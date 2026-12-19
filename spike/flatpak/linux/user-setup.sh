#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Installs the Freedesktop 26.08 runtime and SDK from Flathub for the test account and lays out
# the stand-ins in the home folder: a JMRI installation unpacked into the home folder and JMRI's
# hidden user folder, a Project to open, a file to open from Files and an empty backup folder.
set -eu
flatpak --version
flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak --user install -y --noninteractive flathub \
  org.freedesktop.Platform//26.08 org.freedesktop.Platform.GL.default//26.08 \
  org.freedesktop.Sdk//26.08
echo "== installed"
flatpak --user list --columns=application,branch,version,size
mkdir -p "$HOME/JMRI/xml/decoders" "$HOME/.jmri/profiles/spike" "$HOME/Documents/Spurwerk" \
  "$HOME/Backups"
for f in JMRI/xml/decoders/spike-standin.xml JMRI/spike-standin.txt \
  .jmri/profiles/spike/spike-standin.properties .jmri/spike-standin-roster.xml; do
  printf 'synthetic stand-in for the Flatpak spike, not JMRI data: %s\n' "$f" > "$HOME/$f"
done
printf 'spwk-spike-flatpak project\nopened through the file chooser\n' \
  > "$HOME/Documents/Spurwerk/spike-project.spwk"
printf 'spwk-spike-flatpak project\nopened from Files\n' \
  > "$HOME/Documents/Spurwerk/opened-from-files.spwk"
echo "== stand-ins"
ls -laR "$HOME/JMRI" "$HOME/.jmri" "$HOME/Documents/Spurwerk" "$HOME/Backups"
df -h "$HOME"
