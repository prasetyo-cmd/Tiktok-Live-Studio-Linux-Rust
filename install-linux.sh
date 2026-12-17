#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
command -v cargo >/dev/null || { echo 'Rust/Cargo belum terpasang. Install: sudo pacman -S rust cargo' >&2; exit 1; }
cd "$ROOT"
cargo build --release
install -Dm755 target/release/tiktok-studio-rust-linux "$HOME/.local/bin/tiktok-studio-rust-linux"
mkdir -p "$HOME/.local/share/applications"
install -Dm644 packaging/arch/tiktok-studio-rust-linux.desktop "$HOME/.local/share/applications/tiktok-studio-rust-linux.desktop"
echo 'Installed to ~/.local/bin/tiktok-studio-rust-linux'
