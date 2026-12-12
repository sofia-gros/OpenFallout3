# S2-BATCH-S003-NEXT27 STATUS

- Lane: S2-BATCH-S003-NEXT27 (PC batch build/test + ledger flip, OpenFallout3 STEP 2)
- Rows (10): 00449ac0, 00449d80, 00450980, 00450b40, 00450b70, 00450ba0, 00450d00, 00450d70, 00450de0, 00450e10
- Audited commit: 6b0d64a334861782648036fd7aa4102465e2b92f (w01 lineage, crate fo3_esm)
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S003.tsv
- Scratch/logs: ~/workspace/openfallout3/step2-scratch-batch-next27/ (test.log, check.log, test-utf8.log, s2-batch-next27.ps1)
- Started: 2026-12-05 11:22 JST; PC driver ran ~11:26-11:32 JST
- Verdict: **BATCH PASS + FLIP DONE**

## Unproven-marker gate
- Grepped RA record S2-RA-S003-NEXT27-STATUS.md for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named
- Exactly ONE hit: line 21, the 00449d80 report-seam paragraph ("modelled as the name field"), explicitly judged in RA "PRECEDENT APPLIES, non-blocking" with reasons. Per coordinator adjudication this does NOT block. No other hits.
- GATE RESULT: PASS - all 10 rows flippable.

## Telemetry
- Before: RAM 29.2% used, GPU 42.05C, A: 109.8 GB free (117,886,119,936 B), C: 33.6 GB free (36,100,960,256 B); no cargo/rustc running (snapshot-batch serialization check clear)
- After: GPU 40.04C, A: 109.7 GB free (117,847,764,992 B), C: 33.6 GB free (36,101,062,656 B) - all within limits

## Snapshot build/test (PC)
- Snapshot ONLY from `git archive` of named commit 6b0d64a334861782648036fd7aa4102465e2b92f (never live worktree; PC HEAD at archive time also 6b0d64a), extracted to A:\tmp\s2snap-w01, target A:\tmp\s2t-snap-w01, 407 files (matches CK record)
- Archive SHA-256: BCC1B0138550DFAB29B41DC10820C42B69E1ADB1FFADF7F823E0558A20DB49E8 - MATCHES CK record (bcc1b013...)
- Archive size 10,823,680 bytes - matches CK
- Mtime reset: ALL extracted files reset to now - MTIME_RESET_DONE confirmed in result file
- Driver: A:\Project\openfo3-re\staging\s2-batch-next27.ps1 (ASCII-only, staged via scp inline+quoted), run windowless over SSH; CARGO_BUILD_JOBS=3; cargo C:\Users\metal\.cargo\bin\cargo.exe; logs A:\tmp\s2-batch-next27-check.log / -test.log
- cargo check -p fo3_esm: CHECK_EXIT=0 (2 pre-existing lib warnings + manifest unused-dependency warning, same as CK)
- cargo test -p fo3_esm: TEST_EXIT=0
  - lib: **267 passed / 0 failed** (NOT 257 - no stale-binary signature)
  - integration: **37 passed / 0 failed** (9+1+6+8+5+6+2)
  - doc: 0
  - **Total: 304 / 0** - TRIPWIRE MATCHES exactly (expected 267/0 + 37/0 = 304)
- NEXT27 new tests present by name in log, all ok (10): open_file_passes_directory_filename_and_args_in_order, resolve_link_keeps_only_the_two_accepted_kinds, resolve_link_reports_each_unresolved_shape, settings_reset_zeroes_and_initializes_the_scale_table_once, member_forward_runs_only_when_not_suppressed, dispatch_query_gates_on_object_base_and_wrap, dispatch_notify_gates_and_passes_arguments_in_order, load_int_fields_reads_five_overlapping_windows_only_with_bit_eight, load_short_fields_reads_five_windows_only_with_bit_eight, context_block_moves_only_when_the_flag_is_set

## Flip
- Flip list (this lane only, field 5 verdict -> 合格, all 8 fields and row order preserved): 00449ac0, 00449d80, 00450980, 00450b40, 00450b70, 00450ba0, 00450d00, 00450d70, 00450de0, 00450e10
- Pre-flip rows all field5 = 関数がない未実装, NF=8 (lines 78,85,253,263,264,265,267,268,269,270)
- Ledger-S003 pre-count: 543 合格 (own read, matches coordinator baseline)
- Ledger-S003 post-count (re-counted from disk): **553 合格** - delta +10, exactly as expected

## Verdict
BATCH PASS + FLIP DONE for the 10 NEXT27 rows at 6b0d64a334861782648036fd7aa4102465e2b92f. Local only - no pushes, no GitHub writes, no code edits.

## What is running
- Nothing - lane complete.
