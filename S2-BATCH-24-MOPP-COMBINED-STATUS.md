# S2-BATCH-24-MOPP-COMBINED status — PC build/test + scoped flip, MOPP combined w26 @ 6748c18

Lane: S2-BATCH-24-MOPP-COMBINED (PC batch lane; build/test + scoped flip only).
Scope: crate fo3_physics, worktree A:\Project\openfo3-s2-w26 @ 6748c185006ac082bf38f3fb7af4b580c86876cc (branch port/s2-w26).
Flip scope (EXACTLY 4 rows): 00a88610, 00a86c10, 00a88a60, 00a86eb0.
Chain: S2-RA-MOPP-FIX5 PASS (00a88610 @ 6748c18; byte-untouched confirmation for the other
three rows through 6748c18); S2-RA-MOPP-FIX4 PASS (00a86c10); S2-RA-MOPP-ROUNDING-FIX PASS
(00a88a60, 00a86eb0); VM checks S2-CK-MOPP-FIX5 / S2-CK-MOPP-FIX4 / S2-CK-MOPP-ROUNDING-FIX
all CHECK-PASS on record.

OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own
worktrees via the PC SSH helper, and reading this project's own git/build/test output.
Local only — NO pushes, no GitHub writes. No tool result was flagged during this lane.

## HEAD gate — PASS
PC git at batch start: HEAD = 6748c185006ac082bf38f3fb7af4b580c86876cc (exact match),
branch port/s2-w26, `git status --porcelain` count 0 (clean). Re-checked clean (0) at end.

## Telemetry (floors A: ≥30 GB, C: ≥30 GB — all OK; no ANOMALY)
- Before build: memory used 28.8%, committed bytes 13,413,552,128; GPU 37.12 C / util 0% /
  1065 MiB (nvidia-smi); disk A: 102.1 GB free / C: 32.41 GB free.
- Mid-batch (after check, before test): memory used 28.7%; GPU 37.04 C / util 0% / 1065 MiB;
  disk A: 102.1 GB / C: 32.41 GB.
- End: memory used 27.8%; GPU 37.04 C / util 0% / 1065 MiB; disk A: 102.09 GB / C: 32.41 GB.
No WHEA / driver reset / thermal or load anomaly observed; no job died oddly.

## Build/test (CARGO_TARGET_DIR=A:\tmp\s2t-w26, CARGO_BUILD_JOBS=5, cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh)
- `cargo check -p fo3_physics` — exit 0. 5 warnings, all pre-existing unused_mut
  (matches the S2-CK-MOPP-FIX5 record).
- `cargo test -p fo3_physics` — exit 0. **8 passed / 0 failed / 0 ignored**
  (lib unittests 7 passed; tests/cell_unload_test.rs 1 passed; doc-tests 0).
Full PASS — flip authorized.

## UNPROVEN-MARKER GATE — PASSED
Grep of the certification records for the extended list (unproven / modelled / modeled /
disclosed / not element-proven / spot-check only / recorded-not-claimed / recorded, not
claimed / residual risk / could not be isolated / not isolated / risk named):
- S2-RA-MOPP-FIX5-STATUS.md (00a88610): **zero hits**.
- S2-RA-MOPP-FIX4-STATUS.md (00a86c10): hits are the scope summary "PASS 1 / MISMATCH 1 /
  UNPROVEN 2" and the UNPROVEN entries for rows **00e08a60** and **00a89840** only (plus
  "the modelled plane-position cost is gone" inside the 00a89840 entry, stating that
  element now PASSes). No marker attaches an unproven element to 00a86c10, the record's
  sole PASS row. Rows 00e08a60 / 00a89840 are NOT in scope and were NOT flipped.
- S2-RA-MOPP-ROUNDING-FIX-STATUS.md (00a88a60, 00a86eb0): only hit is the summary line
  "PASS 2 / MISMATCH 0 / UNPROVEN 0". (The older S2-RA-MOPP-ROUNDING record's
  "could not be isolated" text concerns the pre-fix state and row 00a89680; it is
  superseded for these two rows by ROUNDING-FIX's binary extraction + Unicorn execution
  proof, 0 mismatches.)
No PASS row in scope carries an unproven element. GATE PASSED for exactly the 4 rows.

## Flip
STEP2-STATUS.md updated:
- Totals line re-read LIVE at flip time: **889 standing** (S2-BATCH-23 had not landed in
  STEP2-STATUS.md yet — its status file still reads RUNNING). 889 + 4 = **893 standing**,
  remaining 29,907 − 893 = **29,014**. Totals line now carries a clause citing this batch,
  the RA records (FIX5 / FIX4 / ROUNDING-FIX), the CK records (FIX5 / FIX4 /
  ROUNDING-FIX), and this batch's build/test result.
- Per-file entry added at the top of Per-file state for the MOPP combined flip.
Rows flipped (exactly 4, no more): 00a88610, 00a86c10, 00a88a60, 00a86eb0.
Rows 00e08a60 and 00a89840 explicitly NOT flipped; they stay pending UNPROVEN.
