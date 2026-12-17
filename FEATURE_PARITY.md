# Feature parity tracker

This table prevents features from disappearing silently during the rewrite. “Pending” means not claimed as implemented.

| Feature from uploaded Linux source | State | Notes |
|---|---|---|
| TikTok cookie session/account check | Implemented, manual cookie input | No embedded login browser/cookie extraction yet |
| TikTok regional webcast host detection | Implemented | Uses cookie IDC/country mapping and fallback hosts |
| LIVE Studio permission lookup/apply | Implemented | API responses may change |
| LIVE create/end | Implemented | Requires account permission |
| 5-second anchor heartbeat | Implemented | Runs while session worker is active |
| OBS WebSocket v5 connect/auth | Implemented | Needs OBS WebSocket enabled |
| OBS custom RTMP/start/stop/status | Implemented | Profile/service restoration not ported |
| Portrait / horizontal mode | Implemented | OBS scene dimensions still user-configured |
| Topic/game tag IDs | Implemented | Manual IDs; native topic picker pending |
| One-click OBS scene/profile generation | Pending | Original `obs-setup.js` is not ported |
| Five scene themes and 7-scene collection | Pending | Artwork references are retained |
| Robot/cat/fox/panda avatars + mic-reactive engine | Pending | Original JS avatar engine not ported |
| Pinned browser window | Pending | Requires Linux window-manager-specific work |
| Hide-private-info mode | Partial | Basic UI masking only |
| Plugin host and built-in Launch OBS plugin | Pending | Original plugin host not ported |
| Twitch stream/chat/multi-RTMP | Pending | Original Twitch plugin not ported |
| Scene picker and previews | Pending | Reference screenshots retained |
| AppImage / Arch install packaging | Partial | Arch PKGBUILD starter included; AppImage pipeline pending |

The older TikTok Studio Rust v1.6.4 documentation describes an even broader feature set. Those additional functions (Live Feed chat/gifts/follows, Browser Source, Mobile Casting, Viewer Wishes, filters/LUTs, diagnostics, auto scene switching, replay buffer, and others) are also pending unless explicitly listed above.
