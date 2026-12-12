# S2-RA-13 STATUS — independent re-audit of VV-11F class-(b) rows, f3blk_00a00000_o2.cpp (ledger-G030)

Lane: RA-13 (independent re-audit; judge ≠ implementer VV-11F). Date: 2026-12-07 JST.
Target: clone ~/workspace/openfallout3/vm-drafts/vv-11/repo @ commit 2411610 (read-only). Canon derived independently from ledger-G030 canon_trace AND the canon bodies in ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00a00000_o2.cpp (via vv11f-scratch extractions, spot-checked against the ledger traces, which agree verbatim).
Scope: ONLY the 5 class-(b) rows. Verdicts are element-level (computation trace), per RULES.md / VERIFICATION.md.

## Row verdicts

### 00a029e0 — PASS
- Canon: IF count<=0 RET; o=out+10; DO { o[-2..5] = item fields 0x1a0,0x1a4,0x1a8,0x1ac,0x1b0,0x1b4,0x1b8,0x1bc (8 writes, dest out+8..+15) FIRST; then o[-10..-3] = fields 0x130,0x134,0x138,0x13c,0x150,0x154,0x158,0x15c (8 writes, dest out+0..+7); o+=16 } WHILE ++i<count.
- Port (b070_havok_copies.rs `gather_context_block`, final form): GatherItem.block_b is documented as the 0x1a0..0x1bc block, block_a as the 0x130..0x15c block. Loop writes `out[o+8+j]=block_b[j]` for j=0..8 FIRST, then `out[o+j]=block_a[j]`, o+=16 per item; empty slice returns immediately (equivalent to count<=0 for a slice length).
- Element check: write order (block_b→+8..15 before block_a→+0..7), per-item stride 16, iteration count/order, early return — all 1:1. No differing element.

### 00a0a260 — PASS
- Canon: initial=arg; node=initial; DO { IF lookup(initial,&result) RET result; node=node.next() } WHILE node; RET initial.flag()?1:2. The lookup argument is `initial` on EVERY iteration; node advance only sets the iteration count (chain length, initial included).
- Port (b070_havok_metadata.rs `lookup_class_value_in_chain`, final form): `initial = nodes[0]`; loop calls `lookup_class_value(table, initial, &mut result)` every iteration and returns result on hit; loop body executes exactly nodes.len() times (i increments, break at i>=len); fall-through returns final_flag()?1:2.
- Element check: lookup argument identity (always initial), iteration count (= chain length; verified for len=1: canon exits after 1 lookup when next() is null, port runs 1 iteration), return values 1/2 via the final-flag seam bound to initial. Empty-slice guard is port-only but canon presupposes a non-null arg (do-while), so no defined-behaviour difference. No differing element.

### 00a0b990 — PASS
- Canon backward loop: va=mulLanes(invMassesA,x); vb likewise; la=setMul3r(jac.lin, va.w); lb=setMul3r(jac.lin, vb.w); a.linVel xyz += la xyz (3 lanes); b.linVel xyz -= lb xyz; va.mul3r(jac.angA); vb.mul3r(jac.angB); a.angVel.add3(va); b.angVel.add3(vb) (ADD on both sides); impulses[j] += x, j descending with i.
- Port (b070_havok_chain.rs `solve_chain`, final form): va_ang/vb_ang built as [va[k]*ang[k] for k=0..2, va[3]] — i.e. mul3r semantics with w lane preserved in the temporary; then ONLY lanes 0..2 are added into a.ang_vel and b.ang_vel (`a.ang_vel[0..2] += va_ang[0..2]`, same for b, ADD on both sides). ang_vel[3] (w) is never written in the backward loop. linVel adds/subtractions are 3-lane; impulses[i] += x with i descending matches canon's j (j==i throughout).
- Element check: the fixed element (3-lane add3, w untouched) matches canon exactly; surrounding forward/backward elements (lam[-1]=0 sentinel, rhs = s*lin.w − horizontalAdd3(sum), lam recurrence, x = lam[i] − x*upper) re-verified 1:1. No `vec4_add` remains on ang_vel (grep-verified). No differing element.

### 00a0af50 — PASS
- Canon scratch defaults, in assignment order: unk0C=1, unk10=1, unk14=0, unk18=0, unk5C=0, unk60=0, unk64=0x80000000, unk68=0, unk6C=0, unk70=0, unk74=0, unk78=0, unk7C=0; then result=body(input,0,0,&s); capacity=s.unk64; IF (capacity&0x80000000)==0 pool.free(s.unk5C,(capacity&0x3fffffff)*4,0x17); RET result.
- Port (b070_havok_solver.rs, final form): ScratchDefaults now carries all 13 assigned fields in canon order — unk0c=1, unk10=1, unk14=0, unk18=0, unk5c=0, **unk60=0**, unk64=0x8000_0000, **unk68=0, unk6c=0, unk70=0, unk74=0, unk78=0, unk7c=0** — `scratch_defaults()` returns exactly these values (test `scratch_defaults_values` green). `run_with_scratch`: body seam first, capacity check `(capacity & 0x8000_0000)==0`, free size `(capacity & 0x3fff_ffff)*4`, result returned — order/condition/formula match (pool lookup and 0x17 kind are seam-internal).
- Element check: the previously missing seven zero fields are present with value 0 in the correct positions relative to unk64. No differing element in the audited fix.
- Residual seam note (not a verdict changer, same modelling as accepted in VV-11F's record): `run_with_scratch` reads capacity from the immutable defaults passed to the body seam, so a body-side mutation of unk64 (canon reads s.unk64 after the call) is not modelled. This is the pre-existing seam abstraction for callee row 00a0a680, outside the class-(b) element audited here; flagged for the file-level flip review.

### 00a05900 — PASS
- Canon (row trace): eps=1.192092896e-07; set4x4ColumnMajor; translation=getTranslation; cur=getRotation; DO { prev=cur; invT=prev; invT.invert(eps); invT.transpose; tmp=prev; tmp.add(invT); cur.setMul(0.5,tmp); i++ } WHILE i<30 && !cur≈prev(eps); basis=cur; c0,c1,c2 = columns normalize3; cross=c1×c2; det=cross·c0; IF det<0 c0.mul4(−1); flips=det<0; rot.setCols; q=quat(rot), rotation=q normalized; qInv=setInverse(rotation); rotInv.set(qInv); scaleAndSkew=rotInv*getRotation; scale=(sas00,sas11,sas22,0); hasScale=!scale.equals3(one,1e-3); invScale=diag(1/scale); skew=invScale*scaleAndSkew; hasSkew=!skew≈identity(1e-3). No det==0 branch and no identity fallback anywhere in the canon body or in the callee reference within this file.
- Port (b070_havok_decomp.rs, final form): `decompose_transform` reproduces the above sequence (re-verified element-by-element, incl. loop condition order i<30 && !approx, 0.5 factor, det/flips order, both 1e-3 constants). Helper `mat3_inverse` (the invert(eps) seam) is now a pure adjugate/determinant computation: det via Laplace expansion in canon-consistent term order (a00·(a11a22−a12a21) − a01·(a10a22−a12a20) + a02·(a10a21−a11a20)), inv=1/det, all 9 adjugate entries verified against the cofactor-transpose formula. The invented `if det == 0.0 { return identity }` branch is GONE (grep-verified: no det==0 test remains); singular input now flows through 1/det with no invented value.
- Element check: the removed fallback was the only invented element; none remains. No differing element. (Callee-level invert(eps) epsilon-singularity semantics live in the callee, not in this row's trace — same seam treatment as VV-11F's record.)

## Test record (RA-13's own run)
- Fresh LOCAL clone: ~/workspace/openfallout3/vm-drafts/ra-13 (git clone --local from vv-11/repo), checked out at 2411610.
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=<clone>/.ra13-target, cargo (rustup toolchain 1.99.1 per HANDOVER.md §7) `cargo test -p fo3_physics b070`.
- Result: **22 passed, 0 failed** (0 ignored; 40 filtered out in the lib target) — independently reproduces VV-11F's count. Relevant tests green: gather_writes_blocks_in_order, chain_lookup_falls_back_to_flag, chain_solve_single_link, scratch_defaults_values, decompose_identity, decompose_uniform_scale.
- Private target directory deleted after the run. Nothing pushed. vv-11 clone untouched (read-only use).

## Summary
- PASS: 5/5 — 00a029e0, 00a0a260, 00a0b990, 00a0af50, 00a05900.
- MISMATCH: 0.
- All 5 class-(b) rows are flip-ready from this lane per VERIFICATION.md §4 (element records above + own green scoped test + judge ≠ implementer), with the one seam note on 00a0af50 recorded for the file-level flip review.
