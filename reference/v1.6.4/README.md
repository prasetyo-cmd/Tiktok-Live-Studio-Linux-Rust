# TikTok Studio Rust — by JiwanDev

![TikTok Studio Rust — by JiwanDev](./images/vo_scene1.png)

> [!CAUTION]
> Proyek independen (*unofficial client*) disediakan apa adanya (*"as is"*). Segala risiko penggunaan (termasuk kendala akun, siaran, atau data) ditanggung oleh pengguna. Tidak berafiliasi dengan TikTok atau ByteDance Ltd.

**TikTok Studio Rust — by JiwanDev** adalah aplikasi desktop Windows 10/11 (x64) ringan untuk **live streaming** dan **rekaman (recording)** ke TikTok menggunakan **MediaSDK resmi (`v1.41.2`)** secara *headless*, dibalut antarmuka native **Rust (`eframe`/`egui`)** bergaya OBS Studio.

**[Download Rilis Terbaru (Windows x64)](https://github.com/wans-studio/tiktok-studio-rust---by-jiwandev/releases)** · **[Website JiwanDev](https://jiwandev.my.id)** · **[Support via SociaBuzz](https://sociabuzz.com/jiwanff/tribe)** · **[Changelog](./CHANGELOG.md)** · **[User Guide](./docs/USER_GUIDE.md)**

---

## Unduh & Instalasi (`v1.6.4`)

1. Buka halaman **[Releases](https://github.com/wans-studio/tiktok-studio-rust---by-jiwandev/releases)** dan unduh **`TikTok-Studio-Rust-by-jiwandev-Setup.exe`** (`~10.30 MB`).
2. Jalankan installer, pilih folder instalasi dan opsi shortcut, lalu klik **Install Now**.
   - **Upgrade dari versi lama (`v1.6.3`):** cukup **timpa di folder instalasi lama** — **TikTok Engine (`.runtime`) dipakai ulang otomatis** (tidak perlu download ulang) dan akun login/scene di `.userdata` tetap aman.
3. Buka **TikTok Studio Rust — by JiwanDev**. Untuk pengguna baru, klik **Download v1.41.2** pada popup **TikTok LIVE Engine Setup** untuk mengunduh *core* MediaSDK resmi TikTok secara otomatis (terverifikasi MD5 & Windows Authenticode).
4. Login akun TikTok Anda melalui **QR Code** atau **Browser Login**, lalu mulai siaran.

| File Installer | Versi | Ukuran | SHA256 |
| :--- | :---: | :---: | :--- |
| `TikTok-Studio-Rust-by-jiwandev-Setup.exe` | `v1.6.4` | 10.30 MB | `39DAC10524328377BA09BA45DBB416329231BF5C17D6E5D50FEC3C985BE0E5EE` |

---

## Fitur Utama

### Studio & Siaran
- **Native Rust UI + Headless MediaSDK (`v1.41.2`):** Jauh lebih ringan dari aplikasi Electron penuh, dengan penggunaan CPU & GPU ekstra rendah serta telemetri real-time di top bar.
- **Dual Canvas Landscape (`16:9`) & Portrait (`9:16`):** Layout dan susunan layer terpisah untuk masing-masing orientasi dengan sinkronisasi audio mixer.
- **Studio Mode:** Pisahkan layar **Preview** dan **Program** serta kirim perpindahan scene lewat transisi *Cut / Fade / Slide*.
- **Sumber Visual Lengkap & Filter:** Display/Game/Window Capture, Camera, Browser Source, Media/Video, Text, Image, Color, Slideshow, Alert Box, LIVE Wishes, hingga **Mobile Casting (iOS AirPlay & Android Wireless/USB)**.
- **1-Click Import & Export Scenes:** Migrasi langsung dari **OBS Studio**, **Streamlabs Desktop** (termasuk `.overlay`), atau backup JSON (dilengkapi redaksi token URL Browser Source saat ekspor).

### Fitur Pro Kreator & Update Terbaru (`v1.6.4`)
- **Pro Audio Filters (OBS Expert Mode) & Input `0.0 dB`:** Ketik angka dB presisi langsung di Audio Mixer & Properties, dilengkapi **Gain Filter**, **Noise Gate**, **Compressor Mode Simple & Expert** (Ratio, Threshold, Attack, Release, Makeup Gain + live **Gain Reduction meter**), **Limiter**, dan **Mic Hardware Boost**.
- **Kamera Face Beauty & Webcam Frame:** Pengaturan *Skin Smooth*, *Brighten*, *Warmth*, *Detail Sharpen*, *Background Blur*, preset 1-klik (*Natural*, *Studio Glow*, *Soft Korean*, *Clean Sharp*), serta bentuk frame *Normal*, *Rounded*, dan *Circle*.
- **Live Feed Pop-out Upgrade Total:** Fitur **Lock & Click-Through (`Ctrl+Shift+L`)**, **tetap tampil saat jendela utama di-minimize**, header 2 baris responsif anti-tumpang tindih, dan **baris Join terpisah di bawah** dengan komentar mengalir dari bawah ke atas.
- **Clean Game Only (Emulator & `scrcpy`) + 1-Klik `scrcpy` & Capture Card Audio:** **Auto-Trim Frame** untuk memotong bingkai emulator/HP agar bersih hanya game, launcher **scrcpy (Android USB)** 1-klik di menu Tools, serta dropdown **Audio Monitoring** langsung untuk Capture Card HDMI.
- **Mobile Web Remote (`/remote`) + QR Code:** Kontrol pindah scene, mute audio, record & replay langsung dari browser HP di jaringan Wi-Fi/LAN yang sama cukup scan QR Code.
- **Local Plugins Manager (Sandbox Aman):** Pasang overlay HTML lokal, tema CSS Live Feed, dan preset Auto-Scene Switcher dari folder `plugins/` (anti path-traversal & memblokir `.dll`/`.exe`).
- **In-App Update Checker:** Cek otomatis versi terbaru dari GitHub Releases saat startup atau lewat **Settings → About**, lengkap dengan notifikasi pill di Menu Bar.
- **Replay Buffer, Audio Ducking, Multi-Track (`T1–T6`), Auto-Scene Switcher & Local TTS:** Semua fitur pro tetap hadir lengkap dan diperkuat dengan perbaikan refresh instan (`assetRev`) untuk source Text/Color/Image tanpa perlu Hide/Show.

### Keamanan (Security Hardened)
- Pembatasan navigasi HTTPS khusus domain resmi TikTok pada Browser Login & isolasi *sandbox* Browser Source.
- Penegakan koneksi `wss://` (*fail-closed*) pada Live IM & Boost Feed.
- Verifikasi Windows Authenticode sebelum menjalankan runtime/source eksternal dan penguncian path `System32` untuk utilitas sistem.

---

## Preview Tampilan

### Main Workspace & Telemetri Ringan
![Main Workspace](./images/frame_480.png)

| Top Telemetry Bar (`CPU / GPU / FPS`) | Dual Mode `9:16` & Studio Mode |
| :---: | :---: |
| ![Telemetry Bar](./images/frame_700.png) | ![Dual Mode & Studio Mode](./images/frame_1080.png) |

| Audio Mixer (`DUCK` & `T1–T6`) | Live Feed & Local Voice Alerts (TTS) |
| :---: | :---: |
| ![Audio Mixer](./images/frame_1480.png) | ![Live Feed TTS](./images/frame_1760.png) |

| Replay Buffer (`Save Clip`) | Auto-Scene Switcher & Remote Control API |
| :---: | :---: |
| ![Replay Buffer](./images/frame_2200.png) | ![Auto-Scene & Remote API](./images/frame_2420.png) |

### Sorotan Update v1.6.4

| Pro Audio Filters (OBS Expert Mode & `0.0 dB`) | Live Feed Pop-out Lock, Click-Through & Join Line |
| :---: | :---: |
| ![Pro Audio Expert](./images/v164_scene2_audio.png) | ![Live Feed Upgrade](./images/v164_scene4_livefeed.png) |

| Mobile Web Remote QR & Local Plugins Manager | Upgrade v1.6.4 & Links |
| :---: | :---: |
| ![Mobile Remote & Plugins](./images/v164_scene6_remote.png) | ![Update v1.6.4](./images/v164_scene8_outro.png) |

---

## Build from Source

Di Windows 10/11 x64, pastikan **Rust `1.88+`**, **Node.js `20+`**, dan **Windows SDK (MSVC)** sudah terpasang:

```powershell
Set-Location tiktok-studio-rust
.\scripts\build_setup.ps1
```

Installer single-file akan dihasilkan di `target\release\TikTok-Studio-Rust-by-jiwandev-Setup.exe`. Untuk panduan kontribusi dan keamanan, lihat **[CONTRIBUTING.md](./CONTRIBUTING.md)** dan **[SECURITY.md](./SECURITY.md)**.

---

## Dukungan & Kontak

- **Website / Portfolio:** [jiwandev.my.id](https://jiwandev.my.id)
- **Dukung Pengembangan:** [sociabuzz.com/jiwanff/tribe](https://sociabuzz.com/jiwanff/tribe)
- **Releases:** [github.com/wans-studio/tiktok-studio-rust---by-jiwandev/releases](https://github.com/wans-studio/tiktok-studio-rust---by-jiwandev/releases)

---

## Lisensi & Atribusi

Proyek ini berlisensi **[GPL-3.0-only](./LICENSE)** dengan preservasi catatan hukum dan atribusi penulis asli (`hayzeedsukacuking`) sesuai **GPL-3.0 Section 7(b)** pada file `NOTICE`. Untuk inventaris modul protokol lokal, lihat **[docs/PROVENANCE.md](./docs/PROVENANCE.md)**.
