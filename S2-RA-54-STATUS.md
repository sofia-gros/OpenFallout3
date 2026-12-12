# S2-RA-54 STATUS — re-audit src/bsshader/tallgrassgroup.cpp (G008, 3 rows)
Started: 2026-12-07 18:25 JST. Judge only; no port code modified, no ledger flip.
Clone under audit: ~/workspace/openfallout3/vv-36/work @ 7ebb741 (branch nextwave-b010-draft).

## Element comparison (done, against f3_decomp canon directly)
- Reset 00b59950: memset order/sizes, -10.0 loop, shared -= contribution, contribution=0, UpdateBounds last — port reset_grass_group matches element-for-element.
- Destroy 00b59e70: unconditional InsertReferenced, conditional parent insert, four clears, Reset, buffer A conditional free, buffer B unconditional free — port destroy_grass_group matches (aux clear order 0x0C/0x08 indistinguishable, no observable effect, as VV-36 noted).
- Constructor 00b599c0: full ordered sequence re-derived — tag/strand/source-ref order, allocations, m12=0, Reset, conditional root release, useStyleOne==1, property (renderer_level>=2 && detail_flag), extra attach, geometry material/parent, flag arithmetic (low-byte bit 4 of flags_a, field_38=0 only on change, |=4 / &=!4; flags_b 0x2000 set/clear), Attach geometry, m58=2, geometry ref, total = vertex_count × 32-bit read of (strand_count | following 16 bits << 16) with wrapping i32 multiply, GridBuffer(total,1), config(1), upload(0, vertices, total*4, 0), setup(0,0,0,1,total,4,4), setBuffer, FinalizeRoot(0,0), node assign/retain, small/other creation, child ResetShared order, AttachRoot(root,1) — port construct_grass_group matches.
- Seed seam judgment: GrassGeometrySeed only supplies the geometry object's own constructor outputs (initial flags_a/flags_b/field_38), which are NOT in this canon body; every operation this row itself performs on them is present in the port in canon order. No row behaviour is smuggled into the seed. Seam faithful.
- Cosmetic (not a verdict input): b010_geometry_d.rs is 470 lines vs the 400-line house guideline (VV-36F note confirmed by line count).

## Tests (independent run by RA-54, 2026-12-07)
- Command: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under ra-54/ (deleted after), `cargo test -p fo3_gamebryo_core b010_geometry`.
- Result: 12 passed / 0 failed (1034 filtered out). Includes reset_row_zeroes_and_marks (00b59950), destroy_row_event_order (00b59e70), and construct_row_style_one_high_quality / construct_row_style_two_flag_clearing / construct_row_flag_bit_already_set_keeps_field (00b599c0). Confirms VV-36F's 12/12 record independently.

## VERDICTS
- 00b59950 Reset: PASS
- 00b599c0 Constructor: PASS (seed seam faithful — see above)
- 00b59e70 Destroy: PASS
- tallgrassgroup.cpp: 3/3 PASS — MERGE-READY (commit 7ebb741 in vv-36/work).
- Record-only note: b010_geometry_d.rs is 470 lines vs the 400-line house guideline; not a verdict input.
