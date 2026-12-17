# OBS WebSocket diagnostic patch

This patch changes only `src/obs.rs` so the app reports the WebSocket close code and reason sent by OBS, and identifies whether the close happened during Hello, Identify, or an OBS request.

## Apply on CachyOS

From the extracted project directory:

```bash
cp /path/to/downloaded/obs.rs ./src/obs.rs
./install-linux.sh
```

Then fully close and reopen the application and press **Test connection** again. The new status should show a code/reason if OBS sends a WebSocket close frame.

Do not share OBS passwords, TikTok cookies, or stream keys when reporting the error.
