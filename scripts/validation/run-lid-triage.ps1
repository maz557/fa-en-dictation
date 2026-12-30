# LID triage screen (smoke-scale, not the full 8.1 protocol).
# Measures raw TinyLID label + chosen language and always-fa / always-en / current Auto outputs.
# Writes docs/validation/lid_triage_results.tsv.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $root
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$exe = Join-Path $root "target\release\fa-en-dictation.exe"
$outDir = Join-Path $root "docs\validation"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$TAB = [char]9

$fixtures = [ordered]@{
  "en_tech_1.wav" = "We deployed the FastAPI service with PostgreSQL and Docker on GitHub."
  "en_tech_2.wav" = "The TypeScript client calls the GitHub API and uses JSON and YAML."
  "en_tech_3.wav" = "Please check OpenCode and Copilot on localhost before running the tests."
  "en_negative.wav" = "The weather is nice today and we will walk in the park."
}
$locals = @("samples\fa_0.wav", "samples\fa_1.wav", "samples\en_0_16k.wav")

function Get-Wer([string]$ref, [string]$hyp) {
  $r = @($ref.ToLower() -replace "[^a-z0-9 ]", " " -split "\s+" | Where-Object { $_ })
  $h = @($hyp.ToLower() -replace "[^a-z0-9 ]", " " -split "\s+" | Where-Object { $_ })
  $n = $r.Count; $m = $h.Count
  $d = New-Object "int[,]" ($n + 1), ($m + 1)
  for ($i = 0; $i -le $n; $i++) { $d[$i,0] = $i }
  for ($j = 0; $j -le $m; $j++) { $d[0,$j] = $j }
  for ($i = 1; $i -le $n; $i++) {
    for ($j = 1; $j -le $m; $j++) {
      $cost = if ($r[$i-1] -eq $h[$j-1]) { 0 } else { 1 }
      $a = $d[($i-1),$j] + 1; $b = $d[$i,($j-1)] + 1; $c = $d[($i-1),($j-1)] + $cost
      $d[$i,$j] = [Math]::Min([Math]::Min($a,$b),$c)
    }
  }
  return @{ edits = $d[$n,$m]; words = $n; wer = if ($n -gt 0) { [Math]::Round($d[$n,$m] / $n, 4) } else { 0 } }
}

function Get-LidInfo([string]$wav) {
  $raw = (& $exe lang $wav 2>&1 | Out-String)
  $lines = @($raw -split "\r?\n" | Where-Object { $_.Trim() })
  $chosen = $lines[-1].Trim()
  $detected = "unknown"
  $p = ""
  if ($raw -match "\[LID\]\s+([A-Za-z]+)\s+\((\d+)%\)") {
    $detected = $Matches[1].ToLower()
    $p = [int]$Matches[2] / 100.0
  }
  return @{ chosen = $chosen; detected = $detected; p = $p }
}

function Get-TextOf([string]$mode, [string]$wav) {
  if ($mode -eq "auto") {
    $raw = (& $exe file $wav --no-hotwords --no-text-layer 2>&1 | Out-String)
  } else {
    $flag = if ($mode -eq "fa") { "fa_mixed" } else { $mode }
    $raw = (& $exe file $wav --lang $flag --no-hotwords --no-text-layer 2>&1 | Out-String)
  }
  $lines = @($raw -split "\r?\n" | Where-Object { $_ -and $_ -notmatch "^\[(audio|LID|clipboard|empty)\]" -and $_ -notmatch "^$" })
  return ($lines -join " ").Trim()
}

$rows = @(("dataset" + $TAB + "file" + $TAB + "detected_lang" + $TAB + "detected_conf" + $TAB + "chosen_lang" + $TAB + "auto_wer" + $TAB + "fa_wer" + $TAB + "en_wer" + $TAB + "auto_text"))
$agg = @{
  fixture = @{ n = 0; detectedEn = 0; autoFa = 0; autoEdits = 0; faEdits = 0; enEdits = 0; words = 0 }
}

foreach ($file in $fixtures.Keys) {
  $wav = Join-Path $root ("fixtures\bench\" + $file)
  if (-not (Test-Path $wav)) { throw "missing fixture $file; run scripts/generate-fixtures.ps1" }
  $ref = $fixtures[$file]
  $lid = Get-LidInfo $wav
  $auto = Get-TextOf "auto" $wav
  $fa = Get-TextOf "fa" $wav
  $en = Get-TextOf "en" $wav
  $wa = Get-Wer $ref $auto; $wf = Get-Wer $ref $fa; $we = Get-Wer $ref $en
  $autoModel = if ($auto -eq $fa) { "fa" } elseif ($auto -eq $en) { "en" } else { "unknown" }
  $rows += (@("fixtureSAPI" + $TAB + $file + $TAB + $lid.detected + $TAB + $lid.p + $TAB + $lid.chosen + $TAB + $wa.wer + $TAB + $wf.wer + $TAB + $we.wer + $TAB + $auto) -join $TAB)
  $agg.fixture.n++
  if ($lid.detected -eq "en") { $agg.fixture.detectedEn++ }
  if ($autoModel -eq "fa") { $agg.fixture.autoFa++ }
  $agg.fixture.words += $wa.words
  $agg.fixture.autoEdits += $wa.edits; $agg.fixture.faEdits += $wf.edits; $agg.fixture.enEdits += $we.edits
}

foreach ($rel in $locals) {
  $wav = Join-Path $root $rel
  if (-not (Test-Path $wav)) { continue }
  $lid = Get-LidInfo $wav
  $auto = Get-TextOf "auto" $wav
  $rows += (@("local" + $TAB + $rel + $TAB + $lid.detected + $TAB + $lid.p + $TAB + $lid.chosen + $TAB + "n/a" + $TAB + "n/a" + $TAB + "n/a" + $TAB + "(transcript omitted: local sample not redistributed)") -join $TAB)
}

$rows | Set-Content -Encoding utf8 (Join-Path $outDir "lid_triage_results.tsv")
$a = $agg.fixture
Write-Output (@("fixture_n","detected_en","chosen_fa","auto_wer","always_fa_wer","always_en_wer") -join $TAB)
Write-Output (@($a.n, "$($a.detectedEn)/$($a.n)", "$($a.autoFa)/$($a.n)", [Math]::Round($a.autoEdits/$a.words,4), [Math]::Round($a.faEdits/$a.words,4), [Math]::Round($a.enEdits/$a.words,4)) -join $TAB)
