#!/usr/bin/env bash
# Publish @mempipe/docxify-editor to npm at the version in package.json.
#
#   packages/editor/publish.sh
#
# The workflow in .github/workflows/publish-editor.yml runs this, and npm
# trusts that workflow without a token. Run it by hand only for a publish the
# workflow cannot make, signed in with `npm login`, from a clean checkout of
# main. Arguments pass through to `npm publish`, so `--dry-run` shows what
# would ship.
set -euo pipefail
cd "$(dirname "$0")"

if [ -n "$(git status --porcelain)" ]; then
  echo "The checkout has uncommitted changes. Publish from a clean checkout of main." >&2
  exit 1
fi

name=$(node -p "require('./package.json').name")
version=$(node -p "require('./package.json').version")
if npm view "$name@$version" version >/dev/null 2>&1; then
  echo "$name@$version is already on npm. Raise the version in package.json first." >&2
  exit 1
fi

# Build, then run every check the package has, so what is published passed them.
# The module's notices are checked against the generator, and its dependencies'
# licenses against the allow list, in the crate that builds it.
moon run editor:test editor:types docx-engine-wasm:test docx-engine-wasm:licenses

# npm, not pnpm: npm makes the exchange with GitHub that trusted publishing needs.
echo "Publishing $name@$version with npm $(npm --version)"
npm publish "$@"
