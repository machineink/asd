#!/usr/bin/env bash
# Build the asd NuGet packages from release archives.
#
#   packaging/nuget/pack.sh <archives-dir> <version> [out-dir]     # default out-dir: ./nupkg
#
# <archives-dir> holds asd-<version>-<target>.tar.gz for all four release targets. Produces:
#   MachineInk.Asd.<version>.nupkg          tool pointer package (RID-specific tool, .NET 10 SDK+)
#   MachineInk.Asd.<rid>.<version>.nupkg    the native executable for <rid>, Runner="executable"
#   MachineInk.Asd.Native.<version>.nupkg   every executable under runtimes/<rid>/native/
#
# Needs the .NET 10 SDK and tar. ASD_COMMIT is the commit recorded in the packages (default: HEAD).
set -euo pipefail
[ $# -ge 2 ] && [ $# -le 3 ] || { echo "usage: $0 <archives-dir> <version> [out-dir]" >&2; exit 2; }
ARCHIVES=$(cd "$1" && pwd)
VERSION=$2
OUT=$(mkdir -p "${3:-nupkg}" && cd "${3:-nupkg}" && pwd)
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
COMMIT=${ASD_COMMIT:-$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || true)}
ID=MachineInk.Asd

# Release target -> .NET runtime identifier.
TARGETS=(
  x86_64-unknown-linux-musl:linux-x64
  aarch64-unknown-linux-musl:linux-arm64
  x86_64-apple-darwin:osx-x64
  aarch64-apple-darwin:osx-arm64
)
# Not `any`, which `dotnet pack` would use: with it, installing on macOS arm64 first downloads an
# x64 apphost package that a native tool does not need (found while packaging akb).
TOOL_TFM=net10.0

WORK=$(mktemp -d "${TMPDIR:-/tmp}/asd-nuget.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
OBJ=(-p:BaseIntermediateOutputPath="$WORK/obj/" -p:MSBuildProjectExtensionsPath="$WORK/obj/")

docs() { # docs <stage-dir> <readme>
  cp "$2" "$1/README.md"
  cp "$ROOT/LICENSE" "$ROOT/NOTICE" "$1/"
}
pack() { # pack <nuspec> <stage-dir> [extra NuspecProperties]
  local props="version=$VERSION;commit=$COMMIT${3:+;$3}"
  dotnet pack "$HERE/Pack.csproj" --nologo -v quiet -o "$OUT" "${OBJ[@]}" \
    -p:NuspecFile="$HERE/$1" -p:NuspecBasePath="$2" -p:NuspecProperties="\"$props\""
}

dotnet restore "$HERE/Pack.csproj" --nologo -v quiet "${OBJ[@]}"
native="$WORK/native"
mkdir -p "$native"
docs "$native" "$HERE/native.README.md"
rid_packages=""
for entry in "${TARGETS[@]}"; do
  target=${entry%%:*} rid=${entry##*:}
  mkdir -p "$WORK/x"
  tar -xzf "$ARCHIVES/asd-$VERSION-$target.tar.gz" -C "$WORK/x"
  bin="$WORK/x/asd-$VERSION-$target/asd"

  stage="$WORK/$rid"
  mkdir -p "$stage/tools/$TOOL_TFM/$rid"
  cp "$bin" "$stage/tools/$TOOL_TFM/$rid/"
  cat > "$stage/tools/$TOOL_TFM/$rid/DotnetToolSettings.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<DotNetCliTool Version="2">
  <Commands>
    <Command Name="asd" EntryPoint="asd" Runner="executable" />
  </Commands>
</DotNetCliTool>
EOF
  docs "$stage" "$HERE/README.md"
  pack asd.rid.nuspec "$stage" "rid=$rid"
  rid_packages+="    <RuntimeIdentifierPackage RuntimeIdentifier=\"$rid\" Id=\"$ID.$rid\" />"$'\n'

  mkdir -p "$native/runtimes/$rid/native"
  cp "$bin" "$native/runtimes/$rid/native/"
done

stage="$WORK/pointer"
mkdir -p "$stage/tools/any/any"
cat > "$stage/tools/any/any/DotnetToolSettings.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<DotNetCliTool Version="2">
  <Commands>
    <Command Name="asd" />
  </Commands>
  <RuntimeIdentifierPackages>
${rid_packages}  </RuntimeIdentifierPackages>
</DotNetCliTool>
EOF
docs "$stage" "$HERE/README.md"
pack asd.nuspec "$stage"
pack native.nuspec "$native"
ls -l "$OUT"/*.nupkg
