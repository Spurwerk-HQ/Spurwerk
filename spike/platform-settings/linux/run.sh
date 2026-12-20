#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Starts the probe in the logged-in GNOME session with a given text-scaling-factor, optionally
# changes the factor while it runs, and sends its log and the session's state to the host.
# Usage: run.sh <label> <wayland|x11> <factor at start> [<factor while running>]
set -u
label="$1"
backend="$2"
factor="$3"
live="${4:-}"
base=http://10.0.2.2:8765
out="$HOME/results-platform-settings/$label"
bin="$HOME/probe-platform-settings/target/release/spwk-spike-platform-settings"
mkdir -p "$out"

state() {
  echo "-- $1 at $(date +%T.%N)"
  echo "text-scaling-factor $(gsettings get org.gnome.desktop.interface text-scaling-factor)"
  echo "scaling-factor $(gsettings get org.gnome.desktop.interface scaling-factor)"
  echo "xrdb $(xrdb -query 2>&1 | grep -i 'Xft.dpi' || echo 'no Xft.dpi')"
  busctl --user call org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop \
    org.freedesktop.portal.Settings ReadOne ss org.gnome.desktop.interface text-scaling-factor \
    2>&1 | sed 's/^/portal text-scaling-factor /'
}

gsettings set org.gnome.desktop.interface text-scaling-factor "$factor"
sleep 2
{
  echo "label $label backend $backend factor $factor live ${live:-none}"
  echo "session ${XDG_SESSION_TYPE:-?} wayland ${WAYLAND_DISPLAY:-none} display ${DISPLAY:-none}"
  uname -r
  gnome-shell --version
  state "before start"
} > "$out/session.txt" 2>&1

seconds=10
[ -n "$live" ] && seconds=16
cd "$out" || exit 1
if [ "$backend" = x11 ]; then
  env -u WAYLAND_DISPLAY "$bin" --log "$out/probe-log.txt" --quit-after "$seconds" > "$out/stdout.txt" 2>&1 &
else
  "$bin" --log "$out/probe-log.txt" --quit-after "$seconds" > "$out/stdout.txt" 2>&1 &
fi
pid=$!
if [ -n "$live" ]; then
  sleep 5
  gsettings set org.gnome.desktop.interface text-scaling-factor "$live"
  state "after live change to $live" >> "$out/session.txt" 2>&1
  sleep 5
  gsettings set org.gnome.desktop.interface text-scaling-factor "$factor"
  state "after change back to $factor" >> "$out/session.txt" 2>&1
fi
wait "$pid"
echo "probe exit $?" >> "$out/session.txt"
gsettings set org.gnome.desktop.interface text-scaling-factor 1.0
for f in session.txt probe-log.txt stdout.txt; do
  curl -sf -T "$out/$f" "$base/put/$label/$f" || echo "upload of $f failed"
done
grep -m 3 'EGUI' "$out/probe-log.txt"
