#!/bin/sh
# Runs in-container.sh in each image of the minimum platforms, once without FUSE and once with
# the image's FUSE 3 utilities and /dev/fuse, as an account with the runner's user ID.
# Usage: container-checks.sh <AppImages folder> <output folder>
set -u

ci=$(readlink -f "$(dirname "$0")")
appimages=$(readlink -f "$1")
mkdir -p "$2"
results=$(readlink -f "$2")
uid=$(id -u)
gid=$(id -g)

for image in debian:13 ubuntu:26.04 rockylinux/rockylinux:10; do
    label=$(printf '%s' "$image" | tr '/:' '--')
    for mode in nofuse fuse; do
        out=$results/$label-$mode
        mkdir -p "$out"
        prepared=spwk-spike-$label-$mode
        if ! docker run --name "$prepared" -v "$ci:/ci:ro" "$image" \
            sh /ci/container-prep.sh "$mode" "$uid" "$gid" > "$out/00-prepare.txt" 2>&1; then
            echo "container-prep.sh failed" >> "$out/00-prepare.txt"
            docker rm "$prepared" > /dev/null 2>&1
            continue
        fi
        docker commit "$prepared" "$prepared" > /dev/null
        docker rm "$prepared" > /dev/null
        if [ "$mode" = fuse ]; then
            fuse_options="--device /dev/fuse --cap-add SYS_ADMIN --security-opt apparmor=unconfined"
        else
            fuse_options=""
        fi
        work=$(mktemp -d)
        cp -R "$appimages" "$work/appimages"
        # shellcheck disable=SC2086
        docker run --rm -u "$uid:$gid" -e HOME=/work/home $fuse_options \
            -v "$ci:/ci:ro" -v "$work:/work" -v "$out:/out" "$prepared" \
            sh /ci/in-container.sh > "$out/00-run.txt" 2>&1
        echo "in-container.sh exit=$?" >> "$out/00-run.txt"
        rm -rf "$work"
    done
done
