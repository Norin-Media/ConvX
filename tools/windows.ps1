param($Shrink="../Shrink",$Office="C:/Program Files/LibreOffice")
$ErrorActionPreference="Stop"
$root="portable/engines"
New-Item -ItemType Directory -Force $root | Out-Null
function Install-Engine($name,$url,$hash){
  $archive="portable/$name.$($url.Split('.')[-1])"
  if(!(Test-Path $archive)){curl.exe -fsSL $url -o $archive}
  if((Get-FileHash $archive).Hash -ne $hash){throw "Invalid $name archive"}
  New-Item -ItemType Directory -Force "$root/$name" | Out-Null
  tar.exe -xf $archive -C "$root/$name"
  if($LASTEXITCODE){throw "Extract failed $name"}
}
Install-Engine pdf https://github.com/oschwartz10612/poppler-windows/releases/download/v26.09.0-0/Release-26.09.0-0.zip 7a6f256a0ddf7536182246a5733331bf4677cbcc34f4663774947ad34556c8d0
Install-Engine pandoc https://github.com/jgm/pandoc/releases/download/3.15/pandoc-3.15-windows-x86_64.zip e2a4ef90759932b574f4e4afcf624b7f8b9b14cbba8744e86266a9096d351247
Install-Engine image https://github.com/ImageMagick/ImageMagick/releases/download/7.1.2-38/ImageMagick-7.1.2-38-portable-Q16-x64.7z 19fa9c5a02bbcb3f980f47b27d2fc3170dc94839dcd412661526676fd92b37a7
Copy-Item "$Shrink/src-tauri/binaries/shrink-ffmpeg-x86_64-pc-windows-msvc.exe" "$root/ffmpeg.exe"
Copy-Item "$Shrink/src-tauri/notices" $root -Recurse -Force
if(!(Test-Path "$root/office")){Copy-Item $Office "$root/office" -Recurse}
Install-Engine vector https://github.com/visioncortex/vtracer/releases/download/1.0.0/vtracer-x86_64-pc-windows-msvc.zip 3aa7a15f816c75d551915c743c01a5b44f042c632a193dd1b2738def5cff2008
Install-Engine model https://github.com/assimp/assimp/releases/download/v6.0.6/windows-x64-v6.0.6.zip e610390f681f1afd3a8de88dd32162aa8e9be5a468176517db73ab0c42f75bcc
curl.exe -fsSL https://github.com/TomWright/dasel/releases/download/v3.12.1/dasel_windows_amd64.exe -o "$root/dasel.exe"
if((Get-FileHash "$root/dasel.exe").Hash -ne "29d73c87bec630fe3188309f043e022d3a1dcb5e282609a1f5727b57f36f2c5a"){throw 'Invalid dasel'}
./tools/model.cmd
if($LASTEXITCODE){throw "Assimp build failed"}
Get-ChildItem "$root/office/*.msi","$root/model/Release/*.pdb" | Move-Item -Destination portable -Force
Get-ChildItem "$root/image/*.exe" | Where-Object Name -ne 'magick.exe' | Move-Item -Destination portable -Force
