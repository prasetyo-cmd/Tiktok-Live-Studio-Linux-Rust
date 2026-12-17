# OBS WebSocket Diagnostic Patch v2

This patch corrects the earlier diagnostic patch: the previous version still discarded Close-frame details and the UI displayed only anyhow's outer context. This version reports the WebSocket close code/reason and prints the complete error chain.

From the project root (`~/Downloads/tiktok_studio_rust_port`), extract this ZIP with overwrite, then run `./install-linux.sh`. Fully close and reopen the app, then press **Test connection** once.

The OBS password is not written to the logs. Do not share it, TikTok cookies, or stream keys.
