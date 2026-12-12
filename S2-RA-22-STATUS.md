# S2-RA-22 STATUS — independent re-audit of VV-10F2's 3 fixes, f3blk_00a40000_o2_3.cpp (ledger-G031)

Started: 2026-12-07 16:47 JST. Judge ≠ implementer: RA-22 did not write any of the judged code (implementer = VV-10F2).
Target: final form = commit **dba29a2** in clone `vm-drafts/vv-10f2` (branch nextwave-b075-draft), read-only for the audit; tests run in a separate fresh local clone `vm-drafts/ra-22` @ dba29a2.
Canon: f3_decomp bodies via ra-10-scratch/canon/<va>.cpp splits of src/f3staging/f3blk_00a40000_o2_3.cpp; ledger traces from audit/chunks/ledger-G031.tsv.
Scope: ONLY the 3 rows RA-10 found MISMATCH and VV-10F2 fixed (00a4f7f0, 00a57690, 00a4e900). No ledger edits, no flips, no push.

Execution-risk flag note: a runtime execution-risk notice was attached to this project's own git-clone output during this lane. Per the owner's explicit pre-authorization (2026-12-07 14:57 JST; builds/tests/git on this project's worktrees are pre-authorized), the flag is recorded here and work continued — not parked.

## Verdict summary
- **PASS: 3 rows — 00a4f7f0, 00a57690, 00a4e900.** All elements of RA-10's three mismatches are corrected in the final form, and no other element of these rows differs from canon.
- The file's 3 named holds (00a542a0, 00a59540, 00a59a70 — extern double constants absent from decompiled text) are untouched and still block whole-file integration regardless of these verdicts (not RA-22's job).

## Row 00a4f7f0 — emit_linear_bilateral_pair (b075_constraint.rs) — PASS

Canon element trace (canon body; the ledger trace does not expand buildJacobian for this row — derived from the body, as RA-10 did):
1. mA = in.m_bodyA; rhsFactor = in.m_rhsFactor; mB = in.m_bodyB; sch = out.m_jac (read order A, rhsFactor, B).
2. buildJacobian(pivotA, pivotB, constrainedDofW, in, mA, mB, sch->m_jac, rhsFactor):
   - jac.m_linear0 = dir (all 4).
   - rA = pivotA − A.centerOfMass (sub4); rB = pivotB − B.centerOfMass (sub4).
   - c0 = cross(rA, dir); angular[0] = A identity ? c0 : rotatedDir(A.coreFromWorld, c0).
   - c1 = cross(dir, rB); angular[1] = B identity ? c1 : rotatedDir(B.coreFromWorld, c1).
   - diag = getDiag(A, B) + HK_REAL_EPSILON, where getDiag: ang_i² componentwise · respective invMasses, added; w overwritten = B.invMasses.w + A.invMasses.w; horizontalAdd4 = x+y+z+w.
   - angular[1](3) = diag; **angular[0](3) = 1.0f / diag — virtMassFactor is never read anywhere in this row.**
   - return diff.dot3(dir) · rhsFactor, diff = pivotB − pivotA, dot3 in x,y,z order.
3. j = sch; sch++; j->m_linear0(3) = rhs; j->setF(info.m_f30, info.m_f34); j->m_linear0.x += 1.1920928955078125e-07 (double literal, cast back to float); *(char*)&j->m_linear0 = 6; out.m_jac = sch.

Port element trace (emit_linear_bilateral_pair + shared build_linear_bilateral_core):
- Core: linear = dof (all 4) ✓; r_a/r_b = sub4 vs center_of_mass ✓; cross3(r_a, dof) → identity ? xyz-copy : core_from_world.rotate_dir, angular_a.w = 0 ✓; cross3(dof, r_b) likewise for B ✓; weighted_sum: squares (w slot 0 during xyz weighting — canon getDiag also multiplies w but then overwrites w before the sum, so the w product never enters the sum; bit-identical), sa componentwise · A.inv_masses xyz, sb · B.inv_masses xyz, sa = sb + sa componentwise, sa.w = B.w + A.w ✓; s = sa.y + sa.x + sa.z + sa.w + EPSILON_BIAS — canon's horizontalAdd4 is x+y+z+w; the first two addends are swapped, and IEEE addition is exactly commutative, so the sum is bit-identical (same argument RA-10 accepted for 00a4f230) ✓; core sets angular_b.w = s (= diag incl. eps) ✓ and angular_a.w = tau/s (intermediate only, see next).
- **Fix element: emit_linear_bilateral_pair immediately overwrites `row.angular_a.w = 1.0 / row.angular_b.w` after the core call — final angular_a.w = 1.0/diag, with no dependence on query.virt_mass_factor (tau is read inside the core but its only product, tau/s, is unconditionally overwritten before any other use; no other core output depends on tau). ✓ RA-10's differing element is gone.**
- Core rhs: diff = pivot_b.sub4(pivot_a); rhs = dof.dot3(diff) — canon is diff.dot3(dir); products commute exactly and the sum order is x,y,z in both ✓; row.linear.w = rhs · rhs_factor ✓ (pair does not overwrite linear.w).
- field30 = info.field30, field34 = info.field34 (plain copies, in that order) ✓ = setF ✓.
- linear.x = stamp_type_byte(linear.x + EPSILON_BIAS, 6): canon's double-literal add + cast vs port's f32 add of 2^-23 — both are a single rounding of the same exact sum, bit-identical ✓; stamp writes byte 6 into linear.x low byte ✓ = *(char*)&linear0 = 6 ✓.
- Cursor advance (sch++/out.m_jac = sch) is modelled by returning the row — same modelling RA-10 accepted for this file's rows ✓.

Other callers of the shared core — confirmed unchanged and canon-conformant: commit dba29a2 does not touch build_linear_bilateral_core or any other caller (diff touches only emit_linear_bilateral_pair + its test in b075_constraint.rs). Canon spot-checks by RA-22: 00a4ebf0 canon body sets angularA.w = tau/s with s = (sA.y+sA.x+sA.z+sA.w) + eps, angularB.w = s ✓ core behaviour; 00a4f230 canon: angular[0](3) = virtMassFactor/diag, angular[1](3) = diag ✓; 00a4f510 canon buildLinearBegin: setUserValue(diag) on angular[1], setInvJacDiag(virtMassFactor/diag) on angular[0] ✓; 00a4fb30 canon: angular[0](3) = virtMassFactor/diag, angular[1](3) = diag ✓. All four keep the core's tau/diag output because none of them overwrites angular_a.w afterwards (grep-verified in the final form; RA-10 PASSed all four rows and their code is byte-identical to what RA-10 judged).

## Row 00a57690 — expand_edge (b075_hull_b.rs) — PASS

Canon element trace:
1. findEdge(*edge) over visited in index order: match iff `(o.a == e.a && o.b == e.b) || (o.b == e.a && o.a == e.b)` (o = visited entry, e = query edge) — UNDIRECTED, tri never compared; if found (≠ −1) return immediately.
2. visited->AddBack(*edge).
3. neighbours init (data 0, size 0, capacity 0x80000000); if *FUN_00a57480(flag, &edge->plane, vertices, edge->a, edge->b, edge->tri, &neighbours): planes->pushBackPlain(neighbours.data[0].plane); for i in 0..neighbours.size: e1 = (data[i].v0, data[i].v2, tri=&data[i]), plane via FUN_00a56fa0(vertices, v0, v2, v1), recurse e1; e2 = (data[i].v1, data[i].v2, tri=&data[i]), plane via FUN_00a56fa0(vertices, v1, v2, v0), recurse e2.
4. neighbours.clearAndFree() unconditionally at the end.

Port element trace (expand_edge):
- **Fix element: visited check is now `visited.iter().any(|e| (e.a == edge.a && e.b == edge.b) || (e.b == edge.a && e.a == edge.b))` — visited entry as o, query edge as e, exactly canon's two directed disjuncts covering both orientations, NO tri comparison. ✓ RA-10's differing elements (1) reversed edge and (2) same-(a,b)-different-tri are both gone.** Scan order is index order; .any() short-circuits on first match, same observable result as findEdge's first-index return (only the boolean is used) ✓.
- visited.push(*edge) ✓; neighbours seam call gated on its bool ✓; first neighbour's plane pushed — port guards on !neighbours.is_empty() before pushing neighbours[0].plane; canon pushes unconditionally when the flag is set, which reads out of bounds (undefined) in the flag-set-with-empty-list case, so this is not a difference in any defined case (same note as RA-10) ✓; loop over neighbours in order, e1 (v0, v2; plane from v0, v2, v1) then recurse, e2 (v1, v2; plane from v1, v2, v0) then recurse ✓; e.tri = tri.id (the neighbour triangle's own identity, supplied by the seam) ✓; neighbours Vec dropped at end = clearAndFree modelling ✓.
- All non-visited-check elements are byte-identical to the form RA-10 PASSed (dba29a2 diff for this file = the check + doc comment + one test).

## Row 00a4e900 — emit_single_entry / build_single_entry (b075_constraint_b.rs) — PASS

Canon element trace (FUN body + its own build helper, same namespace/file — part of this row's canon):
build(input, pair, output):
1. entry = output.cursor (no advance in build); scale = pair.f20; a = pair.p30; b = pair.p34.
2. entry->linear = direction (all 4).
3. da = input.position − a->position (sub, all 4); db = input.position − b->position (sub, all 4).
4. c = cross(da, direction); rotate(entry->angularA, *a, c) — rotate: body.flag ? dst.xyz = src.xyz : dst.x = col1.x·src.y + col0.x·src.x + col2.x·src.z (likewise y, z); dst.w = 0.
5. c = cross(direction, db); rotate(entry->angularB, *b, c).
6. va = angularA² (all 4); vb = angularB² (all 4); va ·= a->inertia (all 4); vb ·= b->inertia (all 4); va += vb (all 4); va.w overwritten = a->inertia.w + b->inertia.w.
7. denom = va.sum() (x+y+z+w, float); denom = (float)(denom + 1.1920928955078125e-7) (double add, cast).
8. entry->angularB.w = denom; entry->angularA.w = scale / denom (= pair.f20 / denom).
9. entry->linear.w = input.p24->f04 · pair.f1c.
FUN body: build first; entry = output.cursor; output.cursor = entry+1; entry->f30 = input.f20 · pair.f04; entry->linear.x = (float)(linear.x + 1.1920928955078125e-7); *(unsigned char*)entry = 8.

Port element trace (build_single_entry + emit_single_entry, final form):
- build_single_entry(input, pair) exists concretely in the crate and emit_single_entry calls it as its first step; the old unspecified caller closure is gone (grep: no other callers of emit_single_entry/build_single_entry in the crate) ✓ — RA-10's "build helper absent" mismatch is gone.
- Bodies modelled by ConstraintBody as in build_motor (RA-10-verified modelling for 00a507b0): position = center_of_mass, inertia weights = inv_masses, identity flag = matrix_is_identity, rotation = core_from_world ✓.
- row.linear = input.direction (all 4) first ✓ (step 2).
- da = position.sub4(a.center_of_mass), db = position.sub4(b.center_of_mass) — sub4 all 4 ✓ (step 3).
- ca = da.cross3(direction) — cross3 = (y·z−z·y, z·x−x·z, x·y−y·x, w=0), canon cross operand order (da, direction) ✓; angular_a = identity ? ca : core_from_world.rotate_dir(ca). rotate_dir computes col0.x·v.x + col1.x·v.y + col2.x·v.z per component with w = 0; canon rotate computes col1·y + col0·x + col2·z — the first two addends are swapped, IEEE addition is exactly commutative, so each component is bit-identical; identity branch: canon copies xyz and sets w = 0, port's ca already has w = 0 from cross3 ✓ (step 4).
- cb = direction.cross3(db); angular_b likewise with B ✓ (step 5; operand order direction × db preserved).
- va/vb: squares all 4, componentwise · a.inv_masses / b.inv_masses all 4, va = va.add4(vb) all 4, then va.w = a.inv_masses.w + b.inv_masses.w (A+B order) ✓ (step 6).
- denom = va.x + va.y + va.z + va.w + EPSILON_BIAS in f32; canon is float sum (same left-to-right x+y+z+w order) then a double add of 2^-23 cast to float — both are a single rounding of the same exact sum, bit-identical ✓ (step 7).
- row.angular_b.w = denom, then row.angular_a.w = pair.field20 / denom ✓ order and operands (step 8).
- row.linear.w = input.holder_field04 · pair.field1c ✓ operand order holder·pair (step 9).
- emit_single_entry: row.field30 = input.field20 · pair.field04 ✓ (canon input.f20 · pair.f04, same order); row.linear.x = stamp_type_byte(linear.x + EPSILON_BIAS, 8) — eps equivalence as above; stamp writes byte 8 into linear.x low byte, and Entry begins with linear, so this is *(unsigned char*)entry = 8 ✓. Cursor advance modelled by returning the row, as RA-10 accepted ✓.

## Test record (RA-22's own run)
- Fresh LOCAL clone `vm-drafts/ra-22` of vv-10f2, checked out at dba29a2 (working tree clean at checkout).
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<clone>/.ra22-target cargo test -p fo3_physics --lib b075` (rustup toolchain 1.99.1 bin on PATH).
- Result: **26 passed, 0 failed** (0 ignored, 40 filtered out), exit code 0 — independently reproduced in the ra-22 clone (VV-10F2 reported the same 26/0). This includes VV-10F2's 4 new tests (pair_angular_w_is_reciprocal_diag, expand_edge_visited_undirected_ignores_tri, single_entry_build_trace, single_entry_emit_stamps) and all 22 pre-existing b075 tests, including the other core users' tests. (Note: an earlier piped run's delivery was contradicted by a SIGTERM notice with no output, so the result was re-established from a detached run writing to an on-disk log in the clone; the log's final lines and EXIT=0 are the record relied on here.)
- Private target dir deleted after the run. vv-10f2 clone left untouched (read-only; git status clean @ dba29a2).

## Summary for coordinator
3/3 VV-10F2-fixed rows independently re-audited at element level against the canon bodies: **00a4f7f0 PASS, 00a57690 PASS, 00a4e900 PASS.** No differing elements remain in these rows. RA-22 made no ledger edits, no flips, no push. Whole-file integration remains blocked by the 3 named holds (00a542a0, 00a59540, 00a59a70) regardless of these verdicts.
