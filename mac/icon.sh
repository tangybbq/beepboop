#!/bin/sh
# Rebuild icon.icns after changing icon.svg. Needs rsvg-convert.
set -eu
cd "$(dirname "$0")"

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
set="$work/icon.iconset"
mkdir "$set"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    rsvg-convert -w $size -h $size icon.svg -o "$set/icon_${size}x${size}.png"
    rsvg-convert -w $double -h $double icon.svg -o "$set/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$set" -o icon.icns
