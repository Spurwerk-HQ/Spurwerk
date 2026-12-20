# job 107
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
set -u
echo "== open the file chooser in a folder that does not exist"
ls -la /home/spwk/Gone 2>&1
sh "$HOME/spike-flatpak/linux/run.sh" 38-open-in-missing open-in /home/spwk/Gone
cat "$HOME/results-flatpak/38-open-in-missing/stdout.txt"
tail -n 8 "$HOME/results-flatpak/38-open-in-missing/host.txt"
