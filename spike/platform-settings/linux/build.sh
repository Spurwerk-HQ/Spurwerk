#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Fetches the probe's source and scripts from the host, builds it in release mode and reports the
# toolchain and the desktop. Usage: sh build.sh
set -eu
. "$HOME/.cargo/env"
base=http://10.0.2.2:8765
dir="$HOME/probe-platform-settings"
mkdir -p "$dir"
curl -sf "$base/platform-settings.tar" -o /tmp/platform-settings.tar
tar -xf /tmp/platform-settings.tar -C "$dir"
cd "$dir"
uname -r
rustc --version
cargo --version
gnome-shell --version
command -v xrdb || echo "xrdb not installed"
cargo build --release --locked
echo BUILD OK
