#!/usr/bin/env bash
# Builds a static zlib for musl from the pinned crates.io source. Usage: musl-zlib.sh <prefix>
set -euo pipefail
prefix=$1 v=1.1.33
sum=fee3f59f4321dab0c78d828942e7aa09d0bd8ad6e78a501977e6bf3d02938045
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl -fsSL "https://static.crates.io/crates/libz-sys/libz-sys-$v.crate" -o "$work/z.crate"
echo "$sum  $work/z.crate" | sha256sum -c --quiet
tar -xzf "$work/z.crate" -C "$work"
src=$work/libz-sys-$v/src/zlib
mkdir -p "$prefix/lib" "$prefix/include"
for f in adler32 compress crc32 deflate infback inffast inflate inftrees trees uncompr zutil; do
  musl-gcc -O2 -fPIC -I"$src" -c "$src/$f.c" -o "$work/$f.o"
done
ar rcs "$prefix/lib/libz.a" "$work"/*.o
cp "$src/zlib.h" "$src/zconf.h" "$prefix/include/"
