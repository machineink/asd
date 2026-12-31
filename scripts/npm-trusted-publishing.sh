#!/usr/bin/env bash
# One-time setup of npm trusted publishing (OIDC) for the asd npm package.
#
#   npm login                                   # an owner of the @machineink org, with 2FA
#   scripts/npm-trusted-publishing.sh           # or: --dry-run
#
# For each package it:
#   1. creates the package if it does not exist yet. npm can only attach a trusted publisher to
#      an existing package, so a placeholder 0.0.0 (package.json + README, deprecated) is
#      published once from this machine;
#   2. trusts .github/workflows/release.yml in machineink/asd, environment `npm`, to publish
#      (`npm trust github … --allow-publish`), unless that trust already exists.
#
# npm expires a trusted publisher that has not published within 2 days, so run this shortly
# before pushing the release tag (packaging/README.md). Needs npm 11.15.0 or later.
set -euo pipefail

REPO=machineink/asd
WORKFLOW=release.yml
ENVIRONMENT=npm
PACKAGES=("@machineink/pi-asd")
DRY=${1:-}

npm_() { if [ "$DRY" = --dry-run ]; then echo "+ npm $*"; else npm "$@"; fi; }

v=$(npm --version)
if [ "$(printf '%s\n11.15.0\n' "$v" | sort -V | head -1)" != 11.15.0 ]; then
  echo "npm $v is too old for \`npm trust\`; run: npm install -g npm@^11.15.0" >&2
  exit 1
fi
who=$(npm whoami 2>/dev/null) || { echo "not logged in to npm: run \`npm login\` first" >&2; exit 1; }
echo "npm $v, logged in as $who"

for pkg in "${PACKAGES[@]}"; do
  echo "== $pkg"
  if npm view "$pkg" name > /dev/null 2>&1; then
    echo "exists on npm"
  else
    echo "not on npm yet: publishing a placeholder 0.0.0 so a trusted publisher can be attached"
    tmp=$(mktemp -d)
    cat > "$tmp/package.json" <<EOF
{
  "name": "$pkg",
  "version": "0.0.0",
  "description": "Placeholder. Real releases are published from https://github.com/$REPO by trusted publishing.",
  "license": "Apache-2.0",
  "repository": { "type": "git", "url": "git+https://github.com/$REPO.git" }
}
EOF
    printf '# %s\n\nPlaceholder. Releases are published from https://github.com/%s.\n' "$pkg" "$REPO" > "$tmp/README.md"
    (cd "$tmp" && npm_ publish --access public --tag placeholder)
    npm_ deprecate "$pkg@0.0.0" "placeholder; install a released version"
    rm -rf "$tmp"
  fi
  if [ "$DRY" != --dry-run ] && npm trust list "$pkg" --json 2>/dev/null | grep -q "\"$WORKFLOW\""; then
    echo "already trusts $REPO $WORKFLOW"
  else
    npm_ trust github "$pkg" --repo "$REPO" --file "$WORKFLOW" --env "$ENVIRONMENT" --allow-publish --yes
  fi
  [ "$DRY" = --dry-run ] || npm trust list "$pkg"
done

cat <<EOF

Done. Push the release tag within 2 days so each trusted publisher completes its first publish.
Then, for each package on npmjs.com: Settings -> Publishing access ->
"Require two-factor authentication and disallow tokens".
EOF
