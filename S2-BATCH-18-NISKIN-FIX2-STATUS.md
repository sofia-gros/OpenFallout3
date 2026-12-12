# S2-BATCH-18 — PC build/test batch for the 8 fixed NISKIN rows (w29 @ a84a604)

Lane: S2-BATCH-18-NISKIN-FIX2 (PC build/test ONLY + flips of exactly the certified scope; no re-audit, no code changes)
Date: 2026-12-05

## Verdict: DONE — fo3_gamebryo_core full PASS, 8 rows flipped to verified-PASS; slot released.

## Flip certification on record (both at HEAD a84a604)
- S2-RA-NISKIN-FIX2-STATUS.md — scoped re-audit: PASS 8 / MISMATCH 2 / UNPROVEN 0
- S2-CK-NISKIN-FIX2-STATUS.md — CHECK-PASS at a84a604

## UNPROVEN-MARKER GATE
Grep of S2-RA-NISKIN-FIX2-STATUS.md + S2-CK-NISKIN-FIX2-STATUS.md for `unproven` / `modelled` / `modeled` / `disclosed` / `not element-proven` / `spot-check only` / `recorded, not claimed`: hits only the "UNPROVEN: 0" summary line and the seam (a) text for excluded MISMATCH row 0084b2b0 ("not merely UNPROVEN" / "not unproven"). None of the 8 PASS rows carries an unproven marker. GATE PASSED.

## HEAD gate
- PC worktree: A:\Project\openfo3-s2-w29
- git rev-parse HEAD = a84a6047c53fc6d700db75073dc54f1327dbcf2d (matches target)
- Branch: port/s2-w29; git status --porcelain: empty — tree CLEAN.

## Telemetry
Before first build:
- Memory used: 26.9%
- CPU load: 9%
- GPU (nvidia-smi): temp 38.32 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.26 GB free / C: 32.63 GB free (floor 30 GB each — OK)

Mid-batch (post-run, from the batch script):
- Memory used: 27.1%
- CPU load: 2%
- GPU: temp 38.37 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.26 GB / C: 32.63 GB

End:
- Memory used: 26.9%
- CPU load: 0%
- GPU: temp 38.43 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.26 GB / C: 32.63 GB

No ANOMALY (no WHEA / driver reset / temp or load excursion / odd job death).

## Runs (ONE batch run, CARGO_BUILD_JOBS=5, CARGO_TARGET_DIR=A:\tmp\s2t-w29)
Script: A:\Project\openfo3-re\staging\batch18.ps1 (ASCII-only, staged via scp with inline quoted options)
- `cargo check -p fo3_gamebryo_core` — exit 0 (log A:\tmp\s2t-w29-check.log)
- `cargo test -p fo3_gamebryo_core` — exit 0 — **4 passed / 0 failed / 0 ignored** (lib unittests; second suite 0 tests; log A:\tmp\s2t-w29-test.log)

## FLIPPED — exactly the 8 certified rows
0084b710, 0084dd20, 0084f9e0, 0084ab00, 0084afd0, 0084b010, 0084b4e0, 0084ab10

## NOT flipped
0084b2b0 (flag-22 polarity proven inverted) and 0084d5c0 (buffers_equal_f32 IEEE vs canon byte comparison) stay pending MISMATCH. No other row was flipped.

## Totals bookkeeping
- Live totals line in STEP2-STATUS.md read at flip time (before): **845 standing, remaining 29,062** — NOTE: the totals had moved since this batch was briefed (848 at brief time; the RULE VIOLATION #3 correction reverted 3 MOPP rows, 848 → 845). Delta recorded against the LIVE line, per protocol.
- After: 845 + 8 = **853 standing**; remaining = 29,907 − 853 = **29,054**
- STEP2-STATUS.md updated: totals line (853 + S2-BATCH-18 clause + remaining 29,054) and a NISKIN-FIX2 per-file entry at the top of Per-file state.
