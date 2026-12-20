#!/usr/bin/env bash
# Trix installer: clones (or updates) the repo, builds it, puts `trix` in ~/.local/bin.
# Usage: curl -fsSL https://raw.githubusercontent.com/knsumed/trix/main/install.sh | bash
set -euo pipefail
REPO="${TRIX_REPO:-https://github.com/knsumed/trix.git}"
DIR="${XDG_DATA_HOME:-$HOME/.local/share}/trix"

for cmd in git cargo; do
  command -v "$cmd" >/dev/null || { echo "trix: '$cmd' is required (cargo: https://rustup.rs)"; exit 1; }
done
flatpak info org.vinegarhq.Sober >/dev/null 2>&1 || echo "trix: warning, Sober is not installed: flatpak install flathub org.vinegarhq.Sober"

if [ -d "$DIR/.git" ]; then git -C "$DIR" pull --ff-only; else git clone --depth 1 "$REPO" "$DIR"; fi
cargo build --release --manifest-path "$DIR/Cargo.toml"

mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications"
ln -sf "$DIR/target/release/trix" "$HOME/.local/bin/trix"
cat > "$HOME/.local/share/applications/trix.desktop" <<DESKTOP
[Desktop Entry]
Name=Trix
Comment=Roblox launcher for Sober
Exec=$HOME/.local/bin/trix
Icon=applications-games
Terminal=false
Type=Application
Categories=Game;
DESKTOP
echo "trix: installed. Run 'trix' or find Trix in your app menu."
