# S2-INT-16 — REHOME-GBGC integration into int6

Started: 2026-12-05 16:21 JST
Lane: S2-INT-16
Task: Merge w34 cap 788657548576c70451d1758ffe02f5c80d503638 (REHOME-GBGC, 77 rows) into A:\Project\openfo3-int6 branch port/int-20261205, smoke-test, record. No ledger edits, merge only.

## Stage 0 — Base verification + EXE-15 wait state
- Status: PASS
- int6 HEAD verified: 1cba3f1dd51b15842c0b723f1f064870b6e3eed9 (INT-15 final), branch port/int-20261205, tree clean (git status --porcelain empty)
- EXE-15 wait: PC process list checked twice (~16:21 and after 20s poll ~16:22-16:23 JST) — NO cargo/rustc processes running (NO_CARGO_RUSTC). No wait needed; EXE-15 build not running at merge time. Will re-check immediately before smoke build as instructed.
- w34 verified: HEAD 788657548576c70451d1758ffe02f5c80d503638, clean, log shows base 2a18c2c (INT-14)
- Telemetry before: RAM free 20.7 GB / 31.92 GB total; A: free 100.2 GB; C: free 30.87 GB (both >=30 GB floor)
- Batch record S2-BATCH-REHOME-GBGC-STATUS.md: PASS, snapshot 46 passed / 0 failed, re-point statement recorded
- Contained before: 4,882 (after INT-15). Expected after: 4,959 (+77)

## Stage 1 — Merge
- Status: PASS — CLEAN, no conflicts
- Fetch: git fetch A:\Project\openfo3-s2-w34 7886575...:refs/lanes/w34-rehome-gbgc, FETCH_EXIT=0, ref verified == 788657548576c70451d1758ffe02f5c80d503638
- Merge-base: 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51 (as predicted); w34 vs base = extra_data.rs +926/-0 only; int6 extra_data vs base = no diff (INT-14 is the base itself)
- Pre-merge re-check: NO_CARGO_RUSTC_PRE_MERGE
- Merge: git merge --no-ff refs/lanes/w34-rehome-gbgc, MERGE_EXIT=0, recursive strategy, 1 file +926/-0
- New HEAD: f28e94b43ee82ab03097cf9ede2d190a2ce5020e, tree clean

## Stage 2 — Smoke
- Status: PASS
- Script: A:\Project\openfo3-re\staging\int16-smoke.ps1 (ASCII-only, SHA-256 c797ada0a7b3dc51dd151f173bedd38e6aec1bca7678fcebea50f793961522f2, verified identical VM/PC); launched via WMI PID 28648 after a final NO_CARGO_PRE_SMOKE re-check; CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-int16. Log: A:\tmp\s2int16-smoke.log (copy in ~/workspace/openfallout3/step2-scratch-int16/s2int16-smoke.log)
- Telemetry before: RAM free 20.7/31.92 GB; A: 100.2 GB; C: 30.87 GB; GPU 37 C, 1591/8188 MiB
- Telemetry mid-run (poll at smoke end): RAM free 20.0 GB; A: 99.84 GB; C: 30.87 GB (all >=30 GB floor)
- CHECK_EXIT=0 — cargo check -p fo3_gamebryo_core clean
- TEST_EXIT=0 — cargo test -p fo3_gamebryo_core: **47 passed / 0 failed** (plus 0-test harness line ok)
  - Count note: brief expected 46 (=32+14), but INT-15's own recorded smoke (S2-INT-15-STATUS.md) shows fo3_gamebryo_core was **33 passed** at INT-15, not 32 (32 was the count at the 2a18c2c base, where the w34 snapshot's 46 was measured). 33 + 14 = 47 exactly. Verified by name-list diff: merged tree = INT-15's 33 (incl. mobile_object::tests::mobile_object_field, added by INT-15's GEN-ACC-1R merge) + the 14 gb_gc_rehome_tests.
  - All 14 gb_gc_rehome_tests present BY NAME, each ok: entry_table_covers_every_row; remove_table_covers_every_row; every_entry_accessor_returns_planted_entry; every_entry_accessor_returns_none_when_type_absent; every_remove_accessor_removes_only_its_type; remove_clears_presence_flag_even_when_entry_absent; remove_walks_chain_without_presence_flag_gate; remove_first_duplicate_still_clears_presence_flag; ctor_tables_cover_every_row; every_noarg_ctor_builds_zeroed_entry; every_arg_ctor_stores_its_argument; constructed_entries_are_found_by_lookup; new_variant_types_round_trip_through_list; teleport_ctor_row_is_not_claimed
- No failures, no code edits — merge only, as briefed. No ledger edits.

## EXE-15 observation (for parent / EXE-15 lane)
- At all three pre-merge / pre-smoke checks (~16:21, ~16:22, ~16:23 JST) NO cargo/rustc was running on the PC.
- In the poll immediately after my smoke finished (smoke END 16:23:02 JST), a NEW build was running: cargo build --release -p fo3_viewer against A:\Project\openfo3-int6 (rustc on fo3_render / fo3_script) — i.e. the EXE-15 build started between ~16:22 and ~16:24 JST, AFTER the INT-16 merge (f28e94b) had landed. It did not overlap the merge; it will compile the merged tree. EXE-15 lane should confirm its exe corresponds to HEAD f28e94b (or re-run if it intended the pre-merge 1cba3f1 tree).

## Final state
- int6 HEAD: **f28e94b43ee82ab03097cf9ede2d190a2ce5020e** (merge of 1cba3f1 + 7886575), branch port/int-20261205, tree clean (verified after smoke)
- Contained: 4,882 + 77 = **4,959** (Ledger-S001 line 685 stays w27-basis, NOT contained, unchanged)
- Local commit only, NO push
- Telemetry after: A: 99.82 GB; C: 30.87 GB

## Log
- 16:21 JST: status file written; int6 HEAD/clean verified; EXE-15 not running (check 1)
- ~16:22 JST: EXE-15 not running (check 2, after 20 s poll); telemetry OK; w34 HEAD verified
- ~16:23 JST: fetch + merge-base verified; pre-merge cargo re-check clean; merge clean, HEAD f28e94b
- ~16:23 JST: pre-smoke cargo re-check clean; smoke launched, CHECK_EXIT=0, TEST_EXIT=0, 47/0; EXE-15 fo3_viewer build first observed running after smoke end
- Final: int6 clean at f28e94b; contained 4,959 recorded

## Notes
- Owner pre-authorization noted (git/build/test on project worktrees, 2026-11-26 / 2026-12-04).
- Local commits only, NO push.
