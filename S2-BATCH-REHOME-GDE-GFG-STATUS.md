# S2-BATCH-REHOME-GDE-GFG — STATUS (PC snapshot verification + flip-basis re-point, 31 rows)

Lane: S2-BATCH-REHOME-GDE-GFG (PC-side snapshot build/test; NO code changes, NO ledger edits)
Started: 2026-12-05 16:41 JST
Target commit: 49fef2a57cba286249d8a78e405dfc25618ba6f4 on port/s2-w35 (extra_data.rs +836/-0, blob 9c53fd90ebc8eb4bfee5cb0107b3afe98749251a)
Evidence: IMPL @ 49fef2a (S2-REHOME-GDE-GFG-IMPL-STATUS.md); RA 31/32 PASS, 1 FAIL line 277 (S2-RA-REHOME-GDE-GFG-STATUS.md); CK PASS exit 0, 0 warnings in changed file (S2-CK-REHOME-GDE-GFG-STATUS.md)

## Scope
- Snapshot-verify commit 49fef2a from a `git archive` snapshot in NEW dir A:\tmp\s2snap-w35, target A:\tmp\s2t-snap-w35 (NEVER the live worktree), per Improvement #20 + Window-21 hardening.
- Run cargo check -p fo3_gamebryo_core, then FULL cargo test -p fo3_gamebryo_core.
- TRIPWIRE: expected 69 passed / 0 failed (47 int6 baseline + 22 gd_ge_gf_gg_rehome_tests), and all 22 re-home test names must appear in the log. Any other total = STOP, no re-point.
- Re-point (RECORD only, no ledger edits): the 31 RA-passed rows now stand on commit 49fef2a. Line 277 (FAIL) does NOT re-point; stays on w27 basis @ 1479609.
- Verify ledger-S001 合格 count UNCHANGED (187) before and after.

## Stages
- [x] Stage 0: early status file (this file)
- [x] Stage 1: gate grep on RA record (below); ledger pre-count verified = 187 合格 (audit/chunks/ledger-S001.tsv, 844 lines; all 32 batch rows already 合格)
- [x] Stage 2: PC telemetry + snapshot extraction (lock file, mtime reset, prepared .ps1, SHA-256 recorded)
- [x] Stage 3: cargo check + full cargo test on snapshot; tripwire verification — PASS (below)
- [x] Stage 4: ledger post-count checked (DIFFERS — external concurrent flips, reported below; this lane made NO ledger edits); re-point statement recorded; lock removed

## Gate grep (standing gate rule) — result
Command: grep -n -i -E "unproven|modelled|modeled|disclosed|not element-proven|spot-check only|recorded-not-claimed|residual risk|could not be isolated|not isolated|risk named" on S2-RA-REHOME-GDE-GFG-STATUS.md
Result: exactly ONE hit — line 57, the word "unmodelled" (contains "modelled") in the G-E type-55 paragraph: "canon's +0x11..+0x13 are undefined and unmodelled". Context: those are UNDEFINED padding bytes of the canon type-55 ctor (0x41dd00); every DEFINED store is reproduced in-model, the standalone ctor row is NOT claimed, and RA judged the row PASS with seam S4 NON-BLOCKING. The hit does not describe any of the 31 rows' proven elements as unproven/modelled — it names canon-undefined bytes that carry no trace. No other gate word appears anywhere in the RA record. Seams S1-S4/S6-S8 are explicitly NON-BLOCKING with reasons in the RA record; S5 is BLOCKING for line 277 only, and line 277 is excluded from this re-point.
Gate verdict: the 31 RA-PASS rows are enumerated as fully proven; re-point may proceed for those 31 rows only, contingent on the snapshot tripwire.

## Build
- Prepared script: A:\Project\openfo3-re\staging\s2snap-w35-batch-rehome-gde-gfg.ps1 (ASCII-only, 2126 bytes), SHA-256 = 281d83dfc33732217e979e7ef52c59f34bc7687168ede10501af1fd1b1ad3126 (PC Get-FileHash matches local sha256sum).
- PC pre-telemetry (16:44 JST): FreeRAM 20.6 GB; A: 97.95 GB free; C: 30.86 GB free (above 30 GB floor; nothing build-related written to C:); GPU 36.87 C; cargo = C:\Users\metal\.cargo\bin\cargo.exe; no cargo/rustc processes running.
- PC note: openfo3-s2-w35 HEAD has advanced to 57c1c11 (successor G-H commit on top of 49fef2a). Commit 49fef2a verified present; `git ls-tree 49fef2a crates/fo3_gamebryo_core/src/extra_data.rs` = blob 9c53fd90ebc8eb4bfee5cb0107b3afe98749251a (exact). The snapshot is taken by `git archive` of the NAMED commit 49fef2a, so HEAD movement does not affect it.
- Snapshot script run on PC (one failed launch attempt first: a trailing `;` in the ssh command was absorbed into the -File path and PowerShell refused it — script never ran; relaunched cleanly, no side effects). Summary (A:\tmp\s2snap-w35-summary.txt): GIT_ARCHIVE_EXIT=0, TAR_EXTRACT_EXIT=0, MTIMES_RESET=done, CONFLICTING_CARGO_AGAINST_SNAPSHOT=0, CHECK_EXIT=0, TEST_EXIT=0, LOCK_REMOVED=done (lock verified absent afterwards).
- Telemetry: before FreeRAM 20.17 GB / A: 97.96 GB / C: 30.86 GB / GPU 36.84 C; mid FreeRAM 19.91 GB / A: 97.83 GB / C: 30.86 GB / GPU 36.95 C; after FreeRAM 19.81 GB / A: 97.52 GB / C: 30.86 GB / GPU 36.95 C. C: never touched by the build (stayed 30.86 GB, above the 30 GB floor).
- Snapshot identity: `git hash-object` on the snapshot's crates/fo3_gamebryo_core/src/extra_data.rs = 9c53fd90ebc8eb4bfee5cb0107b3afe98749251a — exact match to the committed blob at 49fef2a.
- cargo check -p fo3_gamebryo_core: exit 0 (finished 13.99s); 0 mentions of extra_data in the check log (0 warnings in the changed file).
- cargo test -p fo3_gamebryo_core (FULL crate suite): exit 0 — **69 passed / 0 failed** (unit) + doc-tests 0 passed / 0 failed.

## Tripwire verification — PASS
Expected 69 passed / 0 failed (47 int6 baseline + 22 gd_ge_gf_gg_rehome_tests): EXACT MATCH.
All 22 re-home test names present in A:\tmp\s2snap-w35-test.log, each "... ok" (counted programmatically = 22): field_ref_table_covers_every_row; every_field_ref_points_at_payload_dword_zero; every_field_ref_returns_none_when_type_absent; field_ref_lookup_walks_past_nonmatching_entries; field_ref_respects_presence_flag_gate; set_or_create_table_covers_every_row; every_setter_creates_entry_with_value_when_absent; every_setter_appends_created_entry_at_tail; every_setter_overwrites_existing_entry_in_place; every_setter_with_zero_removes_entry; type_55_created_entry_has_zeroed_second_dword; branched_accessor_table_covers_every_row; every_branched_accessor_returns_planted_field_value; every_branched_accessor_returns_zero_when_type_absent; remove_if_present_table_covers_every_row; every_remove_if_present_removes_only_its_type; remove_if_present_does_nothing_when_type_absent; remove_if_present_respects_presence_flag_gate; remove_if_present_removes_first_duplicate_and_clears_flag; new_variant_types_round_trip_through_mut_and_read_paths; pointer_payloads_have_no_mutable_dword_projection; excluded_gd_types_are_not_claimed.
Note (per brief): the snapshot @ 49fef2a contains the defective line-277 arm; its covering test is self-consistent and passes — expected, and it does NOT block the 31 rows; line 277 is simply excluded from the re-point below.

## Ledger count check — DIFFERS, external cause (this lane made NO ledger edits)
- Pre-run (this lane, before the snapshot build): ledger-S001 (audit/chunks/ledger-S001.tsv, 844 lines) = **187 合格**; all 32 batch rows already 合格.
- Post-run: **217 合格** (844 lines, unchanged line count) — delta +30.
- This lane never wrote to the ledger (read-only counts only). The ledger file's mtime is 2026-12-05 16:43:12 JST, during this lane's build, and the concurrent lane S2-BATCH-GEN-S001-GI-GM updated its status at the same minute — the +30 is that parallel batch lane's own flips landing mid-run, not this lane's doing.
- All 32 rows of THIS batch (incl. line 277) verified still 合格 after the run; none of this lane's rows changed state. The re-point below is a record in this status file only, exactly as briefed.

## RE-POINT STATEMENT (recorded verbatim, as instructed)
The 31 rows (ledger-S001 lines — G-D: 390, 402, 413, 415, 416 [NOT 277]; G-E: 384, 396, 398, 401, 433, 443, 449, 451, 453, 455; G-F: 346, 351, 352, 355, 356, 357, 358, 562; G-G: 524, 563, 564, 566, 587, 598, 599, 601) now stand on commit 49fef2a (int6 model) as their verification basis; line 277 stays on the w27 basis @ 1479609 pending its fix; G-D lines 405/410/417/418 stay on the w27 basis @ 1479609 (excluded types 83/84/132/133); the deferred lines 276/279/468/579 stay on the w27 basis @ 333da37 and line 685 on the w27 basis @ 7319068.

## RESULT: PASS
Snapshot check + full test green at the exact tripwire (69/0, all 22 re-home tests present and ok), gate grep recorded (one non-blocking hit on canon-undefined bytes), 31 rows re-pointed to 49fef2a57cba286249d8a78e405dfc25618ba6f4 as a record in this file. Line 277 NOT re-pointed (RA FAIL; stays on w27 @ 1479609). No code changes, no ledger edits, no pushes.
