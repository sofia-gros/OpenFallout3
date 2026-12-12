# S2-BATCH-MOPP-PEND-PASS — Status

Lane: S2-BATCH-MOPP-PEND-PASS
Task: snapshot build/test + flips for 2 MOPP rows (ledger-G308 line 54 VA 00e08470, line 56 VA 00e08a60) per RA-MOPP-PEND PASS.
Started: 2026-12-05 20:20 JST (dispatch)

## Stage log
- [20:20] Status file created. Reading RA record + ledger baseline.
- [20:2x] UNPROVEN-MARKER GATE PASSED: grep of S2-RA-MOPP-PEND-STATUS.md for the full marker list — all UNPROVEN verdicts attach to OTHER rows (00a86210, 00a86570, 00a87770 [MISMATCH], 00a882d0, G308 data row, 00e09640, 00451790, 00a89840, G312 data row). NONE attaches to 00e08470 or 00e08a60; both are PASS in the record. The one NON-BLOCKING seam in the record belongs to 00a89840 (not in scope).
- [20:2x] Pre-edit ledger read (own): ledger-G308.tsv (~/workspace/openfallout3/audit/chunks/) line 54 = 00e08470, line 56 = 00e08a60, both NF=8, field 5 = 関数がない未実装. Field-5 合格 count = 42 — matches coordinator baseline exactly.
- [20:2x] Audited code state identified: w26 lineage, worktree A:\Project\openfo3-s2-w26, branch port/s2-w26, audited commit 6748c185006ac082bf38f3fb7af4b580c86876cc (RA-MOPP-PEND audited the 6748c18 shape; the 00e08470/00e08a60 segments verified byte-identical 2b48305 -> 6748c18). Crate under test: fo3_physics.

## Baseline (coordinator-measured at dispatch)
- ledger-G308 = 42 合格; both rows currently 関数がない未実装 — VERIFIED by own pre-edit read (above).

## Tripwire (stated BEFORE the run)
- On-record lineage baseline at the SAME commit 6748c18 (S2-BATCH-24-MOPP-COMBINED): `cargo test -p fo3_physics` = **8 passed / 0 failed / 0 ignored** (lib unittests 7; tests/cell_unload_test.rs 1; doc-tests 0). Delta since: 0 (RA-MOPP-PEND was read-only; no code change to the lineage).
- Expected test-name list (from the 6748c18 tree, CK-MOPP-FIX5 scratch): lib.rs tests test_box_collider_conversion_and_raycast, test_character_controller_grounding_and_gravity, test_interaction_raycast_and_occlusion; **MOPP tests (src/mopp/mod.rs)**: trunc_conversion_rounds_toward_zero, carry_defect_conversion_matches_floor_outside_the_defect_bands, carry_defect_conversion_reproduces_the_negative_carry_defect, carry_defect_conversion_reproduces_the_tiny_negative_band; integration: cell_unload_removes_bodies_and_colliders_and_cycles_cleanly.
- Run must match exactly: total 8 passed, 0 failed, all 4 mopp:: tests present by name. Any other count or a missing name = stale binary -> STOP, no flip.
- Disclosure: no test in the crate directly invokes register_sub_stream / assemble_sub_node_into_chunks (grep-verified on the 6748c18 tree); the MOPP-named tests in the suite are the mopp/mod.rs conversion tests. Row coverage rests on RA-MOPP-PEND's binary arbitration; this batch is the build/test gate, same as S2-BATCH-24 at this HEAD.

- [20:2x] HEAD gate PASS on PC: A:\Project\openfo3-s2-w26 HEAD = 6748c185006ac082bf38f3fb7af4b580c86876cc (exact), branch port/s2-w26, status clean (0).
- [20:2x] Snapshot build launched windowless via WMI (PID 30284, RET=0): script A:\Project\openfo3-re\staging\s2batch-mopp-pend.ps1; lock A:\tmp\s2snap-w26-mopp-pend.lock; git archive of 6748c18 -> A:\tmp\s2snap-w26, mtimes reset to now, target A:\tmp\s2t-snap-w26, CARGO_BUILD_JOBS=2, cargo check + test --list + test -p fo3_physics. Log: A:\tmp\s2batch-mopp-pend.log.

## Telemetry
- Before build: RAM used 34.3%; GPU 43.94 C / util 7% / 1105 MiB; disk A: 74.66 GB free, C: 32.5 GB free (both >= 30 GB floor OK).

- [20:3x] Snapshot build/test DONE: LIVE_HEAD recorded 6748c185006ac082bf38f3fb7af4b580c86876cc; ARCHIVE_EXIT=0, EXTRACT_EXIT=0, FILE_COUNT=379, MTIMES_RESET done; CHECK_EXIT=0; TEST_EXIT=0. Warnings: 5 unused_mut at the CK-record locations (assembler.rs:1510/1529/2466, splitter.rs:62/1332) — pre-existing profile match. Compile lines confirm fo3_physics built fresh from A:\tmp\s2snap-w26 (not the live worktree).
- [20:3x] TRIPWIRE EXACT MATCH: lib 7 passed / 0 failed, integration 1 passed / 0 failed, doc 0 — total **8 passed / 0 failed / 0 ignored**, exactly the S2-BATCH-24 baseline at this commit. Test-name list contains all 4 MOPP tests: mopp::tests::trunc_conversion_rounds_toward_zero, mopp::tests::carry_defect_conversion_matches_floor_outside_the_defect_bands, mopp::tests::carry_defect_conversion_reproduces_the_negative_carry_defect, mopp::tests::carry_defect_conversion_reproduces_the_tiny_negative_band (plus the 3 lib.rs tests + cell_unload_removes_bodies_and_colliders_and_cycles_cleanly — full baseline list).
- [20:3x] FLIPS DONE: ledger-G308.tsv lines 54 (00e08470) and 56 (00e08a60), field 5 only -> 合格. Diff vs pre-edit copy: exactly 2 rows changed; all non-field-5 columns byte-identical file-wide; both rows NF=8 preserved; line count unchanged (62). Post-flip recount: **ledger-G308 = 44 合格** = 42 + 2 exactly, against BOTH the coordinator baseline and this lane's own pre-edit read.

## Telemetry (final)
- Before: RAM 34.3%, GPU 43.94 C / 7% / 1105 MiB, A: 74.66 GB, C: 32.5 GB.
- After build: RAM 32.0%, GPU 44.47 C / 6% / 1111 MiB, A: 72.92 GB, C: 32.49 GB. All floors OK, no anomaly. No tool result was flagged during this lane.

## Result
**PASS — COMPLETE.** Snapshot build/test at audited commit 6748c18 (w26): check exit 0, tests 8/0 with the exact baseline name list incl. all 4 MOPP tests. Exactly the 2 rows flipped; ledger-G308 42 -> 44.
Disclosure (carried from the tripwire section): the crate has no test that directly calls register_sub_stream / assemble_sub_node_into_chunks; the MOPP tests in the suite are the mopp/mod.rs conversion tests. The two rows' PASS rests on RA-MOPP-PEND's binary arbitration (shipped bodies 0xa882d0/0xa883e0/0xa867c0 contain no stream-sync calls / no fixup append); this batch supplied the build/test gate at the audited HEAD, same gate shape as S2-BATCH-24 at this commit.
