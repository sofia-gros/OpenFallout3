# S2-REATK-B1-20 STATUS (lane B1-20, canon f3blk_00ba0000_o2.cpp, category B) — COMPLETE

Updated: 2026-12-07 (final).

## Target determination (file∩holds rule)
- Cluster pre-count: 48. Measured: **47** — difference of 1, breakdown below.
- Canon file (real path): f3_decomp/src/f3staging/f3blk_00ba0000_o2.cpp — 489 unique @f3 VAs ∩ category-B holds (3,805 B rows total) = **47**.
- Difference: B-hold VA **00ba0c30** (B119, ledger-S022:11) has NO @f3 entry in this canon file; it appears only as a declaration/callee reference (lines 1602/2092/2146). Its definition lives in f3blk_00b80000_o2.cpp → that file's lane owns it; excluded here per the file∩holds rule.
- Siblings excluded (recorded): f3blk_00ba0000_o2_2.cpp (8 VAs, ∩B=0), _o2_3.cpp (2, ∩B=0), _o2_4.cpp (1, ∩B=0).
- FUNCTION-INVENTORY missing among the 47: **0** → inventory_missing_candidates.txt is empty (file present).

## Landed-VA check (Window 125)
- Overlap: **0** (full + partial). Method: recursive grep of all drafted.tsv in the tree for all 47 VAs (background full scan, completed): no hits. BASE crates scanned during PLACEMENT work: no existing implementations of these VAs (the SpeedTree/deflate bodies were unimplemented holds). Nothing re-implemented; no partial landings, so no MAPPING/PLACEMENT partial notes beyond this line.

## Bodies recovery
- 47/47 recovered to step2-scratch-reatk-b1-ba0000/bodies/<va>.cpp, total **6,413 lines**.
- Brace balance: **47/47 balance 0 (OK)** — trace_check.tsv. No trace-loss restorations needed; no recovery-based named holds.

## Group 1 drafting (complete, no mid-group split)
- **47 VAs drafted, 6,413 body lines** — the whole target fits the ~11,000-line group-1 band, so group 1 = all 47; named_holds.tsv is empty (header only). Modules g1a–g1j plus split pairs (g1d2/g1e2/g1g2/g1i2/g1i3/g1j2) and table modules (g1i_tables/g1i_tables2), all ≤400 lines, in step2-scratch-reatk-b1-ba0000/src/. drafted.tsv: 47 rows.
- Derivation table written in MAPPING.md BEFORE implementation (count-first, precondition column, pointer/offset element sizes stated). Test expectations were written from canon traces first. Test-expectation-driven re-fetch: **none from implementation** — one bulk fix pass corrected 1 implementation bug (partition swap operand in g1b) and 3 test-expectation miscalculations, each re-derived from the canon body text (0x00ba9e40 count==0 walk block, 0x00bb4860 records[i] index space, send_bits full-value OR for 0x00ba0230); documented in MAPPING.md.
- Mid-checkpoint (Window 121): cargo check after all module groups ran first (deviation: check ran after the full group rather than after the first module group; errors were borrow/suffix issues in g1i/g1j, fixed in bulk). Final: `cargo test --offline` under flock (request/acquire timestamps in build.log; waits were ~0 s — every acquire matched its request second), CARGO_BUILD_JOBS=2, private target dir (deleted after use).
- **Tests: 42 passed / 0 failed** (evidence: step2-scratch-reatk-b1-ba0000/test.log, "test result: ok. 42 passed").
- Forbidden-identifier grep over all drafted .rs (code + comments): **0 hits** (one comment occurrence found and removed before the final grep).

## named_holds.tsv
- Empty (0 VAs). Bands: all zero. The only excluded VA is 00ba0c30, which is not a hold of this lane at all (belongs to f3blk_00b80000_o2.cpp per the file∩holds rule).

## Seams / UB hand-off
- Seams: all unidentified callees/globals/layouts are named host-trait seams or seam constants (degrees divisor, wrap constants, random sources, reader streams, geometry/mesh/particle hosts, deflate helper seams for 0x00ba0ec0). Deflate static tables were transcribed from the canon bodies (extra/base/length/dist codes, static trees) into g1i_tables.rs / g1i_tables2.rs — FIN to diff them element-wise.
- UB: canon UB not reproduced — 0x00ba3c00 32-bit pointer-arithmetic copy (modelled on byte contents), 0x00ba9fe0 zero-tangent normalize (arithmetic preserved). Recorded in MAPPING.md.
- FIN items (in MAPPING.md + PLACEMENT.md): 0x00ba4bd0 &distance aliasing write, 0x00bac160 dir×dir side vector quirk (do not fix), 0x00ba9e40 count==0 walk quirk, 0x00bbfa10 global side-effect order, 0x00ba8300 exception-path partial state, deflate table element-wise diff, plus the placement rewrite list for in-lane cross-calls (0x00ba14c0 / 0x00ba9610 / 0x00baad80 / 0x00ba9fe0 seams → direct calls).
- PLACEMENT.md: BASE crates verified present (fo3_gamebryo_core for the SpeedTree/geometry groups, fo3_bsa for the deflate group); cross-module references listed from a mechanical pub/use scan (169 pub items).
