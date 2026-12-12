# S2-BATCH-16 — PC build/test batch for the 7 fixed ANIMCTL rows (w21 @ 1aedccf)

Lane: S2-BATCH-16-ANIMCTL-FIX2 (PC build/test ONLY + flips of exactly the
certified scope; no re-audit, no code changes)
Date: 2026-12-05

## Verdict: DONE — fo3_render full PASS, 7 rows flipped to verified-PASS; slot released.

## Flip certification on record (both at HEAD 1aedccf)

- S2-RA-ANIMCTL-FIX2-STATUS.md — scoped re-audit: **PASS 7 / MISMATCH 0 /
  UNPROVEN 0** (both named seams judged non-blocking with canon evidence;
  overlap on already-flipped 008b5b70 confirmed canon-correct).
  Flip scope = exactly: 008a8830, 008a8e50, 008a9780, 008b4be0, 008b5070,
  008b5540, 008b5a60.
- S2-CK-ANIMCTL-FIX2-STATUS.md — **CHECK-PASS** at 1aedccf.

## HEAD gate

- PC worktree: `A:\Project\openfo3-s2-w21`
- `git rev-parse HEAD` = `1aedccfd8b876613cbee14960d7fc1684a88ef25` (matches target)
- Branch: `port/s2-w21`; `git status --porcelain`: empty — tree CLEAN.

## Telemetry (overnight mode; sampled before the run and at end)

Before first build:
- Memory used: 27.0%
- CPU load: 2%
- GPU (nvidia-smi): temp 36.95 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.28 GB free / C: 32.63 GB free (floor 30 GB each — OK)

End:
- Memory used: 27.4%
- CPU load: 5%
- GPU: temp 37.51 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.28 GB / C: 32.63 GB

No ANOMALY (no WHEA / driver reset / temp or load excursion / odd job death).

## Runs (ONE slot, CARGO_BUILD_JOBS=5, CARGO_TARGET_DIR=A:\tmp\s2t-w21)

- `cargo check -p fo3_render` — exit **0** (10 pre-existing fo3_render lib
  warnings + 1 manifest warning for unused dependency `pollster`).
- `cargo test -p fo3_render` — exit **0** — **42 passed / 0 failed /
  1 ignored** (41 lib tests + 1 shadow_stability integration test;
  doc-tests: 0 passed / 1 ignored).

## FLIPPED — exactly the 7 certified rows

- nicontrollermanager.cpp (3): 008a8830, 008a8e50, 008a9780
- nigeommorphercontroller.cpp (4): 008b4be0, 008b5070, 008b5540, 008b5a60

## NOT flipped

No other row was flipped. 008b5b70 was judged only for overlap/regression
in the re-audit and is not re-listed as a new flip.

## Totals bookkeeping (Improvement #3)

- Live totals line in STEP2-STATUS.md read at flip time: **825 standing**
  (re-verified immediately before the edit).
- 825 + 7 = **832 standing**; remaining = 29,907 − 832 = **29,075**.
- STEP2-STATUS.md updated: totals line (832 + the S2-BATCH-16 clause +
  remaining 29,075) and the ANIMCTL per-file entry at the top of Per-file
  state.
