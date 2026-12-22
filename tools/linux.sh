#!/bin/bash
set -euo pipefail
cd /src
mkdir -p src-tauri portable/engines
cp -r /input/{package*.json,index.html,tsconfig.json,vite.config.ts,src} .
cp -r /input/src-tauri/{Cargo.*,catalog,src,icons,capabilities,build.rs,app-icon.svg,tauri.conf.json} src-tauri/
npm ci
mkdir -p portable/engines && touch portable/engines/license.txt
npm run build
cargo build --locked --release --manifest-path src-tauri/Cargo.toml &
build=$!
apt-get update -qq
apt-get install -y --no-install-recommends libreoffice-writer libreoffice-impress libreoffice-calc libreoffice-draw ffmpeg poppler-utils pandoc imagemagick fonts-dejavu-core assimp-utils
bash /input/tools/stage-linux.sh || exit 1
bash /input/tools/linux-notices.sh
wait "$build"
bash /input/tools/package-linux.sh
if [[ "${CONVX_PACK_ENGINES:-0}" == 1 ]]; then
  python3 /input/tools/split-linux.py /out
fi
