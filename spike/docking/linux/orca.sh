#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Starts the spike with Orca writing its debug log, walks the main window's controls with Tab,
# presses Shift+Escape and keeps Orca's speech as ~/results-docking-164/<label>/orca-speech.txt.
# Usage: orca.sh <label> [spike options...]
# The screen reader is switched on through GNOME's setting, then replaced by an Orca instance with
# a debug file; AccessKit exposes its tree only while org.a11y.Status IsEnabled is true.
set -u
label="$1"
out="$HOME/results-docking-164/$label"
mkdir -p "$out"
orca --version >> "$out/session.txt" 2>&1
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled true
sleep 4
orca --replace --debug-file="$out/orca-debug.txt" > "$out/orca-stdout.txt" 2>&1 &
orca_pid=$!
sleep 8
sh "$HOME/run.sh" "$@"
sleep 4
python3 "$HOME/pointer.py" "key Tab; sleep 2500; key Tab; sleep 2500; key Tab; sleep 2500; \
key Tab; sleep 2500; key Tab; sleep 2500; key Escape shift; sleep 3000" > "$out/pointer.txt" 2>&1
kill "$(cat "$out/pid")" 2>/dev/null
sleep 1
kill "$orca_pid" 2>/dev/null
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled false
# Orca's speech: the SPEECH OUTPUT entries of its debug log, as time and text.
sed -n "s/^\([0-9:.]*\) - SPEECH OUTPUT: '\(.*\)' {.*/\1  \2/p" "$out/orca-debug.txt" \
  > "$out/orca-speech.txt"
cat "$out/orca-speech.txt"
grep -E 'emergency|backend' "$out/events.log"
