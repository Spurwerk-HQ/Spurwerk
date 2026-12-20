# job 103
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
set -u
app=org.spurwerk.spurwerk.FlatpakSpike
log="$HOME/.var/app/$app/data/spwk-spike-flatpak/spike-log.txt"
out="$HOME/results-flatpak/34-open-from-files"
mkdir -p "$out"
before=$(wc -l < "$log")
echo "== open both Projects as the file manager does"
gio open "$HOME/Documents/Spurwerk/opened-from-files.spwk"
sleep 10
gio open "$HOME/Documents/Spurwerk/spike-project.spwk"
sleep 10
tail -n +"$((before + 1))" "$log" > "$out/spike-log.txt"
{
  echo "== flatpak documents $app"
  flatpak documents --columns=id,path,permissions "$app" 2>&1
  echo "== permission store, table documents"
  flatpak permissions documents 2>&1
} > "$out/host.txt"
sh "$HOME/spike-flatpak/linux/upload.sh" 34-open-from-files
cat "$out/spike-log.txt" "$out/host.txt"
cat "$HOME/.var/app/$app/data/spwk-spike-flatpak/state.tsv"
