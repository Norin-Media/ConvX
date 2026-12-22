# ConvX

ConvX är ett lokalt konverteringsverktyg från Norin Media byggt med Vue 3, Rust och Tauri 2. Det använder Shrinks gränssnitt. Inget konto eller någon konverteringsserver behövs.

## Testversioner

Windows och Linux x64 har [små startpaket](https://github.com/Norin-Media/ConvX/releases). Välj filtyper vid första start eller hämta paketen när de behövs. Kugghjulet öppnar pakethanteraren. Hämtningar kan återupptas. Installerade verktyg fungerar offline.

### Starta programmet

Kör installationsprogrammet i Windows. I Linux packar du upp hela arkivet till en ny, tom mapp. Behåll mappen `engines` bredvid programmet. Windows x64 använder WebView2. Linux x64 använder GTK 3, WebKitGTK 4.1 och glibc 2.35 eller senare. Starta med `./ConvX` i Linux.

1. Släpp filer i fönstret eller klicka för att välja dem.
2. Välj ett målformat för varje filändelse. Välj exempelvis ODT för DOCX och PNG för PDF. Varje PDF-sida blir då en bild. TXT extraherar befintlig text utan OCR.
3. Välj vid behov en annan målmapp i sidfoten. Klicka på Konvertera.
4. Visa i mapp markerar första resultatet. Namnkrockar får ett nummer. En misslyckad fil kan köras om. Stopp gäller efter aktuell fil.

Språk och vald målmapp sparas lokalt. Du kan växla mellan svenska, engelska och tyska.

## Omfattning

Se RULES i [Rust-koden](src-tauri/src/main.rs) för kombinationerna. Listan är baserad på filändelser. Enskilda kodekar, dokumentversioner, plattformsbyggen eller innehåll kan begränsa vad som fungerar. Använd betrodda, fristående indata. Konverterarna körs med användarens rättigheter och filer med externa resurser kan tappa exempelvis texturer eller länkar. Tillfälliga kopior kräver ledigt diskutrymme. Programmet har inget inbyggt nätverksförbud för underprocesser.

| Verktyg | Användning |
| --- | --- |
| LibreOffice | Dokument, presentationer, kalkylblad och PDF-export |
| Poppler | PDF till text, bilder eller PostScript |
| Pandoc | Markdown, EPUB och dokument |
| ImageMagick | Bildformat |
| FFmpeg | Video, ljud och undertexter |
| Assimp | 3D-modeller |
| Dasel | JSON, YAML, XML, TOML och CSV |
| VTracer | Rasterbild till SVG |
| Inkscape (valfritt tillägg) | SVG, SVGZ, EMF och WMF till bland annat PDF, EPS och DXF |

Detta är en delmängd av [ConvertX](https://github.com/C4illin/ConvertX). Bland annat saknas full täckning av e-böcker, DjVu, MSG, VCF, TeX, vissa vektorformat och hela FFmpeg- och ImageMagick-utbudet. macOS-flödet har inte verifierats. Arkiven är för intern testning. Kontrollera licenser, källkodspaket, signering och uppdateringar innan distribution.

## Bygg från projektroten

Använd Node 22, Rust stable och Tauri 2:s plattformsberoenden. Kör `npm ci` följt av `npm run build` för gränssnittet. Kör `node --test tools/queue.test.mjs` för kötestet. När motorerna finns i portable/engines körs integrationstestet med `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture`.

### Windows x64

PowerShell 7, MSVC Build Tools och Windows tar med stöd för 7z behövs på byggdatorn. Anpassa vid behov vcvars64.bat i tools/model.cmd. Förbered Shrinks Windows-FFmpeg med notices i systerprojektet och en lokal installation av LibreOffice. Byggskriptet tar parametrarna -Shrink och -Office.

```powershell
npm ci
./tools/windows.ps1
./tools/package-windows.ps1
```

### Linux x64

Kör med Docker från Linux eller WSL. Använd en ny volym för ett rent bygge.

```bash
mkdir -p dist-linux
docker build -t convx-build -f tools/linux.Dockerfile tools
docker run --rm -v "$PWD:/input:ro" -v "$PWD/dist-linux:/out" -v convx-linux:/src -v convx-registry:/root/.cargo/registry convx-build bash /input/tools/linux.sh
```

Kör om sista kommandot med tools/package-linux.sh i en ny container för att testa utan installerade konverteringsverktyg.

### macOS

Kör `bash tools/macos.sh` på en Mac med Homebrew och Xcode Command Line Tools eller använd det manuella macOS-flödet. Verifiera länkar till dynamiska bibliotek och rättigheter efter paketering på en separat Mac.
