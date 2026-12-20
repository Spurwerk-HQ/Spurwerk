#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Sends a run's files under ~/results-docking-164/<label> to the host. Usage: upload.sh <label>
set -u
label="$1"
out="$HOME/results-docking-164/$label"
for f in session.txt events.log layout.json stdout.txt orca-speech.txt pointer.txt; do
  if [ -f "$out/$f" ]; then
    curl -sf -T "$out/$f" "http://10.0.2.2:8765/put/$label/$f" || echo "upload of $f failed"
  fi
done
