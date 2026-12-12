# S2-BATCH-23-S003-NEXT2 status - PC build/test + scoped flip, S003-NEXT2 w01 @ 23895ec

Lane: S2-BATCH-23-S003-NEXT2 (PC batch lane; build/test + scoped flip only).
Scope: crate fo3_esm, worktree A:\Project\openfo3-s2-w01 @ 23895ec
Flip scope (EXACTLY the 23 PASS rows of S2-RA-S003-NEXT2-STATUS.md):
00451240, 00451870, 004518e0, 00451950, 00451a60, 00451aa0, 00451b90, 00451d50, 00451d60, 00451d70, 00451d90, 00451da0, 00451f80, 00452020, 00452150, 004521a0, 004521f0, 00452240, 00452290, 004522f0, 00452350, 004523b0, 00452410
Chain: S2-RA-S003-NEXT2 PASS 23 / MISMATCH 0 / UNPROVEN 0; S2-CK-S003-NEXT2 CHECK-PASS at same HEAD.

OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via PC SSH helper, and reading this project's own git/build/test output (2026-11-26; 2026-12-04 23:33). Local only - NO pushes, no GitHub writes. No tool result flagged.

## Verdict: DONE - fo3_esm full PASS, 23 rows flipped to verified-PASS; slot released.

## UNPROVEN-MARKER GATE
Grep of S2-RA-S003-NEXT2-STATUS.md for extended list (unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded, not claimed / residual risk / could not be isolated / not isolated / risk named):
- Line 6 and line 61: "UNPROVEN 0" summary lines only.
- Line 49: "modelled" in Seam S6 (part copy/compare modelled inline, rows 00451aa0/00451b90) - seam explicitly judged NON-BLOCKING; string rule grounded in actual part-class bodies (TESModel verbatim-equivalent, TESSoundFile outcome-identical); port clones every modelled byte.
- Line 50: "modelled" in Seam S7 (stored length word modelled as string length) - seam explicitly judged NON-BLOCKING with proof: every constructible port part corresponds to a canon word equal to the string length or the 0xFFFF sentinel, both give Length()==strlen==path_length().
No other hits. No PASS row carries an unproven element. GATE PASSED for exactly the 23 PASS rows.

## HEAD gate
- PC worktree A:\Project\openfo3-s2-w01
- git rev-parse HEAD = 23895ecc2db292d414477f92b2599d5afcb25c19 (matches target)
- Branch port/s2-w01; git status --porcelain 0 lines - CLEAN.

## Telemetry
Before: memory used 27.6%, CPU 1%, GPU temp 37.73 C / util 0% / power [N/A] / 1065 MiB, disk A: 102.13 GB / C: 32.41 GB (floor 30 GB OK)
Mid: memory 27.6%, CPU 2%, GPU temp 37.73 C / util 0%, disk A: 102.13 / C: 32.41 GB
End: memory 27.7%, CPU 6%, GPU temp 36.93 C / util 0%, disk A: 102.09 / C: 32.41 GB
No ANOMALY at any reading.

## Build / test
Script A:\Project\openfo3-re\staging\batch23.ps1 (ASCII-only, staged via scp with inline quoted options; SHA-256 3e7f0c932a1223a8ca648a779034000a9ac94d928490db179af6dd87164bfddf verified identical VM/PC). CARGO_TARGET_DIR=A:\tmp\s2t-w01, CARGO_BUILD_JOBS=5. ONE batch run:
- cargo check -p fo3_esm - exit 0 (2 pre-existing warnings in untouched files + 1 manifest unused-dependency warning; log A:\tmp\s2t-w01-check23.log)
- cargo test -p fo3_esm - exit 0 (log A:\tmp\s2t-w01-test23.log)
  - Total: 110 passed / 0 failed / 0 ignored across 9 suites (73 lib; 9 + 1 + 6 + 8 + 5 + 6 + 2 integration; 0 doc-tests)

## Flip
FLIPPED exactly 23 rows: 00451240, 00451870, 004518e0, 00451950, 00451a60, 00451aa0, 00451b90, 00451d50, 00451d60, 00451d70, 00451d90, 00451da0, 00451f80, 00452020, 00452150, 004521a0, 004521f0, 00452240, 00452290, 004522f0, 00452350, 004523b0, 00452410.
Row 00452470 was excluded from the slice and is NOT flipped.

## Totals bookkeeping
- Live totals line read at flip time (before): 893 standing, remaining 29,014 (brief snapshot was 889 / 29,018 - it had moved +4 by S2-BATCH-24-MOPP-COMBINED landing meanwhile; delta recorded against the live line, not the assumed baseline).
- After: 893 + 23 = 916 standing; remaining 29,907 - 916 = 28,991.
- STEP2-STATUS.md updated: totals line (916 + S2-BATCH-23 clause + remaining 28,991) and S2-BATCH-23 per-file entry at top of Per-file state; both verified present in the live file.
