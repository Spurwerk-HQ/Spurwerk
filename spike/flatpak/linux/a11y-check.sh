#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Opens the spike's window inside its Flatpak with the screen reader on and records what reaches
# the host: the accessibility tree and focus events through AT-SPI, and Orca's speech.
# Usage: a11y-check.sh <label> <seconds> [flatpak run options...]; the window moves its own focus.
# SPIKE_NATIVE=1 runs the same binary outside the sandbox instead, for comparison.
set -u
label="$1"
seconds="$2"
shift 2
app=org.spurwerk.spurwerk.FlatpakSpike
dir="$HOME/spike-flatpak"
out="$HOME/results-flatpak/$label"
mkdir -p "$out"
if [ "${SPIKE_NATIVE:-}" = 1 ]; then
  launcher=native
  log="$HOME/.local/share/spwk-spike-flatpak/spike-log.txt"
  launch() { "$dir/target/release/spwk-spike-flatpak" gui "$seconds"; }
else
  launcher=flatpak
  log="$HOME/.var/app/$app/data/spwk-spike-flatpak/spike-log.txt"
  launch() { flatpak run "$@" "$app" gui "$seconds"; }
fi
status() {
  for p in IsEnabled ScreenReaderEnabled; do
    printf '%s=%s ' "$p" "$(busctl --user get-property org.a11y.Bus /org/a11y/bus org.a11y.Status "$p" 2>&1)"
  done
  echo
}
{
  echo "label $label, session ${XDG_SESSION_TYPE:-?}, $(orca --version 2>&1)"
  echo "launcher $launcher, flatpak run options: ${*:-none}"
  echo "before: $(status)"
} > "$out/host.txt"
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled true
sleep 4
orca --replace --debug-file="$out/orca-debug.txt" > /dev/null 2>&1 &
orca_pid=$!
sleep 8
echo "screen reader on: $(status)" >> "$out/host.txt"
before=$(cat "$log" 2>/dev/null | wc -l)
launch "$@" > "$out/stdout.txt" 2>&1 &
gui_pid=$!
python3 "$dir/linux/atspi-dump.py" "$out/atspi" "$seconds" "Emergency stop" \
  > "$out/atspi-stdout.txt" 2>&1
wait "$gui_pid"
tail -n +"$((before + 1))" "$log" > "$out/spike-log.txt" 2>/dev/null
kill "$orca_pid" 2>/dev/null
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled false
echo "after: $(status)" >> "$out/host.txt"
sed -n "s/^\([0-9:.]*\) - SPEECH OUTPUT: '\(.*\)' {.*/\1  \2/p" "$out/orca-debug.txt" \
  > "$out/orca-speech.txt"
rm -f "$out/orca-debug.txt"
sh "$dir/linux/upload.sh" "$label"
