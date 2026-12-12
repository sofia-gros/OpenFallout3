# S2-BATCH-GEN-S001-GH — STATUS (PC snapshot batch verification + ledger flips)

Lane: S2-BATCH-GEN-S001-GH. Scope: 14 rows — G-H1 ledger lines 693,695,697,699,713,738,791; G-H2 lines 704,705,709,711,715,787,788.
Implementation under test: commit 171e008bc59f755d65382f1ac9ce9baee28dbc40 on port/s2-w27 (A:\Project\openfo3-s2-w27), file crates/fo3_gamebryo_core/src/extra_data.rs.
Baseline: ledger-S001 合格 pre-edit count verified by this lane = 173 (matches coordinator baseline 173). Post-flip target = 187.
Evidence: RA S2-RA-GEN-S001-GH PASS 14/14; CK S2-CK-GEN-S001-GH PASS (exit 0, 0 warnings).
Gate grep on S2-RA-GEN-S001-GH-STATUS.md for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named: ONE hit — line 76, seam S1, containing "models"/"disclosed" inside a seam explicitly judged NON-BLOCKING with reasons (RTTI cast vs type-byte model; no representable value distinguishes them for these leaf kinds). Per the gate rule, NON-BLOCKING seams with reasons do not block flips. All 14 rows are enumerated PASS row-by-row in the RA verdict table. → Flip list = all 14 rows.
Tripwire: expected full-crate total 55 passed / 0 failed (46 parent cap + 9 new GH tests); 46 = stale binary → STOP, no flip.

Stages:
- [x] Stage 0: status file created; RA/IMPL records read; ledger baseline 173 verified; all 14 rows currently 関数がない未実装
- [x] Stage 1: gate grep on RA record — only hit is seam S1 (NON-BLOCKING, with reasons); all 14 rows flippable
- [x] Stage 2: PC snapshot build (git archive of 171e008 → A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, lock s2snap-w27.batch-gen-s001-gh.lock, mtimes reset)
  - Pre-flight telemetry (2026-12-05 ~16:32 JST): no lock present, no cargo/rustc processes, RAM free 20.67 GB, A: free 99.74 GB, C: free 30.86 GB (floor 30 GB; nothing build-related written to C:), GPU 37 C.
  - Prepared script: A:\Project\openfo3-re\staging\s2batch-gen-s001-gh.ps1, SHA-256 d25946caff3574c0f4cf4b80ceae22926c49e8e77791a601853c0df573c6a418 (verified identical local vs PC after scp). CARGO_BUILD_JOBS=2.
  - Run 2026-12-05 16:31:52–16:31:58 JST: git_archive_exit=0, tar_exit=0, all extracted mtimes reset to now, lock removed on completion (verified absent). Telemetry in A:\tmp\s2batch-gen-s001-gh-telemetry.txt: RAM 35.3%→36.8% used, GPU 37 C, A: free 99.7 GB, C: free 30.9 GB.
- [x] Stage 3: cargo check + full cargo test -p fo3_gamebryo_core — PASS
  - cargo check exit 0 (log A:\tmp\s2batch-gen-s001-gh-check.err; only pre-existing manifest unused-dependency warnings for slotmap/thiserror, unrelated to this slice).
  - cargo test exit 0: **55 passed / 0 failed** (lib unittests; doc-tests 0). Log A:\tmp\s2batch-gen-s001-gh-test.out/.err shows "Compiling fo3_gamebryo_core (A:\tmp\s2snap-w27\...)" — the snapshot crate was freshly compiled, not a stale binary.
  - TRIPWIRE PASS: total is exactly 55 (= 46 parent cap + 9 new), not 46. All 9 new GH tests present and ok: compare_tables_cover_every_row, every_dword_compare_matches_on_equal_payload, every_dword_compare_differs_on_unequal_payload, every_compare_differs_when_other_absent_or_wrong_kind, every_compare_differs_when_receiver_type_differs, every_float_compare_matches_on_equal_value, every_float_compare_differs_on_unequal_value, every_float_compare_treats_signed_zeroes_as_equal, every_float_compare_differs_on_nan.
- [x] Stage 4: ledger flips DONE

## Result

- Gate grep: only hit = seam S1 in the RA record, explicitly judged NON-BLOCKING with reasons → does not block. All 14 rows enumerated PASS row-by-row in the RA verdict table.
- Flip list (field 5 → 合格, ONLY field 5 changed; verified: diff touches exactly these 14 lines, all other fields/bytes identical, all rows still 8 fields): 693, 695, 697, 699, 713, 738, 791 (G-H1), 704, 705, 709, 711, 715, 787, 788 (G-H2).
- Ledger-S001 合格 count: pre-edit 173 → post-edit **187** (+14), verified by recount after the edit.
- No code changes by this lane. No pushes, no GitHub writes.

**VERDICT: PASS — snapshot check/test green, tripwire satisfied, 14/14 rows flipped.**
