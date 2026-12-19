#!/bin/sh
# Container cases of the AppImage spike, run as the unprivileged account: every AppImage under
# /work/appimages is copied with the portable marker into its own folder and started plainly and
# through both extract-and-run switches; each case goes to /out/<variant>-<case>.txt.
set -u

mkdir -p "$HOME"
{
    id
    ls -l /dev/fuse 2>&1
    ldd --version 2>&1 | head -n 1
} > /out/00-user.txt

# Runs one case: run <case> <folder> [VARIABLE=value ...] <command> [arguments ...]
run() {
    case_name=$1
    case_dir=$2
    shift 2
    {
        echo "\$ $*"
        (cd / && env TMPDIR="$case_dir/tmp" "$@")
        echo "exit=$?"
        echo "--- files after exit"
        (cd "$case_dir" && find . -mindepth 1 -printf '%M %p\n' | sort -k 2)
    } > "/out/$case_name.txt" 2>&1
}

for appimage in /work/appimages/*/*.AppImage; do
    variant=$(basename "$(dirname "$appimage")")
    name=$(basename "$appimage")
    dir=/work/cases/$variant
    mkdir -p "$dir/app" "$dir/tmp"
    cp "$appimage" "$dir/app/$name"
    : > "$dir/app/spurwerk.portable"
    run "$variant-1-start" "$dir" "$dir/app/$name"
    run "$variant-2-extracted-flag" "$dir" "$dir/app/$name" --appimage-extract-and-run
    run "$variant-3-extracted-variable" "$dir" APPIMAGE_EXTRACT_AND_RUN=1 "$dir/app/$name"
done
