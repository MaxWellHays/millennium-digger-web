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
cp web/index.html web/mq_js_bundle.js web/storage.js web/music.js web/input.js web/pwa.js web/manifest.webmanifest web/favicon.ico dist/
cp -r web/icons dist/icons
cp "target/wasm32-unknown-unknown/$profile/millennium-digger.wasm" dist/
cp -r assets dist/assets
touch dist/.nojekyll

# Service worker with the list of files to cache and a per-build version.
version=$(cd dist && find . -type f ! -name sw.js -print0 | sort -z | xargs -0 cat | sha1sum | cut -c1-12)
files=$(cd dist && find . -type f ! -name sw.js ! -name .nojekyll ! -path './assets/extra/*' | sort | sed 's|^\./||' | python3 -I -c 'import json,sys; print(json.dumps(["./"] + [l.strip() for l in sys.stdin if l.strip()]))')
python3 -I - "$version" "$files" <<'PY'
import sys
v, files = sys.argv[1], sys.argv[2]
s = open("web/sw.js").read().replace("__VERSION__", v).replace("__FILES__", files)
open("dist/sw.js", "w").write(s)
PY
echo "Built dist/ ($profile): $(du -sh dist | cut -f1)"
