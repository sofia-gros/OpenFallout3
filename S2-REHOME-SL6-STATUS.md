# S2-REHOME-SL6-IMPL — STATUS

Lane: S2-REHOME-SL6-IMPL (PC implementation lane, OpenFallout3 STEP 2)
Started: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl6/
Spec: ~/workspace/openfallout3/S2-REHOME-SL6-ANALYSIS-STATUS.md (read fully)

## Scope
- Re-home ONLY the 4 type-15 (0x0F) triple rows onto int6's BsExtraData model, additively, in ONE file: crates/fo3_gamebryo_core/src/extra_data.rs
  - L339 triple get, window at dword 3 (position)
  - L340 triple get, window at dword 0 (rotation)
  - L341 triple set+get, window at dword 3 (position)
  - L342 triple set+get, window at dword 0 (rotation)
- Additions per analysis §Seams: 2 private entry helpers on ExtraData (`triple_window` / `set_triple_window`, field-direct over `ExtraStartingPosition { rotation, position }`), 1 private list helper (`get_or_create_entry_for_type_15`), 2 private list compositions (`triple_window_for_type_15` / `set_triple_window_for_type_15`), 4 public wrappers with w27 names verbatim, 1 new test module `sl6_rehome_tests` (3 ported triple tests + 1 new both-windows/tail pin).
- R9 rows (L623–626, types 102/101) are STAY on w27 — NOT touched, no `keyed_flag_*` surface created.
- D-SL6-3 preserved identically: wrappers take opaque `_reference: u32`; created entries born `[0.0;3]`/`[0.0;3]` (all-zero bits). Keyed by TYPE BYTE (type 15 = 0x0F); the `add` prepend set's 0x15 entry is type byte 21, so created type-15 entries land at the TAIL.
- No ledger edits, no flips, no pushes. Local commit only.

## Baseline
- Base: int6 @ ba5800b6788139501347c110f84dfc5fdc4688bd (to be re-measured on PC at worktree creation)
- Worktree: A:\Project\openfo3-s2-w41 (LOCAL clone of A:\Project\openfo3-int6), branch port/s2-w41, private target dir A:\tmp\s2t-w41
- Expected crate baseline: fo3_gamebryo_core = 169 passed / 0 failed; expected after slice: 173 passed / 0 failed (delta +4)

## Stage log
- [x] Stage 0: early status written (Improvement #22); analysis read fully; w27 SL-6 helper/wrapper/test bodies and int6 ba5800b surface (variant shape @:585/:590, `add` prepend set, `get_by_type(_mut)`, typed accessors, test-module layout) re-read from the analysis lane's hash-verified local copies.
- [x] Stage 1: PC worktree A:\Project\openfo3-s2-w41 created as LOCAL clone of A:\Project\openfo3-int6; HEAD = ba5800b6788139501347c110f84dfc5fdc4688bd verified, tree clean, branch port/s2-w41, git identity set (sofia-gros <sofiagros4@gmail.com>). On-PC extra_data.rs SHA-256 == analysis lane's audited copy (442907f7…). Baseline re-measured on PC: **169 passed / 0 failed** ✓ (note: that baseline run's `$env:` assignments were mangled by the SSH layer, so it used the worktree default target dir; the Stage-3 verification uses a driver script with the private target dir A:\tmp\s2t-w41). Telemetry at start: A: ≈92 GB free, C: ≈33 GB free, RAM ≈17 GB free.
- [x] Stage 2 (local prep): implementation built on the audited local copy — diff vs ba5800b file is PURELY ADDITIVE: 0 removed / 210 added lines (2 entry helpers, 1 create helper, 2 compositions, 4 wrappers, sl6_rehome_tests with 4 tests); CRLF line endings preserved; no decompiler identifiers / canon addresses in the additions.
- [x] Stage 3: scoped PC verification in w41 via driver script A:\tmp\run-w41.cmd (private CARGO_TARGET_DIR=A:\tmp\s2t-w41, CARGO_BUILD_JOBS=3, windowless): **cargo check exit 0; cargo test -p fo3_gamebryo_core = 173 passed / 0 failed** ✓ (169 baseline + 4). Telemetry after run: A: ≈91 GB free, C: ≈33 GB free, RAM ≈17 GB free (all ≥ limits).
- [x] Stage 4: pre-commit process check (Improvement #19): running cargo/rustc processes on the PC target A:\tmp\s2t-w42 (another lane) — NONE against w41. Local commit made; hash recorded below immediately.
- [x] Stage 5: int6 verified untouched at the end: HEAD still ba5800b6788139501347c110f84dfc5fdc4688bd, tree clean.

## Commit
- **Hash: 8af1ec78579aee9221efca577c41bd59027c8ca8** (branch port/s2-w41, worktree A:\Project\openfo3-s2-w41, base ba5800b6788139501347c110f84dfc5fdc4688bd; local only, no push)
- Diff stat: 1 file changed (crates/fo3_gamebryo_core/src/extra_data.rs), **210 insertions(+), 0 deletions** — purely additive; file SHA-256 verified equal on both sides after scp (2d1a6465…).
- Implemented rows (4, all type 15 / 0x0F):
  - L339 — `triple_window_for_type_15_at_dword_3` (get, position window)
  - L340 — `triple_window_for_type_15_at_dword_0` (get, rotation window)
  - L341 — `set_triple_window_for_type_15_at_dword_3` (set+get, position window)
  - L342 — `set_triple_window_for_type_15_at_dword_0` (set+get, rotation window)
- NOT touched: R9 rows L623–626 (types 102/101) — STAY on w27 per analysis §STAY; no `keyed_flag_*` surface created; no existing body/arm/struct/test modified; no `new_for_type_15`; no `payload_dword_at`/`payload_byte_range` changes.

## Test evidence
- Baseline @ ba5800b (PC, before editing): 169 passed / 0 failed.
- After slice (PC, w41, private target dir): **173 passed / 0 failed**; cargo check exit 0. Delta +4 as expected.
- The 4 new tests (all ok, from the PC test log):
  - extra_data::sl6_rehome_tests::triple_window_reads_the_planted_window_of_each_row
  - extra_data::sl6_rehome_tests::triple_window_set_stores_only_its_window_and_returns_the_value
  - extra_data::sl6_rehome_tests::triple_window_get_or_create_makes_a_zeroed_type_15_entry
  - extra_data::sl6_rehome_tests::triple_window_create_births_both_windows_zero_and_lands_at_tail (NEW pin: both windows zero on create + tail landing — closes RA-SL6 W-3 on this basis, S-pin 2)

## Deviations from the analysis
- None in the implementation: helpers, compositions, wrappers, names, test names and counts all follow §Seams exactly; D-SL6-3 preserved identically (opaque `_reference: u32`, created entries `[0.0;3]`/`[0.0;3]`).
- Process note (not a spec deviation): the pre-edit baseline test run executed with the worktree default target dir because the SSH layer mangled the inline `$env:` assignments; the baseline count (169/0) is unaffected, and the post-edit verification ran with the specified private target dir A:\tmp\s2t-w41 via a driver .cmd. CARGO_BUILD_JOBS=3 used per the brief (analysis slice plan said 2).
