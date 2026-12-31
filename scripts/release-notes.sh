#!/usr/bin/env bash
# Write the GitHub Release notes for asd <version> to stdout.
#
#   scripts/release-notes.sh <version> [ref]      # ref: default v<version> if it exists, else HEAD
set -euo pipefail
[ $# -ge 1 ] && [ $# -le 2 ] || { echo "usage: $0 <version> [ref]" >&2; exit 2; }
v=$1
cd "$(dirname "$0")/.."
repo=https://github.com/machineink/asd
if [ $# -eq 2 ]; then ref=$2
elif git rev-parse -q --verify "refs/tags/v$v" > /dev/null; then ref=v$v
else ref=HEAD
fi
prev=$(git describe --tags --abbrev=0 --match 'v*' "$ref^" 2> /dev/null || true)

# A pre-release does not go to the tap, and NuGet installs one only when asked by version.
pin='' npm='' brew="| Homebrew | \`brew install machineink/tap/asd\` |"
case "$v" in *-*) pin=" --version $v" npm=@next brew='' ;; esac
cat <<EOF
## Install

| Channel | Command |
|---|---|
${brew:+$brew
}| .NET 10 SDK | \`dotnet tool install -g MachineInk.Asd$pin\` |
| Pi | \`pi install npm:@machineink/pi-asd$npm\`, with asd on your PATH |
| Archive | Download the one for your platform below |

macOS and Linux, x64 and arm64. The Linux builds are static. On Windows, use WSL.

Check a download with \`sha256sum -c SHA256SUMS --ignore-missing\` (macOS: \`shasum -a 256 -c\`), and where it was built with \`gh attestation verify FILE -R machineink/asd\`. \`asd-$v.cdx.json\` lists every dependency.

## Changes${prev:+ since $prev}

EOF
git log --reverse --no-merges --format="- %s ([%h]($repo/commit/%H))" "${prev:+$prev..}$ref"
