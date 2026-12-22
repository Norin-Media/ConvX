<picture>
  <img src="src-tauri/app-icon.svg" alt="" width="64">
</picture>

# ConvX

**Drop a mixed batch of files. Choose one output format per file type. Convert locally.**

ConvX is a desktop file converter from [Norin Media](https://norin.media/en/). Drop a folder’s worth of Word documents and PDFs into the same window, choose ODT for the documents and PNG for the PDFs, and start the queue. Each PDF page becomes a separate image.

[Swedish guide](README.sv.md) · [Conversion tools](#conversion-tools) · [Build from source](#build-from-source) · [Licenses](#credits-and-licenses)

## Using ConvX

1. Drop files into the window or click to browse.
2. Choose a destination format for each group. For example, choose **LibreOffice Writer (.odt)** for DOCX or **LibreOffice Calc (.ods)** for XLSX.
3. Save beside the originals or choose a folder in the footer.
4. Start the conversion. Open the output folder from a completed row, or retry files that failed.

ConvX keeps your originals and numbers duplicate output names. The interface is available in English, Swedish and German. No account or conversion server is required.

## Project status

[Windows and Linux x64 test releases](https://github.com/Norin-Media/ConvX/releases) start with a small download. On Linux extract into a fresh directory, keep the engines folder beside the executable and run `./ConvX`. On Windows run the installer. Select file types on first launch or install the required packages when converting. Open the gear to manage downloads. See [package management](docs/packages.md) and [engine sources](https://github.com/Norin-Media/ConvX-Engines).

Windows and Linux have passed local conversion tests. Both offer the same nine optional packages. Codec support depends on the individual builds. macOS is experimental. [Local API and MCP](docs/automation.md) are under consideration.

Use trusted, self-contained files. The converters run with your user permissions. Linked textures, fonts or other external resources may be unavailable. PDF text extraction requires an existing text layer. Format availability depends on the included tools and codecs.

## Conversion tools

| Files | Engine |
| --- | --- |
| Documents, presentations and spreadsheets | [LibreOffice](https://www.libreoffice.org/) |
| PDF pages, text, SVG, EPS and PostScript | [Poppler](https://poppler.freedesktop.org/) |
| Markdown, EPUB and other document formats | [Pandoc](https://pandoc.org/) |
| Images | [ImageMagick](https://imagemagick.org/) |
| Video, audio and subtitles | [FFmpeg](https://ffmpeg.org/) |
| 3D models | [Assimp](https://github.com/assimp/assimp) |
| JSON, YAML, TOML, XML and CSV | [Dasel](https://github.com/TomWright/dasel) |
| Raster images to SVG | [VTracer](https://github.com/visioncortex/vtracer) |
| SVG, SVGZ, EMF and WMF to PDF, EPS, DXF and more | [Inkscape](https://inkscape.org/) (optional download) |

See the [conversion rules](src-tauri/src/main.rs) for individual formats. See the [ConvertX coverage comparison](docs/coverage.md) for gaps and optional package ideas.

## Build from source

Use Node.js 22, stable Rust and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. The build scripts stage native tools under `portable/engines`. Keep that directory with the executable when moving a portable build.

**Windows x64** requires PowerShell 7, MSVC Build Tools, Windows tar with 7z support, a local LibreOffice installation and the Windows FFmpeg binary and notices from a prepared [Shrink](https://github.com/Norin-Media/Shrink) checkout. Set the paths with `-Office` and `-Shrink`. Adjust the Visual Studio path in [model.cmd](tools/model.cmd) if needed.

```powershell
npm ci
./tools/windows.ps1
./tools/package-windows.ps1
```

**Linux x64** uses Docker. Run from Linux or WSL. The desktop needs GTK 3, WebKitGTK 4.1 and glibc 2.35 or newer.

```bash
mkdir -p dist-linux
docker build -t convx-build -f tools/linux.Dockerfile tools
docker run --rm -v "$PWD:/input:ro" -v "$PWD/dist-linux:/out" -v convx-linux:/src -v convx-registry:/root/.cargo/registry convx-build bash /input/tools/linux.sh
```

**macOS** has an experimental [build script](tools/macos.sh) for a Mac with Homebrew and Xcode Command Line Tools.

Run the queue test with `node --test tools/queue.test.mjs`. After staging the converters, run `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture`.

## Credits and licenses

ConvX is based on [Emrik Östling’s](https://github.com/C4illin) work on [ConvertX](https://github.com/C4illin/ConvertX). Thank you, Emrik, for bringing so many conversion tools together in one open source project.

ConvX uses its own Vue and Tauri desktop implementation, with an interface adapted from [Shrink](https://github.com/Norin-Media/Shrink). The original ConvX code is available under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). Each third-party project retains its own license.

Open **About → Licenses** to read the local `license.txt`. The [license generator](tools/licenses.mjs) combines [project credits](licenses/index.txt), license texts and dependency notices for the current build. Windows also includes a separate FFmpeg appendix. See [third-party notices](THIRD-PARTY-NOTICES.md) for distribution notes.
