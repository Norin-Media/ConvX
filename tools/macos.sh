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
for tool in ffmpeg magick pandoc pdftotext pdftoppm pdftops pdfinfo pdftocairo assimp dasel; do
  cp -L "$(command -v "$tool")" "$e/$tool"
  chmod u+w "$e/$tool"
  args+=(-x "$e/$tool")
done
# Homebrew bottles such as Poppler use @rpath. Do not prompt in CI.
prefix=$(brew --prefix)
args+=(-s "$prefix/opt/poppler/lib" -s "$prefix/lib")
for d in "$prefix"/opt/*/lib; do
  if [[ -d "$d" ]]; then args+=(-s "$d"); fi
done
dylibbundler -of -b "${args[@]}" -d "$e/lib/" -p @executable_path/lib/ <<< quit
for f in "$e"/lib/*.dylib; do codesign --force -s - "$f"; done
for f in "$e"/*; do if [[ -f "$f" ]]; then codesign --force -s - "$f"; fi; done
mkdir -p portable/engines && touch portable/engines/license.txt
npm run build
cargo test --release --manifest-path src-tauri/Cargo.toml -- tests::smoke --ignored --nocapture
if [[ "${1:-}" != packages ]]; then
  cargo test --release --manifest-path src-tauri/Cargo.toml -- install_local --ignored --nocapture
fi
for formula in ffmpeg imagemagick poppler assimp dasel pandoc; do
  for f in "$(brew --prefix "$formula")"/{LICENSE*,COPYING*,NOTICE*}; do
    if [[ -f "$f" ]]; then printf '\n===== %s =====\n' "$formula"; cat "$f"; fi
  done
done > "$e/brew-notices.txt"
node tools/licenses.mjs
if [[ "${1:-}" == packages ]]; then
  python3 tools/split-macos.py
  exit
fi
# Only build a distributable DMG after the signed catalog covers every tool.
node tools/check-catalog.mjs "macos-$(uname -m | sed s/x86_64/x64/)"
npm run tauri build -- --ci --bundles app
bundle=src-tauri/target/release/bundle
app=$bundle/macos/ConvX.app
codesign --force -s - "$app"
mkdir -p "$bundle/dmg"
hdiutil create -volname ConvX -srcfolder "$app" -ov -format UDZO "$bundle/dmg/ConvX-$(uname -m).dmg"
