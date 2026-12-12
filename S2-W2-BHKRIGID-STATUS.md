# S2-W2-BHKRIGID STATUS

Lane: S2-W2-BHKRIGID, worktree A:\Project\openfo3-s2-w22 (branch port/s2-w22, base 2413b32 verified clean).
Scope: src/unmapped/bhkrigidbody.cpp (divergent 2 / missing 15 / data 1),
src/unmapped/nibsplinebasis.cpp (divergent 1),
src/gamebryo2.2/corelibs/nianimation/nibsplinebasisdata.cpp (missing 7).
Ledgers: G353 (bhkrigidbody + nibsplinebasis), G060 (nibsplinebasisdata).
G004 hkRigidBodyInfo layout data row: adjacent file's ledger, covered as a
by-product via a runtime-layout struct in the new bhk module.

State: drafting (2026-12-04 23:50 JST). No builds/tests (verification queue).
Unproven: ConfigureBody / shape-swap canon .rdata float constants are
extern-only in the decomp source (no values in ledger or decomp); they are
implemented as named constants flagged unresolved.

## Result (2026-12-04)
Implemented, commit 5133124 on port/s2-w22 (local only, no push). Awaiting verification queue.
- bhkrigidbody.cpp: divergent 2 (post-load fixups; LoadBinary link-registration pass), missing 15, data 1 (motion-type name table) — new crates/fo3_physics/src/bhk_rigid.rs + lib.rs mod.
- nibsplinebasis.cpp: divergent 1 — CubicSplineBasis in fo3_render/src/animation.rs, evaluate_bspline_channel rewired to canon closed form for degree 3 / count>=4.
- nibsplinebasisdata.cpp: missing 7 — NiBSplineBasis ctor state, NiSplineImpl factory, create_spline_object, IsEqual, SaveBinary write, class name + viewer strings in fo3_nif/src/blocks/animation.rs.
- G004 hkRigidBodyInfo layout: RigidBodyInfo struct + offset constants in bhk_rigid.rs (rotation @0x30 before position @0x40, size 0xE0).
Unproven: 7 canon .rdata float constants (ConfigureBody clamps/limits, AABB extent limit, scale threshold, shape-swap amount) are extern-only in decomp + ledger; implemented as named constants = 0.0 flagged TODO(verify) — verification must resolve from the binary. No local rustc; syntax not compile-checked in this lane (by design, verification lane builds).
