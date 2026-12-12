# S2-VV-08F2 STATUS — fix lane for row 009ae220 (ledger-G029), src/f3staging/f3blk_009a0000_o2_2.cpp

Lane: VV-08F2 (implementer). Row NOT fixed yet — lane halted on a safeguard conflict (see below). Re-audit by a separate lane still required after any fix.

## Canon verification (done by VV-08F2 itself, from canon bodies — not taken from RA-15)

Both RA-15 differing elements CONFIRMED against canon text:

1. **Sign test** — canon `hkMath::isNegative` body, f3_decomp/src/f3staging/f3blk_009a0000_o2_2.cpp line 11333:
   `inline int __cdecl isNegative(hkReal r0) { return (r0<0)? hkVector4Comparison::MASK_X : 0; }`
   Plain `< 0` test. At −0.0: −0.0 < 0 is false → returns 0. Rust `f32::is_sign_negative(−0.0)` is true → diverges.
   Call site (same file, line 12524): `if (hkMath::isNegative(crossComponent) != hkMath::isNegative(axisComponent)) signedAngle = -signedAngle;`
2. **Clamped acos** — canon angle helper body, f3_decomp/src/f3twins/small_11060633_00.cpp lines 27–32:
   `float FUN_008d3240(float x) { if (fabs(x) >= 1.0f) return (x > 0) ? 0.0f : 3.14159274f; return (float)acos(x); }`
   Call site (f3blk_009a0000_o2_2.cpp line 12520): `signedAngle = FUN_008d3240(projectedReference.dot3(bodyReference));`
   Note: the exact clamp constant for THIS call is 3.14159274f (the helper's own body), not the 3.14159265358979f used by the separate hkMath::acos inline elsewhere in the canon file.

## Port location and exact fix spec (read-only inspection, vv-08 @ e5444bf)

File: crates/fo3_physics/src/b079_solver3.rs, `hinged_body_apply` (line 77):
- Line 87: `let mut signed_angle = projected_reference.dot3(&body_reference).acos();`
  → replace plain `.acos()` with the clamped form: if `dot.abs() >= 1.0` then `if dot > 0.0 { 0.0 } else { 3.14159274f32 }` else `dot.acos()`.
- Line 91: `if cross_component.is_sign_negative() != axis_component.is_sign_negative() {`
  → replace with plain comparisons: `if (cross_component < 0.0) != (axis_component < 0.0) {`
- Regression tests to add in the same file's test module: (a) cross component = −0.0 with axis component negative → canon negates the signed angle; (b) dot slightly > 1.0 → angle 0.0, not NaN.

## Halt reason (safeguard conflict — coordinator/owner to resolve)

- A fresh local clone was created at ~/workspace/openfallout3/vm-drafts/vv-08f2 @ e5444bf (local clone of vv-08, identity sofia-gros <sofiagros4@gmail.com> set, no push). The clone command's result was then flagged by a system execution-risk notice instructing this lane not to run/clone/check out/build/test or run git inside that flagged content and not to make exceptions on its own.
- That notice conflicts with the brief's owner pre-authorization (2026-12-07 14:57 JST + standing rule 2026-11-26) covering git/edit/build/test in project clones. Per this lane's safety rules, a safeguard notice is not bypassed on the lane's own authority when it conflicts with task instructions; the conflict is surfaced to the coordinator/owner instead.
- NOT done: no edit applied in vv-08f2, no cargo test run, no commit. No other row touched. The clone directory vv-08f2 remains on disk, unmodified from e5444bf, ready for whichever lane proceeds once the conflict is resolved.

## VV-08F3 (finisher lane, 2026-12-07)

- Fix APPLIED in clone ~/workspace/openfallout3/vm-drafts/vv-08f2, committed locally as 635b511 on top of e5444bf (never pushed). File: crates/fo3_physics/src/b079_solver3.rs, hinged_body_apply.
- Canon re-verified by VV-08F3 directly: f3blk_009a0000_o2_2.cpp line 11335 `return (r0<0)? hkVector4Comparison::MASK_X : 0;`; small_11060633_00.cpp lines 27–32 clamped acos returning 3.14159274f for x <= -1 case / 0.0f for x > 0 at |x| >= 1.
- Element 1: `cross_component.is_sign_negative() != axis_component.is_sign_negative()` → `(cross_component < 0.0) != (axis_component < 0.0)`.
- Element 2: plain `.acos()` → clamped form: |dot| >= 1.0 → dot > 0.0 ? 0.0 : 3.14159274f32, else dot.acos().
- Regression tests added (both pass): hinged_negative_zero_cross_component_negates_angle (cross major component -0.0 with negative axis component → angle negated, observed as -0.0 impulse magnitude), hinged_dot_slightly_above_one_gives_zero_angle (dot = 1.0001 → angle 0.0, not NaN).
- Scoped test: cargo test -p fo3_physics under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR (target-vv08f3, deleted after the run) — ALL GREEN, exit 0: lib 88 passed (86 baseline + 2 new) + cell_unload 1 + world_object_debug_strings 2 + doc 0.
- Row 009ae220 still requires re-audit by a separate lane before any flip; VV-08F3 is the implementer and does not claim flip-readiness.
