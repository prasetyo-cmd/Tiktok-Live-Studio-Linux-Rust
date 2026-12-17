# Prompt Update Keamanan — TikTok LIVE Studio Lite (`tiktok-studio-rust`)

Salin dan berikan prompt di bawah ini kepada AI coding agent untuk melakukan *security hardening* pada repositori ini.

---

```markdown
Saya ingin melakukan peningkatan keamanan (security hardening) pada proyek **TikTok LIVE Studio Lite** (`tiktok-studio-rust`) berdasarkan temuan audit kode sumber. Kerjakan perbaikan berikut secara bertahap, jaga kompatibilitas Windows 10/11 x64, dan tambahkan unit test untuk setiap perubahan penting.

### 1. Hardening `auth.openBrowserLogin` (`bridge/app/rpc/auth.js`)
- Pada `new BrowserWindow(...)` di `auth.openBrowserLogin`:
  - Tambahkan `sandbox: true` di `webPreferences` (tetap pertahankan `nodeIntegration: false` dan `contextIsolation: true`).
  - Tambahkan `win.webContents.setWindowOpenHandler(() => ({ action: 'deny' }))` untuk memblokir popup liar.
  - Tambahkan handler `will-navigate` dan `will-redirect` yang hanya mengizinkan navigasi ke domain login resmi TikTok (`tiktok.com`, `tiktokv.com`, `tiktokv.us`, `tiktokv.eu`, dan subdomain tepercaya terkait) dengan protokol `https:`. Blokir protokol lain (`file:`, `http:`, `javascript:`, dll.) dan domain asing.

### 2. Hilangkan Bare `Command::new("powershell")` dan `"taskkill"` (Mitigasi PATH/CWD Hijacking)
- Ganti semua pemanggilan `Command::new("powershell")` menjadi path absolut `System32` menggunakan `studio_core::engine_updater::windows_powershell_exe()`:
  - `crates/studio-app/src/app/state/sync.rs` (baris sekitar 548, 571, 593, 611, dan pemanggilan serupa lainnya di file tersebut).
  - `crates/studio-core/src/bridge_client.rs` (sekitar baris 493 saat memanggil `stage_runtime.ps1`).
  - `crates/studio-core/src/engine_updater/mod.rs` (sekitar baris 760).
- Buat helper `windows_taskkill_exe()` (atau `system32_exe("taskkill.exe")`) yang mengarah ke `%SystemRoot%\System32\taskkill.exe` dan gunakan di `crates/studio-core/src/bridge_client.rs` (sekitar baris 940) serta tempat lain yang memanggil `taskkill`.

### 3. Paksa `wss://` (Fail-Closed) pada Webcast IM (`bridge/app/runtime/live_im.js`)
- Pada `connectImWebSocket(wsUrl, ...)` di `bridge/app/runtime/live_im.js`:
  - Tolak koneksi jika `u.protocol !== 'wss:'` (hapus fallback plaintext `ws:` / `net.connect`) agar seluruh koneksi WebSocket Live Feed selalu terenkripsi TLS.
  - Tambahkan test di `bridge/test/` untuk memastikan URL `ws://` ditolak.

### 4. Verifikasi Authenticode untuk `TTL_SOURCE_DIR` (`crates/studio-core/src/bridge_client.rs`)
- Saat runtime di-stage atau dijalankan dari `TTL_SOURCE_DIR` (custom source directory), pastikan biner `.exe`/`.dll` tetap melewati `studio_core::authenticode::verify_staged_directory_authenticode` sebelum dieksekusi, kecuali jika mode debug/test eksplisit menonaktifkannya (atau gagalkan dengan pesan error yang jelas jika signature tidak valid).

### 5. Proteksi Token pada Export Scene & Validasi Scene Impor
- Pada fitur **Scenes > Export Scenes...**:
  - Tambahkan opsi checkbox (default aktif): **"Sembunyikan query/token sensitif pada URL Browser Source"** yang mengganti nilai query parameter sensitif (`token`, `key`, `secret`, `auth`, `password`, atau seluruh query string) dengan placeholder yang aman saat diekspor, atau tampilkan peringatan jelas jika user memilih mengekspor URL mentah.
- Saat mengimpor file scene eksternal (`.json` / OBS / Streamlabs) yang memiliki `customCss` atau URL Browser Source:
  - Tampilkan ringkasan konfirmasi keamanan sebelum mengaktifkan Browser Source baru jika ditemukan `customCss` yang memuat `url(...)` eksternal.

### 6. Evaluasi & Dokumentasi `--no-sandbox` (`crates/studio-core/src/bridge_client.rs`)
- Periksa apakah sandbox Chromium dapat diaktifkan kembali untuk Browser Source (misalnya dengan memperbaiki ACL direktori `.runtime` atau mengisolasi proses Browser Source terpisah dari `TikTok LIVE Studio.exe` yang memiliki manifest `highestAvailable`).
- Jika platform/manifest `TikTok LIVE Studio.exe` memaksa `--no-sandbox`, dokumentasikan batasan risikonya secara jelas dan terapkan mitigasi kompensasi maksimal pada seluruh `BrowserWindow` (strict CSP/navigation guard, `sandbox: true`, deny-all permissions).

### Verifikasi Akhir
- Jalankan `cargo test` untuk seluruh workspace Rust dan `node --test bridge/test/*.test.js` untuk seluruh test bridge.
- Pastikan tidak ada regresi pada login QR/Browser, Browser Source, maupun Live Feed.
```
