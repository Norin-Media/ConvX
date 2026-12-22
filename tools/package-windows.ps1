$ErrorActionPreference="Stop"
node tools/licenses.mjs
if($LASTEXITCODE){throw "License generation failed"}
npm run tauri build -- --no-bundle --ci
if($LASTEXITCODE){throw "Build failed"}
Copy-Item src-tauri/target/release/convx.exe portable/ConvX.exe -Force
Copy-Item LICENSE*,THIRD-PARTY-NOTICES.md,README.md,README.sv.md portable/
tar.exe -a -cf ConvX-windows-x64.zip -C portable ConvX.exe engines LICENSE LICENSE-MIT LICENSE-APACHE README.md README.sv.md THIRD-PARTY-NOTICES.md
if($LASTEXITCODE){throw "Packaging failed"}
