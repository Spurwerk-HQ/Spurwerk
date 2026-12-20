# job 105
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
set -u
echo "== restart the document portal"
systemctl --user status xdg-document-portal.service --no-pager 2>&1 | head -n 4
systemctl --user restart xdg-document-portal.service
sleep 3
systemctl --user status xdg-document-portal.service --no-pager 2>&1 | head -n 4
sh "$HOME/spike-flatpak/linux/run.sh" 36-reopen-after-portal-restart reopen
cat "$HOME/results-flatpak/36-reopen-after-portal-restart/stdout.txt"
tail -n 12 "$HOME/results-flatpak/36-reopen-after-portal-restart/host.txt"
echo "== permission store, table documents"
flatpak permissions documents 2>&1
