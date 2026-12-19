#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Run once with sudo: installs Flatpak and flatpak-builder from Debian and lays out a stand-in for
# an XTrackCAD installation where Debian's xtrkcad-common package puts it. The stand-in files are
# synthetic, not XTrackCAD data.
set -eu
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -y -q --no-install-recommends flatpak flatpak-builder
echo "== versions"
dpkg-query -W -f='${Package} ${Version}\n' flatpak flatpak-builder bubblewrap xdg-dbus-proxy \
  xdg-desktop-portal xdg-desktop-portal-gnome xdg-desktop-portal-gtk gnome-shell nautilus \
  at-spi2-core orca 2>&1 || true
root=/usr/share/xtrkcad
mkdir -p "$root/params" "$root/examples" "$root/demos"
for f in params/spike-standin-a.xtp params/spike-standin-b.xtp examples/spike-standin.xtc \
  demos/spike-standin.xtr; do
  printf '# synthetic stand-in for the Flatpak spike, not XTrackCAD data: %s\n' "$f" > "$root/$f"
done
chmod -R a+rX "$root"
echo "== stand-in"
ls -lR "$root"
df -h / /home
