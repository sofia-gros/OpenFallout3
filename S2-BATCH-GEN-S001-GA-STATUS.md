# S2-BATCH-GEN-S001-GA — STATUS

Lane: S2-BATCH-GEN-S001-GA (OpenFallout3 STEP 2, PC snapshot batch)
Scope: build/test commit 333da37 on branch port/s2-w27 (worktree A:\Project\openfo3-s2-w27),
crate fo3_gamebryo_core, from a git-archive snapshot; on PASS flip exactly the 54
ledger-S001 rows listed in S2-GEN-S001-GA-IMPL-STATUS.md (field 5 only -> 合格).
Scratch: ~/workspace/openfallout3/step2-scratch-batch-gen-s001-ga/
Only ledger edit allowed: field 5 of the 54 named lines in audit/chunks/ledger-S001.tsv.

## Baseline counts (verified 2026-12-05 15:2x JST, recounted from raw TSV)
- ledger-S001.tsv: 844 lines (incl. header), all NF=8.
- Pre-flip verdict census: 合格 2 / 関数がない未実装 758 / 関数あるが中身が違う 4 / 現代化層 79 (+header).
- 合格 == 2 matches the mandatory pre-count (BATCH-GEN-ACC-1 lines 165/204). Gate OK.
- Pre-flip copy saved: step2-scratch-batch-gen-s001-ga/ledger-S001-preflip.tsv

## Evidence chain (on record)
- IMPL S2-GEN-S001-GA-IMPL-STATUS.md: commit 333da37, 54 rows, 6 extra_data tests scoped PASS.
- RA S2-RA-GEN-S001-GA-STATUS.md: PASS all 54 rows; lookup seam PASS (non-blocking);
  two non-blocking observations on add_entry / payload_dword.
- CK S2-CK-GEN-S001-GA-STATUS.md: VM cargo check PASS.

## Unproven-marker gate
- Grep hits in RA: "as modelled" (line 60), "unmodelled cache/lock" (line 87) — both
  refer solely to the lookup seam, which RA explicitly judged PASS (non-blocking) with
  full callee disassembly + cache-equivalence proof. NON-BLOCKING class per brief.
- Grep hits in IMPL: "Modelled inside extra_data.rs" (line 45), "not modelled" re TLS
  cache/global lock (line 50) — same seam, same NON-BLOCKING class.
- No other hits (unproven / disclosed / spot-check only / residual risk / not isolated /
  recorded-not-claimed / etc.) in either file. GATE: PASS, flip not blocked.

## Flip-target verification
- Parsed 54 rows from IMPL table; each ledger line's VA asserted == list VA: 54/54 OK;
  each row's current verdict == 関数がない未実装: 54/54 OK. List saved to scratch flip-rows.txt.
- Extra_data test names (from committed extra_data.rs, via CK scratch tree):
  accessor_table_covers_every_row, every_accessor_returns_planted_field_value,
  every_accessor_returns_zero_when_type_absent, lookup_walks_past_nonmatching_entries,
  presence_flag_gates_the_lookup, type_beyond_lookup_flag_limit_is_absent (6 tests).

## Telemetry / staging
- Before build (2026-12-05 ~15:24 JST): RAM free 64.8%, A: free 106.2 GB, C: free 30.9 GB
  (both >= 30 GB floor), GPU temp ~40 C — no anomaly.
- Full commit verified on PC: 333da379853274e0041cec8c7e41f6c625826029 (git rev-parse 333da37).
- No foreign lock in A:\tmp; own lock A:\tmp\s2snap-w27.batch-gen-s001-ga.lock written BEFORE extraction.
- Snapshot script: step2-scratch-batch-gen-s001-ga/batch-gen-s001-ga.ps1, ASCII-only,
  SHA-256 9bbf4f0a0f0a521bf6a4cb7a7803e689c9eaf239711e88b2bc5145bc15857485, scp to
  A:\Project\openfo3-re\staging\ (SCP_OK, options inline+quoted).
- Launched detached via WMI Win32_Process.Create: PID 20248 RC=0.
  Snapshot build ran 2026-12-05T15:21:52–15:21:58+09:00 (main log START/END):
  archive 333da37 -> A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, CARGO_BUILD_JOBS=3;
  logs A:\tmp\batch-gen-s001-ga-{main,check,test}.log, done marker "DONE test_exit=0".
  In-script telemetry repeats: RAM_FREE_PCT=64.8, A_FREE_GB=106.2, C_FREE_GB=30.9.

## Build/test result (TRIPWIRE PASS)
- Main log: ARCHIVE_EXIT=0, TAR_EXIT=0, MTIMES_RESET, CHECK_EXIT=0, TEST_EXIT=0.
- cargo check -p fo3_gamebryo_core: exit 0 (Finished 3.76s; only pre-existing manifest
  warnings slotmap/thiserror).
- cargo test -p fo3_gamebryo_core: exit 0; totals 15 passed / 0 failed / 0 ignored
  (lib unittests) + 0 doc-tests. Test log shows "Compiling fo3_gamebryo_core
  (A:\tmp\s2snap-w27\...)" — snapshot binary is the subject commit, not stale.
- All 6 extra_data tests present BY NAME in test log, all ok:
  extra_data::tests::accessor_table_covers_every_row,
  extra_data::tests::every_accessor_returns_planted_field_value,
  extra_data::tests::every_accessor_returns_zero_when_type_absent,
  extra_data::tests::lookup_walks_past_nonmatching_entries,
  extra_data::tests::presence_flag_gates_the_lookup,
  extra_data::tests::type_beyond_lookup_flag_limit_is_absent.
  (accessor_table_covers_every_row is the table-driven test over all 54 (type, disp) pairs.)
- Logs copied to scratch: batch-gen-s001-ga-{main,check,test}.log (+ .txt UTF-8 conversions).
- Lock A:\tmp\s2snap-w27.batch-gen-s001-ga.lock: removed on completion — verified LOCK_EXISTS=False.

## Ledger flip (ONLY edit by this lane)
- Flipped field 5 -> 合格 on exactly the 54 lines: 273, 274, 275, 276, 279, 280, 281,
  283, 284, 285, 293, 294, 295, 316, 343, 360, 363, 364, 365, 371, 373, 379, 380, 383,
  395, 397, 399, 400, 403, 420, 421, 422, 424, 427, 429, 432, 439, 440, 442, 444, 448,
  450, 452, 454, 456, 468, 471, 475, 489, 498, 579, 582, 584, 588 (VAs per flip-rows.txt,
  each asserted against the IMPL list before editing).
- Count sequence: ledger-S001 合格 = 2 before flip -> exactly 56 after flip.
- Byte-diff vs pre-flip copy (ledger-S001-preflip.tsv): exactly 54 lines changed,
  field 5 only on every changed line, all 844 lines still NF=8.
- Post-flip census: 合格 56 / 関数がない未実装 704 / 関数あるが中身が違う 4 / 現代化層 79.

## VERDICT: PASS — snapshot build/test green, 54 rows flipped

## Stages
- [x] Status file created; baseline counts; gate grep; VA assertion
- [x] PC telemetry + lock + snapshot script staged (SHA-256 recorded above)
- [x] Snapshot build: cargo check + cargo test -p fo3_gamebryo_core
- [x] Tripwire check (check exit 0, test 0 failures, 6 extra_data tests by name)
- [x] Flip 54 rows + count sequence 2 -> 56 + byte-diff verification (54 lines, field 5 only, NF=8)
- [x] Lock removed; final record
