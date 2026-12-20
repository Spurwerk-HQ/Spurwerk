#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Runs in a terminal of the logged-in GNOME session: fetches the host's current job every two
# seconds and runs each numbered job once, with this session's environment, sending its output
# back. The first line of a job is "# job <n>". Usage: sh agent.sh
set -u
base=http://10.0.2.2:8765
last=""
while :; do
  if curl -sf "$base/job.sh" -o /tmp/probe-job.sh; then
    id=$(sed -n '1s/^# job //p' /tmp/probe-job.sh)
    if [ -n "$id" ] && [ "$id" != "$last" ]; then
      last="$id"
      echo "== job $id $(date +%T)"
      sh /tmp/probe-job.sh > "/tmp/probe-job-$id.txt" 2>&1
      echo "exit $?" >> "/tmp/probe-job-$id.txt"
      curl -sf -T "/tmp/probe-job-$id.txt" "$base/put/jobs/job-$id.txt" || echo "upload failed"
      tail -n 3 "/tmp/probe-job-$id.txt"
    fi
  fi
  sleep 2
done
