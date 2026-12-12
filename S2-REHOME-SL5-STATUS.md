# S2-REHOME-SL5-IMPL — STATUS / DELIVERABLE

Lane: S2-REHOME-SL5-IMPL (PC implementation)
Worktree: A:\Project\openfo3-s2-w40, branch port/s2-w40, base ba5800b6788139501347c110f84dfc5fdc4688bd
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl5/
Target dir: A:\tmp\s2t-w40 (private), CARGO_BUILD_JOBS=3

## COMMIT (recorded immediately after commit, Improvement #19)
**84f17a28bc632e82e5ef876115087e5de18e663d** on port/s2-w40
Parent: ba5800b6788139501347c110f84dfc5fdc4688bd (verified HEAD before editing; int6 re-verified untouched at ba5800b, clean, at end)
Diff stat: 1 file changed, 205 insertions(+), 0 deletions — crates/fo3_gamebryo_core/src/extra_data.rs only, purely additive. SHA-256 of transferred file verified equal PC/local (f3c5fd2e…).

## Implemented rows (7, keyed by type byte)
- L804 t29 (A*) ExtraFollower::new(vec![]) via new_for_type_29
- L811 t53 (A) ExtraDataValue35::new(0) via new_for_type_53
- L813 t27 (A*) ExtraRunOncePacks::new(vec![]) via new_for_type_27
- L830 t94 (A) ExtraDataValue5E::new(0) via new_for_type_94
- L834 t115 (A*) ExtraSayTopicInfoOnceADay::new(vec![]) via new_for_type_115
- L825 t120 (A) ExtraDataValue78::new(0) via new_for_type_120
- L826 t121 (A) ExtraRoom::new(0) via new_for_type_121
S1 traps honoured: 29→ExtraFollower (not ExtraDataValue29), 53→ExtraDataValue35 (not new_for_type_35/ExtraIntValue23), 120→ExtraDataValue78 (not new_for_type_78/ExtraByteData). No new variant, no payload_dword_at/set arm for 29/27/115, no existing body/arm/test modified. D-SL5-1 form change for 29/27/115 implemented per coordinator decision (empty-Vec inline member), flagged for fresh RA re-judgement as in the analysis.

## Test evidence
Scoped PC run in w40: cargo check -p fo3_gamebryo_core OK; cargo test -p fo3_gamebryo_core = **174 passed / 0 failed** (169 baseline + 5, exact expected). Filtered re-run `sl5_rehome`: 5 passed, 169 filtered out.
The 5 new tests (module sl5_rehome_tests):
1. member_and_container_ctor_tables_cover_every_row
2. every_member_ctor_builds_single_dword_entry
3. every_container_ctor_builds_empty_head_entry
4. member_ctor_names_are_keyed_by_decimal_type_byte
5. member_alloc_list_entries_hold_no_pointer_dword
Telemetry: before FreeRAM ~16.2 GB, A free 92.3 GB, C free 32.9 GB; after FreeRAM ~16.8 GB, A 91.4 GB, C 32.9 GB (all ≥30 GB floor). Pre-commit process check: no cargo/rustc running against w40.

## Stage log
- [x] Stage 0: early status written
- [x] Stage 1: worktree created via git clone --local of int6 (fallback plain clone + checkout -b after --branch failed on non-existent remote branch), HEAD == ba5800b, clean, git identity sofia-gros <sofiagros4@gmail.com> set
- [x] Stage 2: source inspection against analysis-verified int6/w27 copies (ctor family, getters, variant shapes/fields)
- [x] Stage 3: implementation — 7 ctors + sl5_rehome_tests (205 insertions, 0 deletions, locally diff-verified purely additive before transfer)
- [x] Stage 4: cargo check + test scoped PASS 174/0
- [x] Stage 5: commit 84f17a28bc632e82e5ef876115087e5de18e663d recorded
- [x] Stage 6: int6 untouched verified (HEAD ba5800b, clean); deliverable complete

## Deviations from analysis
- None in code/test content. Process note only: initial `git clone --local --branch port/s2-w40` failed because the branch does not exist upstream; fell back in the same command to plain local clone + `checkout -b port/s2-w40`, resulting state exactly as specified.
- Note: the combined check+test SSH invocation returned exit 1 from the PowerShell pipeline despite cargo check finishing and tests reporting 174/0; the filtered re-run (exit 0) confirmed all 5 sl5 tests by name. No code impact.
- No ledger edits, no flips (batch lane re-points after RA + CK).
