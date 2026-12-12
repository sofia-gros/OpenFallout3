# S2-REATK-B1-23 STATUS (lane B1-23, canon f3blk_007a0000_o2.cpp, category B) — COMPLETE

Updated: 2026-12-07 (final).

## Target determination (file∩holds rule)
- Cluster pre-count: 33. Measured: **33** — no difference, no breakdown needed.
- Canon file: f3_decomp/src/f3staging/f3blk_007a0000_o2.cpp — 426 @f3 VAs ∩ category-B holds (3,805 B rows) = **33**: 007a0e40 007a2ea0 007a51f0 007a5620 007a7760 007aa400 007aaca0 007aaf60 007abe80 007ac3a0 007aec10 007af7b0 007b02f0 007b0540 007b2080 007b28c0 007b3c70 007b49e0 007b7890 007b8200 007b8c50 007b9530 007b97b0 007b9aa0 007ba040 007ba590 007bac40 007bb9c0 007bc740 007bcb40 007bcff0 007bdea0 007be5c0.
- Siblings excluded (recorded): f3blk_007a0000_o2_2.cpp (3 VAs, ∩B=0), f3blk_007a0000_o2_3.cpp (1 VA, ∩B=0), f3blk_007a0000_od.cpp (3 VAs, ∩B=0).
- FUNCTION-INVENTORY missing among the 33: **0** → inventory_missing_candidates.txt is empty.
- No VA excluded by the definition-elsewhere rule.

## Landed-VA check (Window 125)
- Overlap: **0 full landings, 0 partial** — grep over all drafted.tsv in the tree (excluding this lane) and over BASE crates for all 33 VAs: no hits. All drafted normally here; no MAPPING/PLACEMENT partial-landing notes required.

## Bodies recovery
- 33/33 recovered to step2-scratch-reatk-b1-7a0000/bodies/<va>.cpp, total **10,561 lines**.
- Brace balance: **33/33 balance 0 (OK)** — trace_check.tsv. No trace-loss restorations; no recovery-based named holds.

## Group 1 drafting (complete, no mid-group split)
- **All 33 VAs drafted, 10,561 body lines** (total ≤ ~11,000 band, so no remainder). Modules common + g1a–g1f, all ≤400 lines (38/192/107/120/162/141/188; tests.rs 368). drafted.tsv: 33 rows.
- named_holds.tsv: **empty** (header only).
- Derivation table in MAPPING.md was written BEFORE implementation (count-first: per-VA if/for/while/return occurrence counts for all 33 bodies). Precondition column included; pointer/offset element sizes stated (Point3 12 B, filter word 4 B).
- **Boundary-value column applied (Window 127)**: boundary table in MAPPING.md covers every threshold branch; test suite includes boundary cases (tests named `bnd_*`). Listed boundary cases were cross-checked against written expectations before running. **Boundary-origin expectation errors: 1** (007b02f0: 67108863 is not representable in f32 and rounds to the best-init value; test fixed to 67108860).
- Test expectations written from canon traces first. **Test-expectation-driven re-fetch: 1 bulk fix containing 2 expectation errors** — (1) 007abe80: the 65536 floor dominates the range² test value (canon rejects lsq=100 at range=10), test corrected to canon behaviour; (2) the 007b02f0 f32-representability item above. Plus 1 compile-stage type-annotation fix in tests (final_choice None inference; type-error category, not an expectation error). Real implementation bugs found by tests: **0**.
- Mid-checkpoint (Window 121): `cargo check` run as its own flock invocation after the modules were written — passed with 2 warnings only. Final: `cargo test --offline` under flock (request/acquire timestamps in build.log; first flock wait ~39 s, later waits ~0 s), CARGO_BUILD_JOBS=2, private target dir (deleted after use).
- **Tests: 49 passed / 0 failed** (evidence: step2-scratch-reatk-b1-7a0000/test.log, "test result: ok. 49 passed").
- Forbidden-identifier grep over all drafted .rs (code + comments): **0 hits**.

## Seams / UB hand-off
- Seams: all unidentified callees/globals/settings are named seams (ballistic angle solver and aim/trace closures in g1a, world-query and setting seams in g1b, heading/pitch seams in g1c, map-iterator entry list in 007a7760, sector-assign seam in 007ba040, force-adjust seam in 007bc740). FIN items listed in MAPPING.md/PLACEMENT.md: 007aec10 full element-level trace, 007b0540/007b2080 candidate-scan tails, 007af7b0 selection tail, 007bdea0 blocked-tail, 007a5620 log-format string identity, seam-driven sections (007b3c70 tick, serialisation and tree-dialogue builds) modelled as ordered event traces with their numeric sub-computations in g1d/g1f.
- UB not reproduced (recorded in MAPPING.md): 007b9aa0 uninitialised scaled.w read, 007be5c0 do-while reading hits[0] when count==0 (draft guards it), 007b8200 gravity-branch division by zero speed.
- PLACEMENT.md: BASE crate verified present (**fo3_combat** for all groups); cross-module references from a mechanical pub/use scan (81 pub items; `crate::` outside tests only the common::P3 uses); canon cross-calls between this lane's targets listed, distinguishing real seam wirings (007bac40→007ba590 trace, 007b3c70→007aec10/007b0540, 007aaf60→007aaca0) from modelled-as-data call traces (SerEv/TreeEv/Ev, not placement rewrites).
