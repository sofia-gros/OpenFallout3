# S2-PARTICLE-FIX-SCALEDTIME-2 — Status

- Lane: S2-PARTICLE-FIX-SCALEDTIME-2 (repair lane, STEP 2)
- Scope: fix exactly E1/E2/E3 from RA of 9cc1541 on port/s2-w27
  (A:\Project\openfo3-s2-w27, crates/fo3_render/src/particle_system.rs)
- Baseline (stated): fo3_render at 9cc1541: 50 lib + 1 integration tests
- Started: 2026-12-05 20:30 JST
- State: DONE — committed 55852b7, tests 53 lib + 1 integration pass

## Repairs
- E1: remove added !hi.is_nan() && !lo.is_nan() gate (NaN hi/lo -> switch runs -> NaN)
- E2: scaled:=lo path ONLY on span == 0.0 exactly (NaN span -> fmod path -> NaN)
- E3: case-0 dividend rounded to f32 before f64 remainder
- M1 modelling stands, untouched. No ledger edits. Local commit only, no push.

## Evidence
- (pending)
- HEAD verified on PC before editing: 9cc1541 on port/s2-w27, clean tree.
- Expected delta: +3 lib tests (nan_key_time_still_runs_the_transform,
  infinite_equal_key_times_yield_nan_not_lo,
  wrap_remainder_uses_single_precision_dividend) -> 53 lib + 1 integration.
- E3 expectation derived by hand: scaled 8388609, lo 0.5, span 4:
  f64 diff 8388608.5 -> f32 8388608 -> fmod 0 -> result 0.5 (old port: 1.0).

## Result — DONE
- New commit: 55852b7afc7cced33184e3ac95888d23bbd3ff3c on port/s2-w27,
  on top of 9cc1541e7d4f1d2f6aa19e213d467881ae0e6733 (verified HEAD before editing).
  1 file changed (crates/fo3_render/src/particle_system.rs), +43/-9. Local only, no push.
- E1: removed the added !hi.is_nan() && !lo.is_nan() gate lines; the switch
  gate is now only hi != -FLT_MAX && lo != +FLT_MAX.
- E2: both cycle 0 and cycle 1 branch conditions changed from
  !span.is_nan() && span != 0.0 to span != 0.0 (lo path only on exact zero span;
  NaN span flows through the remainder path to NaN).
- E3: cycle-0 dividend changed from (scaled as f64 - lo as f64) to
  (scaled - lo) as f64 — the f32 subtraction rounds the dividend to single
  precision before the f64 remainder. M1 modelling untouched; nothing else changed.
- Tests (PC, CARGO_BUILD_JOBS=2, private target A:\Project\openfo3-s2-w27-target-fix2,
  log A:\Project\openfo3-re\staging\fix2-test.log):
  baseline 50 lib + 1 integration -> post-edit 53 lib + 1 integration, all pass
  (plus 1 ignored doc-test, as in baseline shape). New tests, all ok:
  nan_key_time_still_runs_the_transform,
  infinite_equal_key_times_yield_nan_not_lo,
  wrap_remainder_uses_single_precision_dividend.
- Note: first test attempt via a PowerShell script died early from PS 5.1
  NativeCommandError handling of cargo stderr; re-run via cmd redirection
  completed cleanly. cargo fmt --check on the crate shows many pre-existing
  diffs in untouched files; the one hunk in my edited region was adjusted to
  the rustfmt-preferred form.
