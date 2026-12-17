# Prompt Verifikasi & QA Semua Fitur (Suara, Gambar, Video & Otomasi) — TikTok LIVE Studio Lite (`tiktok-studio-rust`)

Salin dan berikan prompt di bawah ini kepada AI coding agent atau gunakan sebagai panduan QA menyeluruh untuk memastikan **hasil suara, gambar/video, rekaman, fitur baru, keamanan, dan performa** berjalan sempurna di Windows 10/11 x64.

---

```markdown
Saya ingin melakukan pengujian menyeluruh (verifikasi teknis otomatis + panduan cek kualitas suara & gambar) pada **TikTok LIVE Studio Lite** (`tiktok-studio-rust`). Jalankan langkah otomatis yang memungkinkan, verifikasi setiap modul, lalu buat laporan ringkas berstatus **PASS / WARN / FAIL** lengkap dengan langkah perbaikan jika ada temuan.

---

### 1. Verifikasi Otomatis (Build, Test, Self-Check)
Jalankan dan pastikan seluruh perintah berikut lolos tanpa error:
1. **Rust Lints & Unit Tests:**
   - `cargo clippy --workspace --all-targets` (target: `0` error, `0` warning).
   - `cargo test --workspace --no-fail-fast` (pastikan semua test di `studio-core`, `studio-installer`, dan `tiktok-studio-lite` lolos, termasuk test `audio_ducking`, `remote_api`, `tts`, `automation`, `obs_import`, `bridge_client`, `win32_util`).
2. **Bridge JS Tests:**
   - `node --test bridge\test\auth.test.js bridge\test\boost.test.js bridge\test\browser.test.js bridge\test\capture_guard.test.js bridge\test\features.test.js bridge\test\feed.test.js bridge\test\preview_surface.test.js bridge\test\scene.test.js bridge\test\visual_sources.test.js`
   - Pastikan test statis konsistensi `ctx` (`browser.test.js`) dan test `features.test.js` (multi-track & replay buffer) lolos 100%.
3. **Headless Engine Self-Check (jika `.runtime` sudah terpasang):**
   - Jalankan `.\target\release\tiktok-studio-lite.exe --self-check`
   - Pastikan output JSON menunjukkan `"selfCheck": "PASS"`, `"mediaSdkReady": true`, `canvasPixelsCheck` bukan layar hitam kosong, dan `encodersCheck` mendeteksi encoder video & audio (`FDK_AAC` / hardware H.264).

---

### 2. Cek Kualitas Suara & Hasil Audio
Periksa kode & jalankan verifikasi untuk setiap aspek audio berikut:
1. **Input Mic, Desktop Audio & App Audio:**
   - Pastikan perangkat default Windows terdeteksi dan VU Meter bergerak responsif di **Audio Mixer**.
   - Cek **Lyrax AEC/ANS** pada Mic utama tidak menyebabkan suara putus-putus atau bisu.
   - Uji *Audio Monitoring* (`Monitor Off`, `Monitor Only`, `Monitor and Output`) di **Advanced Audio Properties**.
2. **Audio Ducking (Sidechain):**
   - Aktifkan **Settings > Audio > Auto-Ducking (Sidechain)** (mis. Attenuation `-12 dB`, Threshold `0.18`).
   - Putar audio/musik di Desktop lalu bicara ke Mic: pastikan badge **`DUCK`** muncul di Audio Mixer, volume Desktop turun halus saat bicara, dan kembali normal halus setelah berhenti (*hold* + *release*).
   - Matikan Auto-Ducking saat sedang ducking: pastikan volume langsung kembali 100% tanpa nyangkut.
3. **Per-Scene Audio Binding:**
   - Di **Advanced Audio Properties**, ikat satu channel audio ke Scene A saja (bukan `All Scenes`).
   - Pindah ke Scene B: pastikan indikator berubah menjadi **`SCENE OFF`** dan suara channel tersebut otomatis di-mute di Program. Kembali ke Scene A: suara aktif lagi.
4. **Multi-Track Audio Recording:**
   - Di **Settings > Audio**, klik preset **`Stream (T1) + Split Mic (T2) / Desktop (T3)`** dan pilih format **`MKV`** atau **`MP4`** di **Settings > Output**.
   - Rekam 10 detik sambil berbicara + memutar musik, lalu inspeksi file hasil rekaman (mis. via VLC / `ffprobe` jika tersedia):
     - Pastikan file valid (tidak 0 byte, tidak korup).
     - Pastikan audio tidak pecah, tidak *clipping*, dan sinkron dengan video.
     - Periksa jumlah stream audio / track yang tertulis sesuai bitmask `record_audio_track_mask`.
5. **Local TTS (Voice Alerts):**
   - Buka **Live Feed > Gear (Settings) > Local TTS (Voice Alerts)**.
   - Aktifkan TTS, klik **Test TTS**: pastikan suara Windows SAPI terdengar jelas sesuai pengaturan *Volume* dan *Rate*.
   - Verifikasi pesan yang berisi URL (`https://...`), kata di *Banned Words*, atau gift di bawah *Min Diamonds* tidak dibacakan.

---

### 3. Cek Kualitas Gambar, Visual & Hasil Video
1. **Semua Tipe Source:**
   - **Display Capture:** gambar tajam, bukan layar hitam; aktifkan **Show Cursor** dan gerakkan mouse untuk memastikan kursor terlihat mulus.
   - **Window & Game Capture:** tidak menangkap jendela Studio Lite sendiri, proporsi/crop rapi (tidak terpotong seperempat layar saat resize).
   - **Camera / Media Source / Image:** warna akurat (tidak terbalik/washed out), *Alt-drag crop* & *Reset Crop* berfungsi.
   - **Browser Source (Alert/Overlay):** latar belakang transparan (tidak kilatan putih), animasi berjalan mulus, dan bisa digeser/resize meski sedang transparan.
2. **Landscape (16:9) & Portrait (9:16) + Studio Mode:**
   - Pindah tab **Landscape** ↔ **Portrait**: pastikan scene, resolusi, dan layout masing-masing tersimpan terpisah tanpa merusak Audio Mixer.
   - Aktifkan **Studio Mode**: edit scene di Preview lalu klik **Transition**; pastikan Program berubah halus dan tidak berkedip hitam.
3. **Recording & Replay Buffer (Instant Clip):**
   - Aktifkan **Settings > Output > Enable Replay Buffer** (durasi `15s` atau `30s`).
   - Klik **Start Replay Buffer** di Controls (atau via Hotkey), tunggu ~5–10 detik, lalu klik **Save Clip** (atau via Hotkey).
   - Putar file `replay_*.mp4` di folder rekaman: pastikan video mulus, resolusi & FPS sesuai canvas, gambar tidak hitam, audio ikut terekam, dan Replay Buffer tetap aktif setelah save.
   - Klik **Stop Replay** dan pastikan folder sementara `.replay_tmp` otomatis terhapus bersih.
4. **OBS Virtual Camera (Opsional):**
   - Jika driver OBS Virtual Camera terpasang, uji **Tools > Start OBS Virtual Camera (Program)** dan cek output-nya di aplikasi kamera/Discord/Zoom.

---

### 4. Cek Otomasi, Keamanan & Performa
1. **Auto-Scene Switcher (`Tools > Auto-Scene Switcher...`):**
   - Aktifkan dan buat 1 aturan (mis. `notepad.exe` → Scene 2, fallback → Scene 1).
   - Pindah fokus ke Notepad lalu kembali ke jendela lain: pastikan scene berpindah otomatis (termasuk auto-transition saat Studio Mode aktif).
2. **Remote Control API (`Tools > Remote Control API...`):**
   - Aktifkan pada `127.0.0.1:44560`, salin Auth Token.
   - Uji `GET http://127.0.0.1:44560/api/status` **tanpa token** → wajib ditolak `401 Unauthorized`.
   - Uji `GET /api/status` **dengan header `Authorization: Bearer <token>`** → wajib `200 OK` berisi daftar scene & audio.
   - Uji `POST /api/action` (`{"action":"SwitchScene","index":0}` dan `{"action":"ToggleAudioMute","channel":"Mic/Aux"}`) serta koneksi `ws://127.0.0.1:44560/ws?token=<token>`.
3. **Keamanan Export/Import Scene:**
   - Uji **Scenes > Export Scenes...** dengan checkbox redaksi aktif → pastikan query/token URL Browser Source diganti `<REDACTED>`.
   - Uji **Import Scenes...** dengan file yang memuat `customCss` berisi `url(...)` → pastikan muncul peringatan keamanan + opsi *Strip External CSS*.
4. **Performa & Clean Shutdown:**
   - Bandingkan penggunaan CPU/GPU saat *Low Power Preview* / *Eco Mode* aktif vs nonaktif.
   - Tutup aplikasi secara normal, lalu cek Task Manager / `tasklist`: pastikan tidak ada proses `TikTok LIVE Studio.exe` (dari `.runtime`) atau `MediaSDK_Server.exe` yang tersisa.

---

### Format Laporan yang Diharapkan
Sajikan ringkasan dalam tabel:
| Kategori | Item Uji | Status (PASS / WARN / FAIL / SKIP) | Catatan / Bukti Output |
| :--- | :--- | :--- | :--- |

Jika ada item **FAIL** atau masalah kualitas suara/gambar, jelaskan akar penyebabnya (file & baris kode terkait) dan berikan langkah perbaikan konkret.
```
