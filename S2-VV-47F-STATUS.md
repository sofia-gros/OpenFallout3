# S2-VV-47F STATUS — finisher for src/bsshader/tallgrassshaderproperty.cpp row G008:42

Lane: VV-47F (finisher for VV-47, dispatched with owner pre-authorization stated in brief,
2026-12-07). Started: 2026-12-07 18:37 JST.
Target: ONE row — G008:42 (VA 00ae1080, PopulateGrassInstances) in draft bundle B022
(crates/fo3_render/src/b022_grass.rs + b022_grass_b.rs, draft commit ade23aa on base da77641).
The other 5 assigned rows are (a) drafted-match per VV-47 audit; their behaviour must not change.

## Clone
- Own fresh local clone created (did NOT trust vv-47/work): git clone --local from
  ~/workspace/openfallout3/vm-drafts/b022, branch nextwave-b022-draft, at
  ~/workspace/openfallout3/vv-47f/work. HEAD verified = ade23aa, tree clean.
  Origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git; git identity set
  (sofia-gros <sofiagros4@gmail.com>).

## Fix spec (from S2-VV-47-STATUS.md, governs)
1. Group-obtained semantics: populate must use the exact group produced by get-or-create;
   on geometry-lookup failure (no group) return immediately — NO UpdateBounds, NO node v47,
   NO VBSet Create. Internal helper returns (cache idx, group idx, remaining) or None;
   public get_or_create_grass_group keeps u16 return as wrapper (row 41 unchanged).
2. Precision: canon computes with double literals (65534.0, 32767.0, 1.0, 0.5, 100.0);
   double intermediates, single rounding to float on assignment. Mirror in draft.
3. Field type: third-value field read as float in canon; draft models as i32 + `as f32`.
   Change field to f32; update two test literals in b022_grass.rs (2 → 2.0, 0 → 0.0).

## Progress
- [x] Read VV-47 audit/status; fix spec extracted.
- [x] Clone created and verified (ade23aa, clean).
- [x] Read draft b022_grass.rs / b022_grass_b.rs and canon body (f3_decomp
      tallgrassshaderproperty.cpp lines 505–612; canon trace confirmed: total += count →
      per-group get-or-create with out-param group, null → immediate return → per-instance
      seed/pos/double-precision rand+scale/clamp/floor-add/push → UpdateBounds per group →
      node v47 → GetAt + VBSet Create; third-value field is float at offset 0x0C).
- [x] Apply fixes 1–3 (details in report section below).
- [x] Add/adjust tests: 6 new populate tests in b022_grass_b/tests.rs (split into a
      submodule file to keep every .rs under the repo 400-line rule; b022_grass_b.rs is
      now 101 lines, tests.rs 342, b022_grass.rs 372); 2 test literals updated in
      b022_grass.rs (third_value 2 → 2.0, 0 → 0.0).
- [x] Run scoped tests: `cargo test -p fo3_render b022` (flock-wrapped, jobs=2, private
      target under vv-47f/, deleted after the run). Result: lib target 23 passed / 0 failed
      (includes all 6 new populate tests and the 4 b022_grass tests with updated literals);
      other fo3_render test targets 0 matched the filter, 0 failed. Exit code 0.
- [x] Commit locally (no push): f576518 on branch nextwave-b022-draft, on top of ade23aa.
      3 files changed (b022_grass.rs, b022_grass_b.rs, new b022_grass_b/tests.rs).

## State: COMPLETE (fix applied + tested + committed; ledger NOT flipped — re-audit lane judges)
No remaining divergence known for row G008:42. Note for the re-audit lane: canon FloorF is a
cast-based floor; the port uses f32::floor — identical for all values inside i32 range; outside
that range the canon cast is undefined behaviour (outside the 100% target per standing rule).

## Fixes applied
1. Group-obtained semantics: new internal helper `get_or_create_grass_group_located`
   in b022_grass.rs returns Option<(cache idx, group idx, remaining)> — None exactly when
   the geometry lookup fails. Public `get_or_create_grass_group` is now a thin wrapper
   returning the remaining count (row 41 behaviour unchanged). `populate_grass_instances`
   uses the located (cache, group) directly — no predicate re-search — and returns
   immediately on None: no bounds update, no node update, no VB create (total-counter
   addition still happens first, as in canon).
2. Precision: rand1/rand2 and the scale expression are evaluated in f64 with the canon
   double literals (65534.0, 32767.0, 0.5, 1.0) and rounded once to f32 on assignment;
   the third-value term is (f32 product third × rand2) widened to f64, × 100.0, rounded
   once to f32, then floored and added (clamp stays before the floor addition, canon order).
3. Field type: `GrassParamBlock.third_value` changed i32 → f32 (canon reads the offset-0x0C
   field as float); populate uses it directly as f32 (no numeric conversion).
