#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Focuses the inspector's drop-down list with Orca writing its debug log, then opens, moves through
# and closes the list with typed keys (keys.py) while atspi-watch.py logs the AT-SPI tree and
# events, and sends the run's files to the host. Usage: combo-keys.sh <label> [spike options...]
# Keys, 3 s apart from 8 s after the start: Space, Down, Down, Up, Escape, Alt+Down, Down, Down,
# Return, Return, Escape. Tree dumps: list open, closed by Escape, closed by a choice, open again.
set -u
label="$1"
shift
uid=$(id -u)
export XDG_RUNTIME_DIR="/run/user/$uid"
export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
export DISPLAY="${DISPLAY:-:0}"
if [ -S "$XDG_RUNTIME_DIR/wayland-0" ]; then export WAYLAND_DISPLAY=wayland-0; fi
base=http://10.0.2.2:8765
dir="$HOME/spike-accesskit"
out="$HOME/results-accesskit/$label"
rm -rf "$out"
mkdir -p "$out"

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
  gnome-shell --version
  orca --version 2>&1
  echo "options: --focus insp.article --step-ms 4000 $*"
  echo "before: $(a11y_status)"
} > "$out/session.txt"

gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled true
sleep 4
echo "screen reader on: $(a11y_status)" >> "$out/session.txt"
orca --replace --debug-file="$out/orca-debug.txt" > "$out/orca-stdout.txt" 2>&1 &
orca_pid=$!
sleep 8
cd "$out" || exit 1
echo "spike started $(date +%T.%N)" >> "$out/session.txt"
"$dir/target/release/spwk-spike-accesskit" --focus insp.article --step-ms 4000 \
  --log "$out/spike-log.txt" "$@" > "$out/spike-stdout.txt" 2>&1 &
spike_pid=$!
python3 "$dir/linux/atspi-watch.py" "$out/atspi" 45 "$spike_pid" 9.5 21.5 33.5 36.5 \
  > "$out/atspi-stdout.txt" 2>&1 &
watch_pid=$!
python3 "$dir/linux/keys.py" "sleep 7000; key space; sleep 3000; key Down; sleep 3000; \
key Down; sleep 3000; key Up; sleep 3000; key Escape; sleep 3000; key Down alt; sleep 3000; \
key Down; sleep 3000; key Down; sleep 3000; key Return; sleep 3000; key Return; sleep 3000; \
key Escape; sleep 3000" > "$out/keys.txt" 2>&1
wait "$watch_pid"
kill "$spike_pid" 2>/dev/null
sleep 1
kill "$orca_pid" 2>/dev/null
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled false
echo "after: $(a11y_status)" >> "$out/session.txt"
# Orca's speech: the SPEECH OUTPUT entries of its debug log, as time and text.
sed -n "s/^\([0-9:.]*\) - SPEECH OUTPUT: '\(.*\)' {.*/\1  \2/p" "$out/orca-debug.txt" \
  > "$out/orca-speech.txt"
for f in "$out"/session.txt "$out"/spike-log.txt "$out"/orca-speech.txt "$out"/keys.txt \
  "$out"/atspi-events.txt "$out"/atspi-tree-*.txt; do
  [ -f "$f" ] && curl -sf -T "$f" "$base/put/$label/$(basename "$f")" || echo "upload of $f failed"
done
cat "$out/orca-speech.txt"
