# S2-BATCH-GEN-S001-GB — STATUS

Lane: S2-BATCH-GEN-S001-GB (OpenFallout3 STEP 2, PC snapshot batch)
Scope: build/test commit 291d55f on branch port/s2-w27 (worktree A:\Project\openfo3-s2-w27),
crate fo3_gamebryo_core, from a git-archive snapshot; on PASS flip exactly the 36
ledger-S001 rows listed in S2-GEN-S001-GB-IMPL-STATUS.md (field 5 only -> 合格).
Scratch: ~/workspace/openfallout3/step2-scratch-batch-gen-s001-gb/
Only ledger edit allowed: field 5 of the 36 named lines in audit/chunks/ledger-S001.tsv.

## Baseline counts (verified 2026-12-05 15:3x JST, recounted from raw TSV)
- ledger-S001.tsv: 844 lines, all NF=8.
- Pre-flip 合格 count = **56** — matches mandatory pre-count (2 ACC-1 + 54 GA). Gate OK.
- Pre-flip copy saved: step2-scratch-batch-gen-s001-gb/ledger-S001-preflip.tsv

## Evidence chain (on record)
- IMPL S2-GEN-S001-GB-IMPL-STATUS.md: commit 291d55f, 36 rows (12 lookup + 24 remove thunks), 8 new tests.
- RA S2-RA-GEN-S001-GB-STATUS.md: PASS 36/36 + remove-callee model PASS.
- CK S2-CK-GEN-S001-GB-STATUS.md: VM cargo check PASS (exit 0, zero warnings).

## Unproven-marker gate
- Grep patterns: unproven / modelled / modeled / disclosed / not element-proven / spot-check only /
  recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named.
- Hits: RA line 20 "any unproven element = FAIL" (method statement, not a claim about these rows);
  "unmodelled/modelled" hits in RA+IMPL all refer to the three seams RA explicitly judged
  NON-BLOCKING with reasons: (a) drop-modelled destroy, (b) remove callee cache/epoch/lock
  bookkeeping, (c) line 505 signature framing. No other hits. GATE: PASS, flip not blocked.

## Flip-target verification
- Parsed 36 rows from IMPL table; each ledger line's VA asserted == list VA: 36/36 OK;
  each row's current verdict == 関数がない未実装: 36/36 OK. List: scratch flip-rows.txt.
- 8 new GB extra_data tests (from committed extra_data.rs): entry_table_covers_every_row,
  remove_table_covers_every_row, every_entry_accessor_returns_planted_entry,
  every_entry_accessor_returns_none_when_type_absent, every_remove_accessor_removes_only_its_type,
  remove_clears_presence_flag_even_when_entry_absent, remove_walks_chain_without_presence_flag_gate,
  remove_first_duplicate_still_clears_presence_flag.
  Tripwire total: 23 passed (GA snapshot 15 + 8 new), 0 failures.

## Telemetry / staging
- Before build (2026-12-05 ~15:33 JST): RAM free 63%, A: free 106.1 GB, C: free 30.9 GB
  (both >= 30 GB floor), GPU temp ~40 C — no anomaly.
- Full commit verified on PC: 291d55f4cb2a192d808dfe2737a4138cd5bb1caa (git rev-parse 291d55f).
- No foreign lock in A:\tmp; own lock A:\tmp\s2snap-w27.batch-gen-s001-gb.lock written BEFORE extraction (LOCK_WRITTEN=True).
- Snapshot script: step2-scratch-batch-gen-s001-gb/batch-gen-s001-gb.ps1, ASCII-only,
  SHA-256 0a7e436ae6d8768f49678a6635459b3f17ae69f8c61ec1f15b4a07bfb740a75e, scp to
  A:\Project\openfo3-re\staging\ (SCP_OK, options inline+quoted).
- Launched detached via WMI Win32_Process.Create: PID 20376 RC=0, at ~15:34 JST.
  Snapshot build running since ~15:34 JST (archive 291d55f -> A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, CARGO_BUILD_JOBS=3).

## Build/test result (TRIPWIRE PASS)
- Main log: START 2026-12-05T15:33:43+09:00, ARCHIVE_EXIT=0, TAR_EXIT=0, MTIMES_RESET,
  CHECK_EXIT=0, TEST_EXIT=0, END 15:33:48; done marker "DONE test_exit=0".
  In-script telemetry: RAM_FREE_PCT=62.8, A_FREE_GB=106, C_FREE_GB=30.9.
- cargo check -p fo3_gamebryo_core: exit 0 (Finished 2.64s).
- cargo test -p fo3_gamebryo_core: exit 0; **23 passed / 0 failed / 0 ignored**
  (lib unittests) + 0 doc-tests — exactly GA snapshot's 15 + 8 new. Test log shows
  "Compiling fo3_gamebryo_core (A:\tmp\s2snap-w27\...)" — snapshot binary is the
  subject commit, not stale.
- All 8 new GB extra_data tests present BY NAME in test log, all ok:
  entry_table_covers_every_row, remove_table_covers_every_row,
  every_entry_accessor_returns_planted_entry,
  every_entry_accessor_returns_none_when_type_absent,
  every_remove_accessor_removes_only_its_type,
  remove_clears_presence_flag_even_when_entry_absent,
  remove_walks_chain_without_presence_flag_gate,
  remove_first_duplicate_still_clears_presence_flag.
- Logs copied to scratch: batch-gen-s001-gb-{main,check,test}.log (+ .txt UTF-8 conversions).
- Lock A:\tmp\s2snap-w27.batch-gen-s001-gb.lock: removed on completion — verified LOCK_EXISTS=False.

## Ledger flip (ONLY edit by this lane)
- Flipped field 5 -> 合格 on exactly the 36 lines: 272, 289, 323, 324, 325, 326, 327, 328,
  329, 330, 331, 332, 333, 334, 336, 338, 350, 437, 464, 465, 467, 469, 473, 477, 483, 485,
  486, 487, 490, 491, 494, 496, 497, 500, 504, 505 (VAs per flip-rows.txt, each asserted
  against the IMPL list before editing).
- Count sequence: ledger-S001 合格 = 56 before flip -> exactly **92** after flip.
- Byte-diff vs pre-flip copy (ledger-S001-preflip.tsv): exactly 36 lines changed,
  field 5 only on every changed line, all lines still NF=8.
- Post-flip census: 合格 92 / 関数がない未実装 668 / 関数あるが中身が違う 4 / 現代化層 79.

## VERDICT: PASS — snapshot build/test green, 36 rows flipped

## Stages
- [x] Status file created; baseline counts (56); gate grep; VA assertion 36/36
- [x] PC telemetry + lock + snapshot script staged (SHA-256 recorded above)
- [x] Snapshot build: cargo check + cargo test -p fo3_gamebryo_core
- [x] Tripwire check (check exit 0, test 0 failures, 8 new tests by name, total 23)
- [x] Flip 36 rows + count sequence 56 -> 92 + byte-diff verification (36 lines, field 5 only, NF=8)
- [x] Lock removed; final record
