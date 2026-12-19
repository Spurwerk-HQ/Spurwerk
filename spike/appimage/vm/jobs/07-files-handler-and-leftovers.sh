# job 7
# The file type and handler Files sees for the AppImage, the session journal of the starts from
# Files, and what the runs left in /tmp and as loop devices.
set -u
for folder in exec download; do
    file=$HOME/spike-files/$folder/Spurwerk-0.0.1-spike-x86_64.AppImage
    echo "== $folder"
    gio info -a standard::content-type,access::can-execute "$file" | sed -n '/attributes:/,$p'
done
echo "== handlers"
gio mime application/vnd.appimage
gio mime application/x-executable
echo "== journal"
journalctl --user --since "-10 min" --no-pager -o short-monotonic | grep -iE 'nautilus|appimage|spurwerk' | tail -n 20
echo "== /tmp"
ls -la /tmp | grep -E 'appimage|\.mount_' || echo "no AppImage folders"
du -sh /tmp/appimage_extracted_* 2>/dev/null
echo "== loop devices"
losetup -a 2>&1 || udisksctl dump | grep -E '^/org/freedesktop/UDisks2/block_devices/loop' | head
