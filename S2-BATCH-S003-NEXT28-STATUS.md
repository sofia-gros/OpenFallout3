# S2-BATCH-S003-NEXT28 STATUS
- Lane: S2-BATCH-S003-NEXT28 (PC batch build/test + ledger flip, OpenFallout3 STEP 2)
- Started: 2026-12-05 11:43 JST
- Scope: ONLY 8 RA-PASSED rows: 004589f0, 00459f80, 0045a0f0, 0045a170, 0045a450, 0045a4d0, 0045a580, 0045ba50
- EXCLUDED: 0045bd90 (RA FAIL, do NOT flip)
- Audited commit: 3fd6cc9ab494436c2697da66162992d470870479 (w01 lineage, crate fo3_esm)
- Baseline ledger-S003 pass (coordinator): 553; pre-edit must be 553 or 557 (FLAGGED4 concurrent)
- Status: STARTED - reading evidence + gate grep

## Gate grep (RA record S2-RA-S003-NEXT28-STATUS.md)
- Pattern: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named (+ unmodelled variant)
- Hits: (1) 004589f0 line: "unmodelled vtable reinstall is a NON-BLOCKING seam ... disclosed in the port doc comment" - RA explicitly judged NON-BLOCKING with reasons (constant store, no later read in row); brief confirms this judgement stands. (2) 00459f80 "exactly as the lane modelled" and (3) 0045ba50 "exactly as modelled" - ordinary verb use meaning the port model MATCHES the binary, not an unproven/disclosed-risk marker; both rows PASS element-for-element, no residual risk named.
- GATE RESULT: PASS - all 8 rows flippable. 0045bd90 excluded (RA FAIL).

## Telemetry (before)
- No cargo/rustc process running on PC (snapshot serialization clear)
- RAM 29.8% used, GPU 37.62 C, A: 109.6 GB free, C: 31.6 GB free

## Running
- PC driver s2-batch-next28.ps1 running since 2026-12-05 ~11:47 JST: git archive of 3fd6cc9 -> A:\tmp\s2snap-w01, mtime reset, cargo check + cargo test -p fo3_esm (JOBS=3, target A:\tmp\s2t-snap-w01)

## Snapshot build/test (PC) - PASS
- Snapshot ONLY from `git archive` of named commit 3fd6cc9ab494436c2697da66162992d470870479 (never live worktree; PC HEAD at run time a2d8eedfa9662c727c6265d645e0fa3ada3ed6ee, advanced past as brief stated), extracted to A:\tmp\s2snap-w01, target A:\tmp\s2t-snap-w01, 407 files
- Archive SHA-256: ED767BD3F9B286DBB00544244A613CF35B0D7890A061CCE06E69502E2FC5AE08 - MATCHES CK record; size 10,844,160 bytes - matches CK
- Mtime reset: MTIME_RESET_DONE confirmed
- Driver: A:\Project\openfo3-re\staging\s2-batch-next28.ps1 (ASCII-only, staged via scp inline+quoted), run windowless over SSH; CARGO_BUILD_JOBS=3; cargo C:\Users\metal\.cargo\bin\cargo.exe; logs in ~/workspace/openfallout3/step2-scratch-batch-next28/ (check.log, test.log, test-utf8.log)
- cargo check -p fo3_esm: CHECK_EXIT=0
- cargo test -p fo3_esm: TEST_EXIT=0
  - lib: **276 passed / 0 failed** (NOT 267 - no stale-binary signature)
  - integration: **37 passed / 0 failed** (9+1+6+8+5+6+2)
  - doc: 0
  - **Total: 313 / 0** - TRIPWIRE MATCHES exactly (expected 276/0 + 37/0 = 313)
- NEXT28 new tests present in log, all ok (8 flip rows): map_base_destroy_releases_held_then_self_under_flag, deep_copy_list_needs_cast_and_drops_failed_node_copies, counted_form_list_adds_removes_and_appends, keyed_value_list_sets_replaces_and_skips_null_appends, remap_entry_list_walks_only_under_flag_bit_two, record_receiver_prepends_stream_records_in_order, ref_form_list_prunes_only_under_the_form_flag, form_path_prefers_the_texture_string. (form_value_follows_the_cast_chain also present/ok in code, but its row 0045bd90 was NOT flipped per RA FAIL.)
- Telemetry after: GPU 37.40 C, A: 109.6 GB free, C: 31.6 GB free

## Flip
- Serialization: FLAGGED4 lane made NO edit (its 4 rows were already flipped by NEXT16; its status file confirms) - pre-edit count settled at 553, one of the two expected values.
- Flip list (this lane only, field 5 verdict -> 合格, all 8 fields and row order preserved): 004589f0, 00459f80, 0045a0f0, 0045a170, 0045a450, 0045a4d0, 0045a580, 0045ba50
- Ledger-S003 pre-count: 553 (own read)
- Ledger-S003 post-count (re-counted from disk): **561** - delta +8, exactly as expected
- 0045bd90 verified unchanged (still 関数がない未実装)

## Verdict
BATCH PASS + FLIP DONE for the 8 NEXT28 RA-PASSED rows at 3fd6cc9ab494436c2697da66162992d470870479. Local only - no pushes, no GitHub writes, no code edits.

## What is running
- Nothing - lane complete.
