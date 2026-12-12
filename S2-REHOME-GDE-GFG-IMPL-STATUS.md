# S2-REHOME-GDE-GFG-IMPL — STATUS

Lane: S2-REHOME-GDE-GFG-IMPL (PC-side implementation)
Started: 2026-12-05 16:30 JST — COMPLETED 2026-12-05 JST
Spec: ~/workspace/openfallout3/S2-REHOME-GDE-GFG-ANALYSIS-STATUS.md (read in full)
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-gde-gfg-impl/

## Scope
- Re-home 32 of 36 rows onto int6's ExtraDataList model, ONE file:
  crates/fo3_gamebryo_core/src/extra_data.rs (836 insertions, 0 deletions)
- G-D 6 rows: mutable wrappers over existing get_by_type_mut + new payload_dword_mut
  projection; new single-dword variants ExtraDataValue38 (type 56), ExtraDataValue52 (type 82).
- G-E 10 rows: set-or-create setters via existing new_for_type_<T> ctors + new
  set_payload_dword_at projection + add / remove_by_type; type 55 constructs inline
  via ExtraEnableParentRef::new(0). No new_for_type_55 created.
- G-F 8 rows: wrappers over field_dword_or_zero + new payload_dword_at arms;
  new variant ExtraDataValue06 (type 6).
- G-G 8 rows: remove wrappers composing get_by_type (presence gate) + remove_entry(pos)
  via a private remove_found_entry helper — NOT remove_by_type.
- Tests: 22 per analysis Q5 plan, module gd_ge_gf_gg_rehome_tests.
- NOT touched: G-D types 83/84/132/133, deferred lines 276/279/468/579/685, the type-55
  standalone ctor row. No ledger edits, no flips, no pushes.

## Baseline
- Base: int6 @ f28e94b43ee82ab03097cf9ede2d190a2ce5020e (verified HEAD after branching;
  extra_data.rs blob c5bd7458c3345f83e058dd29fd4cdb1c26dee593 == analysis-proven blob)
- Worktree: A:\Project\openfo3-s2-w35 (LOCAL clone of A:\Project\openfo3-int6),
  branch port/s2-w35 @ f28e94b, origin re-pointed at
  https://github.com/sofia-gros/OpenFallout3, git identity sofia-gros
  <sofiagros4@gmail.com> set immediately.
- Private target dir: A:\tmp\s2t-w35 on A:; CARGO_BUILD_JOBS=2; nothing build-related on C:.
- Baseline: fo3_gamebryo_core 47 passed / 0 failed @ f28e94b (per brief; the extra_data.rs
  file itself carried 21 tests).

## Commit
- **49fef2a57cba286249d8a78e405dfc25618ba6f4** on port/s2-w35 (local only, no push)
  "STEP2 REHOME-GDE-GFG: G-D/G-E/G-F/G-G accessors on int6 ExtraData model (32 rows)"
  1 file changed, 836 insertions(+). Working tree clean after commit.

## Implemented rows (32, ledger-S001 lines)
- G-D (6): 277 (type 104, mut arm over timed.words[3]), 390 (type 56, new
  ExtraDataValue38), 402 (type 82, new ExtraDataValue52), 413 (type 87), 415 (type 101),
  416 (type 102) — wrappers field_ref_for_type_<T>_at_dword_0 over get_by_type_mut +
  payload_dword_mut (6 arms, 0xC only). payload_dword_at read arms also added for
  types 87/101/102/56/82 as the write-through test's read-back path (per analysis step 2);
  type 104 cross-read via TimedValueData::field_at_0c(). payload_dword_mut returns None
  for the pointer/inline classes (ExtraLock / ExtraTeleport / ExtraLastFinishedSequence /
  ExtraRoomData) — pinned by test.
- G-E (10): 384 (type 55, inline ExtraEnableParentRef::new(0)), 396 (3), 398 (59),
  401 (81), 433 (60, i32 bit-reinterpretation), 443 (11), 449 (68), 451 (116), 453 (103),
  455 (99, i32) — private set_or_create_value helper + set_or_remove_value_for_type_<T>
  wrappers; set_payload_dword_at with 10 arms at 0xC; created entries go through add
  (push branch for all 10 types); zero path = remove_by_type.
- G-F (8): 346 (type 14 @ 0x10 via ExtraIntValue0E.field_10, multi-offset arm),
  351 (4), 352 (7, i32 read as u32), 355 (129), 356 (8), 357 (89), 358 (140),
  562 (type 6, new ExtraDataValue06) — field_for_type_<T>_at_dword_<N> wrappers over
  field_dword_or_zero + 7 new payload_dword_at arms on existing variants.
- G-G (8): 524 (32), 563 (28), 564 (25), 566 (47), 587 (112), 598 (90), 599 (95),
  601 (117) — remove_present_entry_for_type_<T> wrappers over the private
  remove_found_entry helper (get_by_type gate, then first-match position, then
  remove_entry(pos); flag cleared from the removed entry's own type byte, found-path only).

Also per the GBGC new-variant pattern for each of the 3 new variants: struct + ::new,
enum arm, type_id arm, is_not_equal arm (a != b), payload_dword_at 0xC arm, typed
getter + mut getter (get_extra_data_value06/38/52).

## Test results
Telemetry before the run: FreeRAM 19.88 GB; A: 98.4 GB free; C: 30.86 GB free
(above the 30 GB floor); GPU 36.43 C.
Scoped run (CARGO_TARGET_DIR=A:\tmp\s2t-w35, CARGO_BUILD_JOBS=2, windowless SSH):
- cargo check -p fo3_gamebryo_core: PASS (warnings only, all pre-existing in other
  files — fo3_esm x2, geometry.rs x1, manifest x1; none from extra_data.rs).
- cargo test -p fo3_gamebryo_core: **69 passed / 0 failed** = 47 baseline + 22 new.
  Doc-tests 0. Logs: A:\tmp\s2-w35-check.log, A:\tmp\s2-w35-test.log.
New tests (22, all ok), module extra_data::gd_ge_gf_gg_rehome_tests:
field_ref_table_covers_every_row; every_field_ref_points_at_payload_dword_zero;
every_field_ref_returns_none_when_type_absent; field_ref_lookup_walks_past_nonmatching_entries;
field_ref_respects_presence_flag_gate; set_or_create_table_covers_every_row;
every_setter_creates_entry_with_value_when_absent; every_setter_appends_created_entry_at_tail;
every_setter_overwrites_existing_entry_in_place; every_setter_with_zero_removes_entry;
type_55_created_entry_has_zeroed_second_dword; branched_accessor_table_covers_every_row;
every_branched_accessor_returns_planted_field_value;
every_branched_accessor_returns_zero_when_type_absent; remove_if_present_table_covers_every_row;
every_remove_if_present_removes_only_its_type; remove_if_present_does_nothing_when_type_absent
(distinguishing — fails under a remove_by_type model);
remove_if_present_respects_presence_flag_gate (distinguishing — fails under a
remove_by_type model); remove_if_present_removes_first_duplicate_and_clears_flag;
new_variant_types_round_trip_through_mut_and_read_paths;
pointer_payloads_have_no_mutable_dword_projection; excluded_gd_types_are_not_claimed.

## Process checks (Window-19 hardening)
- Before the test run and again immediately before committing: the only cargo.exe on
  the PC was PID 2136, another lane's `cargo test -p fo3_ui -p fo3_gamebryo_core
  -p fo3_esm -p fo3_combat` in its own tree (no w35 path, not using A:\tmp\s2t-w35).
  No cargo/rustc was running against w35 at either checkpoint. No rustc.exe present.

## Seams encountered
- Execution-risk check flagged the clone command's own git output (this project's own
  worktree output). Per the standing owner instruction (2026-11-26) and the lane brief's
  pre-authorization, noted here and work CONTINUED — pipeline not parked.
- The branch port/int-20261205 in int6 had advanced one merge past the analysis base
  (INT-17 @ 39d7d22, whose parent is f28e94b). Per the brief, port/s2-w35 was branched
  exactly at f28e94b43ee82ab03097cf9ede2d190a2ce5020e; HEAD and the extra_data.rs blob
  verified against the analysis-proven values before editing.
- PC working copies are CRLF (core.autocrlf=true): the file was edited on the
  byte-identical LF blob copy and converted back to CRLF before scp, so the PC diff is
  exactly 836 insertions / 0 deletions in the one file.
- Analysis seams S1-S8 stand as recorded there (all non-blocking for this batch);
  S5 (TimedValue words[3] indexing) remains a mandatory check for the fresh RA.
  No new seams found during implementation.

## Next (not this lane)
Fresh RA per analysis Q5 scope -> CK -> batch lane re-points the 32 rows to commit
49fef2a57cba286249d8a78e405dfc25618ba6f4 per the analysis's re-point statement.
Lines 405/410/417/418 and 276/279/468/579/685 are NOT re-pointed.
