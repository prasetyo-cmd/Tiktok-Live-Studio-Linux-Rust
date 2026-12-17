use crate::{obs::{ObsClient, ObsConfig}, tiktok::{RoomInfo, TikTokApi}};
use anyhow::Result;
use tokio::{sync::watch, time::{sleep, Duration}};

#[derive(Debug, Clone)]
pub enum LiveNotice {
    Started(RoomInfo),
    State(String),
    Warning(String),
    Ended(String),
}

pub async fn run_live(
    mut api: TikTokApi,
    obs_config: ObsConfig,
    title: String,
    topic_id: String,
    game_tag_id: String,
    vertical: bool,
    drive_obs: bool,
    mut stop_rx: watch::Receiver<bool>,
    mut mark_live_rx: watch::Receiver<bool>,
    tx: tokio::sync::mpsc::UnboundedSender<LiveNotice>,
) -> Result<()> {
    let _ = tx.send(LiveNotice::State("Mendeteksi server regional TikTok…".into()));
    api.detect_host().await?;
    let _ = tx.send(LiveNotice::State("Membuat LIVE room…".into()));
    let room = api.create_room(&title, &topic_id, &game_tag_id, vertical).await?;
    if room.server.is_empty() || room.key.is_empty() {
        let _ = api.ping_anchor(4, &room.ping_room_id, &room.stream_id).await;
        anyhow::bail!("TikTok membuat room tetapi tidak mengirim RTMP push URL yang dapat digunakan OBS");
    }
    let _ = tx.send(LiveNotice::Started(room.clone()));
    let mut obs: Option<(ObsClient, serde_json::Value)> = None;
    if drive_obs {
        let _ = tx.send(LiveNotice::State("Menghubungkan OBS…".into()));
        let setup = async {
            let mut client = ObsClient::connect(&obs_config).await?;
            if client.stream_status().await? { anyhow::bail!("OBS sudah sedang streaming. Hentikan stream yang aktif terlebih dahulu."); }
            let previous = client.get_stream_service().await?;
            client.set_custom_rtmp(&room.server, &room.key).await?;
            if let Err(e) = client.start_stream().await {
                let service_type = previous["streamServiceType"].as_str().unwrap_or("rtmp_custom");
                let settings = previous["streamServiceSettings"].clone();
                let _ = client.restore_stream_service(service_type, settings).await;
                return Err(e);
            }
            Ok::<(ObsClient, serde_json::Value), anyhow::Error>((client, previous))
        }.await;
        match setup {
            Ok(client) => obs = Some(client),
            Err(e) => { let _ = api.ping_anchor(4, &room.ping_room_id, &room.stream_id).await; return Err(e); }
        }
    } else {
        let _ = tx.send(LiveNotice::State("PREPARING — salin RTMP ke OBS lalu klik Mark LIVE".into()));
    }

    let mut live_status: u8 = 1;
    let mut has_been_live = false;
    let _ = tx.send(LiveNotice::State("PREPARING".into()));
    loop {
        tokio::select! {
            _ = sleep(Duration::from_secs(5)) => {
                if let Some((client, _)) = obs.as_mut() {
                    match client.stream_status().await {
                        Ok(true) => { if !has_been_live { has_been_live = true; live_status = 2; let _ = tx.send(LiveNotice::State("LIVE".into())); } }
                        Ok(false) if has_been_live => { let _ = tx.send(LiveNotice::State("OBS berhenti; mengakhiri LIVE…".into())); break; }
                        Ok(false) => {}
                        Err(e) => { let _ = tx.send(LiveNotice::Warning(format!("Status OBS gagal dibaca: {e}"))); }
                    }
                }
                match api.ping_anchor(live_status, &room.ping_room_id, &room.stream_id).await {
                    Ok(body) => {
                        let code = body["status_code"].as_i64().unwrap_or(0);
                        if code == 30003 || code == 0x1c9cf39 { let _ = tx.send(LiveNotice::State("TikTok menyatakan room selesai".into())); break; }
                        if code != 0 && code != 4_003_150 { let _ = tx.send(LiveNotice::Warning(format!("Heartbeat TikTok status_code={code}"))); }
                    }
                    Err(e) => { let _ = tx.send(LiveNotice::Warning(format!("Heartbeat gagal: {e}"))); }
                }
            }
            changed = stop_rx.changed() => {
                if changed.is_err() || *stop_rx.borrow() { break; }
            }
            changed = mark_live_rx.changed(), if !drive_obs && !has_been_live => {
                if changed.is_ok() && *mark_live_rx.borrow() { live_status = 2; has_been_live = true; let _ = tx.send(LiveNotice::State("LIVE (manual OBS)".into())); }
            }
        }
    }
    if let Some((client, previous)) = obs.as_mut() {
        let _ = client.stop_stream().await;
        let service_type = previous["streamServiceType"].as_str().unwrap_or("rtmp_custom");
        let service_settings = previous["streamServiceSettings"].clone();
        if let Err(e) = client.restore_stream_service(service_type, service_settings).await {
            let _ = tx.send(LiveNotice::Warning(format!("Tidak bisa memulihkan OBS stream service sebelumnya: {e}")));
        }
    }
    let _ = api.ping_anchor(4, &room.ping_room_id, &room.stream_id).await;
    let _ = tx.send(LiveNotice::Ended("LIVE selesai".into()));
    Ok(())
}
