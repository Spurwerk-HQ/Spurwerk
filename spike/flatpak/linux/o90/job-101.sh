# job 101
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
set -u
base=http://10.0.2.2:8765
app=org.spurwerk.spurwerk.FlatpakSpike
echo "== versions"
uname -r
flatpak --version
dpkg-query -W -f '${Package} ${Version}\n' flatpak xdg-desktop-portal xdg-desktop-portal-gnome nautilus 2>&1
gdbus call --session --dest org.freedesktop.portal.Documents --object-path /org/freedesktop/portal/documents --method org.freedesktop.DBus.Properties.Get org.freedesktop.portal.Documents version 2>&1
gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop --method org.freedesktop.DBus.Properties.Get org.freedesktop.portal.FileChooser version 2>&1
echo "== spike data before"
ls -la "$HOME/.var/app/$app" 2>&1
flatpak --user list --app --columns=application,branch 2>&1
echo "== fetch sources"
curl -sf "$base/spike.tgz" -o /tmp/spike.tgz || { echo "download failed"; exit 1; }
mkdir -p "$HOME/spike-flatpak"
tar -xzf /tmp/spike.tgz -C "$HOME/spike-flatpak" || { echo "unpack failed"; exit 1; }
ls -l --time-style=full-iso "$HOME/spike-flatpak/src"
echo "== build"
sh "$HOME/spike-flatpak/linux/build.sh" || { echo "build failed"; exit 1; }
echo "== file type"
xdg-mime default "$app.desktop" application/x-spwk-spike-project
xdg-mime query filetype "$HOME/Documents/Spurwerk/opened-from-files.spwk"
xdg-mime query default application/x-spwk-spike-project
grep '^Exec' "$HOME/.local/share/flatpak/exports/share/applications/$app.desktop"
echo "== document store"
flatpak documents --columns=id,path,permissions "$app" 2>&1
flatpak permissions documents 2>&1
