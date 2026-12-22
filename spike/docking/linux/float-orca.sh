#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Floats two panels with Orca writing its debug log, walks the newest float with Tab, presses its
# Announce button, stops with Shift+Escape, switches windows with Alt+Escape and does the same
# there; logs the AT-SPI trees and events of all windows beside it and sends the files to the host.
# Usage: float-orca.sh <label> [spike options...]
set -u
label="$1"
shift
base=http://10.0.2.2:8765
dir="$HOME/egui-8810/spike/docking"
out="$HOME/results-8810/$label"
rm -rf "$out"
mkdir -p "$out"
{
  echo "label $label"
  echo "session ${XDG_SESSION_TYPE:-?} wayland ${WAYLAND_DISPLAY:-none} display ${DISPLAY:-none}"
  uname -r
  orca --version
  gnome-shell --version
  echo "options: $*"
} > "$out/session.txt" 2>&1
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled true
sleep 4
orca --replace --debug-file="$out/orca-debug.txt" > "$out/orca-stdout.txt" 2>&1 &
orca_pid=$!
sleep 8
cd "$out" || exit 1
"$dir/target/release/spwk-spike-docking" --crate tiles --fresh --layout "$out/layout.json" \
  --log "$out/events.log" --float Inspector,Throttle "$@" > "$out/stdout.txt" 2>&1 &
spike_pid=$!
python3 "$dir/linux/atspi-floats.py" "$out/atspi" 62 "$spike_pid" 17 50 > "$out/atspi-stdout.txt" 2>&1 &
watch_pid=$!
sleep 20
t="key Tab; sleep 1800;"
python3 "$dir/linux/pointer.py" "$t key space; sleep 2500; $t $t $t $t $t key Escape shift; \
sleep 3500; key Escape alt; sleep 2500; $t key space; sleep 2500; $t $t" > "$out/pointer.txt" 2>&1
wait "$watch_pid"
kill "$spike_pid" 2>/dev/null
sleep 1
kill "$orca_pid" 2>/dev/null
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled false
sed -n "s/^\([0-9:.]*\) - SPEECH OUTPUT: '\(.*\)' {.*/\1  \2/p" "$out/orca-debug.txt" \
  > "$out/orca-speech.txt"
for f in session.txt events.log stdout.txt pointer.txt orca-speech.txt atspi-events.txt \
  atspi-tree-1.txt atspi-tree-2.txt atspi-stdout.txt; do
  curl -sf -T "$out/$f" "$base/put/$label/$f" || echo "upload of $f failed"
done
