# Security Policy

## Supported Versions

Security fixes are provided on the latest release line on `main` targeting **TikTok LIVE Studio 1.41.2** on Windows 10/11 x64.

| Version | Supported |
| --- | --- |
| 1.6.x | Yes |
| 1.5.x | Security maintenance |
| < 1.5.0 | No |

## Reporting a Vulnerability

Please **do not** open public GitHub issues for security vulnerabilities (such as IPC bypasses, session/cookie exposure, Authenticode verification bypasses, or Browser Source sandbox escapes).

Instead, report vulnerabilities privately via GitHub Security Advisories (**Security → Advisories → Report a vulnerability**) on this repository with:

1. Affected version / commit hash and Windows build.
2. Clear reproduction steps or proof-of-concept.
3. Expected security invariant vs. observed behavior.

We aim to acknowledge reports within 72 hours and coordinate a fix before public disclosure.

## Security Model Notes

- **Engine downloads & custom `TTL_SOURCE_DIR`**: Staged `.exe` and `.dll` binaries from TikTok's official CDN are verified against both in-archive MD5 (`md5.json`) and Windows Authenticode (`WinVerifyTrust` embedded + Windows Catalog) with a publisher allowlist before execution or staging commit. Overrides supplied via `TTL_SOURCE_DIR` are also verified fail-closed via `verify_staged_directory_authenticode` and staged executable Authenticode checks before launch.
- **IPC**: Named pipe IPC uses 16-byte CSPRNG pipe names, a 32-byte per-session handshake secret verified via constant-time comparison, and single-client lock-in per pipe.
- **Webcast IM transport**: WebSocket connections to TikTok Webcast IM (`live_im.js` and `buildImWebSocketUrl`) enforce `wss://` fail-closed and reject plaintext `ws://` endpoints.
- **Windows system tool invocation**: All invocations of `powershell.exe`, `taskkill.exe`, `tasklist.exe`, and `reg.exe` resolve via explicit `%SystemRoot%\System32` paths (`windows_powershell_exe`, `windows_taskkill_exe`, `windows_tasklist_exe`, `windows_reg_exe`) to prevent `PATH` / current-working-directory binary hijacking.
- **Scene Export & Import protections**: `Scenes > Export Scenes...` redacts query parameters, fragments, and embedded URL credentials in Browser Source URLs by default (with an explicit warning when exporting raw URLs). `Import Scenes...` inspects imported Browser Source `customCss` for external `url(...)` or `@import` references and prompts the user to strip them or review before committing.
- **Browser Source & Login isolation (`--no-sandbox` evaluation)**:
  - Every `BrowserWindow` (Browser Sources, Official Browser Login, and the offscreen avatar decoder) enforces `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, `webSecurity: true`, `allowRunningInsecureContent: false`, `webviewTag: false`, and `enableRemoteModule: false`.
  - Browser Source windows run in an isolated Electron partition (`persist:browser-sources`) with deny-all permissions, `http`/`https`-only navigation/redirect guards, popup denial (`setWindowOpenHandler`), and URL query/fragment redaction in debug logs.
  - Official Browser Login (`auth.openBrowserLogin`) denies popups and restricts `will-navigate` / `will-redirect` to official `https://` TikTok login/passport domains (`isAllowedTikTokLoginUrl`).
  - **Why `--no-sandbox` remains required**: `TikTok LIVE Studio.exe` embeds a Windows PE manifest with `requestedExecutionLevel="highestAvailable"` and is staged under `%LOCALAPPDATA%\Programs` without `ALL APPLICATION PACKAGES` ACLs; modifying the PE manifest would invalidate TikTok's Authenticode signature. Removing `--no-sandbox` causes Chromium sandboxed renderers and cross-origin OOPIFs to abort with `exitCode=18`. As an operational safeguard, **do not** run TikTok LIVE Studio Lite elevated as Administrator, and only load trusted overlay URLs in Browser Sources.
