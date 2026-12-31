# Build the optional per-user Inno Setup installer from a clean dist stage.
# Run scripts\build-release.ps1 first. Never allow personal settings.txt into the installer.
param(
  [string]$Version = "0.2.3"
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$stage = Join-Path $root "dist\fa-en-dictation-v$Version-win-x64"
if (-not (Test-Path (Join-Path $stage "fa-en-dictation.exe"))) {
  throw "release stage missing: $stage (run scripts\build-release.ps1 first)"
}
if (Test-Path (Join-Path $stage "settings.txt")) {
  throw "stage contains settings.txt; remove/avoid personal settings before building installer"
}
$iscc = "C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $iscc)) { throw "Inno Setup 6 compiler not found at $iscc" }

$outDir = Join-Path $root "dist"
$iss = Join-Path $root "installer\fa-en-dictation.iss"
& $iscc "/DAppVersion=$Version" "/DSourceDir=$stage" "/DOutputDir=$outDir" $iss
if ($LASTEXITCODE -ne 0) { throw "ISCC failed with exit code $LASTEXITCODE" }

$setup = Join-Path $root "dist\fa-en-dictation-v$Version-win-x64-setup.exe"
if (-not (Test-Path $setup)) { throw "installer output not found: $setup" }

# Refresh outer checksums: ZIP (if present) + installer.
$lines = @()
$zip = Join-Path $root "dist\fa-en-dictation-v$Version-win-x64.zip"
if (Test-Path $zip) {
  $lines += ("$((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower())  $(Split-Path $zip -Leaf)")
}
$setupHash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
$lines += ("$setupHash  $(Split-Path $setup -Leaf)")
Set-Content -Encoding ascii (Join-Path $root "dist\SHA256SUMS.txt") $lines

Write-Output "setup=$setup"
Write-Output "setup_bytes=$((Get-Item $setup).Length)"
Write-Output "setup_sha256=$setupHash"
