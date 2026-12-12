# S2-RA-33 STATUS — independent re-audit of row 009ae220 (ledger-G029)

Lane: RA-33 (independent re-auditor; did NOT write the fix). Implementer: VV-08F3.
Target: src/f3staging/f3blk_009a0000_o2_2.cpp, row 009ae220, port fn `hinged_body_apply`
in crates/fo3_physics/src/b079_solver3.rs.
Final form audited: clone ~/workspace/openfallout3/vm-drafts/vv-08f2 @ 635b511
(635b51173b3f09739be11c5420fb1a57377c2713), diff vs parent e5444bf = 1 file,
52 insertions / 2 deletions, hunks only in `hinged_body_apply` + its test module.

## Verdict: PASS — 009ae220

All elements below independently re-read from canon by RA-33 (not taken from
VV-08F2/VV-08F3 reports).

## Canon re-read by RA-33

- f3_decomp/src/f3staging/f3blk_009a0000_o2_2.cpp line 11335 (isNegative body, shown at 11333-11335):
  `return (r0<0)? hkVector4Comparison::MASK_X : 0;` — plain `< 0` test.
- Same file, call site line 12520: `signedAngle = FUN_008d3240(projectedReference.dot3(bodyReference));`
  line 12524: `if (hkMath::isNegative(crossComponent) != hkMath::isNegative(axisComponent)) signedAngle = -signedAngle;`
  Full canon body lines 12512-12527 also re-read (enabled early return, rotated dirs,
  distance / addMul4(-distance) / normalize3, cross + major-axis components, damping
  setMul4(dampingGain * m_invDeltaTime, angularVelocity), applyAngularImpulse with
  MakeCorrectiveImpulse(correctionGain * signedAngle * m_invDeltaTime, bodyAxis, damping)).
- f3_decomp/src/f3twins/small_11060633_00.cpp lines 27-32 (FUN_008d3240):
  `if (fabs(x) >= 1.0f) return (x > 0) ? 0.0f : 3.14159274f; return (float)acos(x);`
- Ledger canon trace: audit/chunks/ledger-G029.tsv line 66, row 009ae220 — matches
  the above sequence element for element.
- Note: the distinct hkMath::acos inline in the same canon file (lines ~11325-11331)
  uses 3.14159265358979f; that is NOT the helper used at this call site. The final
  form correctly uses the FUN_008d3240 constant 3.14159274f32.

## Element-by-element verification

1. **Sign test — PASS.** Final form (b079_solver3.rs, hinged_body_apply):
   `if (cross_component < 0.0) != (axis_component < 0.0) { signed_angle = -signed_angle; }`
   Plain `< 0.0` on BOTH components; no `is_sign_negative` remains in the function
   (the only `is_sign_negative` in the file is an assertion inside the new test,
   line 279, checking the resulting -0.0 impulse — not the sign test).
   At -0.0: `-0.0 < 0.0` is false in Rust, matching canon `(r0<0)` false at -0.0.
   The earlier wrong form using `is_sign_negative` (true at -0.0) is gone.

2. **Clamped acos — PASS.** Final form:
   `let dot = projected_reference.dot3(&body_reference);`
   `let mut signed_angle = if dot.abs() >= 1.0 { if dot > 0.0 { 0.0 } else { 3.14159274f32 } } else { dot.acos() };`
   Matches canon exactly: condition `fabs(x) >= 1.0f`, branch `x > 0 ? 0.0f : 3.14159274f`,
   constant EXACTLY `3.14159274f32`, else plain `acos`. Computation order preserved
   (dot computed once, before cross/major-axis extraction, as in canon).

3. **Regression tests — PASS (both exercise the elements; both would fail pre-fix).**
   - `hinged_negative_zero_cross_component_negates_angle`: local_reference (1.0,-0.0,0.0),
     local_axis (0.0,-1.0,0.0), desired (1.0,0.0,0.0), identity rotation.
     RA-33 trace: body_reference=(1,-0,0), projected=(1,0,0) (distance 0),
     cross = body_reference × projected = (-0.0, 0, 0) (x = -0.0*0 - 0*0 = -0.0),
     major axis 0 → cross_component = -0.0; axis_component = -1.0 (major axis 1).
     Plain test: false != true → negate → signed_angle 0.0 → -0.0 → impulse x = -0.0;
     test asserts x == 0.0 AND x.is_sign_negative(). Pre-fix: is_sign_negative(-0.0)=true
     == is_sign_negative(-1.0)=true → no negation → +0.0 → assertion fails.
   - `hinged_dot_slightly_above_one_gives_zero_angle`: local_reference (1.0001,0,0),
     local_axis (0,0,1), desired (1,0,0). RA-33 trace: dot = 1.0001 → |dot|>=1.0,
     dot>0 → angle 0.0; test asserts impulse not NaN and == 0.0.
     Pre-fix: plain acos(1.0001) = NaN → both assertions fail.

4. **Nothing else changed — PASS.** `git show 635b511` inspected by RA-33: single file
   b079_solver3.rs; production hunk replaces only the acos line and the sign-test line;
   remaining hunk is purely additive tests. All other trace elements (enabled return,
   rotated dirs, distance/add_mul(-distance)/normalize3 order, cross order
   body_reference × projected_reference, major-axis component extraction on both
   vectors, damping = angular_velocity * (damping_gain * inv_delta_time),
   impulse argument correction_gain * signed_angle * inv_delta_time, seam calls)
   are unchanged from e5444bf and match the canon/ledger trace above.

## Test leg (run by RA-33 itself)

- Fresh `git clone --local` from vv-08f2 into ~/workspace/openfallout3/vm-drafts/ra-33
  @ 635b51173b3f09739be11c5420fb1a57377c2713 (verified via git log/rev-parse).
- An execution-risk notice was attached to the clone's tool output; per the owner's
  pre-authorization (2026-12-07 14:57 JST) and the standing rule for this project's
  own output, it was noted and work continued — not parked.
- Command: PATH prepended with /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin,
  `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR=target-ra33, `cargo test -p fo3_physics`.
- Result: exit 0, ALL GREEN — lib 88 passed / 0 failed (86 baseline + the 2 new
  hinged regression tests), cell_unload 1 passed, world_object_debug_strings 2 passed,
  doc-tests 0. Matches VV-08F3's reported counts exactly.
- Private target dir target-ra33 deleted after the run (verified absent).

## Conclusion

Row 009ae220: **PASS** (100% computation-trace match on the audited elements).
No differing elements. RA-33 did not edit the ledger, did not flip, did not push.
With this PASS, per the brief's context, file f3blk_009a0000_o2_2.cpp is 54/54 merge-ready
(the other 53 rows were already flip-ready).
