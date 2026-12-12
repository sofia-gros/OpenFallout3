# S2-BATCH-15 — PC build/test batch for the 8 fixed PARTICLE rows (w27 @ 6efbd16)

Lane: S2-BATCH-15-PARTICLE-FIX2 (PC build/test ONLY + flips of exactly the
certified scope; no re-audit, no code changes)
Date: 2026-12-05

## Verdict: DONE — fo3_render full PASS, 8 rows flipped to verified-PASS; slot released.

## Flip certification on record (both at HEAD 6efbd16)

- S2-RA-PARTICLE-FIX2-STATUS.md — scoped re-audit: **PASS 8 / MISMATCH 0 /
  UNPROVEN 0**. Flip scope = exactly: 00abc080, 00abc2f0, 00abb890, 00c1ba50,
  00abbb40, 00abbe90, 00abbdf0, 00abd330. (Audit also confirmed the 37
  previously flipped PARTICLE rows are behaviour-unchanged by this fix.)
- S2-CK-PARTICLE-FIX2-STATUS.md — **CHECK-PASS** at 6efbd16.

## HEAD gate

- PC worktree: `A:\Project\openfo3-s2-w27`
- `git rev-parse HEAD` = `6efbd1676d09616b5ff6532bb3602442f16f69eb` (matches target)
- Branch: `port/s2-w27`; `git status --porcelain`: empty — tree CLEAN.

## Telemetry (overnight mode; sampled before the run and at end)

Before first build:
- Memory used: 27.2%
- CPU load: 3%
- GPU (nvidia-smi): temp 36.39 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.32 GB free / C: 32.63 GB free (floor 30 GB each — OK)

End:
- Memory used: 27.6%
- CPU load: 3%
- GPU: temp 36.73 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.30 GB / C: 32.63 GB

No ANOMALY (no WHEA / driver reset / temp or load excursion / odd job death).

## Runs (ONE slot, CARGO_BUILD_JOBS=5, CARGO_TARGET_DIR=A:\tmp\s2t-w27)

- `cargo check -p fo3_render` — exit **0** (8 pre-existing fo3_render lib
  warnings + 1 manifest warning for unused dependency `pollster`; none in the
  FIX2-touched files).
- `cargo test -p fo3_render` — exit **0** — **42 passed / 0 failed /
  1 ignored** (41 lib tests + 1 shadow_stability integration test;
  doc-tests: 0 passed / 1 ignored).

## FLIPPED — exactly the 8 certified rows

00abc080, 00abc2f0, 00abb890, 00c1ba50, 00abbb40, 00abbe90, 00abbdf0, 00abd330

## NOT flipped (stay pending)

The 18 modelled-only and 8 not-implemented PARTICLE rows from
S2-RA-PARTICLE-FULL stay pending. No other row was flipped.

## Totals bookkeeping (Improvement #3)

- Live totals line in STEP2-STATUS.md read at flip time: **745 standing**
  (re-verified immediately before the edit; it had not moved during the run).
- 745 + 8 = **753 standing**; remaining = 29,907 − 753 = **29,154**.
- STEP2-STATUS.md updated: totals line (753 + the S2-BATCH-15 clause +
  remaining 29,154) and the PARTICLE per-file entry at the top of Per-file
  state.
