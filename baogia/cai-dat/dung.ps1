# Dựng baogia.exe và BaoGiaChauGiang.msi kèm cap-nhat.json vào thư mục -Out.
# Cần Rust và WiX 5: dotnet tool install --global wix --version 5.0.2
param([Parameter(Mandatory)][string]$Version, [string]$Out = 'phat-hanh')
$ErrorActionPreference = 'Stop'; $PSNativeCommandUseErrorActionPreference = $true
Set-Location (Join-Path $PSScriptRoot '..')
New-Item -ItemType Directory -Force $Out | Out-Null
$env:BAOGIA_VERSION = $Version
cargo build --release --locked --target x86_64-pc-windows-msvc
$exe = (Resolve-Path 'target/x86_64-pc-windows-msvc/release/baogia.exe').Path
$msi = Join-Path (Resolve-Path $Out).Path 'BaoGiaChauGiang.msi'
Push-Location cai-dat
try { wix build BaoGia.wxs -arch x64 -d "Version=$Version" -d "Exe=$exe" -pdbtype none -o $msi } finally { Pop-Location }
[ordered]@{ version = $Version; file = 'BaoGiaChauGiang.msi'; size = (Get-Item $msi).Length; sha256 = (Get-FileHash $msi -Algorithm SHA256).Hash.ToLower(); notes = '' } |
  ConvertTo-Json | Set-Content (Join-Path $Out 'cap-nhat.json') -Encoding utf8NoBOM
Write-Output "Xong $msi ($((Get-Item $msi).Length) byte)"
