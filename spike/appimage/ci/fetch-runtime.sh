#!/bin/sh
# Downloads one released type 2 runtime with its signature and the release's signing key, checks
# the runtime's SHA-256 against the pinned digest and its OpenPGP signature against that key.
# Usage: fetch-runtime.sh <release tag> <arch> <expected sha256> <destination folder>
set -eu

tag=$1
arch=$2
expected=$3
dest=$4
base=https://github.com/AppImage/type2-runtime/releases/download/$tag

mkdir -p "$dest"
for file in "runtime-$arch" "runtime-$arch.sig" signing-pubkey.asc; do
    curl -fsSL --retry 3 -o "$dest/$file" "$base/$file"
done

echo "== sha256 ($tag)"
(cd "$dest" && sha256sum "runtime-$arch" "runtime-$arch.sig" signing-pubkey.asc)
actual=$(sha256sum "$dest/runtime-$arch" | cut -d ' ' -f 1)
if [ "$actual" != "$expected" ]; then
    echo "digest mismatch: expected $expected"
    exit 1
fi
echo "digest matches the pinned $expected"

echo "== signature"
gnupg=$(mktemp -d)
gpg --homedir "$gnupg" --batch --import "$dest/signing-pubkey.asc"
gpg --homedir "$gnupg" --batch --verify "$dest/runtime-$arch.sig" "$dest/runtime-$arch"
rm -rf "$gnupg"

echo "== embedded commit"
strings -a "$dest/runtime-$arch" | grep 'type2-runtime/commit' || echo "none found"
echo "== file"
file "$dest/runtime-$arch"
