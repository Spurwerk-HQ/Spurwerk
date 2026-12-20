#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Runs the spike's tour in the logged-in GNOME session with Orca writing its debug log, and logs
# the AT-SPI tree and events beside it. Usage: a11y-test.sh <label> [spike options...]
# PACE sets the step time in ms (default 4000). The screen reader is switched on through GNOME's
# setting, as a user would, then replaced by an Orca instance with a debug file; AccessKit exposes
# its tree only while org.a11y.Status IsEnabled is true.
set -u
label="$1"
shift
uid=$(id -u)
export XDG_RUNTIME_DIR="/run/user/$uid"
export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
export DISPLAY="${DISPLAY:-:0}"
if [ -S "$XDG_RUNTIME_DIR/wayland-0" ]; then export WAYLAND_DISPLAY=wayland-0; fi
dir="$HOME/spike-accesskit"
out="$HOME/results-accesskit/$label"
mkdir -p "$out"
pace="${PACE:-4000}"
steps=22
seconds=$(( (steps + 2) * pace / 1000 + 4 ))
# Tree dumps: at the start, after the drop-down list's choice changed (step 9), with its list
# open (step 10), after the emergency stop (step 19) and with the dialog open (step 21).
dump_choice=$(( pace * 19 / 2000 ))
dump_list=$(( pace * 21 / 2000 ))
dump_stop=$(( pace * 39 / 2000 ))
dump_dialog=$(( pace * 43 / 2000 ))

a11y_status() {
  for p in IsEnabled ScreenReaderEnabled; do
    printf '%s=%s ' "$p" "$(busctl --user get-property org.a11y.Bus /org/a11y/bus org.a11y.Status "$p" 2>&1)"
  done
  echo
}

{
  echo "label $label"
  echo "session ${XDG_SESSION_TYPE:-?} wayland ${WAYLAND_DISPLAY:-none} display $DISPLAY"
  uname -r
  orca --version 2>&1
  echo "pace ${pace} ms, options: $*"
  echo "before: $(a11y_status)"
} > "$out/session.txt"

gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled true
sleep 4
echo "screen reader on: $(a11y_status)" >> "$out/session.txt"
orca --replace --debug-file="$out/orca-debug.txt" > "$out/orca-stdout.txt" 2>&1 &
orca_pid=$!
sleep 8
cd "$out"
"$dir/target/release/spwk-spike-accesskit" --tour --step-ms "$pace" --log "$out/spike-log.txt" "$@" \
  > "$out/spike-stdout.txt" 2>&1 &
spike_pid=$!
python3 "$dir/linux/atspi-watch.py" "$out/atspi" "$seconds" "$spike_pid" \
  2 "$dump_choice" "$dump_list" "$dump_stop" "$dump_dialog" > "$out/atspi-stdout.txt" 2>&1
kill "$spike_pid" 2>/dev/null
sleep 1
kill "$orca_pid" 2>/dev/null
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled false
echo "after: $(a11y_status)" >> "$out/session.txt"
# Orca's speech: the SPEECH OUTPUT entries of its debug log, as time and text.
sed -n "s/^\([0-9:.]*\) - SPEECH OUTPUT: '\(.*\)' {.*/\1  \2/p" "$out/orca-debug.txt" \
  > "$out/orca-speech.txt"
ls -l "$out"
