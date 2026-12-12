# S2-BATCH-GEN-THUNK-8 STATUS — PC batch, G-B slice 8 flip (FINAL)

Lane: S2-BATCH-GEN-THUNK-8 (PC batch lane, OpenFallout3 STEP 2)
Scope: snapshot check+test of commit e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d
(PC worktree A:\Project\openfo3-s2-w30, branch port/s2-w30), then flip ONLY
the 40 slice-8 rows (ledger lines 712–750 + line 300, enumerated in
S2-GEN-THUNK-8-STATUS.md) to 合格 in ledger-S025.tsv
(actual path: audit/chunks/ledger-S025.tsv), field 5 only.
Count sequence: pre-edit exactly 622 -> post-edit exactly 662.
Stage: STARTED 2026-12-05 14:30 JST — gate + count checks running.

## Unproven-marker gate
- Grep of S2-RA-GEN-THUNK-8-STATUS.md for: unproven / modelled / modeled /
  disclosed / not element-proven / spot-check only / recorded-not-claimed /
  residual risk / could not be isolated / not isolated / risk named
- Hits: 7, ALL inside the SEAM-GBPRIME1 judgement (RA lines 99-117):
  line 99 "modelled): **NON-BLOCKING**", lines 103/107/109/112/116/117
  "modelled"/"unmodelled" wording inside that same NON-BLOCKING judgement
  and its reasons. Per standing adjudication (coordinator 2026-12-05
  13:23 and 13:59 JST), seams explicitly judged NON-BLOCKING with reasons
  do NOT block. No other marker hits. GATE: PASS.

## Pre-edit count
- awk field-5 == 合格 recount: 622 — exactly as required, PROCEED.
- All 40 target rows verified: lines 712-750 = 関数あるが中身が違う (39),
  line 300 = 関数がない未実装 (1). All lines have exactly 8 fields.

## Tripwire test names (derived)
S2-GEN-THUNK-8-STATUS.md describes the 5 new tests but does not name them
verbatim; derived from RA scratch committed.rs vs parent.rs fn diff:
slice8_register_and_lookup_round_trip,
slice8_duplicate_registration_records_diagnostic,
slice8_string_defaults_are_byte_exact,
slice8_family_census_completes_value_settings,
gbprime_message_handler_lifecycle.

## Snapshot result
- Main log: RAM_USED_PCT=49.4, A: FREE_GB=107.9, C: FREE_GB=30.9
  (both >= 30 GB floor OK; GPU temp 44 C read agent-side before build).
  No OTHER_LOCK abort — no live lock was present; script wrote
  A:\tmp\s2snap-w30.batch-gen8.lock. ARCHIVE_EXIT=0, TAR_EXIT=0,
  MTIME_RESET_DONE, CHECK_EXIT=0, TEST_EXIT=0, DONE.
  WMI detached PID 24324.
- cargo check -p fo3_ui: exit 0 (snapshot path A:\tmp\s2snap-w30 compiled).
- TRIPWIRE: cargo test -p fo3_ui = 72 + 1 + 2 + 0 = 75 passed / 0 failed
  — EXACT match, PASS. All 5 slice-8 tests present by name and ok:
  slice8_register_and_lookup_round_trip,
  slice8_duplicate_registration_records_diagnostic,
  slice8_string_defaults_are_byte_exact,
  slice8_family_census_completes_value_settings,
  gbprime_message_handler_lifecycle.
- Lock removed: verified LOCK_EXISTS=False after removal.

## Flip — DONE (ledger-S025.tsv, field 5 only, exactly the 40 slice-8 rows)
Pre-edit count: 622. Post-edit count: 662 (+40).
Independent recount: awk field-5 count = 662; byte-diff vs pre-flip copy
(step2-scratch-batch-gen-thunk-8/ledger-S025.pre-flip.tsv) shows exactly
40 lines differ, each only in field 5 (python field-level check), all
lines still exactly 8 fields.
Pre-flip verdicts of the flipped rows: 39 differing + 1 unimplemented.
Flip list (ledger line: VA):
712: 0x00c9d510, 713: 0x00c9d530, 714: 0x00c9d550, 715: 0x00c9d570, 716: 0x00c9d590, 717: 0x00c9d5b0, 718: 0x00c9d5d0, 719: 0x00c9d5f0, 720: 0x00c9d610, 721: 0x00c9d630, 722: 0x00c9d650, 723: 0x00c9d670, 724: 0x00c9d690, 725: 0x00c9d6b0, 726: 0x00c9d6d0, 727: 0x00c9d6f0, 728: 0x00c9d710, 729: 0x00c9d730, 730: 0x00c9d750, 731: 0x00c9d770, 732: 0x00c9d790, 733: 0x00c9d7b0, 734: 0x00c9d7d0, 735: 0x00c9d7f0, 736: 0x00c9d810, 737: 0x00c9d830, 738: 0x00c9d850, 739: 0x00c9d870, 740: 0x00c9d890, 741: 0x00c9d8b0, 742: 0x00c9d8d0, 743: 0x00c9d8f0, 744: 0x00c9d910, 745: 0x00c9d930, 746: 0x00c9d950, 747: 0x00c9d970, 748: 0x00c9d990, 749: 0x00c9d9b0, 750: 0x00c9d9d0, 300: 0x00c8b9b0

## Stage
COMPLETE.

