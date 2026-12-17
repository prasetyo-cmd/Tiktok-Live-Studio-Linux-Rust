use anyhow::{anyhow, Context, Result};
use reqwest::{Client, Method};
use serde_json::{json, Value};
use std::time::Duration;
use url::Url;

pub const AID: u32 = 8311;
pub const APP_NAME: &str = "tiktok_live_studio";
pub const VERSION: &str = "1.38.0";
pub const LIVE_MODE: u8 = 6;
pub const WEBCAST_DEFAULT: &str = "https://webcast.tiktokv.com";
pub const LOGIN_URL: &str = "https://www.tiktok.com/login";
pub const WWW: &str = "https://www.tiktok.com";

#[derive(Clone)]
pub struct TikTokApi {
    http: Client,
    cookie: String,
    language: String,
    webcast_host: String,
}

#[derive(Debug, Clone)]
pub struct AccountInfo {
    pub user_id: String,
    pub username: String,
    pub nickname: String,
}

#[derive(Debug, Clone)]
pub struct Topic {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct RoomInfo {
    pub room_id: String,
    pub ping_room_id: String,
    pub stream_id: String,
    pub title: String,
    pub server: String,
    pub key: String,
}

impl TikTokApi {
    pub fn new(cookie: String, language: String, override_host: String) -> Result<Self> {
        if cookie.trim().is_empty() { return Err(anyhow!("Cookie TikTok belum diisi")); }
        let cookie = normalize_cookie(&cookie);
        let http = Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent(format!("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36 TikTokLIVEStudio/{VERSION}"))
            .build()?;
        Ok(Self { http, cookie, language, webcast_host: if override_host.trim().is_empty() { WEBCAST_DEFAULT.into() } else { override_host.trim_end_matches('/').into() } })
    }

    pub fn set_host(&mut self, host: String) { self.webcast_host = host; }
    pub fn host(&self) -> &str { &self.webcast_host }

    fn common_params(&self) -> Vec<(String, String)> {
        let tz = std::env::var("TZ").unwrap_or_else(|_| "Asia/Jakarta".into());
        vec![
            ("aid".into(), AID.to_string()),
            ("app_name".into(), APP_NAME.into()),
            ("channel".into(), "studio".into()),
            ("device_platform".into(), "mac".into()),
            ("version_code".into(), VERSION.into()),
            ("webcast_sdk_version".into(), "1380".into()),
            ("live_mode".into(), LIVE_MODE.to_string()),
            ("language".into(), self.language.clone()),
            ("app_language".into(), self.language.clone()),
            ("webcast_language".into(), self.language.clone()),
            ("device_id".into(), "0".into()),
            ("install_id".into(), "0".into()),
            ("timezone_name".into(), tz),
            ("browser_language".into(), self.language.clone()),
            ("browser_platform".into(), "MacIntel".into()),
            ("browser_name".into(), "Mozilla".into()),
            ("browser_version".into(), "5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 Chrome/130.0.0.0 Safari/537.36".into()),
        ]
    }

    async fn request(&self, method: Method, path: &str, params: Vec<(String, String)>, form: Option<Vec<(String, String)>>, www: bool) -> Result<Value> {
        let base = if www { WWW } else { &self.webcast_host };
        let mut url = Url::parse(base)?.join(path)?;
        let mut query = if www { Vec::new() } else { self.common_params() };
        if !www {
            if let Some(region) = cookie_value(&self.cookie, "store-country-code") {
                query.push(("priority_region".into(), region));
            }
        }
        query.extend(params);
        url.query_pairs_mut().extend_pairs(query.iter().map(|(k,v)| (k.as_str(), v.as_str())));

        let region = cookie_value(&self.cookie, "store-country-code");
        let mut req = self.http.request(method.clone(), url)
            .header("accept", "application/json, text/plain, */*")
            .header("content-type", "application/x-www-form-urlencoded; charset=UTF-8")
            .header("sdk_aid", AID.to_string())
            .header("referer", "https://www.tiktok.com/")
            .header("cookie", self.cookie.as_str());
        if let Some(region) = region { req = req.header("x-tt-store-region", region); }

        if let Some(fields) = form {
            let body = serde_urlencoded::to_string(&fields)?;
            let digest = format!("{:x}", md5::compute(body.as_bytes()));
            req = req.body(body).header("x-ss-stub", digest);
        }
        let response = req.send().await.context("Gagal menghubungi endpoint TikTok")?;
        let status = response.status();
        let logid = response.headers().get("x-tt-logid").and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
        let text = response.text().await?;
        if !status.is_success() { return Err(anyhow!("TikTok HTTP {} (log id {}): {}", status, logid, text.chars().take(250).collect::<String>())); }
        let mut value: Value = serde_json::from_str(&text).context("Respons TikTok bukan JSON")?;
        if let Some(obj) = value.as_object_mut() { obj.insert("__log_id".into(), json!(logid)); }
        Ok(value)
    }

    pub async fn account_info(&self) -> Result<AccountInfo> {
        let body = self.request(Method::GET, "/passport/web/account/info/", vec![
            ("aid".into(), AID.to_string()),
            ("app_name".into(), APP_NAME.into()),
            ("device_platform".into(), "web_pc".into()),
        ], None, true).await?;
        let d = &body["data"];
        let user_id = d["user_id_str"].as_str().map(str::to_owned)
            .or_else(|| d["user_id"].as_i64().map(|n| n.to_string()))
            .ok_or_else(|| anyhow!("Cookie tidak valid / belum login: {}", api_message(&body)))?;
        Ok(AccountInfo {
            user_id,
            username: d["username"].as_str().unwrap_or("").into(),
            nickname: d["screen_name"].as_str().or(d["name"].as_str()).or(d["username"].as_str()).unwrap_or("").into(),
        })
    }

    pub async fn detect_host(&mut self) -> Result<Value> {
        let country = cookie_value(&self.cookie, "store-country-code").unwrap_or_default();
        let idc = cookie_value(&self.cookie, "tt-target-idc").or_else(|| cookie_value(&self.cookie, "store-idc")).unwrap_or_default().to_lowercase();
        let alias = match idc.as_str() { "ttp" => "useast5", "ttp2" => "useast8", "sg"|"my" => "alisg", "va"|"maliva" => "useast1a", "ie"|"eu"|"eu-ttp"|"eu-ttp2"|"gcp"|"useast2a" => "no1a", _ => idc.as_str() };
        let mut hosts = Vec::new();
        if self.webcast_host != WEBCAST_DEFAULT && !self.webcast_host.trim().is_empty() { hosts.push(self.webcast_host.clone()); }
        if let Some(h) = host_for_idc(alias) { hosts.push(h.to_string()); }
        if country.eq_ignore_ascii_case("us") {
            hosts.push("https://webcast16-normal-useast5.tiktokv.us".into());
            hosts.push("https://webcast16-normal-useast8.tiktokv.us".into());
        }
        for h in ["https://webcast16-normal-c-alisg.tiktokv.com", "https://webcast16-normal-c-useast1a.tiktokv.com", "https://webcast16-normal-no1a.tiktokv.eu", WEBCAST_DEFAULT] {
            if !hosts.iter().any(|v| v == h) { hosts.push(h.into()); }
        }
        for host in hosts {
            self.webcast_host = host;
            if let Ok(body) = self.get_create_info().await {
                if body["status_code"].as_i64() != Some(20003) { return Ok(body); }
            }
        }
        Err(anyhow!("Tidak menemukan regional TikTok LIVE server yang menerima sesi ini"))
    }

    pub async fn get_create_info(&self) -> Result<Value> {
        self.request(Method::GET, "/webcast/room/create_info/", vec![("live_studio".into(), "1".into())], None, false).await
    }
    pub async fn studio_permission(&self) -> Result<Value> { self.request(Method::GET, "/webcast/room/live_podcast/", vec![], None, false).await }
    pub async fn check_studio_access(&self) -> Result<Value> { self.request(Method::GET, "/webcast/eco/check_access/", vec![("permission_type".into(), "1".into())], None, false).await }
    pub async fn apply_studio_permission(&self) -> Result<Value> { self.request(Method::POST, "/webcast/room/live_permission/apply/", vec![], Some(vec![("permission_name".into(), "live_studio".into())]), false).await }
    pub async fn hashtags(&self) -> Result<Value> { self.request(Method::GET, "/webcast/room/hashtag/list/", vec![("live_studio".into(), "1".into())], None, false).await }

    pub async fn create_room(&self, title: &str, hashtag_id: &str, game_tag_id: &str, vertical: bool) -> Result<RoomInfo> {
        let fields = vec![
            ("title".into(), if title.trim().is_empty() { "LIVE".into() } else { title.into() }),
            ("live_studio".into(), "1".into()), ("gen_replay".into(), "true".into()),
            ("chat_auth".into(), "1".into()), ("gift_auth".into(), "1".into()), ("chat_l2".into(), "1".into()),
            ("star_comment_switch".into(), "true".into()), ("cover_uri".into(), "".into()),
            ("close_room_when_close_stream".into(), "false".into()),
            ("hashtag_id".into(), hashtag_id.to_owned()), ("game_tag_id".into(), game_tag_id.to_owned()),
            ("multi_stream_scene".into(), "0".into()), ("multi_stream_source".into(), if vertical { "1" } else { "0" }.into()),
        ];
        let body = self.request(Method::POST, "/webcast/room/create/", vec![], Some(fields), false).await?;
        let code = body["status_code"].as_i64().unwrap_or(-1);
        if code != 0 {
            let suffix = if code == 20800 { " Akun ini belum mendapat LIVE Studio access." } else { "" };
            return Err(anyhow!("TikTok menolak pembuatan LIVE: {} (status_code={}).{}", api_message(&body), code, suffix));
        }
        let d = &body["data"];
        let room_id = first_string(&[&d["living_room_attrs"]["room_id_str"], &d["room_id_str"], &d["room_id"]]);
        let stream_id = first_string(&[&d["stream_id_str"], &d["stream_id"]]);
        let push_url = first_string(&[&d["stream_url"]["rtmp_push_url"], &d["stream_url"]["push_url"]]);
        let (server, key) = split_push_url(&push_url).unwrap_or_default();
        if room_id.is_empty() || stream_id.is_empty() { return Err(anyhow!("Respons room TikTok tidak lengkap (room_id/stream_id kosong)")); }
        Ok(RoomInfo { room_id: room_id.clone(), ping_room_id: room_id, stream_id, title: title.into(), server, key })
    }

    pub async fn ping_anchor(&self, status: u8, room_id: &str, stream_id: &str) -> Result<Value> {
        self.request(Method::POST, "/webcast/room/ping/anchor/", vec![], Some(vec![
            ("status".into(), status.to_string()), ("room_id".into(), room_id.into()), ("stream_id".into(), stream_id.into()),
        ]), false).await
    }
}

pub fn extract_topics(body: &Value) -> Vec<Topic> {
    fn walk(node: &Value, depth: usize, out: &mut Vec<Topic>) {
        if depth > 6 || out.len() >= 200 { return; }
        match node {
            Value::Array(items) => for item in items { walk(item, depth + 1, out); },
            Value::Object(map) => {
                let id = map.get("id_str").or_else(|| map.get("id"));
                let title = ["title", "show_name", "full_name"].iter().find_map(|k| map.get(*k).and_then(Value::as_str));
                if let (Some(id), Some(title)) = (id, title) {
                    let id = id.as_str().map(str::to_owned).or_else(|| id.as_i64().map(|n| n.to_string())).unwrap_or_default();
                    if !id.is_empty() && id != "0" && !title.trim().is_empty() && !out.iter().any(|t| t.id == id) {
                        out.push(Topic { id, title: title.to_owned() });
                    }
                }
                for value in map.values() { walk(value, depth + 1, out); }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&body["data"], 0, &mut out);
    out
}

pub fn api_message(v: &Value) -> String {
    v["data"]["message"].as_str().or(v["message"].as_str()).or(v["status_msg"].as_str()).unwrap_or("Tidak ada keterangan dari TikTok").to_owned()
}
fn first_string(values: &[&Value]) -> String {
    values.iter().find_map(|v| v.as_str().map(str::to_owned).or_else(|| v.as_i64().map(|n| n.to_string()))).unwrap_or_default()
}
fn split_push_url(push: &str) -> Option<(String,String)> {
    let u = Url::parse(push).ok()?;
    if u.scheme() != "rtmp" && u.scheme() != "rtmps" { return None; }
    let path = u.path().trim_start_matches('/');
    let (base_path, key_path) = path.rsplit_once('/')?;
    let mut server = format!("{}://{}", u.scheme(), u.host_str()?);
    if let Some(port) = u.port() { server.push_str(&format!(":{}", port)); }
    if !base_path.is_empty() { server.push('/'); server.push_str(base_path); }
    server.push('/');
    let mut key = key_path.to_string();
    if let Some(q) = u.query() { key.push('?'); key.push_str(q); }
    Some((server, key))
}
fn cookie_value(cookie: &str, name: &str) -> Option<String> {
    cookie.split(';').filter_map(|p| p.trim().split_once('=')).find(|(k,_)| *k == name).map(|(_,v)|v.to_owned())
}

fn normalize_cookie(cookie: &str) -> String {
    let mut parts: Vec<String> = cookie.split(';').map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned).collect();
    let has_sessionid = parts.iter().any(|p| p.split_once('=').map(|(k,_)| k == "sessionid").unwrap_or(false));
    if !has_sessionid {
        if let Some(sessionid_ss) = parts.iter().find_map(|p| p.split_once('=').filter(|(k,_)| *k == "sessionid_ss").map(|(_,v)| v.to_owned())) {
            parts.push(format!("sessionid={sessionid_ss}"));
        }
    }
    parts.join("; ")
}
fn host_for_idc(idc: &str) -> Option<&'static str> {
    match idc {
        "useast5" => Some("https://webcast16-normal-useast5.tiktokv.us"),
        "useast8" => Some("https://webcast16-normal-useast8.tiktokv.us"),
        "alisg" => Some("https://webcast16-normal-c-alisg.tiktokv.com"),
        "useast1a" => Some("https://webcast16-normal-c-useast1a.tiktokv.com"),
        "no1a" => Some("https://webcast16-normal-no1a.tiktokv.eu"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_rtmp_push_url_at_last_segment_and_keeps_query_in_key() {
        let (server, key) = split_push_url("rtmp://push.example/live/stream-token?auth=abc").unwrap();
        assert_eq!(server, "rtmp://push.example/live/");
        assert_eq!(key, "stream-token?auth=abc");
    }

    #[test]
    fn rejects_non_rtmp_push_url() {
        assert!(split_push_url("https://example.com/live/key").is_none());
    }

    #[test]
    fn maps_indonesia_singapore_idc_to_alisg() {
        assert_eq!(host_for_idc("alisg"), Some("https://webcast16-normal-c-alisg.tiktokv.com"));
    }

    #[test]
    fn extracts_cookie_values_from_cookie_header() {
        let c = "sessionid=abc; tt-target-idc=alisg; store-country-code=id";
        assert_eq!(cookie_value(c, "tt-target-idc").as_deref(), Some("alisg"));
        assert_eq!(cookie_value(c, "store-country-code").as_deref(), Some("id"));
        assert_eq!(normalize_cookie("sessionid_ss=xyz; foo=bar"), "sessionid_ss=xyz; foo=bar; sessionid=xyz");
    }

    #[test]
    fn extracts_topic_ids_from_nested_response_objects() {
        let v = json!({"data":{"items":[{"id":123,"title":"Gaming"},{"id_str":"456","show_name":"Music"}]}});
        let topics = extract_topics(&v);
        assert_eq!(topics.len(), 2);
        assert_eq!(topics[0].title, "Gaming");
    }
}
