#!/bin/sh
# Sets the default GNOME session of the test account and restarts the display manager.
# Usage: set-session.sh gnome-xorg | gnome
set -eu
f=/var/lib/AccountsService/users/spwk
mkdir -p "$(dirname "$f")"
if [ -f "$f" ] && grep -q '^\[User\]' "$f"; then
  sed -i '/^Session=/d;/^XSession=/d' "$f"
  sed -i "s/^\[User\]$/[User]\nSession=$1\nXSession=$1/" "$f"
else
  printf '[User]\nSession=%s\nXSession=%s\nSystemAccount=false\n' "$1" "$1" > "$f"
fi
cat "$f"
systemctl restart gdm3
