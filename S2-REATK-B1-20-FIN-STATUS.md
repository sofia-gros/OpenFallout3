# S2-REATK-B1-20-FIN STATUS (B1-20, f3blk_00ba0000, 47 VA)

Lane: FIN (integration). VM only. Scratch: step2-scratch-reatk-b1-ba0000. Clone: vm-drafts/reatk-b1-ba0000, branch reatk-b1-ba0000, HEAD da77641 (measured clean at start).

## Stage: placement

### drafted.tsv vs PLACEMENT
- drafted.tsv = 47 VA, all drafted, no holds (named_holds.tsv empty). PLACEMENT lists no VA list; module groups match drafted modules. drafted is authoritative.

### PLACEMENT claims verified by grep (measured, not trusted)
- crate:: cross-refs: g1d2->g1d, g1e2->g1e, g1g2->g1g, g1i2->g1i/g1i3/tables, g1i3->g1i/tables, g1j/g1j2->g1g, g1j2->g1j, g1i->tables: ALL confirmed in scratch src.
- Port functions named by PLACEMENT exist: g1a::frame_weight_14c0, g1a::mat3_mul_9610, g1b::partition_ad80, g1e::branch_normals_9fe0: confirmed.
- Destination crates fo3_gamebryo_core / fo3_bsa exist in BASE: confirmed.
- PLACEMENT's placement rewrites (merge split pairs g1d/g1e/g1g/g1i/g1j into single modules; rewrite seam calls to direct calls; rewrite g1j->g1g to destination math types) are NOT byte-identical operations. Per FIN rule 5, NOT performed: all 19 scratch .rs files are aggregated into ONE crate (fo3_gamebryo_core) with identical module names, so every crate:: path resolves unchanged and no file content changes. g1i's PLACEMENT destination fo3_bsa is therefore not used; rationale: pair-merging + cross-crate split + seam rewrites cannot coexist with byte-identical placement; seam rewrites deferred to verification phase (disclosed).
- Note: several placed files exceed the repo AGENTS.md 400-line guideline (they are canon-body-sized drafts, e.g. g1i2); byte-identical mandate of this FIN task takes precedence; splitting is a later refactor, not done here.

### deflate static table element-wise diff (vs canon f3_decomp f3staging/f3blk_00ba0000_o2.cpp and scratch bodies/ excerpts of same)
- EXTRA_LBITS 29, EXTRA_DBITS 30, EXTRA_BLBITS 19, BL_ORDER 19, BASE_LENGTH 29, BASE_DIST 30, LENGTH_CODE 256, DIST_CODE 512, STATIC_LTREE 288 pairs: ALL element-identical (0 diffs).
- STATIC_DTREE 30 pairs: canon body holds it via data-segment reference DAT_00ea6c08 (static_d_desc), no literal array in body text, so literal diff N/A; Rust table verified equal to the canonical construction (all len 5, codes = 5-bit bit-reversal of index), matching MAPPING derivation. No value mismatch found -> placement proceeds.

### FIN verification carry-overs (NOT fixed, for verification phase)
- 00ba4bd0 &distance alias write; 00bac160 side-vector quirk (dir x dir -> NaN) preserved; 00ba9e40 count==0 quirk; 00bbfa10 side-effect order; 00ba8300 exception path.

## Stage: committed / pre-test
- Placement commit: ae72b89 (19 g1 files byte-identical 19/19 via cmp; lib.rs +19 mod lines only).
- Adjustment commit: NONE (no path rewrites needed: single-crate aggregation keeps all crate:: paths valid; disclosed).
- Forbidden identifier grep on placed files (incl. comments, case-insensitive FUN_/DAT_/Cls_/GlobalObjectO2): 0 hits.
- Incident disclosed: initial cp overwrote destination lib.rs with scratch lib.rs; restored via git checkout before commit and re-appended registrations; verified diff = +19 lines only.

## Stage: tested
- Attempt 1: cargo check --offline --tests -p fo3_gamebryo_core: exit 0. cargo test --offline -p fo3_gamebryo_core: exit 0.
- flock: requested/acquired 2026-12-06T18:28:37Z, released 18:29:42Z (single acquisition, both commands inside). CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR target-fin-b120 (deleted after). Cargo.lock temporarily copied from sibling b018 (Window 118), deleted after.
- Results (from actual log lines): crate total 1055 passed / 0 failed. This lane (g1* tests): 42 passed / 0 failed — matches scratch-side measurement 42/0 exactly. No hk_string_ptr failure present.
