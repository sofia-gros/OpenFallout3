# S2-BATCH-22-PARTICLE-IMPL status - PC build/test + scoped flip, PARTICLE IMPL w27 @ 4c3e105

Lane: S2-BATCH-22-PARTICLE-IMPL (PC batch lane; build/test + scoped flip only).
Scope: crates fo3_render AND fo3_nif, worktree A:\Project\openfo3-s2-w27 @ 4c3e105.
Flip scope (EXACTLY the 4 PASS rows of S2-RA-PARTICLE-IMPL-STATUS.md):
00abb1b0, 00abb2b0, 00c1c280, 00c1c300
NOT in scope: 00abb9d0 MISMATCH; 008cd640, 008d0810, 00abbcc0 UNPROVEN.
Chain: S2-RA-PARTICLE-IMPL PASS 4 / MISMATCH 1 / UNPROVEN 3; S2-CK-PARTICLE-IMPL CHECK-PASS at same HEAD.

OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via PC SSH helper, and reading this project's own git/build/test output (2026-11-26; 2026-12-04 23:33). Local only - NO pushes, no GitHub writes. No tool result flagged.

## Verdict: DONE - fo3_render + fo3_nif full PASS, 4 rows flipped to verified-PASS; slot released.

## UNPROVEN-MARKER GATE
Grep of S2-RA-PARTICLE-IMPL-STATUS.md for extended list (unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded, not claimed / residual risk / could not be isolated / not isolated / risk named): hits in the UNPROVEN summary and the UNPROVEN rows 008cd640 / 008d0810 / 00abbcc0 (incl. modelled / not element-proven inside 008d0810), plus ONE hit inside a PASS row: line 53, 00abb2b0 - "(Allocation is Vec-modelled, as everywhere in this list.)" RA explicitly states observable list semantics identical, same standard the flipped add-head row 00af0680 passed on; allocation modelling is the port representation standard, not an unproven element. PASS rows 00abb1b0 / 00c1c280 / 00c1c300 carry no marker. GATE PASSED for exactly the 4 PASS rows.

## HEAD gate
- PC worktree A:\Project\openfo3-s2-w27
- git rev-parse HEAD = 4c3e105125ecf4b092ac419ba7fe30ac35d188a9 (matches target)
- Branch port/s2-w27; git status --porcelain 0 lines - CLEAN.

## Telemetry
Before: memory used 27.0%, CPU 4%, GPU temp 38.07 C / util 0% / power [N/A] / 1061 MiB, disk A: 102.21 GB / C: 32.63 GB (floor 30 GB OK)
Mid: memory 27.1%, CPU 4%, GPU temp 38.07 C / util 0%, disk A: 102.21 / C: 32.62 GB
End: memory 27.8%, CPU 2%, GPU temp 39.46 C / util 0%, disk A: 102.20 / C: 32.62 GB
No ANOMALY at any reading.

## Build / test
Script A:\Project\openfo3-re\staging\batch22.ps1 (ASCII-only, staged via scp with inline quoted options; SHA-256 8e730e8d9216f32f6ece6f5fc0be4175d53ae08e34bcc6cfe32b6c0920ea6a8a verified identical VM/PC). CARGO_TARGET_DIR=A:\tmp\s2t-w27, CARGO_BUILD_JOBS=5. ONE batch run:
- cargo check -p fo3_render -p fo3_nif - exit 0 (warnings pre-existing only; log A:\tmp\s2t-w27-check22.log)
- cargo test -p fo3_render -p fo3_nif - exit 0 (log A:\tmp\s2t-w27-test22.log)
  - fo3_nif: 3 passed / 0 failed / 0 ignored (lib)
  - fo3_render: 41 passed lib + 1 passed shadow_stability integration = 42 passed / 0 failed; doc-tests 0 passed / 1 ignored

## Flip
FLIPPED exactly 4 rows: 00abb1b0, 00abb2b0, 00c1c280, 00c1c300.
NOT flipped: 00abb9d0 (MISMATCH), 008cd640 / 008d0810 / 00abbcc0 (UNPROVEN) stay pending.

## Totals bookkeeping
- Live totals line read at flip time (before): 874 standing, remaining 29,033 (had moved +7 from the 867 in the brief snapshot - S2-BATCH-21 NISTREAM-FIX landed meanwhile; delta recorded against live line, not assumed baseline).
- After: 874 + 4 = 878 standing; remaining 29,907 - 878 = 29,029.
- STEP2-STATUS.md updated: totals line (878 + S2-BATCH-22 clause + remaining 29,029) and S2-BATCH-22 per-file entry at top of Per-file state; both verified present in live file.
