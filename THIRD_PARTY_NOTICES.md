# Third-party notices

fa-en-dictation is licensed under the Apache License 2.0 (see `LICENSE`).

## Bundled / vendored components

| Component | Source | License | Notes |
|---|---|---|---|
| tinyasr (vendored source in `vendor/tinyasr`) | https://github.com/dkaraush/tinyasr | Apache-2.0 | `vendor/tinyasr/LICENSE` is the upstream Apache-2.0 text. Used as a path dependency; no crates.io release is required. |
| tinyasr model files: `fa.tzf`, `en-fa.tzf`, `tinylid.bin`, `tinypar.tpar` | https://github.com/dkaraush/tinyasr/tree/main/models and https://huggingface.co/TelegramMessenger/TinyASR/tree/main/models | Apache-2.0 | Upstream distributes gzip files (`*.tzf.gz`, `tinylid.bin.gz`, `tinypar.tpar.gz`); this release ships the uncompressed runtime files in `models/`, identified by the SHA-256 table below. |
| `silero_vad.onnx` | Upstream `models/silero_vad.onnx.gz`; original project https://github.com/snakers4/silero-vad | MIT | Voice activity detection model; MIT notice applies. |
| cpal | https://github.com/RustAudio/cpal | Apache-2.0 / MIT | Rust audio I/O dependency (Cargo.lock pins the exact version). |
| YODAS v3 training data attribution | https://huggingface.co/datasets/espnet/yodas3 | CC BY 3.0 | Upstream tinyasr states its models were trained primarily on YODAS v3 (ESPnet, CC BY 3.0). Attribution retained as required by upstream. |

## Upstream license verification (checked 2026-12-30)

The upstream tinyasr repository README and Hugging Face model card both state that **tinyasr, including the model files, is licensed under the Apache License 2.0**. The upstream repository changed its license from GPL-3.0-or-later to Apache-2.0 in commit `ded454fb883c967cbb970a866170ada4b7f85fc9` (2026-12-29). Some old mirrored pages may still show the earlier GPL text; the current GitHub source, Hugging Face model card, and the `LICENSE` retained in `vendor/tinyasr` were checked on 2026-12-30 and are Apache-2.0.

**Provenance limitation:** the original local model download did not record an upstream commit/tag, and the local files are uncompressed copies while upstream stores gzip versions, so local hashes cannot be matched directly to published gzip hashes. Re-download from the upstream URLs above (then gunzip) if reproducible upstream pinning is required. The hashes below identify the exact local files shipped in this release.

## Model file checksums (local files verified on 2026-12-30)

| File | Bytes | SHA-256 |
|---|---:|---|
| fa.tzf | 40114515 | A80A02AD9EBF8D07B44AB748F7117A76406DAB060B4DB24D919095E4AAB18D8E |
| en-fa.tzf | 34619127 | 35464D05B0F542C898A1194FB7D5ABCB99F2743760ABCF4DC48934E08A0583C8 |
| tinylid.bin | 4443098 | FD4535843D26625A3267B5CA269E145007C62188DA718672930BB409653E64BC |
| silero_vad.onnx | 2204103 | F6F4407B41E05E277E7F5CFD9B9AE957B1DFE763C6076A934734C0B448E09B31 |
| tinypar.tpar | 809036 | 0A1D94DD4580A67BA3A38946FF66681E2640BF02E411604410A12B6103896AC9 |
