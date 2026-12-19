# job 9
# How often the mount point is still there right after a mounted start exits: 20 starts per
# runtime, output to a file as in host-checks.sh, each listed at once and again after 1 s.
set -u
work=$HOME/spike-appimage
name=Spurwerk-0.0.1-spike-x86_64.AppImage
for variant in dated continuous source; do
    at_once=0
    after_1s=0
    for run in $(seq 1 20); do
        tmp=$(mktemp -d)
        TMPDIR=$tmp "$work/$variant/$name" --data-root "$tmp/data" > "$tmp/out.txt" 2>&1
        [ -n "$(find "$tmp" -maxdepth 1 -name '.mount_*')" ] && at_once=$((at_once + 1))
        sleep 1
        [ -n "$(find "$tmp" -maxdepth 1 -name '.mount_*')" ] && after_1s=$((after_1s + 1))
        rm -rf "$tmp"
    done
    echo "$variant: mount point present at once $at_once of 20, after 1 s $after_1s of 20"
done
