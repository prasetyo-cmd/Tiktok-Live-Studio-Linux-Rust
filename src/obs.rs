use anyhow::{anyhow, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::{net::TcpStream, time::{timeout, Duration}};
use tokio_tungstenite::{connect_async, tungstenite::{client::IntoClientRequest, Message}, MaybeTlsStream, WebSocketStream};

pub struct ObsConfig {
    pub host: String,
    pub port: u16,
    pub password: String,
}

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub struct ObsClient { ws: Ws, next_id: u64, pub version: String }

impl ObsClient {
    pub async fn connect(cfg: &ObsConfig) -> Result<Self> {
        let endpoint = format!("ws://{}:{}", cfg.host, cfg.port);
        let mut request = endpoint.into_client_request()?;
        request.headers_mut().insert("Sec-WebSocket-Protocol", "obswebsocket.json".parse()?);
        let (mut ws, _) = timeout(Duration::from_secs(8), connect_async(request)).await
            .context("Timeout saat membuka koneksi OBS")?
            .with_context(|| format!("Tidak bisa tersambung ke OBS di {}:{}; aktifkan WebSocket Server", cfg.host, cfg.port))?;
        let hello = timeout(Duration::from_secs(8), next_json(&mut ws))
            .await
            .context("Timeout menunggu pesan Hello dari OBS (op=0)")?
            .context("Gagal membaca pesan Hello OBS")?;
        if hello["op"].as_u64() != Some(0) { return Err(anyhow!("OBS tidak mengirim Hello (op 0)")); }
        let version = hello["d"]["obsWebSocketVersion"].as_str().unwrap_or("unknown").to_owned();
        let mut identify = json!({ "rpcVersion": 1, "eventSubscriptions": 65_600 });
        if let Some(auth) = hello.get("d").and_then(|d| d.get("authentication")) {
            if cfg.password.is_empty() { return Err(anyhow!("OBS membutuhkan password WebSocket")); }
            let salt = auth["salt"].as_str().unwrap_or("");
            let challenge = auth["challenge"].as_str().unwrap_or("");
            identify["authentication"] = json!(obs_auth(&cfg.password, salt, challenge));
        }
        ws.send(Message::Text(json!({"op":1,"d":identify}).to_string().into()))
            .await
            .context("Gagal mengirim pesan Identify ke OBS")?;
        loop {
            let msg = timeout(Duration::from_secs(8), next_json(&mut ws))
                .await
                .context("Timeout menunggu OBS menerima Identify")?
                .context("Gagal membaca respons Identify OBS")?;
            match msg["op"].as_u64() {
                Some(2) => break,
                Some(7) => return Err(anyhow!("OBS mengirim RequestResponse saat Identify: code={}, comment={}",
                    msg["d"]["requestStatus"]["code"].as_i64().unwrap_or(-1),
                    msg["d"]["requestStatus"]["comment"].as_str().unwrap_or("tidak ada keterangan"))),
                other => return Err(anyhow!("Respons OBS tidak terduga saat Identify: op={other:?}, pesan={msg}")),
            }
        }
        Ok(Self { ws, next_id: 1, version })
    }

    pub async fn call(&mut self, request_type: &str, data: Value) -> Result<Value> {
        let id = self.next_id.to_string();
        self.next_id += 1;
        self.ws.send(Message::Text(json!({
            "op":6,
            "d":{"requestType":request_type,"requestId":id,"requestData":data}
        }).to_string().into())).await?;
        loop {
            let msg = timeout(Duration::from_secs(10), next_json(&mut self.ws))
                .await
                .context(format!("Timeout menunggu respons OBS untuk {request_type}"))?
                .with_context(|| format!("Gagal membaca respons OBS untuk {request_type}"))?;
            if msg["op"].as_u64() != Some(7) || msg["d"]["requestId"].as_str() != Some(id.as_str()) { continue; }
            let status = &msg["d"]["requestStatus"];
            if status["result"].as_bool() == Some(true) { return Ok(msg["d"]["responseData"].clone()); }
            return Err(anyhow!("OBS {} gagal: {} (code {})", request_type,
                status["comment"].as_str().unwrap_or("unknown"), status["code"].as_i64().unwrap_or(-1)));
        }
    }

    pub async fn stream_status(&mut self) -> Result<bool> {
        let result = self.call("GetStreamStatus", json!({})).await?;
        Ok(result["outputActive"].as_bool().unwrap_or(false))
    }

    pub async fn get_stream_service(&mut self) -> Result<Value> {
        self.call("GetStreamServiceSettings", json!({})).await
    }

    pub async fn restore_stream_service(&mut self, service_type: &str, settings: Value) -> Result<()> {
        self.call("SetStreamServiceSettings", json!({
            "streamServiceType": service_type,
            "streamServiceSettings": settings
        })).await?;
        Ok(())
    }

    pub async fn set_custom_rtmp(&mut self, server: &str, key: &str) -> Result<()> {
        self.call("SetStreamServiceSettings", json!({
            "streamServiceType":"rtmp_custom",
            "streamServiceSettings":{"server":server,"key":key,"use_auth":false,"bwtest":false}
        })).await?;
        Ok(())
    }

    pub async fn start_stream(&mut self) -> Result<()> { self.call("StartStream", json!({})).await?; Ok(()) }
    pub async fn stop_stream(&mut self) -> Result<()> { self.call("StopStream", json!({})).await?; Ok(()) }
    pub async fn version(&mut self) -> Result<String> {
        let v = self.call("GetVersion", json!({})).await?;
        Ok(v["obsVersion"].as_str().unwrap_or(&self.version).to_owned())
    }

    /// Send a proper WebSocket close frame instead of dropping the TCP stream.
    pub async fn close(&mut self) -> Result<()> {
        timeout(Duration::from_secs(3), self.ws.close(None))
            .await
            .context("Timeout saat menutup koneksi OBS")?
            .context("Gagal mengirim WebSocket Close ke OBS")?;
        Ok(())
    }
}

async fn next_json(ws: &mut Ws) -> Result<Value> {
    loop {
        let Some(frame_result) = ws.next().await else {
            return Err(anyhow!("OBS menutup aliran WebSocket tanpa mengirim Close frame (kemungkinan TCP reset atau proses OBS berhenti)"));
        };
        let msg = frame_result.context("Gagal membaca frame WebSocket dari OBS")?;
        match msg {
            Message::Text(text) => {
                return serde_json::from_str(text.as_ref())
                    .context("OBS mengirim teks yang bukan JSON valid");
            }
            Message::Ping(data) => {
                ws.send(Message::Pong(data)).await.context("Gagal membalas Ping dari OBS")?;
            }
            Message::Close(frame) => {
                let detail = match frame {
                    Some(frame) => format!("kode={:?}, alasan={}", frame.code, frame.reason),
                    None => "Close frame tanpa kode/alasan".to_owned(),
                };
                return Err(anyhow!("OBS mengirim WebSocket Close frame: {detail}"));
            }
            Message::Binary(_) => return Err(anyhow!("OBS mengirim frame binary; protokol obswebsocket.json mengharapkan JSON teks")),
            Message::Pong(_) | Message::Frame(_) => {}
        }
    }
}

fn sha256_b64(input: &[u8]) -> String { B64.encode(Sha256::digest(input)) }

pub fn obs_auth(password: &str, salt: &str, challenge: &str) -> String {
    // OBS WebSocket v5 authentication:
    // secret = base64(SHA256(password + salt))
    // auth   = base64(SHA256(secret + challenge))
    let mut first = password.as_bytes().to_vec();
    first.extend_from_slice(salt.as_bytes());
    let secret = sha256_b64(&first);

    let mut second = secret.into_bytes();
    second.extend_from_slice(challenge.as_bytes());
    sha256_b64(&second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obs_auth_is_base64_and_deterministic() {
        let a = obs_auth("password", "salt", "challenge");
        assert_eq!(a, obs_auth("password", "salt", "challenge"));
        assert!(!a.is_empty());
        assert!(B64.decode(a).is_ok());
    }

    #[test]
    fn obs_auth_matches_obs_websocket_v5_algorithm() {
        // Test vector calculated from the documented OBS v5 procedure.
        let result = obs_auth(
            "supersecretpassword",
            "lM1GncleQOaCu9lT1yeUZhFYnqhsLLP1G5lAGo3ixaI=",
            "+IxH4CnCiqpX1rM9scsNynZzbOe4KhDeYcTNS3PDaeY=",
        );
        assert_eq!(result, "1Ct943GAT+6YQUUX47Ia/ncufilbe6+oD6lY+5kaCu4=");
    }
}
