#!/bin/sh
# Build the plugin from source and install it into OpenDeck. Usage: ./install.sh [plugins-dir]
set -e
ID=io.github.achmed20.virtualdeck
DEST="${1:-$HOME/.config/opendeck/plugins}"
cd "$(dirname "$0")"

command -v cargo >/dev/null || { echo "Rust is missing: https://rustup.rs"; exit 1; }
pkg-config --exists webkit2gtk-4.1 gtk+-3.0 2>/dev/null || {
  echo "Missing webkit2gtk-4.1 / gtk3 development files. Install:"
  echo "  Arch:   sudo pacman -S webkit2gtk-4.1 gtk3 base-devel"
  echo "  Debian: sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev build-essential"
  echo "  Fedora: sudo dnf install webkit2gtk4.1-devel gtk3-devel"
  exit 1; }

cargo build --release
mkdir -p "$ID.sdPlugin/bin" "$DEST"
cp target/release/virtualdeck "$ID.sdPlugin/bin/virtualdeck.new"
mv "$ID.sdPlugin/bin/virtualdeck.new" "$ID.sdPlugin/bin/virtualdeck" # safe while the plugin runs
rm -rf "$DEST/$ID.sdPlugin"
cp -r "$ID.sdPlugin" "$DEST/" # a copy, not a symlink: OpenDeck refuses icons behind symlinks
echo "Installed to $DEST/$ID.sdPlugin. Restart OpenDeck and select 'Virtual Deck' as device."
