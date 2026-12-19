#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Sends every file of ~/results-flatpak/<label>/ to the host's spike server.
# Usage: upload.sh <label>
set -u
label="$1"
for f in "$HOME/results-flatpak/$label"/*; do
  [ -f "$f" ] || continue
  curl -sf -T "$f" "http://10.0.2.2:8765/put/$label/$(basename "$f")" || echo "upload failed: $f"
done
