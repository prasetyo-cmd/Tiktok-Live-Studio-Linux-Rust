# Ringkasan & Audit Aplikasi: TikTok LIVE Studio Lite (`tiktok-studio-rust`)

**Tanggal Audit:** 16 Desember 2026  
**Versi Repositori:** `1.6.3`  
**Lisensi:** `GPL-3.0-only` (dengan atribusi di `NOTICE`)  
**Platform Target:** Windows 10 / Windows 11 x64

---

## 1. Ini Aplikasi Apa?

**TikTok LIVE Studio Lite** adalah aplikasi desktop Windows tidak resmi (*unofficial client*) untuk melakukan **live streaming** dan **rekaman (recording)** ke TikTok menggunakan **MediaSDK** resmi milik TikTok LIVE Studio (`1.41.2`).

Aplikasi ini dibangun untuk menggantikan UI bawaan TikTok LIVE Studio resmi yang berat (berbasis Electron penuh dengan banyak *BrowserWindow*, Lynx views, dan AISDK) dengan **antarmuka native Rust bergaya OBS Studio** yang jauh lebih ringan, namun tetap kompatibel dengan protokol MediaSDK, autentikasi, serta fitur siaran TikTok LIVE.

---

## 2. Teknologi yang Digunakan (*Tech Stack*)

Proyek ini menggunakan arsitektur **hibrida Rust + Headless Electron/Node.js**:

### A. Frontend & Core Engine (Rust — Edition 2024, `rustc 1.88+`)
Workspace Cargo (`Cargo.toml`) terdiri dari 3 crate utama + 3 crate port algoritma referensi:
1. **`crates/studio-app` (`tiktok-studio-lite`)**:
   - **GUI Framework:** `eframe` `0.31` (`egui`) untuk antarmuka desktop native yang ringan.
   - **Grafis & Preview Windows:** `windows` `0.58` (Direct3D11, DXGI, Win32 Foundation, Threading) untuk komposisi preview dan shared texture.
   - **Utilitas:** `image` `0.25` (JPEG/PNG/WebP), `qrcode` `0.14` (login QR), `crc32fast`, `serde` / `serde_json`, `tauri-winres` `0.3.7`.
2. **`crates/studio-core`**:
   - **IPC Client (`bridge_client.rs`):** Komunikasi antar-proses menggunakan Windows Named Pipes.
   - **Engine Updater (`engine_updater/`):** Pengunduh parsial berbasis HTTP Range via `WinHTTP`, parser installer NSIS (`nsis.rs`), verifikasi hash MD5, dan verifikasi tanda tangan digital Windows (`authenticode.rs`).
   - **Keamanan & Utilitas:** `zip_extract.rs` (ekstraksi `.overlay` ZIP yang aman), `session_import.rs` (impor cookie sesi dari aplikasi resmi), `runtime_guard.rs`, `flate2`, `getrandom`, `md-5`.
   - **Porting Logika TikTok (`reference-js/rust/`):** `ingest-selector-rs`, `bandwidth-probe-rs`, dan `auto-adapt-rs`.
3. **`crates/studio-installer` (`tiktok-studio-lite-setup`)**:
   - Installer & uninstaller GUI mandiri berbasis `eframe` `0.31` dan `flate2`.

### B. Headless Runtime Bridge (`bridge/app/` — Node.js / Electron)
- Berjalan di dalam host Electron milik runtime **TikTok LIVE Studio 1.41.2** (`.runtime/TikTok LIVE Studio.exe`) tanpa membuka jendela UI bawaan.
- **Dependensi npm:** Hanya `protobufjs` (`^8.8.1`) untuk memanggil RPC MediaSDK dan melakukan *decode/encode* pesan Webcast IM (chat, gift, event room).
- **Struktur modul:**
  - `bridge.js` & `protocol_core.js`: Inisialisasi MediaSDK, *dispatch* RPC, dan manajemen state.
  - `rpc/` (`auth.js`, `stream.js`, `scene.js`, `audio.js`, `feed.js`, `boost.js`): Handler RPC untuk login, manajemen room, scene, audio, feed, dan boost card.
  - `runtime/` (`browser_source.js`, `visual_sources.js`, `audio_capture.js`, `live_im.js`, `net_auth.js`, `preview_surface.js`, `capture_guard.js`).

---

## 3. Fitur-Fitur Utama

1. **Manajemen Scene Ganda (Landscape 16:9 & Portrait 9:16):**
   - Tab terpisah untuk **Landscape** dan **Portrait** dengan resolusi dan daftar scene masing-masing, sementara pengaturan Audio Mixer dipakai bersama.
   - Mendukung **Studio Mode** (Preview vs Program dengan tombol *Transition*), *Undo/Redo*, serta **Export/Import Scenes** dalam format JSON dan impor proyek dari **OBS Studio** / **Streamlabs Desktop** (termasuk paket `.overlay`).
2. **Sumber Video & Overlay (*Sources*):**
   - **Game Capture** (hook DX11/DX12 dengan fallback WGC), **Window Capture**, **Display Capture** (dengan opsi *Show Cursor*), **Camera**, **Media Source** (mendukung *crop* dengan `Alt + drag`), **Image / Slideshow**, dan **Browser Source** (untuk alert/overlay seperti Saweria/SociaBuzz, termasuk drag/resize saat layer transparan).
   - Dukungan filter visual dan **LUT** (`.cube` / `.png`).
3. **Audio Mixer & Pemrosesan:**
   - Kontrol volume/mute per channel, serta dukungan **Lyrax AEC/ANS** (Echo Cancellation / Noise Suppression) untuk mikrofon utama.
4. **Integrasi TikTok LIVE & Live Feed:**
   - **Login fleksibel:** Scan QR Code lintas cluster regional (`auth.checkQrConnect`), Browser Login (`auth.openBrowserLogin`), atau impor sesi lokal dari aplikasi TikTok LIVE Studio resmi (`session_import.rs`).
   - **Manage Broadcast:** Mengatur judul stream, kategori gaming, game tags, dan **Boost Cards**.
   - **Live Feed Dock & Pop-out:** Menampilkan chat, gift, like, follow, share, dan subscribe secara real-time via WebSocket Protobuf (`live_im.js`), lengkap dengan kustomisasi **Custom CSS**.
5. **Extension Hub & Fitur Tambahan:**
   - **Mobile Casting:** Paket opsional untuk casting iOS/Android via kabel USB maupun wireless (ByteLink/CastMate/AirPlay).
   - **Viewer Wishes:** Pelacak target donasi/gift dengan katalog gift terintegrasi.
   - **OBS Virtual Camera (Eksperimental):** Mengirim output Program ke driver OBS Virtual Camera Windows melalui shared memory queue (`OBSVirtualCamVideo`).
   - **Low Power Preview & Eco Mode:** Menurunkan FPS preview di editor (atau menjeda saat minimize/Eco Mode) untuk menghemat CPU/GPU tanpa memengaruhi kualitas encoder siaran.
   - **LIVE Diagnostics:** Statistik capture/encoder/jaringan dan *auto-reconnect* hingga 3 kali.

---

## 4. Cara Kerja & Arsitektur (*How It Works*)

1. **Staging Runtime:** Saat pertama dijalankan, aplikasi memeriksa instalasi TikTok LIVE Studio `1.41.2` atau mengunduh biner engine yang dibutuhkan langsung dari CDN resmi TikTok (menggunakan HTTP Range terhadap installer NSIS) lalu menyimpannya ke `.runtime/`.
2. **Peluncuran Headless Bridge:** `BridgeClient` (`crates/studio-core/src/bridge_client.rs`) menjalankan `.runtime/TikTok LIVE Studio.exe` dengan `bridge/app/bridge.js` dalam mode headless (0 jendela persisten, tanpa Lynx/AISDK).
3. **Komunikasi IPC Aman:** Rust dan Bridge berkomunikasi melalui **dua Named Pipe Windows** (`\\.\pipe\ttl_req_<token>` dan `\\.\pipe\ttl_res_<token>`) dengan token nama acak CSPRNG 16-byte dan verifikasi *handshake secret* 32-byte (`TTL_PIPE_SECRET`) menggunakan perbandingan *constant-time*.
4. **Eksekusi MediaSDK & Preview:** Semua perubahan scene, source, audio, dan start/stop stream dikirim dari UI Rust ke Bridge via JSON-RPC over Named Pipe, lalu diterjemahkan oleh `protobufjs` menjadi panggilan ke DLL **MediaSDK_V2**. Hasil *Program composition* dikembalikan ke UI Rust melalui shared texture / preview surface.
5. **Koneksi TikTok:** Permintaan API TikTok (login, `create_room`, boost card, game tags) dan WebSocket *Live IM* ditangani oleh Bridge (`net_auth.js` & `live_im.js`) menggunakan cookie sesi terisolasi di `.userdata/`.

---

## 5. Audit Keamanan & Celah Bahaya (*Security Audit*)

### A. Kontrol Keamanan yang Sudah Baik (Kelebihan)
- **Verifikasi Biner Engine (`authenticode.rs`):** Tidak hanya mengandalkan MD5 (`md5.json` di dalam arsip), pengunduh memverifikasi tanda tangan **Windows Authenticode** (`WinVerifyTrust` + Windows Catalog) terhadap daftar publisher tepercaya (`TikTok Pte. Ltd.`, `ByteDance`, `Microsoft`).
- **Allowlist Host CDN (`engine_updater/mod.rs`):** Unduhan engine dibatasi ketat ke `https://` pada domain resmi TikTok.
- **Anti-ZipSlip (`zip_extract.rs`):** Ekstraksi arsip `.overlay` menolak path traversal (`..`), path absolut, symlink, dan membatasi ukuran dekompresi serta memvalidasi CRC32.
- **IPC Named Pipe Terautentikasi (`bridge_client.rs`):** Menggunakan nama pipe acak CSPRNG dan *per-session secret* 32-byte dengan *constant-time comparison*.
- **Isolasi Browser Source (`browser_source.js`):** Berjalan di partisi terpisah (`persist:browser-sources`) dengan `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, memblokir semua izin sensitif (kamera/mik/lokasi/notifikasi), membatasi navigasi hanya ke `http:`/`https:`, dan menyensor query/token URL pada log debug.

### B. Celah Bahaya & Risiko yang Ditemukan

| Tingkat | Komponen / Lokasi | Deskripsi Celah & Dampak | Rekomendasi Mitigasi |
| :--- | :--- | :--- | :--- |
| **Tinggi** | `crates/studio-core/src/bridge_client.rs` (baris `383`: `--no-sandbox`) | Flag `--no-sandbox` diterapkan **secara global** pada proses Electron. Artinya seluruh renderer—termasuk **Browser Source** yang memuat URL eksternal pihak ketiga—berjalan tanpa OS-level sandbox Chromium. Karena `TikTok LIVE Studio.exe` juga memiliki manifest `requestedExecutionLevel="highestAvailable"`, kerentanan renderer/V8 pada overlay berbahaya dapat bereskalasi menjadi eksekusi kode penuh dengan hak akses user/admin. | Evaluasi pemisahan proses atau penyesuaian ACL folder staging (mis. `ALL APPLICATION PACKAGES`) agar sandbox Chromium dapat diaktifkan kembali, serta pastikan aplikasi tidak dijalankan dengan hak Administrator. |
| **Sedang–Tinggi** | `bridge/app/rpc/auth.js` (baris `208-246`: `auth.openBrowserLogin`) | Jendela login TikTok hanya menyetel `nodeIntegration: false` dan `contextIsolation: true`, namun **tidak menyetel `sandbox: true`**, **tidak memiliki `setWindowOpenHandler`** (popup diizinkan), dan **tidak memiliki filter `will-navigate` / `will-redirect`**. Jika user mengeklik tautan eksternal/OAuth di halaman login, halaman pihak ketiga berjalan di dalam `session.defaultSession` yang menampung cookie sesi TikTok (`sessionid`, `sid_tt`). | Tambahkan `sandbox: true`, blokir popup via `setWindowOpenHandler(() => ({ action: 'deny' }))`, dan batasi `will-navigate` / `will-redirect` hanya ke domain allowlist login TikTok. |
| **Sedang** | `crates/studio-app/src/app/state/sync.rs` (baris `548, 571, 593, 611`), `bridge_client.rs` (baris `493, 940`), `engine_updater/mod.rs` (baris `760`) | Pemanggilan `Command::new("powershell")` dan `Command::new("taskkill")` menggunakan nama executable telanjang (*unqualified*) alih-alih path absolut `System32` (seperti `windows_powershell_exe()`). Di Windows, ini rentan terhadap **PATH / CWD binary hijacking** jika ada file `powershell.exe` atau `taskkill.exe` berbahaya di direktori kerja atau `PATH`. | Gunakan path absolut ke `System32` (mis. `windows_powershell_exe()` dan `%SystemRoot%\System32\taskkill.exe`) di seluruh pemanggilan `Command::new`. |
| **Sedang** | `Scenes > Export Scenes...`, `session_import.rs`, `net_auth.js` | **Export Scene** menyimpan URL Browser Source dalam JSON *plaintext*—padahal URL overlay donasi (Saweria/SociaBuzz/StreamElements) sering mengandung **stream key / token rahasia** di query string. Selain itu, `ttl_device_identity.json` disimpan dalam bentuk JSON biasa di `.userdata/`. | Tambahkan opsi *"Redact sensitive URLs/tokens"* saat Export Scene atau beri peringatan eksplisit di UI. Lindungi data sensitif lokal menggunakan Windows DPAPI jika memungkinkan. |
| **Rendah–Sedang** | `crates/studio-core/src/bridge_client.rs` (`TTL_SOURCE_DIR`) | Verifikasi Authenticode dilakukan saat mengunduh engine dari CDN, tetapi jika user/lingkungan menyetel `TTL_SOURCE_DIR` ke folder lokal lain, `bridge_client.rs` tidak menjalankan ulang verifikasi Authenticode sebelum mengeksekusi biner di folder tersebut. | Jalankan `verify_staged_directory_authenticode` saat staging dari `TTL_SOURCE_DIR` (atau tampilkan peringatan keras jika tanda tangan tidak valid). |
| **Rendah–Sedang** | `bridge/app/runtime/live_im.js` (baris `50`) | `connectImWebSocket` masih memiliki cabang `ws:` (koneksi TCP plaintext `net.connect`) jika URL `pushServer` tidak menggunakan `wss:`. | Terapkan *fail-closed*: tolak protokol selain `wss:` agar lalu lintas Webcast IM selalu terenkripsi TLS. |
| **Rendah** | `bridge/app/runtime/browser_source.js` (baris `561`: `insertCSS`) & `virtual_camera.rs` | `customCss` dari scene yang diimpor disuntikkan langsung ke halaman Browser Source via `insertCSS` (berpotensi dimanfaatkan untuk eksfiltrasi data DOM via CSS `url()` jika mengimpor scene dari sumber asing). Sementara itu, Named Pipe IPC dan Shared Memory `OBSVirtualCamVideo` memakai DACL default user Windows. | Validasi atau beri peringatan keamanan saat mengimpor scene eksternal yang mengandung `customCss` atau URL Browser Source baru. |

---

## 6. Rekomendasi Fitur Baru (*Feature Roadmap*)

### A. Peningkatan Keamanan & Stabilitas
1. **Sanitasi / Masking Token saat Export Scene:** Opsi menyamarkan query parameter rahasia (`key`, `token`, `secret`) secara otomatis saat mengekspor scene untuk dibagikan ke orang lain.
2. **Hardening Browser Login & Command Execution:** Menutup celah `auth.openBrowserLogin` dan mengganti seluruh pemanggilan `powershell`/`taskkill` ke path absolut `System32`.

### B. Fitur Produktivitas Kreator & Streaming
1. **Replay Buffer / Instant Clip:** Menyimpan buffer video 30–120 detik terakhir di RAM agar kreator bisa menyimpan momen penting (*clip*) dengan satu hotkey tanpa harus merekam penuh.
2. **Audio Ducking (Sidechain) & Per-Scene Audio:** Mengecilkan volume BGM/game secara otomatis saat mikrofon berbicara, serta opsi mengikat sumber audio tertentu agar aktif hanya di scene tertentu.
3. **Multi-Track Audio Recording:** Merekam mikrofon, audio game, dan musik ke trek audio terpisah dalam satu file MKV/MP4 untuk memudahkan editing ulang.
4. **Built-in Local Alert & TTS (Text-to-Speech):** Dukungan notifikasi gift/follow/chat dan pembacaan pesan suara secara lokal tanpa bergantung pada Browser Source eksternal.
5. **Auto-Scene Switcher:** Berpindah scene otomatis berdasarkan jendela aplikasi/game yang sedang aktif di foreground.
6. **Local WebSocket / HTTP Control API (Terautentikasi):** Memungkinkan kontrol dari perangkat eksternal (seperti Stream Deck, tablet, atau skrip otomasi) untuk pindah scene, mute audio, atau memicu klip.
