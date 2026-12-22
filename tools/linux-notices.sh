#!/bin/bash
set -euo pipefail
cd /src
# Include Ubuntu copyright files for the engine packages and bundled libraries.
out=portable/engines/ubuntu-copyright.txt
{
 printf '%s\n' libreoffice-{core,common,writer,impress,calc,draw} imagemagick-6-common imagemagick-6.q16 poppler-utils ffmpeg assimp-utils libnss3
 find portable/engines/lib -type f -name '*.so*' -printf '*/%f\n' | sort -u | xargs -r dpkg-query -S 2>/dev/null | cut -d: -f1 || true
} | sort -u | while read -r pkg; do
 if [[ -f /usr/share/doc/$pkg/copyright ]]; then
   printf '\n===== Ubuntu · %s =====\n' "$pkg"
   cat "/usr/share/doc/$pkg/copyright"
 fi
done > "$out"
for f in /usr/share/common-licenses/{GPL-2,GPL-3,LGPL-2,LGPL-2.1,LGPL-3,Apache-2.0,BSD,Artistic}; do
 if [[ -f "$f" ]]; then printf '\n===== %s =====\n' "$f" >> "$out"; cat "$f" >> "$out"; fi
done