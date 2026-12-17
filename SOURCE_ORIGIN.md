# Source origins

This rewrite was authored from the uploaded archive `tiktok-live-studio-linux-main.zip` (repository snapshot commit `1d3f94ef92d954ff21946bd4b36acf0badb726bf`) and the uploaded TikTok Studio Rust v1.6.4 documentation archive.

The Linux donor source contains Electron/JavaScript. The native Rust implementation in `src/` is a new implementation of its initial LIVE-control workflow, not an automatic or line-for-line translation. Reference-only screenshots, fonts and the donor protocol document are retained in `assets/` and `SOURCE_PROTOCOL.md`.

The v1.6.4 README, changelog, security notes, user guide and audit documents are retained under `reference/v1.6.4/` as design/feature requirements. The original v1.6.4 source code was not present in the uploaded v1.6.4 ZIP/TAR.GZ, so this rewrite cannot reproduce private implementation details that were not supplied.
