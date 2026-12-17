# TikTok Studio Rust Linux

**An unofficial, native Rust desktop controller for TikTok LIVE and OBS Studio on Linux.**

> **Project status: Early alpha / community port.** This project implements the core account-check, LIVE-room, heartbeat, and OBS-control workflow. It is not yet a feature-complete replacement for TikTok Studio Rust v1.6.4 or the original Windows application.

![Application preview](assets/reference/app-preview.png)

## Overview

TikTok Studio Rust Linux is a native desktop application built with **Rust, egui, and eframe**. It connects to TikTok's web LIVE endpoints to verify an account and create a LIVE room, then controls OBS Studio through **OBS WebSocket v5**.

OBS remains responsible for video capture, scenes, audio mixing, encoding, and sending the stream. This application manages the TikTok LIVE session and can configure/start/stop OBS when automatic OBS control is enabled.

This is an independent community project. It is **not affiliated with, endorsed by, or supported by TikTok, ByteDance, or OBS Project**.

## Current features

The following features are implemented in the current Rust baseline:

- Native Linux desktop UI using Rust + egui/eframe (no Electron or Node.js runtime required by this app).
- Manual TikTok session-cookie input and account verification.
- TikTok webcast-region detection using available account cookies, with a configurable host override.
- LIVE precheck and LIVE Studio permission-status lookup.
- Permission-application request where the account/API allows it.
- TikTok LIVE-room creation and RTMP push-URL parsing.
- Five-second anchor heartbeat while a LIVE session is active.
- Portrait/vertical and horizontal LIVE mode selection.
- Title, topic/hashtag ID, and game-tag ID fields.
- OBS WebSocket v5 connection and authentication.
- OBS custom-RTMP service configuration, stream start/stop, and stream-status polling.
- Automatic OBS mode and manual OBS mode (`Mark LIVE`).
- Restoration of the OBS stream-service settings that were active before automatic LIVE setup.
- Basic privacy mode for masking sensitive values in the app UI.
- Preferences stored under the Linux user configuration directory.

### OBS WebSocket authentication fix

The current source includes the OBS WebSocket v5 challenge-response authentication sequence:

1. `secret = Base64(SHA256(password + salt))`
2. `authentication = Base64(SHA256(secret + challenge))`

The Test Connection flow also sends a WebSocket close frame after retrieving the OBS version.

## Features not implemented yet

This is an early port. The following features are **not available or are only partially available** and must not be assumed to work:

- One-click OBS scene/profile generator and the original scene-theme collection.
- Full scene editor, scene picker, source management, transitions, and filters.
- Built-in avatar renderer and Robot/Cat/Fox/Panda avatar behaviors.
- Pinned browser window and browser-window isolation.
- Full plugin host and built-in Launch OBS plugin.
- Twitch integration, Twitch chat, and multi-RTMP workflows.
- TikTok Live Feed for chat, gifts, follows, likes, shares, and subscriptions.
- Built-in Browser Source and alert/overlay management.
- Mobile casting, Viewer Wishes, TTS, and the original Extension Hub.
- Full LIVE diagnostics, auto scene switching, replay buffer, and updater.
- Full migration of Windows profiles, scenes, and user data.

For capture, scenes, audio, and encoding, use OBS Studio directly until the corresponding native features are implemented in this application.

## Requirements

The primary target is **CachyOS / Arch Linux x86_64**. Other Linux distributions may work but have not been comprehensively tested.

- Rust toolchain (`rustc` and `cargo`)
- A C/C++ build toolchain (`base-devel` on Arch-based distributions)
- OBS Studio with OBS WebSocket v5 enabled
- Linux graphics and window-system libraries for eframe (Wayland or X11)
- Network access to TikTok endpoints

### Install dependencies on CachyOS / Arch

```bash
sudo pacman -S --needed \
  base-devel rust cargo pkgconf obs-studio \
  libxkbcommon wayland libx11 libxcb libxkbcommon-x11 mesa
```

## Build from source

Clone your repository and enter the project directory:

```bash
git clone <YOUR-GITHUB-REPOSITORY-URL>
cd <YOUR-REPOSITORY-DIRECTORY>
```

Check formatting and run the Rust tests:

```bash
cargo fmt --all -- --check
cargo test
```

Build and run the release version:

```bash
cargo build --release
cargo run --release
```

If the GUI does not start correctly under Wayland, try the X11 backend:

```bash
WINIT_UNIX_BACKEND=x11 cargo run --release
```

## Install for the current user

The project includes an installation script. From the repository root:

```bash
chmod +x install-linux.sh
./install-linux.sh
```

The script builds the release binary and installs it to:

```text
~/.local/bin/tiktok-studio-rust-linux
```

It also installs a desktop-entry file under:

```text
~/.local/share/applications/
```

Make sure `~/.local/bin` is in your `PATH`. You can also launch the application directly:

```bash
~/.local/bin/tiktok-studio-rust-linux
```

## Initial setup

### 1. Configure OBS Studio

1. Install and open OBS Studio.
2. Open **Tools → WebSocket Server Settings**.
3. Enable the WebSocket server.
4. Use port **4455** (or enter the port configured in OBS in the app).
5. Set an OBS WebSocket password and save the settings.
6. Keep OBS running while connecting the application.

In the application's **OBS** tab, use these typical local settings:

| Setting | Value |
|---|---|
| Host | `127.0.0.1` |
| Port | `4455` |
| Password | The password configured in OBS WebSocket Server Settings |

Select **Test connection**. A successful connection should show the detected OBS version.

> The OBS WebSocket password is separate from your TikTok password, TikTok cookie, and RTMP stream key.

### 2. Sign in to TikTok

1. In the application's **LIVE** tab, choose **Buka login TikTok** to open TikTok in your system browser.
2. Sign in to your TikTok account in the browser.
3. Use a trusted, local browser-cookie export workflow to obtain the session cookie string for your own account.
4. Paste the cookie string into the application's cookie field.
5. Select **Verifikasi cookie**.
6. Check the account, LIVE precheck, and LIVE Studio permission status shown by the application.

The app does not embed a browser or silently extract cookies from your browser profile. Cookie entry is manual. TikTok may require LIVE Studio permission separately from ordinary LIVE eligibility; this application does not bypass TikTok's eligibility rules.

### 3. Prepare a scene in OBS

Create and test your scenes, sources, and audio in OBS. The built-in scene/theme generator has not been ported yet.

For a vertical/portrait stream, configure an OBS video canvas such as **1080 × 1920**. For horizontal streaming, configure a landscape canvas such as **1920 × 1080**. Make sure the output encoder and frame rate are appropriate for your hardware and connection.

## Starting a LIVE

1. Verify the TikTok account in the **LIVE** tab.
2. Confirm OBS is connected in the **OBS** tab if you plan to use automatic OBS control.
3. Enter a LIVE title.
4. Select or enter the topic/hashtag ID and game-tag ID supported by your account. Use `0` when no ID is required.
5. Choose portrait/vertical or horizontal mode.
6. Enable **Drive OBS automatically** to let the app configure the TikTok RTMP service and start OBS, or disable it to configure OBS manually.
7. Select **GO LIVE**.

When automatic OBS control is enabled, the application creates the TikTok LIVE room, obtains the RTMP server and stream key, configures OBS, starts the stream, checks OBS stream status, and sends the TikTok anchor heartbeat while the session is active. When automatic control is disabled, copy the RTMP details into OBS yourself and select **I've started streaming in OBS / Mark LIVE** in the application after starting the OBS stream.

To finish, use the application's **End LIVE** control. In automatic mode, the app stops OBS and attempts to restore the OBS stream-service settings that were present before the LIVE session. In manual mode, stop the OBS stream yourself as well.

**Never share your RTMP stream key.** Treat it as a secret that can allow another person to broadcast to your LIVE room.

## Configuration and data storage

User preferences are stored at:

```text
~/.config/tiktok-studio-rust-linux/settings.json
```

The settings file is written with owner-only permissions (`0600`) on Unix systems.

The application does not write the TikTok cookie or OBS WebSocket password to `settings.json`. These credentials are held in application memory while the app is running. The RTMP stream key is sensitive and should not be exposed in screenshots, recordings, terminal logs, or issue reports.

## Troubleshooting

### OBS does not connect

- Make sure OBS is running and **Enable WebSocket server** is checked.
- Confirm the host and port. For a local OBS instance, use `127.0.0.1` and `4455` unless you changed the OBS port.
- Re-enter the OBS WebSocket password carefully.
- Check whether OBS is listening on the configured port:

  ```bash
  ss -lntp | grep 4455
  ```

- Check the OBS log for `obs-websocket` connection messages. Do not post passwords or stream keys when sharing logs.

### TikTok cookie verification fails

- Confirm you are still logged in to TikTok in the browser.
- Export a fresh cookie string for the TikTok domain and paste it locally.
- Do not include quotes or line breaks added by a text editor.
- TikTok may invalidate sessions or change its web endpoints; retry after signing in again.
- Do not share your cookie with anyone, including in GitHub issues.

### LIVE creation is rejected

- Check the account's LIVE eligibility and LIVE Studio permission in TikTok.
- Review the precheck and permission status shown in the application.
- TikTok may restrict accounts, regions, or third-party clients. The app cannot override those restrictions.

### GUI does not open on Wayland

Try the X11 backend:

```bash
WINIT_UNIX_BACKEND=x11 tiktok-studio-rust-linux
```

## Architecture

```text
TikTok Studio Rust Linux
├── Native UI (egui / eframe)
├── TikTok API client (reqwest / serde)
│   ├── Account and session verification
│   ├── Region/host detection
│   ├── LIVE precheck and permission status
│   ├── LIVE room creation and RTMP parsing
│   └── Anchor heartbeat
├── LIVE session worker (Tokio)
└── OBS WebSocket v5 client (tokio-tungstenite)
    ├── Challenge-response authentication
    ├── Stream service configuration
    ├── Start/stop stream
    └── Stream-status polling

OBS Studio
├── Video and window/display capture
├── Scenes and sources
├── Audio mixing
├── Video/audio encoding
└── RTMP output to TikTok
```

## Known limitations and compatibility

- TikTok's web/LIVE endpoints are undocumented and may change without notice.
- API behavior, regional routing, and LIVE permissions can vary by account and location.
- The app uses the RTMP push URL returned by TikTok when available in a compatible form. It does not implement every proprietary TikTok transport.
- A successful account check does not guarantee permission to create a LIVE room.
- OBS and the application must be running on the same machine for the default `127.0.0.1` configuration.
- This is an early community port. Review the feature list above before relying on it for a production broadcast.

## Contributing

Bug reports and pull requests are welcome. Before opening an issue:

- Include your Linux distribution, desktop session (Wayland/X11), Rust version, OBS version, and OBS WebSocket version.
- Include the exact application error and relevant sanitized log lines.
- Never include TikTok cookies, passwords, RTMP URLs, stream keys, personal account identifiers, or other secrets.
- Clearly distinguish a reproducible bug from a TikTok account/permission restriction.

## Acknowledgements and references

- The initial Linux workflow was studied from the uploaded `tiktok-live-studio-linux` source snapshot and its protocol documentation.
- The v1.6.4 documentation and images were used as feature and design references; the original v1.6.4 source code was not included in the supplied archive.
- OBS WebSocket protocol: <https://github.com/obsproject/obs-websocket>
- TikTok and ByteDance are trademarks of their respective owners. This project is unofficial.

## License

The repository includes an MIT license file for the donor Linux project. Check the included `LICENSE` and each asset/font's accompanying license or attribution file before redistributing or modifying those materials. Do not remove third-party copyright or license notices.
