#!/usr/bin/env bash
# Trix installer: installs dependencies (system packages, Rust, Sober), clones or updates the repo,
# builds it and puts `trix` in ~/.local/bin.
# Usage: curl -fsSL https://raw.githubusercontent.com/knsumed/trix/main/install.sh | bash
set -euo pipefail
REPO="${TRIX_REPO:-https://github.com/knsumed/trix.git}"
DIR="${XDG_DATA_HOME:-$HOME/.local/share}/trix"
say() { echo "trix: $*"; }

# --- system packages: git, C linker, curl, flatpak, and the X11/GL libs egui loads at runtime ---
has_lib() { ldconfig -p 2>/dev/null | grep -q "$1"; }
missing=0
for c in git cc curl flatpak; do command -v "$c" >/dev/null || missing=1; done
has_lib libxkbcommon-x11.so || missing=1
has_lib libGL.so.1 || missing=1

if [ "$missing" = 1 ]; then
  SUDO=""; [ "$(id -u)" -ne 0 ] && SUDO="sudo"
  if command -v apt-get >/dev/null; then
    $SUDO apt-get update
    $SUDO apt-get install -y git build-essential curl flatpak libxkbcommon-x11-0 libgl1
  elif command -v dnf >/dev/null; then
    $SUDO dnf install -y git gcc curl flatpak libxkbcommon-x11 mesa-libGL
  elif command -v pacman >/dev/null; then
    $SUDO pacman -S --needed --noconfirm git base-devel curl flatpak libxkbcommon-x11 libglvnd
  elif command -v zypper >/dev/null; then
    $SUDO zypper install -y git gcc curl flatpak libxkbcommon-x11-0 Mesa-libGL1
  else
    say "unknown package manager: install git, a C compiler (gcc), curl, flatpak and libxkbcommon-x11 yourself"; exit 1
  fi
fi

# --- Rust (per-user, via rustup) ---
if ! command -v cargo >/dev/null; then
  [ -f "$HOME/.cargo/env" ] || curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

# --- Sober (per-user flatpak, no sudo needed). Trix still installs if this fails. ---
if ! flatpak info org.vinegarhq.Sober >/dev/null 2>&1; then
  say "installing Sober from Flathub"
  flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo \
    && flatpak install --user -y flathub org.vinegarhq.Sober \
    || say "warning: Sober install failed, run: flatpak install flathub org.vinegarhq.Sober"
fi

# --- Trix ---
if [ -d "$DIR/.git" ]; then git -C "$DIR" pull --ff-only; else git clone --depth 1 "$REPO" "$DIR"; fi
cargo build --release --manifest-path "$DIR/Cargo.toml"

ICONS="$HOME/.local/share/icons/hicolor/256x256/apps"
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$ICONS"
cp "$DIR/assets/trix.png" "$ICONS/trix.png"
ln -sf "$DIR/target/release/trix" "$HOME/.local/bin/trix"
cat > "$HOME/.local/share/applications/trix.desktop" <<DESKTOP
[Desktop Entry]
Name=Trix
Comment=Roblox launcher for Sober
Exec=$HOME/.local/bin/trix
Icon=trix
StartupWMClass=trix
Terminal=false
Type=Application
Categories=Game;
DESKTOP
say "installed. Run 'trix' or find Trix in your app menu."
case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) say "note: add ~/.local/bin to your PATH to run 'trix' from a terminal";; esac
