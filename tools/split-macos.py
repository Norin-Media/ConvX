"""Package relocated, ad-hoc signed Mac tools with their own library closure."""
from pathlib import Path
import json, os, subprocess

base = Path("portable/engines").resolve()
out = Path("mac-packages").resolve()
out.mkdir(exist_ok=True)
tools = {
    "pdf": ("poppler", ["pdftotext", "pdftoppm", "pdftops", "pdfinfo", "pdftocairo"]),
    "image": ("imagemagick", ["magick"]),
    **{k:(k,[k]) for k in ("ffmpeg", "pandoc", "assimp", "dasel")},
}
versions = {}
def read(*args):
    return subprocess.check_output(args, text=True).strip()

def pack(key, paths):
    subprocess.run(["tar", "-czf", out / (key + ".tar.gz"), *sorted(paths)],
                   cwd=base, env={**os.environ, "COPYFILE_DISABLE":"1"}, check=True)

versions["office"] = read("/usr/libexec/PlistBuddy", "-c", "Print :CFBundleShortVersionString",
                          base / "LibreOffice.app/Contents/Info.plist")
pack("office", ["LibreOffice.app"])
for key, (formula, programs) in tools.items():
    versions[key] = read("brew", "list", "--versions", formula).split()[-1]
    paths = set(programs)
    pending = programs.copy()
    while pending:
        path = pending.pop()
        for line in read("otool", "-L", base / path).splitlines()[1:]:
            lib = line.strip().split(" (compatibility")[0]
            if lib.startswith(("/System/", "/usr/lib/")):
                continue
            relative = "lib/" + Path(lib).name
            if not lib.startswith("@") or not (base / relative).is_file():
                raise RuntimeError(f"Unresolved dependency {path}: {lib}")
            if relative not in paths:
                paths.add(relative)
                pending.append(relative)
    pack(key, paths | {"brew-notices.txt"})
(out / "versions.json").write_text(json.dumps(versions, indent=2))
