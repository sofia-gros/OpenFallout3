# S2-RA-26 STATUS — Independent re-audit lane RA-26 (judge ≠ implementer)

Scope: the 11 class-(b) rows VV-17F fixed/completed in src/f3staging/f3blk_00a80000_o2_2.cpp
(ledger-G032, audit/chunks/ledger-G032.tsv), final form = commit 161fdde in
~/workspace/openfallout3/vm-drafts/vv-17 (crates/fo3_physics/src/b062_havok_{a,b,c}.rs).
Method: per row, canon body read in full in f3_decomp + ledger-G032 canon trace; element-v1
trace built independently (condition evaluation + order, iteration count/order,
assignment/computation/call order, side effects, constants, float-vs-double precision points),
then compared element by element against the port at 161fdde.
The file's other 10 rows were NOT re-audited here (VV-17F class (a), out of this lane's scope).

Execution-risk flag note: a risk notice was attached to this project's own git-clone output
during this run. Per the owner's explicit pre-authorization (2026-12-07 14:57 JST; standing
rule 2026-11-26 for this project's own worktrees/output), work continued; the flag is recorded
here as instructed.

## Verdict summary: 9 PASS / 2 MISMATCH — file is NOT merge-ready on these 11 rows alone.

- MISMATCH 00a92f00: bounds-radius multiplicand precision (double reciprocal used where canon
  multiplies the float-stored state.inverseScale).
- MISMATCH 00a991d0: length-squared kept in f64 where canon MagnitudeSquared() returns float
  (double sum truncated to float before the zero test and before Normalize's sqrt).

Both are single-element precision deviations; every structural element of both rows matches.
Fixes are one-expression changes (see per-row notes). No ledger edits, no flips, no push by
this lane.

## Per-row traces and verdicts

### 00a808b0 visit_shape_tree (b062_havok_a.rs) — PASS
Canon: children.init(); IF (FUN_00a808a0(shape,key,&children) || visitor->Visit(shape,key,&children))
[short-circuit, get-children first] → release, RET 1; FOR i<size: IF data[i].node->shape non-null:
recurse (c.node->shape, c.key) == 1 → release, RET 1; after loop release, RET 0.
Port: collect seam → (children, collected); `collected || visit(...)` same short-circuit order;
released=true set on all three exit paths; loop over entries (shape, key, has_shape): has_shape
gate = node->shape check; recursion passes entry's shape as shape and entry's key as key
(distinct — the VV-17F fix confirmed); ==1 → release + return 1; final release + 0.
All elements correspond 1:1. PASS.

### 00a8f470 sweep_arc (b062_havok_a.rs) — PASS
Canon: step = (end-start)/count (computed unconditionally); direction->Normalize3() THEN
axis->Normalize3(); point = center + R(axis,start)·(direction·radius); matrix rebuilt with step;
IF count>0: do { next = center + R(axis,step)·(point-center); callback(point,next); point = next }
while(--count).
Normalize3 = Mul4(LengthInverse3()): l2 = x·x+y·y+z·z (x,y,z order); inv = l2!=0 ? 1/sqrt(l2) : 0;
Mul4 scales all 4 components — zero vector becomes all-zero.
Port: step identical; normalize3_exact(direction) then normalize3_exact(axis) — l2 via
length_squared3 (same term order), inv = l2!=0.0 ? 1.0/l2.sqrt() : 0.0, v.mul(inv) scales all 4
incl. w → zero vector zeroed (the fix confirmed); point construction and per-step rotate seam
calls in canon order; loop runs exactly count iterations with callback(point,next) then
point=next. PASS.

### 00a91000 process_embedded_pair (b062_havok_a.rs) — PASS
Canon: pCallee = a1->m_0c; e1 from last record (m_2c[m_30-1]+0x10): byte at +0x18 == 1 ?
p + (i8)p[0x10] : 0; e2 same from a2+0x10; points.first from (e1+0xe0, a3); points.second from
(e2+0xe0, a3); relativeOrientation from (e2+0x150, e1+0x150) [e2 first]; argument4/5/6 =
a4/a5/a6 stored on the orientation struct; callee(&first,&second,&relOrient,a4,a5,a6);
owner release a1->FUN_00a50b70(a2) LAST.
Port: embedded_entry gate (byte==1, signed-byte offset) identical, invalid → 0 (canon null,
then +0xe0 applied to it — port unwrap_or(0) then +0xe0, same value); make_point(e1+0xe0) then
make_point(e2+0xe0); combine_orientation(e2+0x150, e1+0x150); callee(first, second,
orientation, arg4, arg5, arg6, arg4, arg5, arg6) — the duplicated triple models the struct's
argument4/5/6 stores; release(other_record) last. Order and offsets all match. PASS.

### 00a929b0 build_mopp_blocks + mopp_tail_sources (b062_havok_b.rs) — PASS
Canon: program = context->unk20; state.unk00 = output; state.unk10 = 1.0f/context->unk10.w
(float); result constructed (unk14 field = 16 in the sibling ctor); bounds.zero = 0;
bounds.radius.setAll((float)(state.unk10 * DAT_00e80570)) [float × double → double product →
float] BEFORE the loop; bulk = n & ~3; loop step 4: dst->transpose(src[0..3]), ++count;
tail: b=src+1, c=src+2, d=src+3; switch(n-i) FALL-THROUGH case1: b=src; case2: c=src;
case3: d=src; then transpose(*src,*b,*c,*d), ++dst, ++count — rem 0 matches no case, so NO
tail transpose and NO count increment; sources rem1→(0,0,0), rem2→(1,0,0), rem3→(1,2,0);
reverse pass from last block down: abs->x/y/z = setAbs(rows), abs->w = 0; adjustment seam
FUN_00a93000(dst, &context->unk10); dst->w.setAdd(dst->w, adjustment) then dst->w.add(dst->w)
(w = (w+adj) doubled); state.unk20 = work; final call FUN_00a942b0(&result, program, &bounds).
Port: reciprocal = 1.0f32/context_origin.w; bounds_radius = ((reciprocal as f64) * unit_scale)
as f32 computed first; bulk loop transposes groups of 4 in order; tail gated to remaining
1..=3 only; mopp_tail_sources returns (0,0,0)/(1,0,0)/(1,2,0) for rem 1/2/3 (default (1,2,3)
unused) — fall-through values confirmed; transpose4 gathers x/y/z/w rows across the 4 sources;
reverse pass idx count-1→0: absolute rows 0/1/2 = componentwise abs, row 3 = splat(0);
adjustment seam called with (block, context_origin); w row = block[3].add(adjustment) then
.add(itself) — order matches; run seam called last with (bounds_radius, 16).
Seam notes (accepted under the file's seam convention): program pointer, bounds.zero constant,
result object and state.unk20=work are inputs to the final-call seam only and are not carried
except bounds_radius and the result index 16. PASS.

### 00a92e00 setup_ray_query (b062_havok_b.rs) — PASS
Canon: m_invLength = 1.0f/seg->m_vTo.w (float); input token stored; info fields zeroed,
m_iElementIndex = 16; offset zeroed; t = (float)(m_invLength * DAT_00e80570) [float field ×
double constant → double product → float]; scale setAll(t); dir = to - seg_to (x,y,z), each
component doubled via += itself; output token stored; ray vector = (dir.x, dir.y, dir.z,
to->w + to->w); VM call (seam).
Port: inv_length = 1.0/seg_to.w (f32); t = ((inv_length as f64) * unit_scale) as f32 — the
double-product fix confirmed (multiplicand is the float inv_length, as canon); dir components
subtracted then doubled in place; ray_vector w = to.w + to.w; input/output tokens and
element_index 16 carried in the returned setup struct; the final VM call itself is the seam
(not modelled, consistent with 00a92f00's treatment in reverse). PASS.

### 00a92f00 setup_sphere_query (b062_havok_b.rs) — MISMATCH (1 element)
Canon: double inverseScale = 1.0 / context->unk10.w [double local]; state.output = output;
result.unk14 = 16; state.inverseScale = inverseScale [state field is FLOAT — value truncated
to float here]; bounds.zero = 0; bounds.radius.setAll((float)(state.inverseScale *
DAT_00e80570)) — the multiplicand is state.inverseScale, the FLOAT-truncated value, promoted
back to double for the product; point = sphere - context->unk10 (x,y,z), each doubled;
state.sphere = (point, sphere->w + sphere->w); state.work = work; call (seam).
Ledger-G032 canon trace records the same: "ASN state.inverseScale = inverseScale" then
"bounds.radius.setAll((float)(state.inverseScale * DAT_00e80570))".
Port: inverse_scale_d = 1.0f64 / origin.w as f64; inverse_scale = inverse_scale_d as f32
(matches the state store); BUT bounds_radius = (inverse_scale_d * unit_scale) as f32 — it
multiplies the UNTRUNCATED double reciprocal instead of (inverse_scale as f64).
Differing element: bounds-radius multiplicand precision. (double)(float)(1/w) ≠ (double)(1/w)
in general; the product can round to a float 1 ulp different from canon for some w/unit_scale.
All other elements match (double reciprocal itself, float store, point differences + doubling
in x,y,z order, sphere w = sphere->w + sphere->w, result index 16).
Fix shape (for the implementer, not done here): bounds_radius = ((inverse_scale as f64) *
unit_scale) as f32. MISMATCH.

### 00a97990 shape_aabb (b062_havok_b.rs) — PASS
Canon: min.SetAll(3.40282e38f), max.SetAll(-3.40282e38f); per vertex: SetTransformedPos
(out = R·v + t, association ((c0·v0 + c1·v1) + c2·v2) + t, out.w = 0.0f ALWAYS); min/max
updated per component x,y,z,w with TERNARY ops (min.c = min.c < v.c ? min.c : v.c — NaN
propagates, comparison-false picks v); r = radius + tolerance; min -= r (all 4), max += r
(all 4).
Port: splat(3.40282e38)/splat(-3.40282e38) inits; transform.apply (Mat3::rotate association
identical, w preserved then overridden) with p.w = 0.0 forced — the w fix confirmed; min/max
built with literal ternary expressions per component in x,y,z,w order, min block before max
block — NOT f32::min/max, NaN semantics preserved; expansion by splat(radius + tolerance).
PASS.

### 00a98580 multiply_matrix6 (b062_havok_b.rs) — PASS
Canon: first.SetRotatedDir(m(0,0), linear); out->linear.SetRotatedDirOut(m(0,1), angular);
second.SetRotatedDir(m(1,0), linear); out->angular.SetRotatedDir(m(1,1), angular);
out->linear.Add4(first); out->angular.Add4(second). SetRotatedDir/Out: component =
(col1·vy + col0·vx) + col2·vz, w = 0.0f cleared.
Port: same four rotate calls in the same order with the same block/vector pairing; each
result's w forced to 0.0 after Mat3::rotate (which otherwise preserves input w) — the w fix
confirmed; linear = linear.add(first), angular = angular.add(second) in canon order; Add4
includes w (0+0=0). (Mat3::rotate sums ((c0·vx + c1·vy) + c2·vz): operand swap inside the
first sum is value-exact in IEEE addition; association identical.) PASS.

### 00a991d0 build_fan (b062_havok_c.rs) — MISMATCH (1 element)
Canon structural trace: staged[] filled from freeFaces[freeCount-1] downward while remaining
(freeCount-- each, break at slot<0), then pool growth index = faceCount++; firstEdge = first;
boundary = firstEdge; loop i<count: IF !boundary RET 2; face = staged[i]; nextFace =
i+1<count ? staged[i+1] : staged[0]; edges[0..2].face = face; next links e1→&e2, e2→&e0,
e0→&e1 (in that assignment order); end = boundary->next->vertex; start = boundary->vertex;
e0.vertex = end; e2.vertex = tip; e1.vertex = start; boundary->opposite = &e0;
e0.opposite = boundary; nextFace->e1.opposite = &e2; e2.opposite = &nextFace->e1;
along = end - start (XYZ); towardTip = start - tip (XYZ); normal = cross(along, towardTip)
(w=0); lengthSquared = MagnitudeSquared(); IF == 0.0f RET 2; Normalize(); distance =
normal.Dot3(end->position); face->normal = normal; next = boundary->next->vertex;
boundary = next->pending; next->pending = 0. After loop: faces[i].pending = 0 for
i<faceCount; vertices[i].pending = 0 for i<vertexCount; RET (firstEdge != boundary &&
boundary != firstEdge) ? 2 : 0.
Port matches EVERY structural element above: free-face pop from stack end then pool growth;
None-boundary → 2 at loop top; next-face wraparound to staged[0]; face/next/vertex/opposite
linking in canon order incl. nextFace edges[1]; cross via cross3; pending-edge walk
(boundary = vertices[end].pending, then clear); final pending clears over all faces/vertices;
return boundary != first_edge ? 2 : 0.
Differing element — length-squared precision: canon MagnitudeSquared() is declared to return
float: `return (double)(x*x) + y*y + z*z;` — the double sum is TRUNCATED TO FLOAT on return,
and both the caller's zero test (`lengthSquared == 0.0f`) and Normalize
(`float squared = MagnitudeSquared(); inverse = 1.0f / float(sqrt(double(squared)))`) consume
the float value. Port keeps `length_squared` in f64 end-to-end: zero test on the f64 sum and
inverse = 1.0f32 / (length_squared.sqrt() as f32) on the untruncated sum. Consequences:
(a) a fan whose cross-product components are ~1e-23 or smaller gives a double sum > 0 but
float(sum) == 0 — canon returns 2, port proceeds (and can produce inf/NaN normals);
(b) Normalize's inverse can differ by 1 ulp when the float truncation moves the sqrt result
across a rounding boundary. All other elements, including the double-precision SUM itself,
match. Fix shape (not done here): truncate the double sum to f32 before the zero test and
reuse that f32 for the inverse computation. MISMATCH.

### 00a995d0 find_nearest_triangle (b062_havok_c.rs) — PASS
Canon: pre-pass FUN_00a99ae0() (seam); nearest = start triangle; goodEdge = 0 (null);
found = failed = false; while(!found && !failed): mark nearest VISITED; for e in 0..3:
skip if &m_edge[e] == goodEdge; start = edge vertex position; end = edge->next vertex
position; edgeVector = end - start; edgeLen2 = lengthSquared3; edgeNormal = cross(edgeVector,
triangle normal); distanceToEdge = start.dot3(edgeNormal); IF distanceToEdge *
fabs(distanceToEdge) < -TOL * TOL * edgeLen2 with TOL = HK_WINGED_EDGE_DISTANCE_TOLERANCE =
1e-5f: neighbour = m_edge[e].m_neighbour->m_triangle; IF start-of-search
triangleOnNearestPlane->m_distanceToOrigin > 0.0f AND neighbour distance < that * 0.9f →
continue; goodEdge = m_edge[e].m_neighbour; nearest = neighbour; failed = (neighbour state ==
VISITED); break. found = (e == 3). Return nearest.
Port: TOL const = 1e-5 (f32) restored — the placeholder fix confirmed; condition written
dist * dist.abs() < -TOL * TOL * edge_len2 (same left-associative evaluation); good_edge
modelled as global edge id (triangle*3 + slot) and UPDATED to neighbour*3 + neighbour_slot on
every move — the missing-update fix confirmed; skip test compares the current edge's global
id; the 0.9 guard reads the ORIGINAL start triangle's distance_to_origin on both sides
(canon uses triangleOnNearestPlane, not the current triangle) and continues; failed set from
the neighbour's visited flag after the move; break; found = (e == 3); visited marked at loop
top. Pre-pass call remains a seam, as recorded by VV-17F. PASS.

### 00a99d10 sample_support_directions + perpendicular_vector (b062_havok_c.rs) — PASS
Canon driver: result.m_plane(3) = DAT_00de731c (seam constant); axis loop do{ axis = *ptr++;
eval(axis); axis.setNeg4; eval(-axis) }while(--count), count=3; main loop limit = 1.0f;
do { limit *= 0.99f; perp = calculatePerpendicularVector(result.m_plane); perp.normalize3();
cross.setCross(result.m_plane, perp) [BEFORE scaling]; perp.mul4(limit); cross.mul4(limit);
n1 = plane+perp; n2 = plane-perp; n3 = plane+cross; n4 = plane-cross; inv =
n1.lengthInverse3() ONLY; n1..n4 all mul4(inv); eval(n1), eval(n2), eval(n3), eval(n4);
limit *= 0.5f } while(limit > 0.001f). Final outputs = result fields (return-value model).
calculatePerpendicularVector: min=0, ok1=1, ok2=2; a0=|v0|, a1=|v1|, a2=|v2|; if(a1<a0){
ok1=0; min=1; a0=a1; } if(a2<a0){ ok2=min; min=2; } out.setZero4(); out(ok1) = v(ok2);
out(ok2) = -v(ok1). lengthInverse3: l2 ? 1/sqrt(l2) : 0 (sqrt via double is value-identical
to f32 sqrt — double rounding innocuous for sqrt at 53 vs 24 bits).
Port: axis loop evaluates +axis then -axis (neg = mul(-1), all 4 components, as setNeg4);
main loop: limit *= 0.99; perp = normalize3_exact(perpendicular_vector(plane)) —
perpendicular_vector reproduces the canon min-component algorithm exactly, including the
a0 = a1 reassignment in the first branch and ok2 = min (possibly updated) in the second, zero
base with out[ok1] = v[ok2], out[ok2] = -v[ok1]; cross = plane.cross3(perp) computed before
either is scaled by limit; perp/cross scaled by limit; n1..n4 built in order; single inv from
n1's length_squared3 with the l2!=0 ? 1/sqrt : 0 rule; all four directions scaled by that
same inv — the single-inverse fix confirmed; evaluations in n1,n2,n3,n4 order; limit *= 0.5
with break iff limit <= 0.001 (do-while condition equivalent; f32 arithmetic gives the same
10 iterations). PASS.

## Scoped test (this lane, fresh local clone)

Fresh clone: git clone --local --branch nextwave-b062-draft from vv-17 into
~/workspace/openfallout3/ra26-scratch/clone, checked out at 161fdde (rev-parse verified,
clean tree). Command (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=.ra26-target inside the clone, toolchain 1.99.1):
cargo test -p fo3_physics — exit code 0, ALL GREEN:
- lib unittests: 53 passed / 0 failed
- tests/cell_unload_test.rs: 1 passed / 0 failed
- tests/world_object_debug_strings_test.rs: 2 passed / 0 failed
- doc-tests: 0 passed / 0 failed
Total: 56 passed / 0 failed. (Suite inventory cross-checked against the crate's tests/
directory and the built deps: exactly these suites exist for fo3_physics.)
Counts match VV-17F's recorded green run exactly. Target dir and the scratch clone were
deleted after the run.

## Bottom line for the parent

9 of the 11 VV-17F rows PASS on independent element-level re-audit; 2 rows (00a92f00,
00a991d0) are MISMATCH on one float/double precision element each, named above with the
canon text and ledger trace both cited. The scoped fo3_physics suite is green in my own
fresh-clone run (56/0), so gate (b) of the flip conditions is met, but gate (a) is not met
for these two rows: the 21-row file should NOT be treated as merge-ready until 00a92f00 and
00a991d0 receive the one-expression precision fixes and a short re-audit of just those two
rows. This lane made no ledger edits, no flips, no push.
