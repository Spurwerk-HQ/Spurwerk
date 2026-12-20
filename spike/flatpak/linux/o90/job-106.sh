# job 106
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
set -u
echo "== a Project in another folder"
mkdir -p "$HOME/Layouts"
[ -f "$HOME/Layouts/layout-b.spwk" ] || printf 'spwk-spike-flatpak project\nin another folder\n' > "$HOME/Layouts/layout-b.spwk"
ls -la "$HOME/Layouts"
echo "== open the file chooser in that folder"
sh "$HOME/spike-flatpak/linux/run.sh" 37-open-in open-in /home/spwk/Layouts
cat "$HOME/results-flatpak/37-open-in/stdout.txt"
tail -n 12 "$HOME/results-flatpak/37-open-in/host.txt"
echo "== permission store, table documents"
flatpak permissions documents 2>&1
