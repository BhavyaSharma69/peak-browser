#!/bin/bash
# Builds Peak.app in this folder. Run it with:  bash build.sh
set -euo pipefail
cd "$(dirname "$0")"
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

if ! xcode-select -p >/dev/null 2>&1; then
  echo "First install Apple's command line tools. A window will open now."
  echo "When it finishes, run this again:  bash build.sh"
  xcode-select --install || true
  exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust is not installed yet. Paste this, press Return when it asks, then run this script again:"
  echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  exit 1
fi

export MACOSX_DEPLOYMENT_TARGET=12.0
echo "Building. The first time is the slowest."
cargo build --release --locked

APP=Peak.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/peak "$APP/Contents/MacOS/peak"
cp assets/Info.plist "$APP/Contents/Info.plist"
cp assets/Peak.icns "$APP/Contents/Resources/Peak.icns"
codesign --force --sign - "$APP"

echo "Done. Opening Peak. To keep it, drag Peak.app into Applications."
open "$APP"
