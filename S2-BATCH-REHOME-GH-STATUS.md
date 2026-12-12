# S2-BATCH-REHOME-GH — STATUS (PC snapshot verification + flip-basis re-point, 14 rows)

Lane: S2-BATCH-REHOME-GH (PC-side snapshot build/test; NO code changes, NO ledger edits)
Started: 2026-12-05 16:43 JST
Target commit: 57c1c11a409f5b479e5a1ce8c33134cc697bbd6f on port/s2-w35 (extra_data.rs +446/-0, blob fc9b731d31038caf4a46ad695432a8270783df9f)
Evidence: IMPL @ 57c1c11 (S2-REHOME-GH-IMPL-STATUS.md); RA PASS 14/14 (S2-RA-REHOME-GH-STATUS.md); CK PASS exit 0, 0 warnings in changed file, blob fc9b731d exact (S2-CK-REHOME-GH-STATUS.md)

## Scope
- Snapshot-verify commit 57c1c11 from a `git archive` snapshot in A:\tmp\s2snap-w35, target A:\tmp\s2t-snap-w35 (NEVER the live worktree), per Improvement #20 + Window-21 hardening.
- SERIALIZATION: lane S2-BATCH-REHOME-GDE-GFG is using the same snapshot dir (commit 49fef2a) under lock s2snap-w35.batch-rehome-gde-gfg.lock. WAIT until that lock is absent before taking own lock (s2snap-w35.batch-rehome-gh.lock); remove own lock on completion.
- Run cargo check -p fo3_gamebryo_core, then FULL cargo test -p fo3_gamebryo_core.
- TRIPWIRE: expected 82 passed / 0 failed (69 at 49fef2a + 13 GH re-home tests), and all 13 GH test names must appear in the log. Any other total = STOP, no re-point.
- Re-point (RECORD only, no ledger edits): the 14 rows now stand on commit 57c1c11. Verify ledger-S001 合格 count UNCHANGED by this lane (read before and after; another batch may legitimately raise 187 -> 217; count must never decrease).

## Stages
- [x] Stage 0: early status file (this file)
- [x] Stage 1: gate grep on RA record (below); ledger pre-count = 217 (see below)
- [x] Stage 2: sibling lock already absent (its run DONE, lock removed); PC telemetry + snapshot extraction done (own lock taken and removed by the script, mtime reset done)
- [x] Stage 3: cargo check + full cargo test on snapshot; tripwire verified (below)
- [x] Stage 4: ledger post-count = 217, unchanged; re-point statement recorded (below); own lock removed (summary LOCK_REMOVED=done, Test-Path lock = False)

## Gate grep (standing gate rule) — result
Command: grep -n -i -E "unproven|modelled|modeled|disclosed|not element-proven|spot-check only|recorded-not-claimed|residual risk|could not be isolated|not isolated|risk named" on S2-RA-REHOME-GH-STATUS.md
Result: NO MATCHES (GATE_GREP_NO_MATCHES). No gate word appears anywhere in the RA record. Seams J1 (S1/S3/S6) and J2 are explicitly judged NON-BLOCKING with reasons in the RA record. All 14 rows are enumerated PASS in the RA per-row table.
Gate verdict: the 14 RA-PASS rows are enumerated as fully proven; re-point may proceed, contingent on the snapshot tripwire.

## Ledger pre-count
- File: audit/chunks/ledger-S001.tsv (844 lines incl. header). Verdict-column count before this lane's run: 合格 = 217 (関数がない未実装 543, 現代化層 79, 関数あるが中身が違う 4). Note: the sibling BATCH-GEN-S001-GI-GM raise from 187 to 217 had already landed before this lane's first reading; this lane makes no ledger edits, so any change is not this lane's.

## Build
- Sibling-lock wait: NONE needed at check time (16:47 JST) — A:\tmp\s2snap-w35-summary.txt (sibling lane) already reads DONE with LOCK_REMOVED=done, its test log shows 69 passed / 0 failed for 49fef2a, and no s2snap-w35*.lock file or cargo/rustc process was present. PC pre-telemetry (16:46 JST): FreeRAM 21.1 GB (21583844 KB), A: free 104,716,095,488 B (~97.5 GiB), C: free 33,133,584,384 B (~30.86 GiB, above 30 GB floor; nothing build-related written to C:), GPU 36.79 C.
- Prepared script: A:\Project\openfo3-re\staging\s2snap-w35-batch-rehome-gh.ps1 (ASCII-only, 2120 bytes), SHA-256 = 43072684062059ea7ef1c7706f79e235c761cb57d96f244db8b44dd990f96b1e (PC Get-FileHash matches local sha256sum).
- RUNNING since ~16:50 JST: snapshot script on PC — git archive 57c1c11 -> A:\tmp\s2snap-w35 (lock A:\tmp\s2snap-w35.batch-rehome-gh.lock written before extraction; all extracted mtimes reset to now), CARGO_TARGET_DIR=A:\tmp\s2t-snap-w35, CARGO_BUILD_JOBS=2, then cargo check + full cargo test -p fo3_gamebryo_core; logs A:\tmp\s2snap-w35-gh-check.log / s2snap-w35-gh-test.log / s2snap-w35-gh-summary.txt.
- DONE (~16:52 JST): summary A:\tmp\s2snap-w35-gh-summary.txt reads: GIT_ARCHIVE_EXIT=0, TAR_EXTRACT_EXIT=0, MTIMES_RESET=done, CONFLICTING_CARGO_AGAINST_SNAPSHOT=0, CHECK_EXIT=0, TEST_EXIT=0, LOCK_REMOVED=done, DONE. Telemetry: before FreeRAM 20.59 GB / A: 97.52 GB / C: 30.91 GB / GPU 36.62 C; mid FreeRAM 20.53 GB / A: 97.79 GB / C: 30.91 GB / GPU 36.59 C; after FreeRAM 20.32 GB / A: 97.51 GB / C: 30.86 GB / GPU 36.54 C (C: stayed above the 30 GB floor; nothing build-related written to C:). Logs copied to ~/workspace/openfallout3/step2-scratch-batch-rehome-gh/ (test.log / check.log / summary.txt).

## Snapshot results + tripwire
- cargo check -p fo3_gamebryo_core (snapshot of 57c1c11): exit 0.
- cargo test -p fo3_gamebryo_core (FULL crate suite, snapshot): **82 passed / 0 failed** (doc-tests 0) — exactly the expected total (69 at 49fef2a + 13 GH re-home tests). TRIPWIRE PASS.
- All 13 GH test names appear in the test log, each ending "... ok": compare_tables_cover_every_row; every_dword_compare_matches_on_equal_payload; every_dword_compare_differs_on_unequal_payload; every_compare_differs_when_other_absent_or_wrong_kind; every_compare_differs_when_receiver_type_differs; every_float_compare_matches_on_equal_value; every_float_compare_differs_on_unequal_value; every_float_compare_treats_signed_zeroes_as_equal; every_float_compare_differs_on_nan; float_projection_exposes_typed_field_for_every_float_kind; compare_differs_when_both_entries_share_a_non_kind_type; rank_payload_dword_projects_through_new_arm; dword_projection_unchanged_for_float_kinds. TRIPWIRE (names) PASS.

## Ledger post-count
- audit/chunks/ledger-S001.tsv verdict-column count after this lane's run: 合格 = 217 — UNCHANGED from the pre-count (217), never decreased. This lane made no ledger edits. All 14 re-point rows individually verified 合格 in the ledger (lines 693, 695, 697, 699, 713, 738, 791, 704, 705, 709, 711, 715, 787, 788).

## Re-point statement (RECORD only — no ledger edits, rows already 合格)
The 14 rows (ledger-S001 lines 693, 695, 697, 699, 713, 738, 791 [G-H1] and 704, 705, 709, 711, 715, 787, 788 [G-H2]) now stand on commit 57c1c11 (int6 lineage model) as their verification basis, superseding the w27 basis @ 171e008.

## Verdict
**PASS** — snapshot check/test green at the exact tripwire total, gate grep clean, re-point recorded for all 14 rows. No code changes, no ledger edits, no pushes by this lane. Own lock removed.
