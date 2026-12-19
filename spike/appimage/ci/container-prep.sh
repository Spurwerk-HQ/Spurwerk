#!/bin/sh
# Prepares a container as root: an account with the runner's user and group ID, and for the mode
# fuse the distribution's FUSE 3 utilities.
# Usage: container-prep.sh <nofuse|fuse> <uid> <gid>
set -eu

mode=$1
uid=$2
gid=$3

. /etc/os-release
echo "os=$PRETTY_NAME"
ldd --version 2>&1 | head -n 1
echo "spike:x:$gid:" >> /etc/group
echo "spike:x:$uid:$gid:spike:/work/home:/bin/sh" >> /etc/passwd

if [ "$mode" = fuse ]; then
    if command -v apt-get > /dev/null 2>&1; then
        apt-get update -qq
        DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends fuse3
        dpkg-query -W -f '${Package} ${Version}\n' fuse3
    else
        dnf -y -q install fuse3
        rpm -q fuse3
    fi
fi
for tool in fusermount fusermount3; do
    if path=$(command -v "$tool"); then ls -l "$path"; else echo "$tool: not found"; fi
done
