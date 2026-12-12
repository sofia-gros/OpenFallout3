# S2-VV-17F2 STATUS — Fix lane VV-17F2 (implementer; judge ≠ implementer)

Scope: the 2 rows found MISMATCH by independent re-audit RA-26 in
src/f3staging/f3blk_00a80000_o2_2.cpp (ledger-G032, MOPP build side), both
float-truncation precision elements.
Base: commit 161fdde. Work clone: ~/workspace/openfallout3/vm-drafts/vv-17f2
(fresh local clone of the vv-17 lineage, branch nextwave-b062-draft,
origin re-pointed to GitHub, never pushed).
Fix commit: 0e78810bce27a1a42d667a90818d0cea14e06380 (on top of 161fdde).

Classification of both rows: **class (b) fixed-by-me — needs independent RA**.
This lane flipped nothing, edited no ledger, and claims no PASS.

## Row 00a92f00 — setup_sphere_query (crates/fo3_physics/src/b062_havok_b.rs)

Canon evidence (re-read by this lane in f3_decomp/src/f3staging/f3blk_00a80000_o2_2.cpp,
lines 562–574, and ledger-G032 canon trace):
- `double inverseScale = 1.0 / context->unk10.w;` (double local)
- State field is float: `float inverseScale;` and `state.inverseScale = inverseScale;`
  — the value is truncated to float at the store.
- `bounds.radius.setAll((float)(state.inverseScale * DAT_00e80570));` — the
  multiplicand is the FLOAT-stored state.inverseScale, promoted back to double
  for the product with the double constant.
Pre-fix port multiplied the untruncated double local:
`bounds_radius: (inverse_scale_d * unit_scale) as f32`.
Fix (exactly RA-26's shape):
`bounds_radius: ((inverse_scale as f64) * unit_scale) as f32`
where `inverse_scale = inverse_scale_d as f32` is the stored float value.
The adjacent explanatory comment was updated to match. All other elements of
the row were already matching per RA-26 and were not touched.

## Row 00a991d0 — build_fan (crates/fo3_physics/src/b062_havok_c.rs)

Canon evidence (same canon file, lines 2187–2195 and 2283–2286):
- `float MagnitudeSquared() const { return (double)(x*x)+y*y+z*z; }` — the
  return type is float, so the double sum is truncated to float on return.
- Caller: `float lengthSquared = normal.MagnitudeSquared(); if (lengthSquared==0.0f) return 2;`
- `Normalize()`: `float squared = MagnitudeSquared(); inverse = 1.0f / float(sqrt(double(squared)));`
  — both the zero test and the inverse consume the truncated float.
Pre-fix port kept the sum in f64 end-to-end (zero test on f64, inverse from
the untruncated sqrt). Fix: the double sum (each term `(c*c) as f64`, the f32
product promoted — unchanged from the pre-fix form, as RA-26 confirmed the
sum itself matches) is now truncated once:
`let length_squared = ( ...f64 sum... ) as f32;`
the zero test compares that f32 against 0.0, and the inverse reuses it:
`let inverse = 1.0f32 / ((length_squared as f64).sqrt() as f32);`
i.e. 1.0f / float(sqrt(double(squared))) exactly as canon. The adjacent
explanatory comment was updated to match. No structural element was touched.

## Regression tests added (3)

- `sphere_setup_radius_uses_float_stored_inverse` (b062_havok_b.rs):
  origin.w = 651.596435546875, unit_scale = 7887.23372263178 — a rounding
  boundary where the two multiplicands give results 1 ulp apart; asserts
  bounds_radius bits == 0x4141abef (canon form).
- `fan_normalize_uses_float_truncated_length` (b062_havok_c.rs):
  fan with tip (0, -8.377404, -5.568979) giving cross (0, -5.568979, 8.377404);
  asserts the normalized face normal bits y == 0xbf0db8d3, z == 0x3f55312d
  (canon form; the untruncated form is 1–2 ulp off).
- `fan_tiny_cross_returns_2` (b062_havok_c.rs): degenerate fan with cross
  component ≈1e-23 (tip (0, -1e-23, 0)); asserts build_fan returns 2.

Pre-fix behaviour of the new tests (run against 161fdde + tests only):
- sphere test: FAILED (got bits 0x4141abf0, expected 0x4141abef) — discriminates.
- fan_normalize test: FAILED (got y bits 0xbf0db8d5, expected 0xbf0db8d3) — discriminates.
- fan_tiny test: PASSED pre-fix too — it pins the canon degenerate outcome but
  does not discriminate in the port's arithmetic (the f32 cross-component
  square underflows to 0 in both forms, so both return 2). Recorded honestly;
  the discriminating coverage for this row is the fan_normalize test.

## Scoped test (this lane)

Command (toolchain 1.99.1 via /home/hatch/.rustup path prepend,
flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=.vv17f2-target, deleted after the run):
`cargo test -p fo3_physics` — exit code 0, ALL GREEN:
- lib unittests: 56 passed / 0 failed (53 baseline + 3 new)
- tests/cell_unload_test.rs: 1 passed / 0 failed
- tests/world_object_debug_strings_test.rs: 2 passed / 0 failed
- doc-tests: 0 passed / 0 failed
Total: 59 passed / 0 failed (RA-26 baseline was 56 total; +3 new tests).

## Bottom line for the parent

Both RA-26 MISMATCH rows received exactly the one-expression precision fixes
RA-26 prescribed, verified against the canon bodies re-read by this lane.
Both rows are class (b) fixed-by-me and require a short independent re-audit
of just these two rows before the 21-row file can be treated as merge-ready.
No ledger edits, no flips, no push.
