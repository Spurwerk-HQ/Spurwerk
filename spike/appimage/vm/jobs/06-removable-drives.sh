# job 6
# The portable AppImage on removable drives: an image each for FAT32, exFAT and NTFS, attached
# and mounted through udisks as the session user, so udisks applies the options it gives a USB
# stick; the AppImage and the marker are copied there and started.
set -u
base=http://10.0.2.2:8765
name=Spurwerk-0.0.1-spike-x86_64.AppImage
work=$HOME/spike-drives
rm -rf "$work"
mkdir -p "$work"
curl -sf -o "$work/$name" "$base/appimages/continuous/$name"
chmod 0755 "$work/$name"

for fs in vfat exfat ntfs; do
    echo "===== $fs"
    image=$work/$fs.img
    truncate -s 256M "$image"
    case $fs in
        vfat) /usr/sbin/mkfs.vfat -F 32 -n SPIKEFAT "$image" > /dev/null ;;
        exfat) /usr/sbin/mkfs.exfat -L SPIKEEXFAT "$image" > /dev/null ;;
        ntfs) /usr/sbin/mkfs.ntfs -F -Q -L SPIKENTFS "$image" > /dev/null ;;
    esac || { echo "mkfs for $fs failed or is missing"; continue; }
    setup=$(udisksctl loop-setup --no-user-interaction -f "$image" 2>&1)
    echo "$setup"
    device=$(printf '%s' "$setup" | sed -n 's#.* as \(/dev/loop[0-9]*\)\.#\1#p')
    [ -n "$device" ] || continue
    sleep 3
    target=$(findmnt -no TARGET "$device")
    if [ -z "$target" ]; then
        udisksctl mount --no-user-interaction -b "$device"
        target=$(findmnt -no TARGET "$device")
    else
        echo "mounted automatically"
    fi
    findmnt -no SOURCE,TARGET,FSTYPE,OPTIONS "$device"
    if [ -n "$target" ]; then
        cp "$work/$name" "$target/$name"
        : > "$target/spurwerk.portable"
        ls -l "$target"
        echo "--- start"
        "$target/$name"
        echo "exit=$?"
        echo "--- chmod +x"
        chmod +x "$target/$name"
        echo "exit=$?"
        ls -l "$target/$name"
        echo "--- start after chmod"
        "$target/$name"
        echo "exit=$?"
        echo "--- extract-and-run"
        "$target/$name" --appimage-extract-and-run
        echo "exit=$?"
        echo "--- files"
        (cd "$target" && find . -printf '%M %p\n' | sort -k 2)
        udisksctl unmount --no-user-interaction -b "$device"
    fi
    udisksctl loop-delete --no-user-interaction -b "$device"
done
