# S2-RA-62 STATUS — Single-row re-audit: tallgrassshaderproperty.cpp G008:42

Lane: RA-62 (judge, read-only on port code; never flips ledger)
Target: src/bsshader/tallgrassshaderproperty.cpp row G008:42 (PopulateGrassInstances)
Fix under audit: VV-47F clone ~/workspace/openfallout3/vv-47f/work, commit f576518 atop ade23aa
Started: 2026-12-07 19:04 JST

## Log
- 19:04 Lane opened. Reading VV-47 / VV-47F status records, canon, and fixed draft.
- 19:1x Canon read in full (f3_decomp tallgrassshaderproperty.cpp, PopulateGrassInstances
  lines 505–612 region + GrassParamF + FloorF + GetOrCreateGrassGroup). Diff f576518 vs
  ade23aa inspected in full; current b022_grass.rs / b022_grass_b.rs read.
- Element verdicts (details in final report):
  1. Group-obtained semantics: CONFIRMED FIXED. Draft: total += count first (line 49),
     then located helper; None → immediate return, no bounds/node/VB. Located group used
     directly (cache_idx, gi from helper), no predicate re-search anywhere in populate.
  2. Precision: CONFIRMED FIXED. rand1/rand2 in f64 with 65534.0/32767.0/0.5/1.0/2.0,
     single `as f32` rounding; scale in f64, single rounding; third term = (f32 product
     third×rand2) widened to f64 ×100.0, single rounding; clamp BEFORE floor addition.
  3. Third-value field: CONFIRMED FIXED. GrassParamBlock.third_value i32→f32; canon
     GrassParamF.m_iThirdValue is float at offset 0x0C (0x00 int, 0x04 ulong, 0x08 int,
     0x0C float). Grep: field read only by populate; get_or_create copies raw bytes only.
- Row-41 confinement: CONFIRMED. Located helper body is the original get_or_create body
  verbatim except return expressions carry (cache_idx, group_idx, remaining) with the
  same values; public wrapper maps None→0 / Some→remaining. Same side-effect order.
  Diff touches only b022_grass.rs (field type, wrapper split, 2 test literals),
  b022_grass_b.rs (populate), new tests.rs. Rows 35–38 functions untouched.
- Floor reasoning: CONFIRMED (see report). Cast floor == f32::floor for all f32 with
  |f| < 2^31; outside, canon (int) cast is UB → outside target per standing rule.
- Test leg RUN BY THIS LANE: `cargo test -p fo3_render b022` in vv-47f/work
  (flock-wrapped, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under ra-62/,
  deleted after the run). Exit code 0. Lib target: 23 passed / 0 failed — includes
  all 6 new populate tests and the b022_grass tests with updated literals; other
  fo3_render test targets 0 matched the filter, 0 failed. Matches VV-47F's record.

## Verdict
- **PASS** — row G008:42 (PopulateGrassInstances). All 3 VV-47 defects confirmed fixed
  element-by-element against canon; full trace otherwise matches; row 41 behaviour
  unchanged; no other row of the file altered. File completes 6/6 → merge queue
  (ledger flip is the coordinator's, not this lane's).
