#!/bin/sh
# Prepares the test guest: build dependencies of the spike and automatic login of the test account.
set -eu
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -y -q --no-install-recommends \
  pkg-config libwayland-dev libxkbcommon-dev libfontconfig-dev libx11-dev curl ca-certificates
echo "== installed"
dpkg-query -W -f='${Package} ${Version}\n' gnome-shell gdm3 gnome-session gnome-session-xsession \
  mesa-vulkan-drivers libgl1-mesa-dri orca xwayland fonts-dejavu-core 2>&1 || true
conf=/etc/gdm3/daemon.conf
if ! grep -q '^AutomaticLoginEnable=true' "$conf"; then
  sed -i 's/^\[daemon\]$/[daemon]\nAutomaticLoginEnable=true\nAutomaticLogin=spwk/' "$conf"
fi
echo "== gdm"
sed -n '/^\[daemon\]/,/^\[/p' "$conf"
ls /usr/share/wayland-sessions /usr/share/xsessions 2>&1
