#!/bin/sh
# Packs the spike program as AppRun into a zstd squashfs image and puts a type 2 runtime in front
# of it, the layout appimagetool writes, without a desktop file, icon or update information.
# Usage: build-appimage.sh <program> <runtime> <output AppImage>
set -eu

program=$1
runtime=$2
out=$3

work=$(mktemp -d)
mkdir "$work/AppDir"
install -m 0755 "$program" "$work/AppDir/AppRun"
mksquashfs "$work/AppDir" "$work/payload.squashfs" \
    -root-owned -noappend -comp zstd -mkfs-time 0 -all-time 0 -no-progress
mkdir -p "$(dirname "$out")"
cat "$runtime" "$work/payload.squashfs" > "$out"
chmod 0755 "$out"
echo "== $out"
ls -l "$runtime" "$work/payload.squashfs" "$out"
sha256sum "$out"
rm -rf "$work"
