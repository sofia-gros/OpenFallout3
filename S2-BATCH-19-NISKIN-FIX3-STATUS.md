# S2-BATCH-19 — PC build/test batch for the 2 fixed NISKIN FIX3 rows (w29 @ 2dbba22)

Lane: S2-BATCH-19-NISKIN-FIX3 (PC build/test ONLY + flips of exactly the certified scope; no re-audit, no code changes)
Date: 2026-12-05

## Verdict: DONE — fo3_gamebryo_core full PASS, 2 rows flipped to verified-PASS; slot released.

## Flip certification on record (both at HEAD 2dbba22)
- S2-RA-NISKIN-FIX3-STATUS.md — scoped re-audit: PASS 2 / MISMATCH 0 / UNPROVEN 0
- S2-CK-NISKIN-FIX3-STATUS.md — CHECK-PASS at 2dbba22

## UNPROVEN-MARKER GATE
Grep of S2-RA-NISKIN-FIX3-STATUS.md for the extended list (`unproven` / `modelled` / `modeled` / `disclosed` / `not element-proven` / `spot-check only` / `recorded, not claimed` / `residual risk` / `could not be isolated` / `not isolated` / `risk named`): only hit is the "UNPROVEN: 0" summary line. Neither PASS row (0084b2b0, 0084d5c0) carries an unproven marker. GATE PASSED.

## HEAD gate
- PC worktree: A:\Project\openfo3-s2-w29
- git rev-parse HEAD = 2dbba22936865b2dea4bfab9652f830d7f16ca3a (matches target)
- Branch: port/s2-w29; git status --porcelain: 0 lines — tree CLEAN.

## Telemetry
Before first build:
- Memory used: 27.0%
- CPU load: 4%
- GPU (nvidia-smi): temp 39.12 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.24 GB free / C: 32.63 GB free (floor 30 GB each — OK)

Mid-batch (after check):
- Memory used: 27.1%
- CPU load: 1%
- GPU: temp 39.10 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.24 GB / C: 32.63 GB

End:
- Memory used: 27.1%
- CPU load: 3%
- GPU: temp 39.12 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.24 GB / C: 32.63 GB

No ANOMALY (no WHEA / driver reset / temp or load excursion / odd job death).

## Runs (ONE batch run, CARGO_BUILD_JOBS=5, CARGO_TARGET_DIR=A:\tmp\s2t-w29)
Script: A:\Project\openfo3-re\staging\batch19.ps1 (ASCII-only, staged via scp with inline quoted options)
- `cargo check -p fo3_gamebryo_core` — exit 0 (log A:\tmp\s2t-w29-check19.log)
- `cargo test -p fo3_gamebryo_core` — exit 0 — **4 passed / 0 failed / 0 ignored** (lib unittests; second suite 0 tests; log A:\tmp\s2t-w29-test19.log)

## FLIPPED — exactly the 2 certified rows
0084b2b0, 0084d5c0

## NOT flipped
No other row was flipped.

## Totals bookkeeping
- Live totals line in STEP2-STATUS.md read at flip time (before): **853 standing, remaining 29,054** — unchanged since brief time.
- After: 853 + 2 = **855 standing**; remaining = 29,907 − 855 = **29,052**
- STEP2-STATUS.md updated: totals line (855 + S2-BATCH-19 clause + remaining 29,052) and a NISKIN-FIX3 per-file entry at the top of Per-file state.
