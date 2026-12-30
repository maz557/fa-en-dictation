# Synthetic fixtures

The WAV files under `bench/` are generated locally by `scripts/generate-fixtures.ps1` using an installed Windows SAPI English voice (Microsoft David/Zira). They are intentionally **not committed** to keep the repository small and avoid redistributing TTS voice output; the text prompts and reference transcripts are fixed in the generator and in `scripts/validation/run-hotwords-bias.ps1`.

Run:

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/generate-fixtures.ps1
```
