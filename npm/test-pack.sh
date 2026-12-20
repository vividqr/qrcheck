#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
npm pack --silent --pack-destination "$tmp"
npm install --prefix "$tmp" --ignore-scripts --no-audit --no-fund "$tmp"/qrcheck-*.tgz
cmp ../README.md "$tmp/node_modules/qrcheck/README.md"
cli="$tmp/node_modules/.bin/qrcheck"
test "$("$cli" --version)" = "qrcheck $(node -p "require('./package.json').version")"
"$cli" ../tests/fixtures/static-clean.png
