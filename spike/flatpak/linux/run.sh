#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Runs one command of the spike inside its Flatpak and records the host side around it: the
# host's recently-used list and the document store's entries for the app.
# Usage: run.sh <label> <command> [arguments...]; writes ~/results-flatpak/<label>/.
# FLATPAK_RUN_OPTS adds options to `flatpak run`, such as a permission granted for this run only.
set -u
label="$1"
shift
app=org.spurwerk.spurwerk.FlatpakSpike
out="$HOME/results-flatpak/$label"
mkdir -p "$out"
recent="$HOME/.local/share/recently-used.xbel"
log="$HOME/.var/app/$app/data/spwk-spike-flatpak/spike-log.txt"

recent_entries() {
  if [ -f "$recent" ]; then
    grep -o 'href="[^"]*"' "$recent" | grep -e '\.spwk' -e Backups -e JMRI -e jmri -e xtrkcad \
      | sort
  else
    echo "(no recently-used.xbel)"
  fi
}

{
  echo "label $label, command: $*, flatpak run options: ${FLATPAK_RUN_OPTS:-none}"
  echo "session ${XDG_SESSION_TYPE:-?} wayland ${WAYLAND_DISPLAY:-none} display ${DISPLAY:-none}"
  echo "== recently-used before"
  recent_entries
} > "$out/host.txt"
before=$(cat "$log" 2>/dev/null | wc -l)
# shellcheck disable=SC2086
flatpak run ${FLATPAK_RUN_OPTS:-} "$app" "$@" > "$out/stdout.txt" 2>&1
echo "exit $?" >> "$out/host.txt"
tail -n +"$((before + 1))" "$log" > "$out/spike-log.txt" 2>/dev/null
{
  echo "== recently-used after"
  recent_entries
  echo "== flatpak documents $app"
  flatpak documents --columns=id,path,permissions "$app" 2>&1
} >> "$out/host.txt"
sh "$HOME/spike-flatpak/linux/upload.sh" "$label"
