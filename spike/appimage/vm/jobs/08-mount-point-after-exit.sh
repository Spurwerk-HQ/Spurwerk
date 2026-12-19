# job 8
# Whether a mounted start leaves its mount point behind: starts each runtime's AppImage with a
# TMPDIR of its own and lists that folder and the mounts below it at once, after 1 s and after 6 s.
set -u
work=$HOME/spike-appimage
name=Spurwerk-0.0.1-spike-x86_64.AppImage
for variant in dated continuous source; do
    tmp=$(mktemp -d)
    echo "== $variant"
    TMPDIR=$tmp "$work/$variant/$name" --data-root "$tmp/data" > /dev/null 2>&1
    echo "exit=$?"
    for wait in 0 1 5; do
        sleep "$wait"
        echo "-- $(date +%T.%N | cut -c 1-12)"
        (cd "$tmp" && find . -maxdepth 1 -name '.mount_*' -printf '%M %p\n')
        echo "mounts: $(grep -c " $tmp/" /proc/self/mountinfo)"
    done
    rm -rf "$tmp"
done
echo "== processes"
pgrep -af 'spike-x86_64.AppImage' || echo "none"
