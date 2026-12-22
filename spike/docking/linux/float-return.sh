#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Focuses a control of the spike's newest window with Tab, switches to the previous window and
# back with Alt+Escape, with Orca writing its debug log: does Orca name the focused control again?
# Usage: float-return.sh <label> [spike options...]
set -u
label="$1"
shift
base=http://10.0.2.2:8765
dir="$HOME/egui-8810/spike/docking"
out="$HOME/results-8810/$label"
mkdir -p "$out"
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled true
sleep 4
orca --replace --debug-file="$out/orca-debug.txt" > "$out/orca-stdout.txt" 2>&1 &
orca_pid=$!
sleep 8
cd "$out" || exit 1
"$dir/target/release/spwk-spike-docking" --crate tiles --fresh --layout "$out/layout.json" \
  --log "$out/events.log" "$@" > "$out/stdout.txt" 2>&1 &
spike_pid=$!
sleep 14
python3 "$dir/linux/pointer.py" "key Tab; sleep 2000; key Tab; sleep 2500; key Escape alt; \
sleep 3500; key Escape alt; sleep 4000" > "$out/pointer.txt" 2>&1
kill "$spike_pid" "$orca_pid" 2>/dev/null
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled false
sed -n "s/^\([0-9:.]*\) - SPEECH OUTPUT: '\(.*\)' {.*/\1  \2/p" "$out/orca-debug.txt" \
  > "$out/orca-speech.txt"
for f in events.log pointer.txt orca-speech.txt; do
  curl -sf -T "$out/$f" "$base/put/$label/$f" || echo "upload of $f failed"
done