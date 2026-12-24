#!/bin/sh
# Build "target/Beep Boop.app".
set -eu
cd "$(dirname "$0")/.."

cargo build --release
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

app="target/Beep Boop.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/beepboop "$app/Contents/MacOS/"
cp mac/icon.icns "$app/Contents/Resources/"
sed "s/VERSION/$version/" mac/Info.plist > "$app/Contents/Info.plist"

# Sign for use on this machine only. Sharing the app needs a Developer ID.
codesign --force --sign - "$app"
echo "Built $app"
