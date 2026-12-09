#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Runs the spike's tour in the logged-in GNOME session with Orca writing its debug log, and logs
# the AT-SPI tree and events beside it. Usage: a11y-test.sh <label> [spike options...]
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
pace=4000
steps=19
seconds=$(( (steps + 2) * pace / 1000 + 4 ))

gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled false
pkill -x orca 2>/dev/null
sleep 1
orca --replace --debug-file="$out/orca-debug.txt" > /dev/null 2>&1 &
orca_pid=$!
sleep 6
cd "$out"
"$dir/target/release/spwk-spike-accesskit" --tour --step-ms "$pace" --log "$out/spike-log.txt" "$@" > /dev/null 2>&1 &
spike_pid=$!
python3 "$dir/linux/atspi-watch.py" "$out/atspi" "$seconds" 2 66 74
kill "$spike_pid" 2>/dev/null
sleep 1
kill "$orca_pid" 2>/dev/null
echo "session ${XDG_SESSION_TYPE:-?} wayland ${WAYLAND_DISPLAY:-none}" > "$out/session.txt"
ls -l "$out"
