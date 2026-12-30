# Generates public-safe synthetic English technical fixtures with Windows SAPI.
# Requires an installed en-US voice (Microsoft David/Zira on Windows).
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Speech
$root = Split-Path -Parent $PSScriptRoot
$outDir = Join-Path $root "fixtures\bench"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$voice = New-Object System.Speech.Synthesis.SpeechSynthesizer
$en = $voice.GetInstalledVoices() | Where-Object { $_.VoiceInfo.Culture.Name -like "en-*" } | Select-Object -First 1
if (-not $en) { throw "No en-US SAPI voice installed" }
$voice.SelectVoice($en.VoiceInfo.Name)

$sentences = @(
  @{ name = "en_tech_1.wav"; text = "We deployed the FastAPI service with PostgreSQL and Docker on GitHub." },
  @{ name = "en_tech_2.wav"; text = "The TypeScript client calls the GitHub API and uses JSON and YAML." },
  @{ name = "en_tech_3.wav"; text = "Please check OpenCode and Copilot on localhost before running the tests." },
  @{ name = "en_negative.wav"; text = "The weather is nice today and we will walk in the park." }
)

$fmt = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(16000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen, [System.Speech.AudioFormat.AudioChannel]::Mono)
foreach ($s in $sentences) {
  $path = Join-Path $outDir $s.name
  $voice.SetOutputToWaveFile($path, $fmt)
  $voice.Speak($s.text)
  $voice.SetOutputToNull()
  Write-Output "$($s.name): $($s.text)"
}
$voice.Dispose()
