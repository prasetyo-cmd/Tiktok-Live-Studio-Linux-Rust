# Prompt Update Fitur Baru — TikTok LIVE Studio Lite (`tiktok-studio-rust`)

Salin dan berikan prompt di bawah ini kepada AI coding agent untuk menambahkan fitur-fitur penting bagi kreator di repositori ini.

---

```markdown
Saya ingin menambahkan fitur-fitur baru yang penting untuk meningkatkan fungsionalitas **TikTok LIVE Studio Lite** (`tiktok-studio-rust`) tanpa mengorbankan performa ringan yang menjadi keunggulan aplikasi ini. Kerjakan fitur berikut dengan mengikuti arsitektur yang sudah ada (UI Rust `eframe`/`egui` di `crates/studio-app` + IPC Named Pipe di `studio-core` + Headless Bridge di `bridge/app/`):

### 1. Replay Buffer / Instant Clip (Simpan Momen Penting Tanpa Rekam Penuh)
- Tambahkan fitur **Replay Buffer** yang dapat diaktifkan/diatur durasinya (mis. 30, 60, 120 detik) di **Settings > Output**.
- Tambahkan tombol **Start/Stop Replay Buffer** dan **Save Replay Clip** di kontrol utama serta dukungannya di **Hotkeys** (`crates/studio-app/src/app/hotkeys.rs`).
- Integrasikan dengan pipeline recording MediaSDK (`bridge/app/rpc/stream.js` & `buildRecordStreamConfig`) atau ring-buffer lokal sehingga kreator dapat menyimpan klip MP4 ke folder rekaman secara instan dengan satu tombol.

### 2. Audio Ducking (Sidechain) & Per-Scene Audio Binding
- Di **Audio Mixer** (`crates/studio-app/src/app/docks/audio_mixer.rs` & `crates/studio-app/src/obs_model/audio.rs`):
  - Tambahkan opsi **Auto-Ducking (Sidechain)**: saat channel **Microphone** mendeteksi suara melewati threshold tertentu, volume channel **Desktop Audio / Game / Media** otomatis diturunkan (mis. -12 dB) dan kembali halus setelah mic diam.
  - Tambahkan opsi **Per-Scene Audio**: izinkan sumber audio tertentu (mis. Media Source atau Browser Source) otomatis di-mute saat tidak berada di scene aktif pada **Program**.

### 3. Multi-Track Audio Recording
- Di **Settings > Audio** (`crates/studio-app/src/app/settings/audio.rs`) dan `bridge/app/protocol/stream_audio.js`:
  - Tambahkan dukungan memilih trek audio (Track 1 untuk Stream utama, Track 2/3 terpisah untuk Mic dan Desktop/Game saat merekam ke MKV/MP4), sehingga kreator dapat mengedit ulang suara game dan mikrofon secara terpisah pasca-live.

### 4. Auto-Scene Switcher (Pindah Scene Otomatis)
- Tambahkan menu/panel **Tools > Auto-Scene Switcher**:
  - Memantau judul/nama executable jendela foreground di Windows (tanpa membebani CPU, mis. polling setiap 500–1000 ms).
  - User dapat membuat aturan pemetaan (contoh: jika `valorant.exe` aktif → pindah ke Scene "Gaming"; jika kembali ke desktop/browser → pindah ke Scene "Just Chatting").
  - Mendukung mode transisi otomatis baik di mode normal maupun Studio Mode.

### 5. Local WebSocket / HTTP Remote Control API (Untuk Stream Deck / Tablet)
- Tambahkan server kontrol lokal opsional (off by default, bind hanya ke `127.0.0.1` atau LAN dengan **token autentikasi wajib**):
  - Endpoint/event dasar: daftar scene, ganti scene (`SwitchScene`), toggle mute channel audio (`ToggleAudioMute`), toggle visibilitas source (`ToggleSourceVisible`), start/stop stream & recording, dan simpan Replay Clip.
  - Integrasikan eksekusi aksinya dengan `crates/studio-app/src/app/state/actions.rs`.

### 6. Built-in Local Alert & Text-to-Speech (TTS) Dasar
- Manfaatkan event Webcast IM yang sudah diterima oleh `live_im.js` (Chat, Gift, Follow, Join):
  - Tambahkan opsi di **Live Feed Settings** untuk membacakan pesan chat/gift tertentu menggunakan Windows SAPI / TTS lokal (dengan filter minimum diamond, cooldown, dan daftar kata terlarang) tanpa harus bergantung pada Browser Source eksternal.

### Prinsip Implementasi & Verifikasi
- Pastikan fitur baru tidak menaikkan penggunaan RAM/CPU saat tidak diaktifkan (lazy initialization).
- Pastikan kompatibilitas **Landscape (16:9)** dan **Portrait (9:16)** tetap terjaga.
- Tambahkan unit test di Rust (`cargo test`) dan JS (`node --test bridge/test/*.test.js`), serta verifikasi kompilasi rilis tanpa warning baru.
```
