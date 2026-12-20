#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Starts the spike (egui_tiles) in the background of the logged-in GNOME session, with its event
# log, layout file and output under ~/results-docking-164/<label>.
# Usage: run.sh <label> [spike options...]
set -u
label="$1"
shift
out="$HOME/results-docking-164/$label"
mkdir -p "$out"
{
  echo "label $label"
  echo "session ${XDG_SESSION_TYPE:-?} wayland ${WAYLAND_DISPLAY:-none} display ${DISPLAY:-none}"
  uname -r
  gnome-shell --version
  echo "experimental-features $(gsettings get org.gnome.mutter experimental-features)"
  python3 "$HOME/pointer.py" monitors
  echo "options: $*"
} >> "$out/session.txt"
cd "$out" || exit 1
nohup "$HOME/spike-docking/target/release/spwk-spike-docking" --crate tiles \
  --layout "$out/layout.json" --log "$out/events.log" "$@" >> "$out/stdout.txt" 2>&1 &
echo $! > "$out/pid"
sleep 4
tail -n 5 "$out/events.log"
