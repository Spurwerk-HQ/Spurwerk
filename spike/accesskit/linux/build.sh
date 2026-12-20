#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Fetches the spike's source and scripts from the host, builds it in release mode and reports the
# toolchain and the desktop. Usage: sh build.sh
set -eu
. "$HOME/.cargo/env"
base=http://10.0.2.2:8765
dir="$HOME/spike-accesskit"
mkdir -p "$dir"
curl -sf "$base/accesskit.tar" -o /tmp/accesskit.tar
tar -xf /tmp/accesskit.tar -C "$dir"
cd "$dir"
uname -r
rustc --version
cargo --version
gnome-shell --version
orca --version
cargo build --release --locked
echo BUILD OK
