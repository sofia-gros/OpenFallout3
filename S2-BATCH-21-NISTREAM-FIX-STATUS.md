# S2-BATCH-21-NISTREAM-FIX — PC batch lane (build/test + scoped flip) — DONE

Lane: S2-BATCH-21-NISTREAM-FIX (PC build/test + scoped flip only).
Worktree: A:\Project\openfo3-s2-w13 @ 2030abe (branch port/s2-w13). Crate: fo3_nif.
Target dir: A:\tmp\s2t-w13 (A: only). CARGO_BUILD_JOBS=5.
Cargo: C:\Users\metal\.cargo\bin\cargo.exe. PC via ssh-pc.sh, windowless.

OWNER PRE-AUTHORIZATION: git/build/test on this project's own worktrees
pre-authorized (standing instruction 2026-11-26; direct order
2026-12-04 23:33). Local commits only, no pushes, no GitHub writes.
No tool result was flagged in this lane.

## Result: FULL PASS — 7 rows flipped to verified-PASS; PC slot released.

## HEAD gate

- PC HEAD = 2030abe1acd52a287e7ac67a53fa88d59382478d (exactly the
  dispatched HEAD), branch port/s2-w13, `git status --porcelain`
  empty (clean).

## Telemetry (no ANOMALY)

- Before: memory used 27.0%, CPU load 1%, GPU temp 38.29 C / util 0% /
  power [N/A] / 1061 MiB (nvidia-smi), disk A: 102.21 GB / C: 32.63 GB
  free (floor 30 GB OK).
- Mid/end (after the run): memory used 27.1%, CPU load 4%, GPU temp
  38.12 C / util 0% / power [N/A] / 1061 MiB, disk A: 102.21 GB /
  C: 32.62 GB free (floor OK).
- No WHEA, no driver reset, no temp/load excursion, no odd job death.

## Batch run (ONE run for the batch)

Script: A:\Project\openfo3-re\staging\batch21.ps1 (ASCII-only, staged
via scp with inline quoted options; SHA-256
3135a4fd0bfa476dd274d67f16af728184173be4a07fddbe14c444771299ece8
verified identical on VM and PC). CARGO_TARGET_DIR=A:\tmp\s2t-w13,
CARGO_BUILD_JOBS=5.

- `cargo check -p fo3_nif` — **exit 0** (1 warning, pre-existing
  manifest warning: unused dependency `fo3_gamebryo_core`; log
  A:\tmp\s2t-w13-check21.log, written 2026-12-05 02:12:56 JST).
- `cargo test -p fo3_nif` — **exit 0 — 3 passed / 0 failed /
  0 ignored** (lib unittests: test_half_to_f32,
  test_alpha_property_flags, test_nif_header_roundtrip; doc-tests 0;
  log A:\tmp\s2t-w13-test21.log, written 2026-12-05 02:12:58 JST;
  fo3_nif recompiled at this HEAD in the test run).

## UNPROVEN-MARKER GATE (extended list, run before flipping)

Grep over S2-RA-NISTREAM-FIX-STATUS.md for: unproven / modelled /
modeled / disclosed / not element-proven / spot-check only /
recorded, not claimed / residual risk / could not be isolated /
not isolated / risk named.
- Hits: ONLY the two summary lines "PASS 7 / MISMATCH 0 / UNPROVEN 0"
  (lines 15 and 171) — UNPROVEN count is zero.
- One related phrase: line 112, the 0082a330 seam judgement says
  "NON-BLOCKING, with the residual named" — the record states the
  residual in full (a hypothetical caller that null-checks the return
  and continues), notes NO caller of get_object_group exists anywhere
  in the port tree at 2030abe, states every element matches for every
  non-empty slot, and the FULL audit prescribed exactly this shape.
  It is a judged, fully-stated seam, NOT an unproven element: the
  row's verdict is PASS with UNPROVEN 0.
- GATE: PASSED for all 7 rows; no marker attaches an unproven element
  to any PASS row.

## Flip applied (exactly the certified scope of S2-RA-NISTREAM-FIX)

FLIPPED 7 rows: **0082a9e0, 0082aec0, 0082a540, 0082a0e0, 0082a330,
0082a400, 0082c410** (S2-RA-NISTREAM-FIX PASS 7 / MISMATCH 0 /
UNPROVEN 0 + S2-CK-NISTREAM-FIX CHECK-PASS at the same HEAD + this
batch's PC build/test full PASS at 2030abe). Nothing else flipped;
no rows held back within this scope (the RA record's scope was
exactly these 7).

## Totals bookkeeping (read LIVE at flip time)

- Before: totals line in STEP2-STATUS.md read **867 standing,
  remaining 29,040** — unchanged since brief time; delta recorded
  against the live line, not an assumed baseline.
- After: 867 + 7 = **874 standing**; remaining = 29,907 − 874 =
  **29,033**.
- STEP2-STATUS.md updated: totals line (874 + S2-BATCH-21 clause +
  remaining 29,033) and an S2-BATCH-21 per-file entry at the top of
  Per-file state (inserted above a concurrent S2-RA-PARTICLE-IMPL
  entry that landed during this run); both verified present in the
  live file after editing.
