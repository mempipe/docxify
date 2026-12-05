#!/usr/bin/env bash
# Publish @mempipe/docxify-editor to npm at the version in package.json.
#
#   NPM_TOKEN=<token> packages/editor/publish.sh
#
# The token must be allowed to publish to the @mempipe scope. Run it from a
# clean checkout of main: pnpm refuses to publish from anything else.
set -euo pipefail
cd "$(dirname "$0")"

: "${NPM_TOKEN:?set NPM_TOKEN to an npm token that may publish to the @mempipe scope}"

name=$(node -p "require('./package.json').name")
version=$(node -p "require('./package.json').version")
if npm view "$name@$version" version >/dev/null 2>&1; then
  echo "$name@$version is already on npm. Raise the version in package.json first." >&2
  exit 1
fi

# Build, then run every check the package has, so what is published passed them.
moon run editor:test editor:types

# The token reaches pnpm through a config file that lasts as long as this run.
config=$(mktemp)
trap 'rm -f "$config"' EXIT
echo "//registry.npmjs.org/:_authToken=\${NPM_TOKEN}" > "$config"
NPM_CONFIG_USERCONFIG="$config" pnpm publish --access public

echo "Published $name@$version."
