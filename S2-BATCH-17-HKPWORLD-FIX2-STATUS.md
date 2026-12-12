# S2-BATCH-17 — PC build/test batch for the 16 fixed HKPWORLD rows (w18 @ 797d85e)

Lane: S2-BATCH-17-HKPWORLD-FIX2 (PC build/test ONLY + flips of exactly the certified scope; no re-audit, no code changes)
Date: 2026-12-05

## Verdict: DONE — fo3_physics full PASS, 16 rows flipped to verified-PASS; slot released.

## Flip certification on record (both at HEAD 797d85e)
- S2-RA-HKPWORLD-FIX2-STATUS.md — scoped re-audit: PASS 16 / MISMATCH 0 / UNPROVEN 1 (00909520 seam, excluded)
- S2-CK-HKPWORLD-FIX2-STATUS.md — CHECK-PASS at 797d85e

## UNPROVEN-MARKER GATE
Grep of S2-RA-HKPWORLD-FIX2-STATUS.md for `unproven` / `modelled` / `modeled` / `disclosed` / `not element-proven` / `spot-check only` / `recorded, not claimed`: only hits are the UNPROVEN:1 summary line and the 00909520 per-row entry — both for the excluded row. None of the 16 PASS rows carries an unproven marker. GATE PASSED.

## HEAD gate
- PC worktree: A:\Project\openfo3-s2-w18
- git rev-parse HEAD = 797d85e68039b10d505bbe4338f7bed7ed3caf52 (matches target)
- Branch: port/s2-w18; git status --porcelain: empty — tree CLEAN.

## Telemetry
Before first build:
- Memory used: 26.9%
- CPU load: 3%
- GPU (nvidia-smi): temp 37.87 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.27 GB free / C: 32.63 GB free (floor 30 GB each — OK)

Mid-batch:
- Memory used: 27.0%
- CPU load: 0%
- GPU: temp 37.90 C / util 6% / power [N/A] / 1061 MiB
- Disk: A: 102.27 GB / C: 32.63 GB

End:
- Memory used: 27.3%
- CPU load: 5%
- GPU: temp 37.93 C / util 7% / power [N/A] / 1061 MiB
- Disk: A: 102.26 GB / C: 32.63 GB

No ANOMALY (no WHEA / driver reset / temp or load excursion / odd job death).

## Runs (ONE batch run, CARGO_BUILD_JOBS=5, CARGO_TARGET_DIR=A:\tmp\s2t-w18)
Script: A:\Project\openfo3-re\staging\batch17.ps1 (ASCII-only, staged via scp with inline quoted options)
- `cargo check -p fo3_physics` — exit 0
- `cargo test -p fo3_physics` — exit 0 — 14 passed / 0 failed / 0 ignored (13 lib tests + 1 cell_unload_test integration; doc-tests 0 passed / 0 failed)

## FLIPPED — exactly the 16 certified rows
009028d0, 009033c0, 00903460, 009034c0, 009037f0, 00903980, 00904470, 009062d0, 009072a0, 00907570, 009078c0, 00907f30, 009082b0, 009083a0, 00909330, 00902320

## NOT flipped
00909520 stays pending (UNPROVEN — SetFromInput body still missing evidence). No other row was flipped.

## Totals bookkeeping
- Live totals line in STEP2-STATUS.md read at flip time (before): 832 standing, remaining 29,075
- After: 832 + 16 = 848 standing; remaining = 29,907 - 848 = 29,059
- STEP2-STATUS.md updated: totals line (848 + S2-BATCH-17 clause + remaining 29,059) and a HKPWORLD per-file entry at the top of Per-file state.
