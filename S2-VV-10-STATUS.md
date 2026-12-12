# S2-VV-10 STATUS — f3blk_00a40000_o2_3.cpp verification

Started: 2026-12-07 15:57 JST
File: src/f3staging/f3blk_00a40000_o2_3.cpp
Ledger: audit/chunks/ledger-G031.tsv — 47 rows for this file, 46 queue rows (関数がない未実装) + 1 現代化層 row (00a4c9c0, out of queue scope)
Canon: f3_decomp/src/f3staging/f3blk_00a40000_o2_3.cpp (6994 lines), split per-VA into vv-10/scratch-canon/

## Evidence chain
- Census evidence: step2-scratch-nextwave-b075/rows.json (46 rows, family HAND) + perrow/ traces = ledger canon traces only.
- Actual draft code: sibling clone vm-drafts/b075, commit 300062b "B075 draft" (clean tree).
- Draft files (crates/fo3_physics/src/): b075_agent.rs, b075_chain.rs, b075_constraint.rs, b075_constraint_b.rs, b075_geom.rs, b075_gsk.rs, b075_hull.rs, b075_hull_b.rs, b075_mopp.rs, b075_mopp_b.rs (3212 lines)
- Clone vv-10 created: git clone --local from vm-drafts/b075, origin re-pointed to b075's GitHub URL, git identity sofia-gros <sofiagros4@gmail.com>. Never pushed.

## Method notes
- element-v1: ledger canon_trace + canon source body (scratch-canon/<va>.cpp) vs draft function body, compared at trace depth.
- hkMonitorStream/TimerMark instrumentation calls (00a56d10) treated as profiling side-effects, not game computation; noted per row.
- DAT_00db5748 / DAT_00e01a58 / DAT_00dfc230: extern double constants whose VALUES appear nowhere in the decomp text sources (searched f3_decomp/src, phase12a datarefs, build/units.json — addresses only). Rows depending on them = named holds (draft assumed 1e-4 / 1e-7 / 2^-16 respectively, unverifiable).
- MOPP PROPERTY8/16/32 propertyCopy quirk: on a first-ever property write with property index != 0, canon writes into an uninitialised scaledQuery then overwrites it from *query, restoring only properties[0] from the stale buffer — reads uninitialised memory = undefined result, out of scope per RULES; draft's clone-then-write matches all defined cases. Recorded, not held.
- MOPP unknown-command path: canon reports hkError and loops on the same PC (hang on corrupt data) — undefined/corrupt-only; draft returns. Recorded.

## Per-row verdicts (46 queue rows)
Class (a) matched as drafted (flip-ready): 00a41f60, 00a4dfa0, 00a4ef60, 00a50cd0, 00a51e40, 00a52bd0, 00a54d90, 00a55b40, 00a56240, 00a56820, 00a56c10, 00a56d10, 00a56e20, 00a57050, 00a58180, 00a58460, 00a58ce0, 00a58f00, 00a59030, 00a59780, 00a59c90, 00a59e30, 00a5f950 (23 rows)
Class (b) fixed/implemented by me (needs independent re-audit): 00a40940, 00a41080, 00a413c0, 00a41610, 00a45660, 00a46dc0, 00a4e410, 00a4e670, 00a4e900, 00a4ebf0, 00a4f230, 00a4f510, 00a4f7f0, 00a4fb30, 00a4fe70, 00a507b0, 00a53120, 00a55c80, 00a57690, 00a5d940 (20 rows)
Class (c) named holds: 00a542a0, 00a59540, 00a59a70 (3 rows)

### (a) detail (canon trace element ↔ draft element, all matched)
- 00a41f60 recalculate_contact: aTb=inv(wTa)*wTb; solve seam; rotated normal (w=0); dimA==1→verticesA[0], dimB==1→verticesBinA[0]+dist*normal, else closestPointA; −dist*normal; inverse-transform point (w=0); normal.w=dist−rA−rB. All order/ops match.
- 00a4dfa0 TaskOptions::default: init list 0,0,−1,−1,false,0×6,0x103,1 = ledger trace exactly.
- 00a4ef60 run_linear_bilateral: begin→end(customRhs,rhsFactor)→flush call order = canon buildLinearBegin/End/flushJacobian.
- 00a50cd0 decompose_block_chain: diag paired (r,c)+(c,r) mirror, diag(r,r)+=regularizer after inner loop; matNext shared or zero on last row; lower=transpose(matPrevious); diag−=lower*upperPrev; clamp diag(i,i) via a>b?a:b with 1.1920929e-7 (f32::max with non-NaN constant is equivalent); invert seam; upper=diag*matNext. Match (seams = element providers + FUN_00cd55a0 invert, other files).
- 00a51e40 decompose_scalar_chain: diagonal+damping; adjacent only if index<count−1; lower=previous; diagonal−=previous*upper; clamp a>b?a:b; upper=adjacent/diagonal; advance. Match.
- 00a52bd0 run_obb_vm: initQuery→generateQuery→mask=(code[0]==0x0d)?−1:0→run(query,pc,0). Match (ledger trace).
- 00a54d90 project_support_range: first child seeds min/max (missing child→0,0), loop rest, lo<min / hi>max updates, negDir = neg4. Match.
- 00a55b40 triangle_normal: e0=b−a, e1=c−b, cross, w=0, normalize3 (len2=x²+y²+z² order, inv=len2!=0?1/sqrtf:0, mul4). Match.
- 00a56240 ray_triangle: Möller–Trumbore trace incl. culling branches, 1e-4 bounds, u/v/t order and inv_det scaling order. Match exactly.
- 00a56820 cast_ray_translated: local from/to = input − translation (sub4), child cast seam. Match.
- 00a56c10 translated_shape_aabb: child AABB seam; translation = col0*x+col1*y+col2*z per component (w=0); min/max += translation (all 4). Match.
- 00a56d10 cast_ray_translated_collector: sub4 ends; changeLevel(+1); cast; changeLevel(−1); if hit setKey(0). Match (TimerMark start/end omitted = monitor instrumentation only).
- 00a56e20 quick_sort_vec4: mid pivot copy, cmp scans, swap only j!=i, recurse left (lo,j), loop right, return i>=hi. Match exactly.
- 00a57050 solve_three_planes: c0=j×k, c1=k×i, c2=i×j; det=i·c0; |det|<1.1920929e-7→1; d=(−wi,−wj,−wk); loc=columns(c0,c1,c2)·d; ×(1/det); swap a/b if i>j. Match.
- 00a58180 perpendicular_seed: d=(ax−bx, ay−by, az−bz, 0); |dx|<1e-6 && |dy|<1e-6 → normalize(cross(d, x-axis)); else normalize(cross(normalize(d), y-axis)), if lengthsq<FLT_EPSILON cross with z-axis first; Normalize = Scale(lenSq?InverseRoot:0) matches draft normalize3 guard. Match.
- 00a58460 vertex_plane_angle + pseudo_angle: dir=a−b, len²<min→0; normalize; sinA=−normal·dir; perp=normalize(cross(b−c, normal)); cosA=perp·dir; cos²+sin²<min→1.70141e38; pseudoAngle branches/constants all match canon body.
- 00a58ce0 to_unit_cube: AABB seam (FUN_00a58b30, other file); center=(max+min)*0.5 per component (trace order variants are commutative adds); extent=max−min; scale_i = extent_i>1.1920929e-7 ? 1/extent_i : 1 (xyz only); points=(p−center)*scale (w kept). Match.
- 00a58f00 from_unit_cube: points = p*extent (xyz), then += offset (all 4). Match.
- 00a59030 is_single_line: index-count branches, low/high/third/fourth ordering swaps, dirA/B/C lengths, normalize-difference < tolerance, count==4 dirD check and third=fourth replacement, longest-edge selection (lenC first-computed order y²+x²+z² is add-commutative equal). Match.
- 00a59780 weld_vertices: reverse scan of kept points, break at lim.x < cur.x−0.01, distSq<tolerance duplicate, duplicate runs skip following duplicates against same lim, kept count out. Match.
- 00a59c90 debug_dump_array: per-element formatted append (i, data[i] field) in order; buffer alloc/free are allocator-internal (modernisation layer). Match on computation.
- 00a59e30 reweight_neighbours: t=radius; branch !(angle<t)&&!(angle>8−t) → if |angle−4|<t axis=normalize(cross(d,axis)); else axis=cross(axis,d)*lengthInverse3; d=cross(axis,d)+origin; from/to by origin==p0 pointer equality; per-entry vertex_plane_angle; sort if count>1. Match (config via seam = body-as-config in canon).
- 00a5f950 build_hull: copy points; restore→to_unit_cube; size>1→sort; weld(tolerance)→n; simplify&&n<300→simplify(0.001); while(!stable||changed){stable=!changed; w=0 all; hull clear; build; post; clean; add(&changed); clean}; restore→from_unit_cube. Match (stage bodies are other-row seams).

### (b) detail — differences found and fixes applied from canon trace only
- 00a41080 support_radius_sum: draft took f64 sqrt of the double sum then cast; canon casts the double sum to float FIRST, then sqrtf. Fixed to (sum as f32).sqrt(). Dot order y,x,z and sum r2+r1 already matched.
- 00a413c0 separating_velocity: (i) draft interpolation value was (t−start)/(end−start) — canon is (t − centerOfMass0.w) * centerOfMass1.w. (ii) draft interpolate was a+(b−a)*t — canon setInterpolate4 is (1−t)*a + t*b (fixed globally in Vec4::interpolate4). (iii) canon scales angVel by the double constant 1.2000000476837158 with double multiply/divide and double add into the float accumulator; draft used f32 1.2. Fixed to f64 path. A-side sign rule (<=0 → *, else /) and B-side (−=, >=0 → *) already matched.
- 00a45660 expand_aabb_by_corner: draft used f32::min/max (NaN-propagating differently); canon Min2/Max2 are a<b?a:b / a>b?a:b ternaries. Fixed to ternary helpers. Transform (FUN_008d28e0: w=0, xyz=rot+translation) already matched via transform_point with p.w=0.
- 00a41610 build_query_frames: draft stored −scalar separately instead of writing unkc0(3)=−unk14, conflated unk50 and bodyB+0x80 vectors, and typed composed outputs as Transform (canon: vectors). Restructured QueryInput/QueryFrames/seams to canon order: t=scale*f; lerp A; lerp B; relative; c0=FUN_008d2a00(rel,unk20); d0=FUN_008d28e0(rel,unk30); c0.w=−unk14; unk110=A+0x80 copy; rotateInversePoints(first.rot, unk60, 2); unk120=FUN_008d28e0(rel, B+0x80); unke0=FUN_00477880(first, unk50).
- 00a46dc0 resolve_contents: draft never made canon's conditional second prepare call (IF(input) FUN_00a466b0(input)). Added prepare_input seam call gated on input_present. Rest matched: data branch / !name-equal→manager→apply→destroy→compare / default build; compare returns 0 on string equality.
- 00a40940 process_agent: draft stopped at add_point — representative registration and result 4/5/6/default pointer semantics were comments, and result==4 potential/reserve logic was inverted vs canon. Rewrote tail faithfully: resultPoints captured before generate; point slot = output.next after generate; closest!=0 → id=features[0].id, next++, representative; result==4: id!=0xFFFF→next++; potential&&entry: reserve(1) success→removeFirst+point=resultPoints, else register potential entry, next++; else addContact, id==0xFFFF→removeFirst+point=resultPoints, else features[0].id=id, next++; result==5→point=resultPoints; result==6→next−−, point=resultPoints; default→point=resultPoints+result; representative: if potential && point<next, append representative. Head (flags&=~0x10, gsk==1 flush, weld B/A branches with neg3 pair, weld 0 flush / 1 flags|=0x10, closest, count>closest generate) already matched.
- Constraint core (affects 00a4ebf0/4f230/4f510/4f7f0/4fb30): draft build_linear_bilateral_core always used pivot_a for the B arm (canon pair-form core uses pivotB) and computed rhs from pivot_a−pivot_a (canon: (pivotB−pivotA)·dof). Fixed core to take both pivots; emit_pair dropped its duplicate rhs recompute.
- Type-byte modelling (00a4e410/4e900/4ebf0/4f230/4f7f0/4fb30): canon writes the type byte INTO the low byte of linear.x (or angularA.x for 0x0B) after the epsilon add — draft kept a separate type_byte field, leaving the float value different from canon. Removed type_byte; added stamp_type_byte (bits & !0xFF | byte) applied at the canon point in each emitter.
- 00a4e410 build_angular_jacobian: identity-B branch used neg3 — canon SetNegated negates all 4 components. Fixed to neg4. Stamp 0x0B on angular_a.x added. (Weighted sum incl. w products, Sum3, responseScale/sum, −dot*velocityScale already matched; double-bias adds are exact-equal to f32 adds here since bias = 2^-23 exactly.)
- 00a4ebf0: NO draft counterpart existed (draft had core + 4f230-style self only). Implemented emit_linear_bilateral_pivot_rhs: core(pivotA,pivotA), rhs2=(pivotB−pivotA)·dof * rhsFactor → linear.w, linear.x += eps, stamp 5.
- 00a4f510: NO draft counterpart existed. Implemented emit_linear_bilateral_inline: core(pivotA,pivotA) then linear.w = customRhs * rhsFactor (buildLinearEnd), no epsilon, no stamp — per canon body.
- 00a4f230 emit_linear_bilateral_self: fixed via core + stamp 5 (was separate type_byte).
- 00a4f7f0 emit_linear_bilateral_pair: fixed via core (pivotB arm/rhs) + stamp 6; f30/f34 plain copies already matched.
- 00a4fb30 emit_linear_bilateral_negated: fixed via core + stamp 7; f30*negTau / negTau*f34 already matched canon order.
- 00a4e900 emit_single_entry: stamp 8 on linear.x after epsilon add (was separate type_byte); f30 = input.f20 * pair.f04 already matched.
- 00a4e670 build_multi_axis_schema: draft delegated the whole per-axis computation to a seam AND fed axis indices in reverse (canon consumes axes forward while the counter runs down). Implemented concretely: angular0 = identity? axis : rotate(axis); angular1 = identity? neg4(axis) : rotate(neg4(axis)); diag = ((ang0²·invMassA + ang1²·invMassB) horizontalAdd3) + eps; angular0.w = 1/diag; angular1.w = weight*damping; scale = inScale*tau; angular0.x += eps, stamp 0x0D; axes/weights consumed in forward order, numAxes iterations.
- 00a4fe70 build_limited_bilateral: matched except it routes through Vec4::interpolate4, whose formula was wrong (see 00a413c0 fix). fraction = sqrt(sqrt(limit/len)), error from jac[0..2].linear.w, axes = identity columns in order, error*fraction written back — all matched.
- 00a507b0 build_motor: draft delegated 100% to seams. Implemented canon build+mass concretely: linear=v; da=p−A.center, db=p−B.center; a = flagA? cross(da,v) : rotate(cross(da,v)); b = flagB? cross(v,db) : rotate(cross(v,db)); mass: aa=a²·weightsA, bb=b²·weightsB (componentwise, all 4), aa+=bb, aa.w = B.w+A.w, d = horizontalAdd4 + eps; b.w = d; d = 1/d; a.w = d; return d.
- 00a55c80 quad_dihedral_angle: draft inv = (1/sqrt(lenSq) in f64) cast; canon inv = 1.0f / (float)sqrt((double)lenSq). Fixed. (Normals, d scale, cross/dot order, atan2 already matched.)
- 00a57690 expand_edge: draft fabricated triangle identity (v0*10^6+v1*10^3+v2) — canon e.tri is the neighbour triangle's own identity (pointer). HullTriangle now carries an explicit id field supplied by the seam; visited check and edge tri use it. Neighbour plane push, e1(v0,v2; plane from v0,v2,v1) then e2(v1,v2; plane from v1,v2,v0) recursion order already matched.
- 00a53120 run_long_ray_vm: four fixes. (i) do_compare second interpolation wrote ray_end1 — canon writes fQuery rayEnds[0] (start point) in both branches. (ii) do_cut rewrote only ray_end0 sequentially — canon cuts rayEnds[1−sign] by the high plane and rayEnds[sign] by the low plane, both from the pre-cut snapshot; rewrote do_cut accordingly (sign from position order, outside checks unchanged). (iii) SCALE commands: draft had offset sign wrong ((offset − extra)*f; canon (offset + extra)*f) and never transformed the ray ends; canon: rayEnds[i] = (rayEnds[i] − extra) * f for both ends, scaledQuery offset=(query offset + extra)*f, shift += shift, scale *= f. Fixed. (iv) early-out: canon recomputes rayEnds[1] = (interpolate(ray.from, ray.to, fraction) − code offset) * FtoBScale − FtoBoffset whenever fraction < 1, then tests component tdir; draft only tested the stale end. Added ray_from/ray_to/code_offset parameters and the recompute. Split tables, jumps, chunk jump (chunkId*512), data offset (+5), term/reoffset/property value decoding and key remap ((chunkId<<8 & mask) | (offset + primitiveOffset)) already matched.
- 00a5d940 run_query_wrapper: canon ContactArray starts with capacity = 0x80000000 (no-free flag) and TemporaryContact is 32 bytes; draft defaulted capacity to 0 and took element size from the seam. Initialise capacity = i32::MIN and element size 32. Free condition (flag clear), masked capacity & 0x3fffffff, class 0x17, return output — already matched.

### (c) named holds
- 00a542a0 prepare_mopp_cast: structure fixed to include the FUN_00a53120 call and *output = hit (was setup-only), BUT query.tolerance = center.w * DAT_00dfc230 and DAT_00dfc230's value is not present in any canon text source available (extern only). Draft assumes 2^-16 = 1.52587890625e-5. HOLD: constant undecidable from canon trace sources.
- 00a59540 find_common_tangent: all structure/order matches canon trace (reverse scans, 2*(na+nb) passes, reseed on change, state/edge/distance init), BUT the move threshold is DAT_00e01a58, value not in canon text sources. Draft assumes 1e-7. HOLD: constant undecidable.
- 00a59a70 build_plane_from_points: all structure matches (cross(direction, a−b), negate if dot(c−b) > 1e-6, normalise + w = −dot(a) if length² > threshold), BUT threshold is DAT_00db5748, value not in canon text sources. Draft assumes 1e-4. HOLD: constant undecidable.

## Tests
- Scoped: `cargo test -p fo3_physics --lib b075` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=vv-10/.vv10-target, rustup 1.99.1 bin on PATH): 22 passed, 0 failed.
- Full touched-crate lib suite: `cargo test -p fo3_physics --lib`: 62 passed, 0 failed.
- Private target deleted after the run. FULLTEST not run (owner stop order).

## Commit
- vv-10 clone commit 4a7c3e3 "VV-10 verification fixes for f3blk_00a40000_o2_3 (B075): trace corrections from canon" on top of draft commit 300062b. Local only, never pushed. Working tree clean.
- Files changed: crates/fo3_physics/src/b075_{agent,chain,constraint,constraint_b,geom,gsk,hull_b,mopp,mopp_b}.rs (b075_hull.rs unchanged).
- Note: b075_hull_b.rs (471 lines), b075_mopp.rs (438) and b075_agent.rs (429) exceed the repo AGENTS.md 400-line guideline — pre-existing draft condition (mopp/agent grew slightly with the canon fixes), not a canon-trace issue; left for integration phase.

## Summary for coordinator
46 queue rows: (a) 23 flip-ready, (b) 20 fixed by me — NOT flip-ready, need independent re-audit, (c) 3 named holds (undecidable extern constants DAT_00dfc230 / DAT_00e01a58 / DAT_00db5748 — values absent from all canon text sources; resolving them needs the binary data section, not the decompiled text).
