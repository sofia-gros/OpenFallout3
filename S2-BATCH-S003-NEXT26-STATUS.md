# S2-BATCH-S003-NEXT26 — PC BATCH (build/test + ledger flip)

- Rows (10): 00448130, 00448190, 00448350, 00448860, 00448900, 00448540, 00449080, 00448dd0, 00447110, 00450ce0
- Commit: 125d77d35c1b14f9706995abf136de45f8eb9f8e
- PC worktree: A:\Project\openfo3-s2-w01 (branch port/s2-w01), crate fo3_esm
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S003.tsv
- Scratch: ~/workspace/openfallout3/step2-scratch-batch-next26/
- Started: 2026-12-05 10:59 JST (coordinator baseline time)
- Verdict: **BATCH PASS + FLIP DONE**

## Baseline
- Coordinator-measured baseline: 533 合格
- Own pre-edit read: 533 合格 (awk field5 count, 687 lines) — MATCHES, flip permitted
- All 10 rows pre-flip: field5 = 関数がない未実装, NF=8 each (lines 33,53,54,56,58,62,63,70,73,266)

## Unproven-marker gate
- Grepped RA (S2-RA-S003-NEXT26-STATUS.md) + CK (S2-CK-S003-NEXT26-STATUS.md) + implementation W3 (S2-W3-S003-NEXT26-STATUS.md) for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named
- CK: no hits.
- RA hits: "modelled" only in seam descriptions for 00449080/00448dd0/00448900 — seams 5,6,8 explicitly judged NON-BLOCKING with reasons; "unproven" only in RA's own gate heading + PASS text: "Every element of every row above was proven ... No row carries an unproven element beyond a judged seam."
- W3 hits: "modelled" only as modelling notes for seams carried to RA, which RA judged NON-BLOCKING.
- GATE RESULT: PASS — no blocking marker touching any of the 10 rows; all 10 flippable.

## Telemetry
- Before: RAM 29.2% used (≤85% OK), A: 109.9 GB free, C: 34.4 GB free (≥30 OK), GPU temp 36.9C; no cargo/rustc running
- Mid/post-batch: RAM 29.3% used, A: 109.9 GB free, C: 34.4 GB free — all within limits

## Snapshot build/test (PC, this lane)
- Snapshot ONLY from `git archive` of named commit 125d77d35c1b14f9706995abf136de45f8eb9f8e (never live worktree), extracted to A:\tmp\s2snap-w01, target A:\tmp\s2t-snap-w01, 407 files (matches CK)
- Archive SHA-256: 05a41a5b63e4eaa8a37df7d8779ef8ed69d7a80a825dd90a7c175bbff13f72e7 — MATCHES CK record
- Mtime reset: ALL extracted files reset to now after extraction — MTIME_RESET_DONE confirmed in result file
- Driver: A:\tmp\s2-batch-next26.cmd, run directly over SSH, windowless; CARGO_BUILD_JOBS=3; cargo C:\Users\metal\.cargo\bin\cargo.exe; logs A:\tmp\s2-batch-next26-check.log / -test.log (local copies in scratch)
- What was running: driver ran ~11:02–11:08 JST (check + test)
- cargo check -p fo3_esm: CHECK_EXIT=0 (2 pre-existing lib warnings + manifest unused-dependency warning)
- cargo test -p fo3_esm: TEST_EXIT=0
  - lib: **257 passed / 0 failed** (NOT 247 — no stale NEXT25-FIX2 shape)
  - integration: **37 passed / 0 failed** (9+1+6+8+5+6+2)
  - doc: 0
  - **Total: 294 / 0** — matches CK tripwire exactly
- NEXT26 new tests present by name in log, all ok (10): queue_and_stamp_writes_the_stamped_head_and_counts, flush_current_sizes_notifies_writes_and_pops, flush_all_honours_the_flag_per_iteration, begin_group_record_assembles_notifies_and_writes, write_pending_block_counts_only_a_present_nonempty_block, register_creates_the_tracker_once_and_marks_once, drain_attached_items_destroys_then_frees_in_order, destroy_all_files_empties_and_clears_the_map, version_check_formats_only_above_the_supported_version, priority_for_flags_reads_only_bit_eight

## Flip
- Flip list (this lane only, field 5 → 合格, all 8 fields and row order preserved): 00448130, 00448190, 00448350, 00448860, 00448900, 00448540, 00449080, 00448dd0, 00447110, 00450ce0
- Ledger-S003 pre-count: 533 合格
- Ledger-S003 post-count (re-counted from disk): **543 合格** — delta +10, exactly as expected

## Verdict
BATCH PASS + FLIP DONE for the 10 NEXT26 rows at 125d77d35c1b14f9706995abf136de45f8eb9f8e. Local only — no pushes, no GitHub writes, no code edits.

## What is running
- Nothing — lane complete.
