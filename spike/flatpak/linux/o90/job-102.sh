# job 102
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
set -u
echo "== stand-in Projects"
ls -la "$HOME/Documents/Spurwerk" 2>&1
mkdir -p "$HOME/Documents/Spurwerk"
[ -f "$HOME/Documents/Spurwerk/spike-project.spwk" ] || printf 'spwk-spike-flatpak project\nopened through the file chooser\n' > "$HOME/Documents/Spurwerk/spike-project.spwk"
[ -f "$HOME/Documents/Spurwerk/opened-from-files.spwk" ] || printf 'spwk-spike-flatpak project\nopened from Files\n' > "$HOME/Documents/Spurwerk/opened-from-files.spwk"
ls -la "$HOME/Documents/Spurwerk"
xdg-mime query filetype "$HOME/Documents/Spurwerk/opened-from-files.spwk"
echo "== open the Project through the file chooser"
sh "$HOME/spike-flatpak/linux/run.sh" 33-open-project open-project
cat "$HOME/results-flatpak/33-open-project/stdout.txt"
tail -n 12 "$HOME/results-flatpak/33-open-project/host.txt"
echo "== permission store"
flatpak permissions documents 2>&1
