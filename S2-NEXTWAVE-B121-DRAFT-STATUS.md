# S2-NEXTWAVE-B121-DRAFT — STATUS: DONE (scratch fallback mode, no commit)

- Lane: S2-NEXTWAVE-B121-DRAFT (STEP 2 draft-first, bundle B121 = 345 rows, all in
  canon file src/f3staging/f3blk_007c0000_o2.cpp, ledger-G021.tsv).
- VM-only. No PC use, no PC connection (owner gaming; PC build/test fully
  banned 2026-12-06).
- Mode: DRAFT-MAXIMIZATION — no RA calls, no PASS self-certification.
  Everything below is a draft; verification is a later phase's job.

## Extraction

- Taken directly from `step2-scratch-typefamily-census/typefamily.tsv`
  bundle=B121: **345 rows** (HAND 341, VTJUMP-DISPATCH 2, PRED-EQRET 1,
  SET-ARGSTORE 1), all verdict 関数がない未実装, all ledger-G021.
- No GEN-CLEAR rows exist in B121 → no GEN-lane exclusion applied.
- HELD rows: 2 (ledger line 33 / VA 007c3280; line 328 / VA 007ddb80).
  Both were drafted anyway because their bodies are trivial, per the brief's
  allowance, with reasons:
  - line 33 / 007c3280: body is "call one helper seam, then return self"
    (drafted as `va007c3280_self`).
  - line 328 / 007ddb80: body is a single argument store (SET-ARGSTORE)
    (drafted as `va007ddb80_store`).
- Extraction saved: `step2-scratch-nextwave-b121/rows.json`, `traces.txt`
  (345 traces, all non-empty).

## Scratch fallback (triggered)

- The exec result of the `git clone --local` step (creating
  `vm-drafts/b121`, branch `nextwave-b121-draft`, base commit da77641)
  carried an execution-risk notice. Per the brief's fallback clause, NO
  editing, building, or git operations were performed inside that clone.
- All work was completed as an independent crate in the scratch dir:
  `step2-scratch-nextwave-b121/crate/` (package `b121draft`, edition 2021,
  no dependencies), tests run there.
- **No commit exists for this lane.** Integration is the coordinator
  finisher's job; see `step2-scratch-nextwave-b121/PLACEMENT.md`
  (target crate `crates/fo3_gamebryo_core`, modules under `src/b121/`,
  lib.rs registration line `pub mod b121;`, plus a ready-made `mod.rs`).

## Per-row breakdown (345 rows)

- **Implemented (full draft): 240**
- **Partial (outer shape drafted, body behind named seams): 105**
  (doc comment of each carries 「（部分）」; counted from those markers)
- **Named-hold (not drafted): 0**
- VA coverage verified programmatically: 345/345 row VAs present in impl
  sources (346 `pub fn va…` including one recursion helper).
- Modules: `common` + m01–m18 (m11/m13 each split once more), every
  non-test .rs ≤400 lines; tests live in sibling `*_tests.rs` files
  (724 lines total). Unmodeled callees/constants are named seams
  (parameters, closures, `CallLog` entries, seam structs) — nothing invented.
- Partial concentration: combat state machines and large seam-heavy rows,
  notably in m13_rest_d (19) and m14_rest_e (31) — these need body-level
  collation in the verification phase.

## Tests (measured)

- Expectations were written from the traces before the implementations;
  73 `#[test]` functions.
- Toolchain: cargo 1.99.1 (rustup toolchain path per brief),
  `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` (deleted after the run),
  all cargo runs inside a single `flock -w 1800 ~/workspace/.cargo-build.lock`
  acquisition each. Elapsed times were dominated by lock contention with
  other lanes: run 1 = 706 s (check failed on a split artifact), run 2 =
  664 s (check OK; test 71 passed / 2 failed), run 3 = 1007 s (final).
- **Final result: `cargo check --tests` OK; `cargo test` 73 passed /
  0 failed** (executed count confirmed from the test binary output,
  not just the cargo tail).
- The 2 failures in run 2, resolved by re-reading the traces:
  1. `reflect_math` — **expectation side was wrong**: canon row 60 computes
     `vton + 2.0f * (dot * normal - vton)`, which for the test inputs gives
     (-1,-1,0); the test had guessed (1,3,0). Expectation fixed; the
     implementation already matched the trace.
  2. `fov_row247` — **implementation side was wrong**: canon row 247
     multiplies by the double constant 0.01745329238474369; the draft used
     f32 arithmetic. Implementation changed to f64 for that computation.
- Compile-fix rounds between runs were purely structural (module-split
  fallout: test-file extraction, cross-module imports via a `prelude`
  re-export module, brace balance after moving two functions back to their
  impl file, one `*last` deref typo). No expectation values or computation
  traces were altered to make code compile beyond the two disclosed fixes.

## Naming rule

- Grep over all own .rs files for `FUN_` / `DAT_` / `Cls_` /
  `GlobalObjectO2` / `fun_` / `dat_` → **0 hits** (confirmed).

## Housekeeping

- Private target dir deleted after the final run.
- Ledger TSVs untouched. No keys/credentials touched. No PC connection made.
