#!/bin/bash
# Build on a Mac with Node 22, Rust, Homebrew and Xcode command line tools.
set -euo pipefail
cd "$(dirname "$0")/.."
brew install dylibbundler imagemagick ffmpeg pandoc poppler assimp dasel
if [[ ! -d /Applications/LibreOffice.app ]]; then brew install --cask libreoffice; fi
npm ci
e=$PWD/portable/engines
mkdir -p "$e/lib"
ditto /Applications/LibreOffice.app "$e/LibreOffice.app"
args=()
for tool in ffmpeg magick pandoc pdftotext pdftoppm pdftops assimp dasel; do
  cp -L "$(command -v "$tool")" "$e/$tool"
  chmod u+w "$e/$tool"
  args+=(-x "$e/$tool")
done
dylibbundler -of -b "${args[@]}" -d "$e/lib/" -p @executable_path/lib/
for f in "$e"/lib/*.dylib; do codesign --force -s - "$f"; done
for f in "$e"/*; do if [[ -f "$f" ]]; then codesign --force -s - "$f"; fi; done
mkdir -p portable/engines && touch portable/engines/license.txt
npm run build
cargo test --manifest-path src-tauri/Cargo.toml -- tests::smoke --ignored --nocapture
for formula in ffmpeg imagemagick poppler assimp dasel pandoc; do
  for f in "$(brew --prefix "$formula")"/{LICENSE*,COPYING*,NOTICE*}; do
    if [[ -f "$f" ]]; then printf '\n===== %s =====\n' "$formula"; cat "$f"; fi
  done
done > "$e/brew-notices.txt"
node tools/licenses.mjs
npm run tauri build -- --ci --bundles app,dmg
