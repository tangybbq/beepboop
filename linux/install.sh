#!/bin/sh
# Build Beep Boop and install it, with an entry in the desktop's app menu.
# Installs into ~/.local, or into the directory given, such as /usr/local.
set -eu
cd "$(dirname "$0")/.."
prefix=${1:-"$HOME/.local"}

cargo build --release
install -Dm755 target/release/beepboop "$prefix/bin/beepboop"
# Name the program in full, as the menu may not search where it went.
mkdir -p "$prefix/share/applications"
sed "s|^Exec=beepboop|Exec=\"$prefix/bin/beepboop\"|" linux/beepboop.desktop \
    > "$prefix/share/applications/beepboop.desktop"
install -Dm644 windows/icon.png "$prefix/share/icons/hicolor/256x256/apps/beepboop.png"

echo "Installed $prefix/bin/beepboop"
