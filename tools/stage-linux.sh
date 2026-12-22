#!/bin/bash
set -euo pipefail
e=$PWD/portable/engines
mkdir -p "$e"/{bin,lib,share,office}
for sample in oo-ad-ldap oo-ldap; do
  if [[ -L /usr/lib/libreoffice/share/registry/$sample.xcd.sample && ! -e /usr/lib/libreoffice/share/registry/$sample.xcd.sample ]]; then
    unlink "/usr/lib/libreoffice/share/registry/$sample.xcd.sample"
  fi
done
cp -aL /usr/lib/libreoffice/. "$e/office/"
curl -fsSL https://github.com/TomWright/dasel/releases/download/v3.12.1/dasel_linux_amd64 -o "$e/dasel"
echo "faa0c23edcd91c400a9ce401a0b2ab0840a969b0c287fef6a79db498e0724001  $e/dasel" | sha256sum -c -
chmod +x "$e/dasel"
mv "$e/office/program/soffice" "$e/office/program/start"
cp -r /usr/lib/x86_64-linux-gnu/ImageMagick* "$e/lib/"
cp -r /etc/ImageMagick* "$e/share/"
for data in pandoc poppler; do if [[ -d /usr/share/$data ]]; then cp -r /usr/share/$data "$e/share/"; fi; done
for n in assimp ffmpeg pandoc pdftotext pdftoppm pdftops pdfinfo pdftocairo convert; do
 cp -L "/usr/bin/$n" "$e/bin/$n"
done
curl -fsSL https://github.com/jgm/pandoc/releases/download/3.15/pandoc-3.15-linux-amd64.tar.gz -o /tmp/pandoc.tar.gz
echo 'b1b952cf00581713d9141f571b1855bc40fc766061ea97e51bba6f48efa0ddac  /tmp/pandoc.tar.gz' | sha256sum -c -
tar -xzf /tmp/pandoc.tar.gz --strip-components=1 -C "$e" pandoc-3.15/bin/pandoc
find "$e/bin" "$e/lib" "$e/office/program" -type f \( -name '*.so*' -o -executable \) -print0 | xargs -0 -n 50 ldd 2>/dev/null | awk '/=> \/(usr\/)?lib/{print $3}' | sort -u > /tmp/libs || true
while read -r lib; do
 case "$(basename "$lib")" in libc.so.*|libpthread.so.*|libdl.so.*|libm.so.*|librt.so.*) continue;; esac
 cp -L "$lib" "$e/lib/"
done </tmp/libs
