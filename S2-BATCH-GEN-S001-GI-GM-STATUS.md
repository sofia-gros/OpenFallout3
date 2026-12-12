# S2-BATCH-GEN-S001-GI-GM — STATUS (PC snapshot batch verification + ledger flips)

Lane: S2-BATCH-GEN-S001-GI-GM. Scope: 30 rows — G-I ledger lines 297,298,299,300,301,302; G-J 534,535,536,537,538,539; G-K1 716,717,718,719,796,810; G-L 746,748,751,753,757,792; G-M 778,779,780,781,782,783.
Implementation under test: commit 5395d449ece9a8423b63f1de646b1526e0acbbff on port/s2-w27, file crates/fo3_gamebryo_core/src/extra_data.rs (+638).
Baseline: ledger-S001 合格 pre-edit count verified by this lane = 187 (matches coordinator baseline 187). Post-flip target = 217.
Evidence: RA S2-RA-GEN-S001-GI-GM PASS 30/30 (all rows enumerated PASS row-by-row, all seams NON-BLOCKING); CK S2-CK-GEN-S001-GI-GM PASS (exit 0, 0 warnings).
Gate grep on S2-RA-GEN-S001-GI-GM-STATUS.md for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named: ONE hit — line 75, "no modelled counterpart" in the G-J allocation-failure note, explicitly judged NON-BLOCKING with reasons (Rust construction cannot fail; same convention as G-E). Per the gate rule, NON-BLOCKING seams with reasons do not block flips. → Flip list = all 30 rows.
Tripwire: expected full-crate total 74 passed / 0 failed (55 parent cap 171e008 + 19 new GI-GM tests); 55 = stale binary → STOP, no flip.

Stages:
- [x] Stage 0: status file created early; RA/IMPL records read; ledger baseline 187 verified; all 30 target rows currently 関数がない未実装, NF=8
- [x] Stage 1: gate grep — only hit is the NON-BLOCKING allocation-failure note; all 30 rows flippable
- [x] Stage 2: PC snapshot build (git archive of 5395d44 → A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, lock s2snap-w27.batch-gen-s001-gi-gm.lock, all extracted mtimes reset to now)
  - Prepared script: A:\Project\openfo3-re\staging\s2batch-gen-s001-gi-gm.ps1, SHA-256 7382364a41681163c9e30c2698fccd1521abea59d7b014462afe78b79e0a4df0 (verified identical local vs PC after scp). CARGO_BUILD_JOBS=2. ASCII-only.
  - Pre-flight: no lock present; lock removed on completion (verified absent). Telemetry (A:\tmp\s2batch-gen-s001-gi-gm-telemetry.txt): run 2026-12-05 16:42:50–16:42:57 JST, git_archive_exit=0, tar_exit=0; RAM 37.1%→36.4% (mid)→36.9% used, GPU 36.8 C, A: free 98→97.9 GB, C: free 30.9 GB (floor 30 GB; nothing build-related written to C:). Telemetry recorded CARGO_PROCS_BEFORE=4 at script start (this lane's own pre-flight minutes earlier showed none); the snapshot crate was nevertheless freshly compiled from A:\tmp\s2snap-w27 (see below) and the tripwire total is exact, so no stale-binary contamination.
- [x] Stage 3: cargo check + full cargo test -p fo3_gamebryo_core — PASS
  - cargo check exit 0 (log A:\tmp\s2batch-gen-s001-gi-gm-check.err; "Checking fo3_gamebryo_core (A:\tmp\s2snap-w27\...)", only pre-existing manifest unused-dependency warnings for slotmap/thiserror).
  - cargo test exit 0: **74 passed / 0 failed** (lib unittests; doc-tests 0). Log A:\tmp\s2batch-gen-s001-gi-gm-test.out/.err shows "Compiling fo3_gamebryo_core (A:\tmp\s2snap-w27\...)" — fresh snapshot compile, not a stale binary.
  - TRIPWIRE PASS: total is exactly 74 (= 55 parent cap + 19 new), not 55. All 19 new GI-GM tests present and ok: direct_compare_table_covers_every_row, every_direct_compare_differs_on_unequal_payload, every_direct_compare_differs_when_cast_fails, every_direct_compare_ignores_receiver_type, every_direct_compare_matches_on_equal_payload, every_triple_ctor_stores_all_three_elements, every_triple_read_copies_planted_elements, every_triple_read_returns_default_when_absent, every_triple_set_creates_at_tail_when_absent, every_triple_set_updates_present_entry_in_place, every_triple_set_with_sentinel_creates_nothing_when_absent, every_triple_set_with_sentinel_removes_present_entry, every_type_only_ctor_sets_only_type_and_empty_link, triple_ctor_preserves_negative_id_bit_pattern, triple_ctor_table_covers_every_row, triple_read_table_covers_every_row, triple_set_table_covers_every_row, triple_set_then_read_round_trips_through_the_list, type_only_ctor_table_covers_every_row.
- [x] Stage 4: ledger flips DONE

## Result

- Gate grep: only hit = the G-J allocation-failure NON-BLOCKING note in the RA record → does not block. All 30 rows enumerated PASS row-by-row in the RA verdict tables.
- Flip list (field 5 → 合格, ONLY field 5 changed; verified: diff touches exactly these 30 lines, all other fields/bytes identical, all rows still 8 fields, line count unchanged): 297, 298, 299, 300, 301, 302 (G-I), 534, 535, 536, 537, 538, 539 (G-J), 716, 717, 718, 719, 796, 810 (G-K1), 746, 748, 751, 753, 757, 792 (G-L), 778, 779, 780, 781, 782, 783 (G-M).
- Ledger-S001 合格 count: pre-edit 187 → post-edit **217** (+30), verified by recount after the edit.
- No code changes by this lane. No pushes, no GitHub writes.

**VERDICT: PASS — snapshot check/test green, tripwire satisfied, 30/30 rows flipped.**
