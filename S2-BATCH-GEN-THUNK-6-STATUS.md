# S2-BATCH-GEN-THUNK-6 STATUS — PC batch, G-A slice 6 TAIL flip

Lane: S2-BATCH-GEN-THUNK-6 (PC batch lane, OpenFallout3 STEP 2)
Scope: snapshot check+test of commit 01cb09954a5d9b400ee3db06e10846949ae7cd8a
(PC worktree A:\Project\openfo3-s2-w30), then flip ONLY the 22 G-A rows
501-522 (ledger-S025 lines 794-815) to pass in ledger-S025.tsv, field 5 only.
Count sequence (Improvement #18): slices 1-4 = 400 (landed) ->
BATCH-GEN-THUNK-5 flips slice 5 (+100 -> 500) -> THIS lane flips slice 6
(+22 -> 522). Expected PRE-EDIT count exactly 500.
Stage: STARTED 2026-12-05 14:08 JST — pre-edit count check + RA marker gate.

## Pre-edit count
- Initial recount (awk field-5 == pass): 500 — PROCEED case (slice-5 flip landed).

## Unproven-marker gate
- PASS: grep of S2-RA-GEN-THUNK-6-STATUS.md for unproven/modelled/modeled/
  disclosed/not element-proven/spot-check only/recorded-not-claimed/
  residual risk/could not be isolated/not isolated/risk named returned
  zero hits (NO_MARKERS_FOUND). No blocking marker.

## Telemetry / snapshot build / tripwire
- Telemetry before build (2026-12-05 ~14:10 JST): RAM 48.7% in use,
  GPU temp ~44 C (nvidia-smi), A: free 108.2 GB, C: free 31.1 GB —
  both >= 30 GB floor OK.
- Lock scan: no s2snap-w30 lock present (batch-5 lock already removed);
  this lane writes A:\tmp\s2snap-w30.batch-gen-thunk-6.lock.
- Snapshot: A:\tmp\s2snap-w30, target A:\tmp\s2t-snap-w30, git archive of
  01cb099, all extracted mtimes reset to now, CARGO_BUILD_JOBS=3.
- Stage: BUILD LAUNCHED ~14:08 JST via WMI detached PID 28700, script
  A:\Project\openfo3-re\staging\batch-gen-thunk-6.ps1, logs
  A:\tmp\batch-gen-thunk-6-*.log.
- Result: ARCHIVE_EXIT=0, TAR_EXIT=0, MTIME_RESET_DONE, CHECK_EXIT=0,
  TEST_EXIT=0. cargo check -p fo3_ui exit 0 (snapshot path compiled).
- TRIPWIRE: cargo test -p fo3_ui = 62 + 1 + 2 + 0 = 65 passed / 0 failed
  — EXACT match, PASS.
- Lock removed: verified LOCK_EXISTS=False after removal.
Expected tripwire: cargo test -p fo3_ui = 65 passed / 0 failed EXACTLY.
61/0 = stale slice-5 binary, do NOT flip.

## Flip — DONE (ledger-S025.tsv, field 5 only, exactly the 22 slice-6 rows)
Pre-edit count (own awk field-5 count, verified before editing): 500.
Post-edit count: 522 (+22).
Independent recount: awk field-5 count = 522; diff vs pre-edit copy shows
exactly lines 794-815 changed, each only in field 5, all rows still
8 fields. Family closure: post-flip pass VA set == the full 522-row G-A
sweep set exactly (sweep set derived with the RA lane's own G-A filter
over prep sweep.json; missing = none, extra = none; pre-flip pass set
equalled sweep rows 1-500 and the flip list equals sweep rows 501-522).
Flip list (22 VAs):
0x00c9f7f0, 0x00c9f850, 0x00c9f8b0, 0x00c9f910, 0x00c9f970, 0x00c9f9d0,
0x00c9fa30, 0x00c9fa90, 0x00c9faf0, 0x00c9fb50, 0x00c9fbb0, 0x00c9fc10,
0x00c9fc70, 0x00c9fcd0, 0x00c9fd30, 0x00c9fd90, 0x00c9fdf0, 0x00c9fe50,
0x00c9feb0, 0x00c9ff10, 0x00c9ff70, 0x00c9ffd0
