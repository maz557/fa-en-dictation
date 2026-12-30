# Measures no-bias / bias / bias+canonicalization on synthetic English technical fixtures.
# Writes docs/validation/hotwords_bias_results.tsv (tab-separated; includes WER and term hits).
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $root
$exe = Join-Path $root "target\release\fa-en-dictation.exe"
$outDir = Join-Path $root "docs\validation"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$TAB = [char]9

$refs = [ordered]@{
  "en_tech_1.wav" = "We deployed the FastAPI service with PostgreSQL and Docker on GitHub."
  "en_tech_2.wav" = "The TypeScript client calls the GitHub API and uses JSON and YAML."
  "en_tech_3.wav" = "Please check OpenCode and Copilot on localhost before running the tests."
  "en_negative.wav" = "The weather is nice today and we will walk in the park."
}
$targetTerms = @("FastAPI","PostgreSQL","Docker","GitHub","TypeScript","API","JSON","YAML","OpenCode","Copilot","localhost")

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
  $edits = $d[$n,$m]
  return @{ edits = $edits; words = $n; wer = if ($n -gt 0) { [Math]::Round($edits / $n, 4) } else { 0 } }
}

function Get-Hypothesis([string]$wav, [string]$mode, [double]$boost, [string]$hwFile) {
  $env:DICTATE_NO_DEFAULT_HOTWORDS = "1"
  $env:DICTATE_HOTWORDS_FILE = $hwFile
  try {
    if ($mode -eq "no-bias") {
      $raw = (& $exe file $wav --lang en --no-hotwords --no-text-layer 2>&1 | Out-String)
    } else {
      $raw = (& $exe file $wav --lang en --boost $boost 2>&1 | Out-String)
    }
  } finally {
    Remove-Item Env:DICTATE_NO_DEFAULT_HOTWORDS -ErrorAction SilentlyContinue
    Remove-Item Env:DICTATE_HOTWORDS_FILE -ErrorAction SilentlyContinue
  }
  $lines = @($raw -split "\r?\n" | Where-Object { $_ -and $_ -notmatch "^\[(audio|LID|clipboard)\]" -and $_ -notmatch "^$" })
  return ($lines -join " ").Trim()
}

$rows = @(("file" + $TAB + "case" + $TAB + "boost" + $TAB + "wer" + $TAB + "edits" + $TAB + "words" + $TAB + "term_hits" + $TAB + "hypothesis"))
$total = @{}
$plain = Join-Path $root "scripts\validation\hotwords_plain.txt"
$canon = Join-Path $root "scripts\validation\hotwords_canonical.txt"
foreach ($file in $refs.Keys) {
  $ref = $refs[$file]
  $wav = Join-Path $root "fixtures\bench\$file"
  $cases = @(
    @{ name = "no-bias"; boost = 0.0; hw = $plain },
    @{ name = "bias-1.3"; boost = 1.3; hw = $plain },
    @{ name = "bias-1.5"; boost = 1.5; hw = $plain },
    @{ name = "bias-2.0"; boost = 2.0; hw = $plain },
    @{ name = "bias-3.0"; boost = 3.0; hw = $plain },
    @{ name = "bias+canonical-1.3"; boost = 1.3; hw = $canon },
    @{ name = "bias+canonical-2.0"; boost = 2.0; hw = $canon }
  )
  foreach ($c in $cases) {
    $hyp = Get-Hypothesis $wav $c.name $c.boost $c.hw
    $score = Get-Wer $ref $hyp
    $hits = 0; $expectedHits = 0; $falseInsertions = 0
    foreach ($t in $targetTerms) {
      $pattern = "\b" + [regex]::Escape($t.ToLower()) + "\b"
      $inRef = $ref.ToLower() -match $pattern
      $inHyp = $hyp.ToLower() -match $pattern
      if ($inRef) { $expectedHits++; if ($inHyp) { $hits++ } }
      elseif ($inHyp) { $falseInsertions++ }
    }
    $rows += (@($file, $c.name, $c.boost, $score.wer, $score.edits, $score.words, "$hits/$expectedHits", $hyp) -join $TAB)
    $key = $c.name
    if (-not $total.ContainsKey($key)) { $total[$key] = @{ edits = 0; words = 0; hits = 0; expected = 0; false = 0 } }
    $total[$key].edits += $score.edits; $total[$key].words += $score.words
    $total[$key].hits += $hits; $total[$key].expected += $expectedHits; $total[$key].false += $falseInsertions
  }
}
$rows | Set-Content -Encoding utf8 (Join-Path $outDir "hotwords_bias_results.tsv")
Write-Output (@("case","wer","edits","terms","false_insertions") -join $TAB)
foreach ($k in @("no-bias","bias-1.3","bias-1.5","bias-2.0","bias-3.0","bias+canonical-1.3","bias+canonical-2.0")) {
  $t = $total[$k]
  $wer = [Math]::Round($t.edits / $t.words, 4)
  Write-Output (@($k, $wer, "$($t.edits)/$($t.words)", "$($t.hits)/$($t.expected)", $t.false) -join $TAB)
}
