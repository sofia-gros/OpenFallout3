# S2-BATCH-GEN-THUNK-10 STATUS — PC batch, G-E slice 10 flip

Lane: S2-BATCH-GEN-THUNK-10 (PC batch lane, OpenFallout3 STEP 2)
Scope: snapshot check+test of commit 30ef9dbb392dbc22d1f4d594197045ff9020c756
(PC worktree A:\Project\openfo3-s2-w30, branch port/s2-w30), then flip ONLY
ledger lines 299 (VA 0x00c8b8c0) and 689 (VA 0x00c9be60) to 合格 in
ledger-S025.tsv (actual path: audit/chunks/ledger-S025.tsv), field 5 only.
Count sequence: pre-edit exactly 662 -> post-edit exactly 664.
Stage: COMPLETE.

## Snapshot result
- Main log: RAM_USED_PCT=49.9, A: FREE_GB=107.9, C: FREE_GB=30.9.
  No OTHER_LOCK abort; script wrote A:\tmp\s2snap-w30.batch-gen10.lock.
  ARCHIVE_EXIT=0, TAR_EXIT=0, MTIME_RESET_DONE, CHECK_EXIT=0, TEST_EXIT=0, DONE.
- cargo check -p fo3_ui: exit 0 (snapshot path A:\tmp\s2snap-w30 compiled).
- TRIPWIRE: cargo test -p fo3_ui = 74 + 1 + 2 + 0 = 77 passed / 0 failed
  — EXACT match (not the 75 stale signature), PASS. Both new tests present
  by name and ok: slice10_step0_family_duplicate_diagnostic_uses_list_wording,
  slice10_array_register_construction_and_cleanup.
- Lock removed: verified LOCK_EXISTS=False after removal.

## Flip — DONE (ledger-S025.tsv, field 5 only, exactly the 2 G-E rows)
Pre-edit count: 662. Post-edit count: 664 (+2).
Independent recount: awk field-5 count = 664; byte-diff vs pre-flip copy
(step2-scratch-batch-gen-thunk-10/ledger-S025.pre-flip.tsv) shows exactly
2 lines differ (299, 689), each only in field 5 (python field-level check),
all lines still exactly 8 fields.
Flip list (ledger line: VA):
299: 0x00c8b8c0
689: 0x00c9be60

## Unproven-marker gate
- Grep of S2-RA-GEN-THUNK-10-STATUS.md for: unproven / modelled / modeled /
  disclosed / not element-proven / spot-check only / recorded-not-claimed /
  residual risk / could not be isolated / not isolated / risk named
- Hits (5): RA lines 116, 139 "Array modelled as [...]" (descriptive, inside
  the PASS sections for lines 299/689); lines 147, 167, 179 "not modelled" /
  "must be modelled" — ALL inside the SEAM-GE1 / SEAM-GE2 judgements, each
  explicitly judged **NON-BLOCKING** with reasons. Per standing adjudication,
  seams explicitly judged NON-BLOCKING with reasons do NOT block. No hit
  bears on either row as an UNPROVEN item outside those judgements.
  GATE: PASS.

## Pre-edit count
- awk field-5 == 合格 recount: 662 — exactly as required, PROCEED.
- Target rows verified BEFORE editing: line 299 f1=0x00c8b8c0,
  line 689 f1=0x00c9be60, both f5=関数がない未実装, both NF=8;
  all lines in ledger have exactly 8 fields.

## Tripwire test names
Named in S2-GEN-THUNK-10-STATUS.md as 2 new tests (step-0 family diagnostic
wording; G-E array construction/cleanup census) and verbatim in the RA
record's committed-vs-parent diff (added_lines.txt):
slice10_step0_family_duplicate_diagnostic_uses_list_wording,
slice10_array_register_construction_and_cleanup.

## Telemetry (before build, windowless)
RAM_USED_PCT=49.6, GPU temp 44 C (nvidia-smi), A: FREE_GB=107.9,
C: FREE_GB=30.9 — both >= 30 GB floor OK. No live s2snap-w30.*.lock present.

## Snapshot
- Script: batch-gen10.ps1, ASCII, SHA-256 =
  5adc225835f3f2e72453bd2aef65d9e632de97482cb66de0b855e7e7d8cbb435
  (verified identical on PC via Get-FileHash). Staged at
  A:\Project\openfo3-re\staging\batch-gen10.ps1; detached WMI launch PID 6052.
  Script writes its own lock A:\tmp\s2snap-w30.batch-gen10.lock, archives
  commit 30ef9dbb392dbc22d1f4d594197045ff9020c756 from A:\Project\openfo3-s2-w30
  to A:\tmp\s2snap-w30, resets all extracted mtimes to now, target
  A:\tmp\s2t-snap-w30, CARGO_BUILD_JOBS=3, cargo check then test -p fo3_ui,
  logs A:\tmp\batch-gen10-{main,check,test}.log.
