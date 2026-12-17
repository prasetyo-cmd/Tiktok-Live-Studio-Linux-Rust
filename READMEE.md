# TikTok Studio Rust Linux — early native port

A native Rust/egui Linux rewrite of the core LIVE workflow from the uploaded `tiktok-live-studio-linux` project. This is an **early functional baseline**, not a feature-complete replacement for JiwanDev's TikTok Studio Rust v1.6.4.

## Implemented in this baseline

- Native Rust desktop UI using egui/eframe (no Electron or Node.js runtime).
- Manual TikTok session-cookie entry and account verification.
- Webcast region detection from `tt-target-idc`, `store-idc`, and `store-country-code` cookies.
- TikTok LIVE precheck, Studio permission lookup, and permission-application request.
- LIVE room creation, RTMP URL parsing, and 5-second anchor heartbeat.
- OBS WebSocket v5 connection/authentication, custom RTMP service selection, stream start/stop, and stream status polling.
- Vertical/horizontal LIVE selection, title, hashtag ID, game tag ID, manual OBS mode, privacy masking, settings persistence under XDG config.
- Linux packaging starter files for CachyOS/Arch.

## Not ported yet (explicitly)

The uploaded source also contains a number of substantial features that are **not implemented in this early Rust baseline**: OBS one-click scene/theme generator, seven themed scene artwork pipeline, avatar renderer and four avatar behaviors, pinned browser window/isolation, hide-private-info overlays beyond this app's basic UI masking, full plugin host, Launch OBS plugin, Twitch integration/multi-RTMP, Twitch chat, scene picker UI, complete settings migration, profile restore, and end-to-end installer/update pipeline. The original v1.6.4 documentation describes additional features beyond the alternative Linux source, including chat/gift feed, browser sources, mobile casting, viewer wishes, diagnostics, and more; those are not represented as completed here.

The cookie login is intentionally manual: the app opens TikTok in the system browser, but the native Rust build does not embed a browser or silently extract browser cookies. Use a browser cookie-export tool only if you understand the security implications, and paste the cookie string locally. The cookie is held in memory only and is not saved in settings.

## Requirements (CachyOS / Arch)

```bash
sudo pacman -S --needed base-devel rust cargo pkgconf obs-studio libxkbcommon wayland libx11 libxcb libxkbcommon-x11 mesa
```

If Rust is not installed already, use the distribution packages or rustup from its official site. Then:

```bash
cargo fmt --all -- --check
cargo test
cargo build --release
cargo run --release
```

The application uses eframe's Wayland and X11 backends. If your graphics stack does not launch on Wayland, try:

```bash
WINIT_UNIX_BACKEND=x11 cargo run --release
```

## OBS setup

1. Install and launch OBS Studio 28 or later.
2. Open **Tools → WebSocket Server Settings**.
3. Enable the WebSocket server, use port `4455`, and configure a password.
4. Enter host, port, and password in this application, then choose **Test connection**.
5. Create a vertical OBS scene/profile (1080×1920) yourself for portrait LIVE until the scene generator is ported.

## TikTok login

1. Click **Buka login TikTok** and sign in using the system browser.
2. Obtain your own TikTok cookie string from a browser session using a trusted local cookie-export workflow.
3. Paste it into the Account panel and click **Verifikasi cookie**.
4. Never share the cookie. Anyone possessing a valid session cookie may be able to access the account.

TikTok may require LIVE Studio access separately from ordinary mobile LIVE eligibility. This application does not bypass eligibility requirements.

## Install locally

```bash
./install-linux.sh
```

## Security and protocol notes

- The TikTok API endpoints are undocumented and can change or reject third-party clients at any time.
- This port does not forge TikTok request signatures or device-registration payloads.
- TikTok session cookies and OBS passwords are not stored in `settings.json`.
- Non-secret UI preferences are stored at `~/.config/tiktok-studio-rust-linux/settings.json`, with mode `0600`.
- Stream keys are shown only after room creation. Keep them private and avoid screen sharing while they are visible.
- This is unofficial software and is not affiliated with TikTok or ByteDance. Review TikTok's terms and local rules before use.

## License and attribution

The donor Linux project's source is MIT-licensed. Its license is included at `LICENSE`. Rust-specific code in this port is provided under MIT unless noted otherwise. The included screenshots/reference assets and font assets retain their original attribution/license files.
