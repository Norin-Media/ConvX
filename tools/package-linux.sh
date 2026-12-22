#!/bin/bash
set -euo pipefail
cd /src
e=$PWD/portable/engines
cp -r /input/src-tauri/{src,catalog,Cargo.*} src-tauri/
cp -r /input/src /input/package*.json /input/index.html .
cp /input/src-tauri/tauri.conf.json src-tauri/
node /input/tools/check-catalog.mjs linux-x64
npm run build
sed -i 's|file:///usr/lib/libreoffice|${ORIGIN}/..|g; s|file:///etc/libreoffice/registry|${ORIGIN}/../share/registry|g' "$e/office/program/fundamentalrc"
if [[ ! -e "$e/lib/libsoftokn3.so" ]]; then
 if ! compgen -G "libnss3*.deb" >/dev/null; then apt-get update -qq
 apt-get download libnss3; fi
 dpkg-deb -x libnss3*.deb /tmp/nss
 cp /tmp/nss/usr/lib/x86_64-linux-gnu/nss/* "$e/lib/"
fi
cat > "$e/launcher" <<'LAUNCH'
#!/bin/bash
set -eu
here=$(dirname "$(readlink -f "$0")")
tool=$(basename "$0")
if [[ $tool == soffice ]]; then here=$(realpath "$here/../.."); fi
export LD_LIBRARY_PATH="$here/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
case "$tool" in
 soffice) exec "$here/office/program/start" "$@";;
 magick)
 export MAGICK_CONFIGURE_PATH="$here/share/ImageMagick-6"
 for p in "$here"/lib/ImageMagick*/modules-*/coders; do export MAGICK_CODER_MODULE_PATH="$p"; done
 exec "$here/bin/convert" "$@";;
 pandoc) exec "$here/bin/pandoc" --data-dir="$here/share/pandoc" "$@";;
 *) exec "$here/bin/$tool" "$@";;
esac
LAUNCH
chmod +x "$e/launcher"
for tool in assimp ffmpeg pandoc pdftotext pdftoppm pdftops pdfinfo pdftocairo magick office/program/soffice; do cp "$e/launcher" "$e/$tool"; done
cargo test --release --manifest-path src-tauri/Cargo.toml -- tests::smoke --ignored --nocapture
cp -r /input/licenses /input/LICENSE* .
node /input/tools/licenses.mjs
npm run tauri build -- --no-bundle --ci
cp src-tauri/target/release/convx portable/ConvX
version=$(node -p "require('./package.json').version")
tar -czf "/out/ConvX_${version}_linux-x64.tar.gz" -C portable ConvX engines/license.txt
