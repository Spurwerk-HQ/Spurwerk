#!/bin/sh
# Runs the spike in the logged-in GNOME session of the test account and switches the GNOME settings
# while it runs. Usage: linux-test.sh <label>; writes spike-<label>.txt and settings-<label>.txt.
set -u
label="$1"
uid=$(id -u)
export XDG_RUNTIME_DIR="/run/user/$uid"
export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
export WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-0}"
export DISPLAY="${DISPLAY:-:0}"
dir="$HOME/spike/text-and-theme"
out="$HOME/results"
mkdir -p "$out"
log="$out/settings-$label.txt"
: > "$log"
start=$(date +%s.%N)

note() {
  now=$(date +%s.%N)
  awk -v a="$start" -v b="$now" -v t="$*" 'BEGIN { printf "%9.3fs  %s\n", b - a, t }' >> "$log"
}

portal() {
  busctl --user call org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop \
    org.freedesktop.portal.Settings ReadOne ss "$1" "$2" 2>&1 | tr '\n' ' '
}

state() {
  note "gsettings color-scheme=$(gsettings get org.gnome.desktop.interface color-scheme)" \
    "high-contrast=$(gsettings get org.gnome.desktop.a11y.interface high-contrast)" \
    "text-scaling-factor=$(gsettings get org.gnome.desktop.interface text-scaling-factor)" \
    "cursor-size=$(gsettings get org.gnome.desktop.interface cursor-size)"
  note "portal appearance color-scheme: $(portal org.freedesktop.appearance color-scheme)"
  note "portal appearance contrast: $(portal org.freedesktop.appearance contrast)"
}

set_and_note() {
  gsettings set "$1" "$2" "$3"
  note "SET $1 $2 $3"
  sleep 1
  state
  sleep 3
}

note "session XDG_SESSION_TYPE=${XDG_SESSION_TYPE:-?} WAYLAND_DISPLAY=$WAYLAND_DISPLAY DISPLAY=$DISPLAY backend=${SPIKE_BACKEND:-default}"
state
cd "$out"
if [ "${SPIKE_BACKEND:-}" = x11 ]; then
  env -u WAYLAND_DISPLAY "$dir/target/release/spwk-spike-text-and-theme" --log "$out/spike-$label.txt" > /dev/null 2>&1 &
else
  "$dir/target/release/spwk-spike-text-and-theme" --log "$out/spike-$label.txt" > /dev/null 2>&1 &
fi
pid=$!
note "spike started, pid $pid; spike log times count from here"
sleep 6
set_and_note org.gnome.desktop.interface color-scheme prefer-dark
set_and_note org.gnome.desktop.interface color-scheme default
set_and_note org.gnome.desktop.a11y.interface high-contrast true
set_and_note org.gnome.desktop.a11y.interface high-contrast false
set_and_note org.gnome.desktop.interface text-scaling-factor 1.5
set_and_note org.gnome.desktop.interface text-scaling-factor 1.0
set_and_note org.gnome.desktop.interface cursor-size 64
set_and_note org.gnome.desktop.interface cursor-size 24
kill "$pid" 2>/dev/null
wait "$pid" 2>/dev/null
note "done"
