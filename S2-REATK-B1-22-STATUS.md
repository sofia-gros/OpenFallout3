# S2-REATK-B1-22 STATUS (lane B1-22, canon f3blk_00be0000_o2.cpp, category B) — COMPLETE

Updated: 2026-12-07 (final).

## Target determination (file∩holds rule)
- Cluster pre-count: 33. Measured: **33** — no difference, no breakdown needed.
- Canon file: f3_decomp/src/f3staging/f3blk_00be0000_o2.cpp — 438 @f3 VAs ∩ category-B holds (3,805 B rows) = **33**.
- Siblings excluded (recorded): f3blk_00be0000_o2_2.cpp (6 VAs, ∩B=0), f3blk_00be0000_o2_3.cpp (11 VAs, ∩B=0).
- FUNCTION-INVENTORY missing among the 33: **0** → inventory_missing_candidates.txt is empty.
- No VA excluded by the definition-elsewhere rule.

## Landed-VA check (Window 125)
- Overlap: **0 full landings, 0 partial** — grep over all drafted.tsv in the tree (excluding this lane) for all 33 VAs: no hits. All drafted/hold-processed normally here; no MAPPING/PLACEMENT partial-landing notes required.

## Bodies recovery
- 33/33 recovered to step2-scratch-reatk-b1-be0000/bodies/<va>.cpp, total **25,226 lines**.
- Brace balance: **33/33 balance 0 (OK)** — trace_check.tsv. No trace-loss restorations; no recovery-based named holds.
- Extracted target-function texts: funcs/<va>.txt (2,414 lines total for group 1).

## Group 1 drafting (complete, no mid-group split)
- **25 VAs drafted, 10,814 body lines** (smallest-first cumulative ≤ ~11,000). Modules g1a–g1j + trait_table, all ≤400 lines (132/276/267/261/222/238/276/188/166/166, trait_table 217; tests.rs 607 is the test suite file). drafted.tsv: 25 rows.
- Remaining 8 VAs (1,631–1,869 lines each, 14,412 lines) → named_holds.tsv.
- Derivation table in MAPPING.md was written BEFORE implementation (count-first: 00bebd10 = 208 register + 3 bool-register = 211; 00bf0720 = 23 op cases; 00bf11d0 = 9 dispatch branches). Precondition column included; pointer/offset element sizes stated (NiPoint3 12 B, NiPoint2 8 B, u16 index 2 B).
- **Boundary-value column applied (Window 127)**: boundary table in MAPPING.md covers every threshold branch; test suite includes boundary cases (tests named `bnd_*`). Listed boundary cases were cross-checked against written expectations before running. **Boundary-origin expectation errors: 0.**
- Test expectations written from canon traces first. **Test-expectation-driven re-fetch: 0** — the first full test run passed everything. Compile-stage fixes before that run (not expectation re-fetches): 3 type/syntax errors in one bulk fix (Copy derive on AnimState, two tuple-paren errors in g1j) + 1 duplicate test-name fix. Real implementation bugs found by tests: **0**.
- Mid-checkpoint (Window 121): `cargo check` run as its own flock invocation after the modules were written (3 errors above, fixed in bulk). Final: `cargo test --offline` under flock (request/acquire timestamps in build.log; waits ~0 s), CARGO_BUILD_JOBS=2, private target dir (deleted after use).
- **Tests: 47 passed / 0 failed** (evidence: step2-scratch-reatk-b1-be0000/test.log, "test result: ok. 47 passed").
- Forbidden-identifier grep over all drafted .rs (code + comments): **0 hits**.

## named_holds.tsv
- 8 VAs, all in the >1,600-line band: 00be8410 (1631), 00be8170 (1760), 00be9590 (1766), 00be81c0 (1825), 00be9c50 (1830), 00be8e80 (1864), 00be8fd0 (1867), 00be8850 (1869). Reason for all: beyond the group-1 cumulative ~11,000-line band.

## Seams / UB hand-off
- Seams: all unidentified callees/globals/layouts are named seams (min/max/round/pow helpers in 00bf0720, tag-name and error-message strings in 00bf11d0/00bf86a0, threshold constants in 00beece0, string pointers behind the 00bebd10 names — names recovered from canon trailing comments, the 00be8850 apply step called by 00be9e80). FIN items are listed in MAPPING.md/PLACEMENT.md, including the seam-driven 00bf86a0 tokenizer loop and 00bf1eb0 sections modelled as ordered event traces with their numeric sub-computations in g1j.
- UB not reproduced (recorded in MAPPING.md): 00bf0720 stack underflow on empty-stack pop, 00bf11d0 null `ad` dereference, 00bf6b80 out[-1] read after soft-hyphen break, 00be7910 path-3 extension pointer on short paths, 00bf6260 letters[0x100] index.
- PLACEMENT.md: BASE crate verified present (**fo3_ui** for all groups); cross-module references from a mechanical pub/use scan (84 pub items; `crate::` outside tests only in g1a→trait_table); canon cross-calls between this lane's targets listed with placement rewrites.
