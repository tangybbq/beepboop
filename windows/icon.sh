#!/bin/sh
# Rebuild icon.ico and icon.png after changing mac/icon.svg. Needs rsvg-convert
# and uv.
set -eu
cd "$(dirname "$0")"

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
# Mac icons have a margin around them, and Windows ones do not.
sed 's/viewBox="0 0 1024 1024"/viewBox="100 100 824 824"/' ../mac/icon.svg > "$work/icon.svg"
for size in 16 24 32 48 64 256; do
    rsvg-convert -w $size -h $size "$work/icon.svg" -o "$work/$size.png"
done
cp "$work/256.png" icon.png
uv run --no-project --with pillow python - "$work" <<'PYTHON'
import sys
from PIL import Image

sizes = [256, 64, 48, 32, 24, 16]
images = [Image.open(f"{sys.argv[1]}/{size}.png") for size in sizes]
images[0].save(
    "icon.ico",
    sizes=[image.size for image in images],
    append_images=images[1:],
    bitmap_format="bmp",
)
PYTHON
