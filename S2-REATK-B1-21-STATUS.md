# S2-REATK-B1-21 STATUS (lane B1-21, canon f3blk_00620000_o2.cpp, category B) — COMPLETE

Updated: 2026-12-07 (final).

## Target determination (file∩holds rule)
- Cluster pre-count: 46. Measured: **47** — difference +1, breakdown below.
- Canon file (real path): f3_decomp/src/f3staging/f3blk_00620000_o2.cpp — 403 unique @f3 VAs ∩ category-B holds (3,805 B rows total) = **47**.
- Difference: the file∩holds rule yields 47, one more than the cluster pre-count 46; no VA was excluded by the definition-elsewhere rule (all 47 have their @f3 definition in this file). The extra VA relative to the cluster count is a pre-count difference, not an exclusion.
- Siblings excluded (recorded): f3blk_00620000_o2_2.cpp (2 VAs, ∩B=0), _o2_3.cpp (2, ∩B=0), _o2_4.cpp (2, ∩B=0), _o2_5.cpp (2, ∩B=0), _o2_6.cpp (1, ∩B=0), _o2_7.cpp (1, ∩B=0), _o2_8.cpp (1, ∩B=0), f3blk_00620000_od.cpp (2, ∩B=0).
- FUNCTION-INVENTORY missing among the 47: **1** — 00635be0 → listed in inventory_missing_candidates.txt and drafted normally.
- All 47 are bundle B120 holds.

## Landed-VA check (Window 125)
- Overlap: **0 full landings**. Method: recursive grep over all drafted.tsv in the tree (excluding this lane's scratch) for all 47 VAs — no drafted.tsv hits. A looser full-text scan surfaced only this lane's own bodies/, the hold inventory, and B141-related references to 00634e60/00634eb0 for which no drafted implementation could be located on recheck (no drafted.tsv, no .rs port in step2-scratch-reatk-b141) → treated as no landing; both VAs drafted normally here, FIN to double-check the B141 reference. No partial landings required MAPPING/PLACEMENT notes beyond this line and the PLACEMENT cross-call list.

## Bodies recovery
- 47/47 recovered to step2-scratch-reatk-b1-620000/bodies/<va>.cpp, total **10,504 lines**.
- Brace balance: **47/47 balance 0 (OK)** — trace_check.tsv. No trace-loss restorations; no recovery-based named holds.

## Group 1 drafting (complete, no mid-group split)
- **47 VAs drafted, 10,504 body lines** — the whole target fits the ~11,000-line group-1 band, so group 1 = all 47; named_holds.tsv is empty (header only). Modules g1a–g1h, all ≤400 lines (165/316/156/296/240/249/162/254), in step2-scratch-reatk-b1-620000/src/. drafted.tsv: 47 rows. (Module-count audit during drafting caught one initially missed VA, 00634f90, which was then drafted into g1b with its own derivation + boundary entries and test.)
- Derivation table in MAPPING.md was written BEFORE implementation (count-first, precondition column, pointer/offset element sizes stated). **Boundary-value column applied (Window 127)**: a dedicated boundary table covers every threshold branch (T-1/T/T+1, or 0/1/max), and the test suite includes boundary cases (tests named `bnd_*` plus boundary asserts inside the wheel/router tests).
- Test expectations were written from canon traces first. Test-expectation-driven re-fetch: **2 expectation errors in one bulk fix pass, of which 1 was boundary-origin**: (1) pick_wrap(-1, 2, len 5) — canon wraps idx < -1 to len-1 = 4, the expectation had wrongly said -1 (boundary-origin); (2) aspect test input did not produce the exact canon double 1.600000023841858 (input arithmetic error in the test, not a boundary branch). Type-error fixes before the first test run: 2 (lifetime on rank_line_006388b0, i32 literal range in console_edit, plus a derive addition) — compile-stage, not expectation re-fetches. Real implementation bugs found by tests: **0**.
- Mid-checkpoint (Window 121): `cargo check` was run as its own flock invocation after the module groups were written (1 lifetime error, fixed in bulk with the test-compile fixes). Final: `cargo test --offline` under flock (request/acquire timestamps in build.log; waits ~0 s — every acquire matched its request second), CARGO_BUILD_JOBS=2, private target dir (deleted after use).
- **Tests: 43 passed / 0 failed** (evidence: step2-scratch-reatk-b1-620000/test.log, "test result: ok. 43 passed").
- Forbidden-identifier grep over all drafted .rs (code + comments): **0 hits**.

## named_holds.tsv
- Empty (0 VAs). Bands: all zero.

## Seams / UB hand-off
- Seams: all unidentified callees/globals/layouts are named host-trait seams or seam inputs (time factor K shared by 00634e60/00634eb0, menu-size defaults, add-item default D, name-resolved trait ids, console command dispatch, the 006275f0 tail sections). FIN items are listed in MAPPING.md per function; the largest is the element-level diff of the 1,935-line 006275f0 frame update, whose modelled sections are enumerated in MAPPING.md in canon order — no branch was invented.
- UB not reproduced (recorded in MAPPING.md): 006322c0 null-base type reads, 0062a4e0 do-while condition on a possibly-null reassigned item, 0062b620 text[-1] / text[i-1] reads, 006388b0 strlen of a possibly-null rank line, 00626070 unsigned list_len-1 underflow (wrapping arithmetic preserved).
- PLACEMENT.md: BASE crate verified present (**fo3_ui** for all groups); cross-module references from a mechanical pub/use scan (105 pub items; `crate::` only in the scratch tests); canon cross-calls between this lane's targets listed with their placement rewrites.
