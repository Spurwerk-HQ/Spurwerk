# job 104
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
set -u
echo "== ask the document portal for persistent entries from inside the sandbox"
sh "$HOME/spike-flatpak/linux/run.sh" 35-persist persist
cat "$HOME/results-flatpak/35-persist/stdout.txt"
tail -n 12 "$HOME/results-flatpak/35-persist/host.txt"
echo "== permission store, table documents"
flatpak permissions documents 2>&1
