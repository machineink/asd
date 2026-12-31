#!/usr/bin/env bash
# Render the Homebrew formula (packaging/homebrew/asd.rb.template) with real SHA-256 sums.
#
#   packaging/homebrew/render.sh [--url-base URL] <version> <SHA256SUMS | archives-dir> [out]
#
# The second argument is a SHA256SUMS file (sha256sum format) or a directory holding the release
# archives asd-<version>-<target>.tar.gz, which are hashed. The formula is written to [out]
# (default: stdout).
#
#   --url-base URL  where the archives are downloaded from. Default:
#                   https://github.com/machineink/asd/releases/download/v<version>
#                   For local tests: --url-base file:///path/to/archives
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
URL_BASE='https://github.com/machineink/asd/releases/download/v@VERSION@'
if [ "${1:-}" = --url-base ]; then URL_BASE=${2:?--url-base needs a URL}; shift 2; fi
[ $# -ge 2 ] && [ $# -le 3 ] || {
  echo "usage: $0 [--url-base URL] <version> <SHA256SUMS | archives-dir> [out]" >&2; exit 2;
}
VERSION=$1 SUMS=$2 OUT=${3:-}
TARGETS=(aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-musl x86_64-unknown-linux-musl)

sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1; }

formula=$(grep -v '^#:' "$HERE/asd.rb.template")
formula=${formula//@URL_BASE@/${URL_BASE%/}}
formula=${formula//@VERSION@/$VERSION}
for target in "${TARGETS[@]}"; do
  archive="asd-$VERSION-$target.tar.gz"
  if [ -d "$SUMS" ]; then
    [ -f "$SUMS/$archive" ] || { echo "missing $SUMS/$archive" >&2; exit 1; }
    sum=$(sha256 "$SUMS/$archive")
  else
    sum=$(awk -v f="$archive" '{ name = $2; sub(/^\*/, "", name) } name == f { print $1 }' "$SUMS")
  fi
  [[ "$sum" =~ ^[0-9a-f]{64}$ ]] || { echo "no SHA-256 for $archive in $SUMS" >&2; exit 1; }
  formula=${formula//@SHA256_$target@/$sum}
done
if grep -q '@[A-Z0-9_]*[a-z0-9_-]*@' <<<"$formula"; then
  echo "unrendered placeholder in the formula" >&2; exit 1
fi
if [ -n "$OUT" ]; then printf '%s\n' "$formula" >"$OUT"; else printf '%s\n' "$formula"; fi
