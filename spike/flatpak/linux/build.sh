#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Builds the spike with the test account's Rust, packs the binary into a Flatpak with
# flatpak-builder, exports it as a single-file bundle as a GitHub release would carry it, and
# installs that bundle for the test account. Each build step writes its own log, so a failure
# stops the script instead of passing an old binary on.
set -eu
app=org.spurwerk.spurwerk.FlatpakSpike
dir="$HOME/spike-flatpak"
export PATH="$HOME/.cargo/bin:$PATH"
cd "$dir"
rustc --version
if ! cargo build --release --locked > "$dir/cargo-build.txt" 2>&1; then
  tail -n 40 "$dir/cargo-build.txt"
  echo "cargo build failed"
  exit 1
fi
grep -E '^(warning|error)|Finished' "$dir/cargo-build.txt" | head -20 || true
ls -l --time-style=full-iso target/release/spwk-spike-flatpak
cd flatpak
flatpak-builder --version
if ! flatpak-builder --force-clean --repo="$dir/repo" "$dir/build-dir" "$app.json" \
  > "$dir/flatpak-builder.txt" 2>&1; then
  tail -n 40 "$dir/flatpak-builder.txt"
  echo "flatpak-builder failed"
  exit 1
fi
tail -n 5 "$dir/flatpak-builder.txt"
flatpak build-bundle "$dir/repo" "$dir/spike.flatpak" "$app"
ls -l "$dir/spike.flatpak"
flatpak --user install -y --noninteractive --bundle "$dir/spike.flatpak"
echo "== installed permissions"
flatpak info --show-permissions "$app"
flatpak info "$app" | head -20
