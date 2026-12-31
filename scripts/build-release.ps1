# Build a clean portable ZIP release and its SHA256SUMS.txt.
param(
  [string]$Version = "0.2.3",
  [string]$Configuration = "release"
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$dist = Join-Path $root "dist"
$name = "fa-en-dictation-v$Version-win-x64"
$stage = Join-Path $dist $name
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path (Join-Path $stage "models") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $stage "docs") | Out-Null

Copy-Item "target\release\fa-en-dictation.exe" (Join-Path $stage "fa-en-dictation.exe")
foreach ($m in @("fa.tzf","en-fa.tzf","tinylid.bin","silero_vad.onnx","tinypar.tpar")) {
  $src = Join-Path "models" $m
  if (-not (Test-Path $src)) { throw "missing model $m" }
  Copy-Item $src (Join-Path (Join-Path $stage "models") $m)
}
Copy-Item "hotwords.example.txt" (Join-Path $stage "hotwords.txt")
Copy-Item "settings.example.txt" (Join-Path $stage "settings.example.txt")
Copy-Item "README.md" (Join-Path $stage "README.md")
Copy-Item "LICENSE" (Join-Path $stage "LICENSE")
Copy-Item "THIRD_PARTY_NOTICES.md" (Join-Path $stage "THIRD_PARTY_NOTICES.md")
Copy-Item "CHANGELOG.md" (Join-Path $stage "CHANGELOG.md")
foreach ($doc in @("guide.md","DEVELOPMENT_PLAN.md","VALIDATION_RESULTS.md")) {
  $src = Join-Path "docs" $doc
  if (-not (Test-Path $src)) { throw "missing doc $doc" }
  Copy-Item $src (Join-Path (Join-Path $stage "docs") $doc)
}
if (Test-Path (Join-Path $root "docs\assets")) {
  Copy-Item "docs\assets" (Join-Path $stage "docs\assets") -Recurse -Force
}
New-Item -ItemType Directory -Force -Path (Join-Path $stage "docs\validation") | Out-Null
foreach ($vf in @("PILOT_MATRIX.md","hotwords_bias_results.tsv","lid_triage_results.tsv","bench_output.txt")) {
  $src = Join-Path "docs\validation" $vf
  if (-not (Test-Path $src)) { throw "missing validation artifact $vf" }
  Copy-Item $src (Join-Path (Join-Path $stage "docs\validation") $vf)
}

# Release audit: no personal settings, samples, audio, build artifacts or source control data.
$forbidden = @("settings.txt")
foreach ($f in $forbidden) {
  if (Test-Path (Join-Path $stage $f)) { throw "release audit failed: $f present in stage" }
}
$bad = Get-ChildItem -Recurse -File $stage | Where-Object {
  $_.FullName -match "\\samples\\|\\target\\|\.git\\" -or $_.Extension -in @(".wav",".flac",".mp3",".docx")
}
if ($bad) { throw "release audit failed: forbidden path present in stage: $($bad.FullName -join ', ')" }

# Hash every file inside the stage.
$hashLines = @()
Get-ChildItem -Recurse -File $stage | Sort-Object FullName | ForEach-Object {
  $rel = $_.FullName.Substring($stage.Length + 1).Replace("\", "/")
  $h = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower()
  $hashLines += "$h  $rel"
}
$hashLines | Set-Content -Encoding ascii (Join-Path $stage "SHA256SUMS.txt")

$zip = Join-Path $dist "$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal

$zipHash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
Set-Content -Encoding ascii (Join-Path $dist "SHA256SUMS.txt") "$zipHash  $name.zip"

$exe = Get-Item (Join-Path $stage "fa-en-dictation.exe")
$modelsBytes = (Get-ChildItem (Join-Path $stage "models") -File | Measure-Object Length -Sum).Sum
$extractedBytes = (Get-ChildItem -Recurse -File $stage | Measure-Object Length -Sum).Sum
$zipBytes = (Get-Item $zip).Length

Write-Output "release_dir=$stage"
Write-Output "zip=$zip"
Write-Output "exe_bytes=$($exe.Length)"
Write-Output "models_bytes=$modelsBytes"
Write-Output "extracted_bytes=$extractedBytes"
Write-Output "zip_bytes=$zipBytes"
Write-Output "zip_sha256=$zipHash"
