# Headless smoke test on public synthetic fixtures (models must be present next to the exe or in cwd/models).
# Run scripts/generate-fixtures.ps1 first if fixtures/bench/*.wav are missing.
# Optional -Exe / -WorkDir are used to test an extracted portable ZIP.
param([string]$Exe = "", [string]$WorkDir = "")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not $Exe) { $Exe = Join-Path $root "target\release\fa-en-dictation.exe" }
if (-not $WorkDir) { $WorkDir = $root }
Set-Location $WorkDir
if (-not (Test-Path $Exe)) { throw "exe not found: $Exe" }
if (-not (Test-Path (Join-Path $WorkDir "models\fa.tzf"))) { throw "models missing in $WorkDir" }

& $Exe version
if ($LASTEXITCODE -ne 0) { throw "version failed" }

$fixture = Join-Path $root "fixtures\bench\en_tech_1.wav"
if (-not (Test-Path $fixture)) { throw "fixtures missing; run scripts/generate-fixtures.ps1" }

$biasOut = (& $Exe file $fixture --lang en 2>&1 | Out-String)
if ($biasOut -notmatch "FastAPI" -or $biasOut -notmatch "PostgreSQL" -or $biasOut -notmatch "GitHub") {
  throw "hotword smoke failed: $biasOut"
}

$negFixture = Join-Path $root "fixtures\bench\en_negative.wav"
$noBiasOut = (& $Exe file $negFixture --no-hotwords --lang en 2>&1 | Out-String)
if ($noBiasOut -notmatch "weather is nice") { throw "negative fixture failed: $noBiasOut" }

# Optional local (gitignored) samples: LID + Persian transcription smoke.
# Keep this script ASCII-only; check markers rather than localized transcript text.
$faSample = Join-Path $root "samples\fa_0.wav"
if (Test-Path $faSample) {
  $lidFa = (& $Exe lang $faSample 2>&1 | Out-String)
  if ($lidFa -notmatch "(?m)^fa\s*$") { throw "Persian LID local smoke failed: $lidFa" }
  $faOut = (& $Exe file $faSample --no-hotwords 2>&1 | Out-String)
  if ($faOut -match "\[empty\]" -or $faOut -notmatch "\[clipboard\]") { throw "Persian local fixture failed: $faOut" }
}
$enSample = Join-Path $root "samples\en_0_16k.wav"
if (Test-Path $enSample) {
  $lidEn = (& $Exe lang $enSample 2>&1 | Out-String)
  if ($lidEn -notmatch "(?m)^en\s*$") { throw "English LID local smoke failed: $lidEn" }
}
Write-Output "SMOKE_OK"
