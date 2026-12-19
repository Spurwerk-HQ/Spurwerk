# job 2
# The runner's host cases on the desktop: every x86-64 AppImage from the host, with Debian's
# FUSE, through host-checks.sh; the plain program is the AppImage's own AppRun.
set -u
base=http://10.0.2.2:8765
work=$HOME/spike-appimage
rm -rf "$work"
mkdir -p "$work"
cd "$work" || exit 1
curl -sf -o host-checks.sh "$base/host-checks.sh"
for variant in dated continuous source; do
    mkdir -p "$variant"
    curl -sf -o "$variant/Spurwerk-0.0.1-spike-x86_64.AppImage" \
        "$base/appimages/$variant/Spurwerk-0.0.1-spike-x86_64.AppImage" || continue
    chmod 0755 "$variant/Spurwerk-0.0.1-spike-x86_64.AppImage"
    sha256sum "$variant/Spurwerk-0.0.1-spike-x86_64.AppImage"
    (cd "$variant" && ./Spurwerk-0.0.1-spike-x86_64.AppImage --appimage-extract AppRun > /dev/null)
    sh host-checks.sh "$variant/Spurwerk-0.0.1-spike-x86_64.AppImage" \
        "$variant/squashfs-root/AppRun" "results/$variant"
    for file in "results/$variant"/*.txt; do
        curl -sf -T "$file" "$base/put/terminal-$variant/$(basename "$file")" || echo "upload failed"
    done
done
ls -R results | head -n 60
