"""Split the staged Ubuntu tools into independent tarballs for ConvX."""
from pathlib import Path
import re, subprocess, tarfile, sys

root = Path("portable/engines")
out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
groups = {
    "office": ["office", "lib/libfreebl*", "lib/libsoftokn*", "lib/libnss*",
               "lib/libsqlite3*", "lib/libsmime*", "lib/libssl3*", "lib/libxmlsec*"],
    "pdf": ["pdf*", "bin/pdf*"],
    "image": ["magick", "bin/convert", "lib/ImageMagick*", "share/ImageMagick*"],
    "ffmpeg": ["ffmpeg", "bin/ffmpeg"],
    "pandoc": ["pandoc", "bin/pandoc", "share/pandoc"],
    "assimp": ["assimp", "bin/assimp"],
    "dasel": ["dasel"],
}
# Resolve transitive dependencies against staged binaries, not the build host.
# Include dynamically loaded filters, codecs and NSS modules as explicit roots.
for key, patterns in groups.items():
    paths = set()
    for pattern in patterns:
        for p in root.glob(pattern):
            paths.update(f for f in ([p] if p.is_file() else p.rglob("*")) if f.is_file())
    assert paths, key
    pending = list(paths)
    while pending:
        f = pending.pop()
        with f.open("rb") as src:
            if src.read(4) != b"\x7fELF":
                continue
        info = subprocess.check_output(["readelf", "-d", f], text=True)
        for lib in re.findall(r"\(NEEDED\).*?\[(.*?)\]", info):
            dep = root / "lib" / lib
            if dep.is_file() and dep not in paths:
                paths.add(dep)
                pending.append(dep)
    archive = out / (key + ".tar.gz")
    with tarfile.open(archive, "w:gz", dereference=True, compresslevel=5) as tar:
        tar.add(root / "ubuntu-copyright.txt", arcname="ubuntu-copyright.txt")
        for f in sorted(paths):
            tar.add(f, arcname=str(f.relative_to(root)), recursive=False)
    print(key, len(paths), archive.stat().st_size, flush=True)
