# ConvX third-party components

Internal test builds. The application license does not cover the external tools. Redistribution review, including complete license texts, matching source archives and build recipes for each platform, is pending.

- [LibreOffice](https://www.libreoffice.org/download/license/) including its bundled components. Windows includes the installed license and notices.
- [FFmpeg](https://ffmpeg.org/) from Shrink on Windows. See engines/notices for this build and its source links.
- [ImageMagick](https://imagemagick.org/), [Poppler Windows](https://github.com/oschwartz10612/poppler-windows), [Pandoc](https://github.com/jgm/pandoc), [Assimp](https://github.com/assimp/assimp), [Dasel](https://github.com/TomWright/dasel), [VTracer](https://github.com/visioncortex/vtracer). See tools/windows.ps1 for pinned Windows downloads.
- Linux tools and shared libraries originate from Ubuntu 22.04 packages and the downloads listed in tools/stage-linux.sh. macOS preparation uses Homebrew.
- Vue, Tauri and transitive dependencies are recorded in package-lock.json and src-tauri/Cargo.lock.

[Inkscape 1.4.4](https://inkscape.org/release/inkscape-1.4.4/) is an optional download from the project. See [license notices](licenses/Inkscape.txt) and [source](https://gitlab.com/inkscape/inkscape).
