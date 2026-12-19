#!/bin/sh
# Builds the type 2 runtime from a pinned commit with the project's Docker build, as its own CI
# does, and compares the result byte for byte with a released runtime.
# Usage: build-runtime-from-source.sh <arch> <commit> <released runtime> <destination folder>
set -eu

arch=$1
commit=$2
released=$(readlink -f "$3")
dest=$4

src=$(mktemp -d)
git clone --quiet https://github.com/AppImage/type2-runtime.git "$src"
git -C "$src" checkout --quiet "$commit"
echo "== commit"
git -C "$src" log -1 --format='%H %cI %s'

# type2-runtime's CI writes the commit URL into this file before it builds (build.yaml).
printf 'https://github.com/AppImage/type2-runtime/commit/' > "$src/src/runtime/version"
git -C "$src" rev-parse --short HEAD | xargs >> "$src/src/runtime/version"
echo "== version file"
cat "$src/src/runtime/version"

echo "== build"
mkdir -p "$src/out"
(cd "$src/out" && ARCH="$arch" bash ../scripts/docker/build-with-docker.sh)

echo "== build image"
docker image inspect --format '{{.Id}} {{.Created}}' type2-runtime-build
docker image inspect --format '{{index .RepoDigests 0}}' alpine:3.21 2>&1 || true
docker run --rm type2-runtime-build cat /etc/alpine-release
docker run --rm type2-runtime-build apk info -v 2>/dev/null | sort

mkdir -p "$dest"
cp "$src/out/runtime-$arch" "$src/out/runtime-$arch.debug" "$dest/"
echo "== sha256"
(cd "$dest" && sha256sum "runtime-$arch" "runtime-$arch.debug")
sha256sum "$released"
echo "== comparison with the released runtime"
if cmp -s "$dest/runtime-$arch" "$released"; then
    echo "identical"
else
    echo "different: $(cmp -l "$dest/runtime-$arch" "$released" 2>/dev/null | wc -l) bytes differ"
    ls -l "$dest/runtime-$arch" "$released"
fi
echo "== embedded commit"
strings -a "$dest/runtime-$arch" | grep 'type2-runtime/commit' || echo "none found"
rm -rf "$src"
