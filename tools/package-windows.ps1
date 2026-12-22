param([switch]$Offline)
$ErrorActionPreference="Stop"
node tools/check-catalog.mjs windows-x64
if($LASTEXITCODE){throw "Incomplete package catalog"}
node tools/licenses.mjs
if($LASTEXITCODE){throw "License generation failed"}
npm run tauri build -- --bundles nsis --ci
if($LASTEXITCODE){throw "Build failed"}
Copy-Item src-tauri/target/release/convx.exe portable/ConvX.exe -Force
if (!$Offline) { return }
Copy-Item LICENSE*,THIRD-PARTY-NOTICES.md,README.md,README.sv.md portable/
tar.exe -a -cf ConvX-windows-x64.zip -C portable ConvX.exe engines LICENSE LICENSE-MIT LICENSE-APACHE README.md README.sv.md THIRD-PARTY-NOTICES.md
if($LASTEXITCODE){throw "Packaging failed"}
