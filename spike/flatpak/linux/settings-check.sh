#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Reads the settings portal from inside the Flatpak, then switches GNOME's settings while the
# spike watches the portal's change signal, and restores them.
# Usage: settings-check.sh <label>
set -u
label="$1"
app=org.spurwerk.spurwerk.FlatpakSpike
out="$HOME/results-flatpak/$label"
mkdir -p "$out"
log="$HOME/.var/app/$app/data/spwk-spike-flatpak/spike-log.txt"
before=$(cat "$log" 2>/dev/null | wc -l)
: > "$out/host.txt"
note() { echo "$(date +%s.%3N)  $*" >> "$out/host.txt"; }
flatpak run "$app" settings > /dev/null 2>&1
flatpak run "$app" watch-settings 50 > /dev/null 2>&1 &
sleep 5
# Each key is switched to a test value and back to the value it had before.
for change in \
  "org.gnome.desktop.interface color-scheme prefer-dark" \
  "org.gnome.desktop.a11y.interface high-contrast true" \
  "org.gnome.desktop.interface text-scaling-factor 1.5" \
  "org.gnome.desktop.interface enable-animations toggle"; do
  # shellcheck disable=SC2086
  set -- $change
  was=$(gsettings get "$1" "$2")
  value="$3"
  if [ "$value" = toggle ]; then
    if [ "$was" = true ]; then value=false; else value=true; fi
  fi
  gsettings set "$1" "$2" "$value"
  note "SET $1 $2 $value"
  sleep 4
  gsettings set "$1" "$2" "$was"
  note "SET $1 $2 $was (restored)"
  sleep 4
done
wait
tail -n +"$((before + 1))" "$log" > "$out/spike-log.txt" 2>/dev/null
sh "$HOME/spike-flatpak/linux/upload.sh" "$label"
