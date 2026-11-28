#!/usr/bin/env bash
# Cria o tarball de código-fonte usado pelo PKGBUILD.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
name="m808-control"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
out="$root/packaging/arch/$name-$version.tar.gz"

tmp="$(mktemp -d)"
mkdir -p "$tmp/$name-$version"
tar -C "$root" \
    --exclude='./target' \
    --exclude='./tools/*/target' \
    --exclude='./.git' \
    --exclude='./packaging/arch/*.tar.gz' \
    --exclude='./.cargo' \
    -cf - . | tar -C "$tmp/$name-$version" -xf -
tar -C "$tmp" -czf "$out" "$name-$version"
rm -rf "$tmp"
echo "Tarball criado: $out"
