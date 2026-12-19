# job 1
# System, FUSE, desktop and removable-drive tools of the test VM.
set -u
. /etc/os-release
echo "os=$PRETTY_NAME"
uname -r
ldd --version | head -n 1
echo "session=${XDG_SESSION_TYPE:-unset} desktop=${XDG_CURRENT_DESKTOP:-unset}"
id
echo "== fuse"
ls -l /dev/fuse
for tool in fusermount fusermount3; do
    if path=$(command -v "$tool"); then ls -l "$path"; else echo "$tool: not found"; fi
done
echo "== packages"
dpkg-query -W -f '${Package} ${Version} ${Status}\n' fuse fuse3 libfuse2t64 libfuse3-4 \
    udisks2 nautilus gvfs-fuse dosfstools exfatprogs ntfs-3g squashfs-tools 2>&1
echo "== tools"
ls -l /usr/sbin/mkfs.vfat /usr/sbin/mkfs.exfat /usr/sbin/mkfs.ntfs 2>&1
command -v udisksctl findmnt
echo "== udisks configuration"
ls -l /etc/udisks2/ 2>&1
grep -v '^#' /etc/udisks2/mount_options.conf 2>/dev/null || echo "no mount_options.conf"
echo "== temporary folders"
findmnt -no SOURCE,FSTYPE,OPTIONS /tmp || echo "/tmp is not a mount of its own"
df -h /tmp "$HOME"
