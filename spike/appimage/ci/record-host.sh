#!/bin/sh
# Prints the runner's system, tools and FUSE setup.
set -u

echo "== os-release"
cat /etc/os-release
echo "== uname"
uname -a
echo "== glibc"
ldd --version 2>&1 | head -n 1
echo "== cpu"
nproc
lscpu 2>/dev/null | grep -E '^(Architecture|Model name|Vendor ID):'
echo "== rust"
rustc -V
cargo -V
echo "== tools"
mksquashfs -version 2>&1 | head -n 1
docker version --format 'docker {{.Server.Version}} {{.Server.Arch}}'
gpg --version | head -n 1
echo "== fuse"
ls -l /dev/fuse
for tool in fusermount fusermount3; do
    if path=$(command -v "$tool"); then ls -l "$path"; else echo "$tool: not found"; fi
done
dpkg-query -W -f '${Package} ${Version} ${Status}\n' fuse fuse3 libfuse2t64 libfuse3-3 squashfs-tools 2>&1
echo "== sysctl"
sysctl kernel.apparmor_restrict_unprivileged_userns kernel.unprivileged_userns_clone 2>&1
echo "== user"
id
