#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Builds the spike with the test account's Rust, packs the binary into a Flatpak with
# flatpak-builder, exports it as a single-file bundle as a GitHub release would carry it, and
# installs that bundle for the test account.
set -eu
app=org.spurwerk.spurwerk.FlatpakSpike
dir="$HOME/spike-flatpak"
export PATH="$HOME/.cargo/bin:$PATH"
cd "$dir"
rustc --version
cargo build --release --locked 2>&1 | grep -E '^(error|warning)|^\s+-->|Finished' | head -40
ls -l target/release/spwk-spike-flatpak
cd flatpak
flatpak-builder --version
flatpak-builder --force-clean --repo="$dir/repo" "$dir/build-dir" "$app.json" 2>&1 | tail -n 15
flatpak build-bundle "$dir/repo" "$dir/spike.flatpak" "$app"
ls -l "$dir/spike.flatpak"
flatpak --user install -y --noninteractive --bundle "$dir/spike.flatpak"
echo "== installed permissions"
flatpak info --show-permissions "$app"
flatpak info "$app" | head -20
