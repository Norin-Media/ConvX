# Conversion coverage in ConvX 0.3.0

Comparison against the [ConvertX converter registry](https://github.com/C4illin/ConvertX/blob/4f7432726d4641238b912671e13a9d939281d4d0/src/converters/main.ts). The registry includes ONLYOFFICE in addition to the converters listed in the README. Counts describe modules, not individual file conversions.

## Current engines

Windows has eight counterparts. LibreOffice, ImageMagick, FFmpeg, Pandoc, Poppler, Dasel, Assimp and VTracer. Linux uses seven without VTracer. Individual file pairs differ. See [the actual rules](../src-tauri/src/main.rs). PDF pages can be exported to SVG and EPS through Poppler. A vector container does not turn a scanned page into paths. VTracer traces raster images into SVG.

## Candidate additions

| ConvertX module | What it would add or overlap | Packaging recommendation |
| --- | --- | --- |
| Inkscape | Vector editing formats including SVG, SVGZ, WMF and EMF, with possible DXF export | First optional vector package. Test each import and export separately, including external dependencies. |
| Potrace | Monochrome tracing to paths for logos, drawings and cutting workflows | Optional companion to VTracer. |
| resvg | SVG rendering to PNG, already offered through ImageMagick | Consider as a fallback after comparing rendering quality. |
| dvisvgm | DVI and XDV to SVG, plus PDF and EPS workflows | Specialist typesetting package. |
| Calibre | E-book formats beyond Pandoc, including MOBI, AZW3 and comic archives | Separate e-book package. |
| MarkItDown | Markdown extraction from PDF, Excel and PowerPoint, with overlap for Word and HTML | Optional document extraction package. |
| msgconvert | Outlook MSG to EML | Optional mail package. |
| VCF | vCard contacts to CSV | Small built-in converter if implemented. |
| DjVuLibre | DJVU and DJV to PDF or TIFF | Optional archive package. |
| XeLaTeX | TeX typesetting to PDF | Separate specialist package with explicit file-access controls. |
| ONLYOFFICE | Alternative Office conversion engine | Compare difficult Office files before adding a second office suite. |
| OxiDocs | Office to PDF and PNG | Evaluate Office preview quality against the existing tools. |
| libjxl | Dedicated JPEG XL tools | Existing Windows image engine includes JPEG XL. |
| libheif | Dedicated HEIF decoding | Existing Windows image engine reads HEIC and HEIF. |
| libvips | Additional image pipelines | Benchmark large images before adding another package. |
| GraphicsMagick | Alternative image conversion engine | Compare formats and actual failure cases with ImageMagick. |

These are candidates, not installed converters. Keep the interface organized by task. Prompt once for a missing capability and display the additional download size before fetching anything.
