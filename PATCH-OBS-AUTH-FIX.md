# OBS WebSocket authentication fix

This patch fixes a bug in `src/obs.rs`: the OBS WebSocket v5 authentication secret was being hashed and Base64-encoded an extra time. The correct sequence is:

1. `secret = base64(SHA256(password + salt))`
2. `authentication = base64(SHA256(secret + challenge))`

It also sends a WebSocket Close frame after the Test Connection version request instead of dropping the TCP stream abruptly. The diagnostic details from the previous patch are retained.

## Apply

From the project root:

```bash
unzip -o ~/Downloads/obs-websocket-auth-fix.zip
./install-linux.sh
```

Then fully close and reopen TikTok Studio Rust Linux, open OBS, and press **Test connection**.

The patch includes a unit test with a fixed OBS v5 authentication test vector. Run `cargo test` to execute it.

Do not share OBS passwords, TikTok cookies, or stream keys.
