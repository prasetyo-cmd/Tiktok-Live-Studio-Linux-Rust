use eframe::egui;
use std::sync::mpsc;
use tokio::sync::watch;

use tiktok_studio_rust_linux::{
    live::{run_live, LiveNotice},
    obs::{ObsClient, ObsConfig},
    settings::Settings,
    tiktok::{extract_topics, AccountInfo, TikTokApi, Topic, LOGIN_URL},
};

#[derive(Debug)]
enum AppEvent {
    AccountOk { account: AccountInfo, host: String, precheck: String, access: String, topics: Vec<Topic> },
    AccountFailed(String),
    ObsOk(String),
    Notice(LiveNotice),
    ActionFailed(String),
    LiveDone,
}

struct StudioApp {
    rt: tokio::runtime::Runtime,
    tx: mpsc::Sender<AppEvent>,
    rx: mpsc::Receiver<AppEvent>,
    settings: Settings,
    cookie: String,
    obs_password: String,
    title: String,
    topic_id: String,
    game_tag_id: String,
    topics: Vec<Topic>,
    username: String,
    nickname: String,
    account_host: String,
    account_status: String,
    account_ok: bool,
    obs_status: String,
    live_status: String,
    live_active: bool,
    live_room: String,
    rtmp_server: String,
    stream_key: String,
    stop_tx: Option<watch::Sender<bool>>,
    mark_tx: Option<watch::Sender<bool>>,
    busy: bool,
    log: Vec<String>,
    tab: StudioTab,
}

#[derive(PartialEq, Clone, Copy)]
enum StudioTab { Live, Obs, Settings, About }

impl StudioApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(25, 28, 35);
        style.visuals.panel_fill = egui::Color32::from_rgb(17, 20, 26);
        style.spacing.item_spacing = egui::vec2(10.0, 9.0);
        cc.egui_ctx.set_style(style);

        let (tx, rx) = mpsc::channel();
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("Tokio runtime");
        let settings = Settings::load();
        Self {
            rt, tx, rx, title: settings.last_title.clone(), settings,
            cookie: String::new(), obs_password: String::new(), topic_id: "0".into(), game_tag_id: "0".into(), topics: Vec::new(),
            username: String::new(), nickname: String::new(), account_host: String::new(),
            account_status: "Belum login".into(), account_ok: false, obs_status: "Belum terhubung".into(),
            live_status: "IDLE".into(), live_active: false, live_room: String::new(),
            rtmp_server: String::new(), stream_key: String::new(), stop_tx: None, mark_tx: None,
            busy: false, log: vec!["TikTok Studio Rust Linux siap.".into()], tab: StudioTab::Live,
        }
    }

    fn push_log(&mut self, line: impl Into<String>) {
        self.log.push(line.into());
        if self.log.len() > 250 { self.log.remove(0); }
    }

    fn save_settings(&mut self) {
        self.settings.last_title = self.title.clone();
        if let Err(e) = self.settings.save() { self.push_log(format!("Settings tidak tersimpan: {e}")); }
    }

    fn check_login(&mut self) {
        if self.cookie.trim().is_empty() { self.push_log("Cookie TikTok belum diisi."); return; }
        let cookie = self.cookie.trim().to_owned();
        let language = self.settings.language.clone();
        let override_host = self.settings.webcast_host.clone();
        let tx = self.tx.clone();
        self.busy = true;
        self.account_status = "Memeriksa sesi TikTok…".into();
        self.rt.spawn(async move {
            let result = async {
                let mut api = TikTokApi::new(cookie, language, override_host)?;
                let account = api.account_info().await?;
                let precheck = api.detect_host().await?;
                let access_json = api.studio_permission().await.unwrap_or(serde_json::Value::Null);
                let access = access_json["data"]["live_studio_permission_status"].as_str().map(str::to_owned).unwrap_or_else(|| access_json["data"]["live_studio_permission_status"].to_string());
                let topics_json = api.hashtags().await.unwrap_or(serde_json::Value::Null);
                let topics = extract_topics(&topics_json);
                let summary = if precheck["status_code"].as_i64() == Some(0) { "Precheck LIVE: siap".to_owned() } else { format!("Precheck LIVE: {}", precheck["status_msg"].as_str().unwrap_or("perlu diperiksa")) };
                Ok::<_, anyhow::Error>((account, api.host().to_owned(), summary, access, topics))
            }.await;
            match result {
                Ok((account, host, precheck, access, topics)) => { let _ = tx.send(AppEvent::AccountOk { account, host, precheck, access, topics }); }
                Err(e) => { let _ = tx.send(AppEvent::AccountFailed(e.to_string())); }
            }
        });
    }

    fn connect_obs(&mut self) {
        let cfg = ObsConfig { host: self.settings.obs_host.clone(), port: self.settings.obs_port, password: self.obs_password.clone() };
        let tx = self.tx.clone();
        self.obs_status = "Menghubungkan…".into();
        self.rt.spawn(async move {
            let result = async {
                let mut obs = ObsClient::connect(&cfg).await?;
                let version = obs.version().await?;
                // Close cleanly after the test request; do not drop the socket abruptly.
                obs.close().await?;
                Ok::<String, anyhow::Error>(version)
            }.await;
            match result { Ok(v) => { let _ = tx.send(AppEvent::ObsOk(v)); }, Err(e) => { let _ = tx.send(AppEvent::ActionFailed(format!("OBS: {e:#}"))); } }
        });
    }

    fn apply_access(&mut self) {
        let cookie = self.cookie.trim().to_owned();
        let lang = self.settings.language.clone();
        let host = self.account_host.clone();
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            let result = async {
                let api = TikTokApi::new(cookie, lang, host)?;
                api.apply_studio_permission().await
            }.await;
            let message = match result { Ok(v) => format!("Permintaan akses dikirim: {}", v["status_msg"].as_str().unwrap_or("periksa akun TikTok")), Err(e) => format!("Gagal mengajukan akses: {e}") };
            let _ = tx.send(AppEvent::ActionFailed(message));
        });
    }

    fn start_live(&mut self) {
        if !self.account_ok { self.push_log("Login dan verifikasi akun TikTok terlebih dahulu."); return; }
        let cookie = self.cookie.trim().to_owned();
        let title = self.title.clone();
        let topic = if self.topic_id.trim().is_empty() { "0".into() } else { self.topic_id.clone() };
        let game = if self.game_tag_id.trim().is_empty() { "0".into() } else { self.game_tag_id.clone() };
        let language = self.settings.language.clone();
        let host = self.account_host.clone();
        let obs_config = ObsConfig { host: self.settings.obs_host.clone(), port: self.settings.obs_port, password: self.obs_password.clone() };
        let drive_obs = self.settings.drive_obs;
        let vertical = self.settings.vertical;
        let (stop_tx, stop_rx) = watch::channel(false);
        let (mark_tx, mark_rx) = watch::channel(false);
        let (notice_tx, mut notice_rx) = tokio::sync::mpsc::unbounded_channel();
        let app_tx = self.tx.clone();
        self.stop_tx = Some(stop_tx);
        self.mark_tx = Some(mark_tx);
        self.busy = true;
        self.live_active = true;
        self.live_status = "Mempersiapkan LIVE…".into();
        self.save_settings();

        let forward = app_tx.clone();
        self.rt.spawn(async move { while let Some(notice) = notice_rx.recv().await { let _ = forward.send(AppEvent::Notice(notice)); } });
        self.rt.spawn(async move {
            let result = async {
                let api = TikTokApi::new(cookie, language, host)?;
                run_live(api, obs_config, title, topic, game, vertical, drive_obs, stop_rx, mark_rx, notice_tx).await
            }.await;
            if let Err(e) = result { let _ = app_tx.send(AppEvent::ActionFailed(format!("LIVE gagal: {e}"))); }
            let _ = app_tx.send(AppEvent::LiveDone);
        });
    }

    fn end_live(&mut self) {
        if let Some(tx) = &self.stop_tx { let _ = tx.send(true); }
        self.live_status = "Mengakhiri LIVE…".into();
    }

    fn handle_events(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                AppEvent::AccountOk { account, host, precheck, access, topics } => {
                    self.username = account.username;
                    self.nickname = account.nickname;
                    self.account_host = host.clone();
                    self.settings.webcast_host = host.clone();
                    self.account_status = format!("{} · {}", precheck, if access == "1" || access == "true" { "LIVE Studio access granted" } else { "status akses: periksa TikTok" });
                    self.account_ok = true;
                    self.topics = topics;
                    self.busy = false;
                    self.push_log(format!("Login valid: @{} · server {}", self.username, host));
                    self.save_settings();
                }
                AppEvent::AccountFailed(e) => { self.account_status = e.clone(); self.account_ok = false; self.busy = false; self.push_log(e); }
                AppEvent::ObsOk(v) => { self.obs_status = format!("Terhubung · OBS {v}"); self.push_log(self.obs_status.clone()); }
                AppEvent::Notice(notice) => match notice {
                    LiveNotice::Started(room) => {
                        self.live_room = room.room_id;
                        self.rtmp_server = room.server;
                        self.stream_key = room.key;
                        self.push_log("TikTok LIVE room berhasil dibuat.");
                    }
                    LiveNotice::State(s) => { self.live_status = s.clone(); self.push_log(s); }
                    LiveNotice::Warning(s) => self.push_log(format!("PERINGATAN: {s}")),
                    LiveNotice::Ended(s) => { self.live_status = s.clone(); self.push_log(s); }
                },
                AppEvent::ActionFailed(e) => { self.push_log(e.clone()); if e.starts_with("LIVE gagal") { self.live_status = "ERROR".into(); self.live_active = false; self.stop_tx = None; self.mark_tx = None; } else { self.obs_status = e; } self.busy = false; }
                AppEvent::LiveDone => { self.live_active = false; self.busy = false; self.stop_tx = None; self.mark_tx = None; if !self.live_status.contains("ERROR") { self.live_status = "IDLE".into(); } }
            }
        }
    }

    fn live_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("TikTok LIVE");
        ui.label("Hubungkan akun TikTok, siapkan OBS, lalu mulai siaran.");
        ui.add_space(8.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("STATUS");
                let color = if self.live_status.contains("LIVE") { egui::Color32::from_rgb(35, 205, 125) } else if self.live_status.contains("ERROR") { egui::Color32::LIGHT_RED } else { egui::Color32::from_rgb(245, 181, 55) };
                ui.colored_label(color, egui::RichText::new(self.live_status.to_uppercase()).strong());
            });
            if !self.live_room.is_empty() { ui.label(format!("Room ID: {}", if self.settings.privacy_mode { "••••••••" } else { &self.live_room })); }
        });
        ui.add_space(10.0);
        ui.columns(2, |cols| {
            cols[0].group(|ui| {
                ui.heading("Account");
                ui.label(if self.account_ok { format!("{} (@{})", self.nickname, self.username) } else { "Belum terverifikasi".into() });
                ui.label(&self.account_status);
                ui.add(egui::TextEdit::multiline(&mut self.cookie).hint_text("Tempel Cookie TikTok (.tiktok.com) di sini — jangan bagikan ke siapa pun").desired_rows(3));
                ui.horizontal(|ui| {
                    if ui.button("Buka login TikTok").clicked() { let _ = webbrowser::open(LOGIN_URL); }
                    if ui.add_enabled(!self.busy, egui::Button::new("Verifikasi cookie")).clicked() { self.check_login(); }
                });
                if ui.button("Ajukan LIVE Studio access").clicked() && self.account_ok { self.apply_access(); }
            });
            cols[1].group(|ui| {
                ui.heading("Broadcast");
                ui.label("Judul LIVE");
                ui.text_edit_singleline(&mut self.title);
                ui.horizontal(|ui| {
                    ui.label("Topic");
                    egui::ComboBox::from_id_salt("topic_picker")
                        .selected_text(self.topics.iter().find(|t| t.id.as_str() == self.topic_id.as_str()).map(|t| t.title.clone()).unwrap_or_else(|| format!("ID {} (manual/default)", self.topic_id)))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.topic_id, "0".into(), "No topic");
                            for topic in &self.topics { ui.selectable_value(&mut self.topic_id, topic.id.clone(), &topic.title); }
                        });
                });
                ui.horizontal(|ui| { ui.label("Game tag ID"); ui.text_edit_singleline(&mut self.game_tag_id); });
                ui.checkbox(&mut self.settings.vertical, "Portrait / Vertical LIVE");
                ui.checkbox(&mut self.settings.drive_obs, "Drive OBS automatically");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!self.live_active && !self.busy && self.account_ok, egui::Button::new(egui::RichText::new("●  GO LIVE").strong().color(egui::Color32::WHITE).background_color(egui::Color32::from_rgb(205, 42, 73)))).clicked() { self.start_live(); }
                    if ui.add_enabled(self.live_active, egui::Button::new("End LIVE")).clicked() { self.end_live(); }
                });
                if self.live_active && !self.settings.drive_obs && self.live_status.contains("PREPARING") {
                    if ui.button("I've started streaming in OBS / Mark LIVE").clicked() { if let Some(tx) = &self.mark_tx { let _ = tx.send(true); } }
                }
            });
        });
        if !self.rtmp_server.is_empty() {
            ui.add_space(8.0);
            ui.group(|ui| {
                ui.heading("RTMP details");
                ui.label(format!("Server: {}", self.rtmp_server));
                ui.horizontal(|ui| {
                    ui.label(format!("Stream key: {}", if self.settings.privacy_mode { "••••••••••••".into() } else { self.stream_key.clone() }));
                    if ui.button("Copy key").clicked() { ui.ctx().copy_text(self.stream_key.clone()); }
                    if ui.button("Copy server").clicked() { ui.ctx().copy_text(self.rtmp_server.clone()); }
                });
                ui.colored_label(egui::Color32::YELLOW, "Rahasiakan stream key. Jangan tampilkan saat screen sharing.");
            });
        }
    }

    fn obs_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("OBS WebSocket");
        ui.label("OBS Studio 28+ → Tools → WebSocket Server Settings → Enable WebSocket server.");
        if ui.button("Launch OBS").clicked() {
            let launched = std::process::Command::new("obs").spawn();
            match launched { Ok(_) => self.push_log("OBS launched."), Err(e) => self.push_log(format!("Tidak dapat menjalankan 'obs': {e}. Pastikan OBS terpasang dan ada di PATH.")) }
        }
        ui.horizontal(|ui| { ui.label("Host"); ui.text_edit_singleline(&mut self.settings.obs_host); ui.label("Port"); ui.add(egui::DragValue::new(&mut self.settings.obs_port).range(1..=65535)); });
        ui.horizontal(|ui| { ui.label("Password"); ui.add(egui::TextEdit::singleline(&mut self.obs_password).password(true).hint_text("OBS WebSocket password")); });
        if ui.button("Test connection").clicked() { self.connect_obs(); }
        ui.label(&self.obs_status);
        ui.separator();
        ui.heading("OBS setup guide");
        ui.label("1. Install OBS Studio from CachyOS repositories.");
        ui.label("2. Open Tools → WebSocket Server Settings.");
        ui.label("3. Enable server and use port 4455.");
        ui.label("4. Enter host, port and password above.");
        ui.label("5. For vertical LIVE, create a 1080×1920 scene collection in OBS.");
        ui.label("This Rust port controls the stream service and start/stop. The original one-click scene/theme builder is not yet ported.");
    }

    fn settings_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Preferences");
        ui.checkbox(&mut self.settings.privacy_mode, "Hide private information");
        ui.horizontal(|ui| { ui.label("Language"); egui::ComboBox::from_id_salt("language").selected_text(&self.settings.language).show_ui(ui, |ui| { ui.selectable_value(&mut self.settings.language, "en".into(), "English"); ui.selectable_value(&mut self.settings.language, "id".into(), "Bahasa Indonesia"); }); });
        ui.horizontal(|ui| { ui.label("Webcast host override"); ui.text_edit_singleline(&mut self.settings.webcast_host); });
        ui.label("Kosongkan host override untuk deteksi regional otomatis dari cookie TikTok.");
        ui.label("Cookie TikTok dan password OBS tidak disimpan ke settings.json.");
        if ui.button("Save preferences").clicked() { self.save_settings(); self.push_log("Preferensi disimpan."); }
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_events();
        egui::TopBottomPanel::top("topbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("TIKTOK STUDIO");
                ui.label(egui::RichText::new("RUST · LINUX").small().color(egui::Color32::from_rgb(70, 200, 175)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.checkbox(&mut self.settings.privacy_mode, "Privacy mode"); });
            });
        });
        egui::SidePanel::left("navigation").resizable(false).default_width(132.0).show(ctx, |ui| {
            ui.add_space(12.0);
            for (tab, label) in [(StudioTab::Live,"LIVE"),(StudioTab::Obs,"OBS"),(StudioTab::Settings,"Settings"),(StudioTab::About,"About") ] {
                if ui.selectable_label(self.tab == tab, label).clicked() { self.tab = tab; }
            }
            ui.separator();
            ui.label(egui::RichText::new("v0.1.0 Linux port").small().weak());
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.tab {
                    StudioTab::Live => self.live_panel(ui),
                    StudioTab::Obs => self.obs_panel(ui),
                    StudioTab::Settings => self.settings_panel(ui),
                    StudioTab::About => {
                        ui.heading("About this Linux port");
                        ui.label("Community Rust rewrite based on the uploaded LIVE Studio for Linux source and its protocol documentation.");
                        ui.label("Unofficial and not affiliated with TikTok or ByteDance. TikTok may change endpoints or restrict third-party clients.");
                        ui.label("The source project is MIT-licensed. This port is an early functional baseline, not a feature-complete replacement for TikTok LIVE Studio Rust v1.6.4.");
                    }
                }
                ui.separator();
                ui.heading("Activity log");
                egui::ScrollArea::vertical().max_height(150.0).stick_to_bottom(true).show(ui, |ui| {
                    for line in self.log.iter().rev().take(80).rev() { ui.monospace(line); }
                });
            });
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 720.0]).with_min_inner_size([820.0, 600.0]), ..Default::default() };
    eframe::run_native("TikTok Studio Rust Linux", options, Box::new(|cc| Ok(Box::new(StudioApp::new(cc)))))
}
