#!/usr/bin/env bash
# Build the WebAssembly version and assemble a static site in dist/.
#
#   tools/build-web.sh            # debug build (fast, used locally)
#   tools/build-web.sh --release  # optimised build (used by CI / GitHub Pages)
#
# Serve locally with:  python3 -m http.server -d dist 8080
set -euo pipefail
cd "$(dirname "$0")/.."

profile=debug
args=()
if [[ "${1:-}" == "--release" ]]; then
  profile=release
  args+=(--release)
fi

cargo build -j "${CARGO_BUILD_JOBS:-6}" --target wasm32-unknown-unknown "${args[@]}"

rm -rf dist
mkdir -p dist
cp web/index.html web/mq_js_bundle.js web/storage.js web/music.js dist/
cp "target/wasm32-unknown-unknown/$profile/millennium-digger.wasm" dist/
cp -r assets dist/assets
touch dist/.nojekyll
echo "Built dist/ ($profile): $(du -sh dist | cut -f1)"
