#!/usr/bin/env sh
# Renders design/icons/*.svg (from the Kobo handoff) into assets/icons/*.png
# at 96 px (4x their 24 px grid). They're drawn black on transparent; the
# app tints them with Image's `color`. Needs resvg: `cargo install resvg`.
set -e
cd "$(dirname "$0")/.."
mkdir -p assets/icons
for svg in design/icons/*.svg; do
    name=$(basename "$svg" .svg)
    resvg --width 96 --height 96 "$svg" "assets/icons/$name.png"
done
echo "rendered $(ls design/icons/*.svg | wc -l) icons into assets/icons"
