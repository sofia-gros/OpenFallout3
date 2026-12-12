# S2-RA-06 STATUS — independent re-audit of 4 rows fixed by VV-06

Lane: RA-06 (independent re-audit; judge ≠ implementer VV-06, ≠ drafter B034-FIN).
Started 2026-12-07 15:44 JST. Target: canon file src/f3staging/f3blk_00a80000_od.cpp,
ledger audit/chunks/ledger-G032.tsv, rows 00a987c0, 00a8fe00, 00a92560, 00a99b30.
Port under audit: vm-drafts/vv-06 @ 8e32e00 (working tree clean, verified by git log/status),
file crates/fo3_physics/src/b034_havok_misc.rs (+ tests in b034_havok_misc_tests.rs).
Method: element-v1 comparison — ledger canon trace AND full canon source body vs final port
form, element by element (condition order, iteration count/order, assignment/computation/call
order, side effects, constants). Read-only audit; no code edited, nothing committed.

## Row 00a987c0 — 6x6 block-matrix inversion (Matrix6::invert_from)

Canon elements (source body + Matrix3 definition in same canon namespace):
- tmp = in (copy); self.setIdentity(): block[0][0]=I, [0][1]=0, [1][0]=0, [1][1]=I, where
  Matrix3 identity = zero all, then (0,0)=(1,1)=(2,2)=1; operator()(r,c) = m_col[c](component r).
- i in 0..2, j in 0..3: inv = 1.0f / tmp.m_m[i][i](j,j) [= column j, component j of block [i][i]];
  mul4(inv) in order: tmp[0][i].col[j], tmp[1][i].col[j], self[0][i].col[j], self[1][i].col[j]
  (mul4 = all 4 components *= s, ascending).
- k in 0..2, c = 0,1,2 (unrolled in canon, ascending): guard (k != i || j != c);
  f = -tmp.m_m[i][k](j, c) [= -(column c, component j of block [i][k])], re-read from current tmp
  at each c; addMul4(f, pivot column j) in order: tmp[0][k].col[c], tmp[1][k].col[c],
  self[0][k].col[c], self[1][k].col[c] (addMul4: comp[t] += f * src[t], t ascending).

Port elements: tmp = *input; *self = identity() (block_identity sets b[j][j]=1 = (row j, col j)
diagonal ✓, off-diagonal blocks zero ✓). inv = 1.0/tmp.m[i][i][j][j] — port layout
m[bi][bj][col][comp], so [j][j] = column j component j ✓. col_mul order tmp[0][i], tmp[1][i],
self[0][i], self[1][i] ✓. Elimination loop k 0..2 × c 0..3, guard `k != i || j != c` ✓;
f = -tmp.m[i][k][c][j] = -(column c, component j) ✓ — this is exactly the canon (j, c) read;
the pre-fix transposed read would have been [j][c]. f re-read from current tmp per (k, c) ✓.
Source columns copied to locals before the four addMul calls: trace-equivalent, because the
guard (k != i || j != c) excludes the only aliasing case (target [x][k].col[c] == source
[x][i].col[j] would need k==i and c==j). addMul order tmp[0][k], tmp[1][k], self[0][k],
self[1][k] ✓; col_add_mul / col_mul cover all 4 components ascending ✓.
Discriminating test invert_nonsymmetric_block independently checked by hand: block columns
(1,0,2),(2,1,0),(0,3,1), det = 13, expected inverse columns (1,6,-2)/13, (-2,1,4)/13,
(6,-3,1)/13 — verified A·A⁻¹ first column = (1,0,0); a transposed factor read yields the
inverse of the transpose and fails this expectation.
**Verdict: PASS.**

## Row 00a8fe00 — plane debug draw (draw_plane_debug + quat_rotate)

Canon elements:
- edge.setScaled((float)(p5 * DAT) , *p3): scale constant is extern const double; product in
  double, cast to float; setScaled multiplies all 4 components.
- quarter-turn snap constructed before eighth-turn snap (both seams in port: passed in as
  quaternion arguments; construction side effects live in the caller seam, as drafted).
- edge.setRotated(eighthTurn, edge) — setRotated(q, dir) body: real = q.w;
  realTerm = real*real - 0.5f; sum = realTerm * dir (4 comps); dotDir = dot3(imag, dir)
  = ((qx*vx + qy*vy) + qz*vz); sum += dotDir * imag (4 comps, imag = whole quat incl. w);
  cross = (qy*vz - qz*vy, qz*vx - qx*vz, qx*vy - qy*vx, 0); sum += real * cross (4 comps);
  result = sum + sum (4 comps). dir aliasing `this` is safe in canon (locals consumed first).
- Loop i in 0..4: corners[i] = *p1; corners[i].add(edge) (4 comps); edge.setRotated(quarterTurn,
  edge) — rotation after every corner including the 4th.
- 6 DisplayLine calls in order (0,1),(1,2),(2,3),(3,0),(0,2),(1,3), args (p4, p6).
- edge.normalize3(): scale by inverseLength3 over all 4 comps; inverseLength3 =
  lengthSq = ((x²+y²)+z²); lengthSq != 0 ? 1/sqrtf(lengthSq) : 0.
- Trailing helper call (p1, p2, &edge, p4, p5, p6).

Port elements: edge = scale4(direction, (size as f64 * edge_scale_const) as f32) ✓ f64 seam.
quat_rotate: real = q[3]; real_term = real*real - 0.5; sum = scale4(v, real_term);
dot = q0v0 + q1v1 + q2v2 (left-to-right ✓); sum[i] += dot*q[i] for i in 0..4 ✓;
cross = [q1v2-q2v1, q2v0-q0v2, q0v1-q1v0, 0.0] ✓; sum[i] += real*cross[i] for i in 0..4
(w adds real*0, unchanged ✓); return add4(sum, sum) ✓ — all 4 components through the full
sequence, w included, exactly the canon operation order (the pre-fix t=2(u×v) form is gone).
v passed by value, so the canon self-alias call is reproduced safely ✓.
Initial rotation uses eighth_turn ✓; loop 0..4: corners[i] = add4(origin, edge) (≡ copy then
add ✓), then edge = quat_rotate(quarter_turn, edge) ✓. Six display_line calls in canon order
with (color, flags) ✓. Normalize: length_sq same association; inv_len =
length_sq != 0.0 ? 1.0/length_sq.sqrt() : 0.0 ✓ (zero case scales all 4 comps by 0, w included,
via scale4 ✓). draw_axis(origin, kind, edge, color, size, flags) last, argument order =
(p1, p2, &edge, p4, p5, p6) ✓.
**Verdict: PASS.**

## Row 00a92560 — vertex-block transpose (transpose_vertices)

Canon elements:
- state.unk10 = 1.0f / context->unk10.w (f32 division); bounds.zero = (0,0,0,0);
  bounds.radius.setAll((float)(state.unk10 * DAT)) — scale constant extern const double,
  product in double, cast float, all 4 radius comps equal.
- bulk = n & ~3; loop i<bulk step 4: dst->transpose(src[0..3]) (x=(a.x,b.x,c.x,d.x), y, z, w
  likewise), ++state.count per block.
- Tail: b=src+1, c=src+2, d=src+3; switch(n-i) fallthrough: case1 b=src; case2 c=src;
  case3 d=src; then transpose(*src,*b,*c,*d), ++count. n-i == 0 matches no case → NO tail
  transpose and NO count increment.
- Reverse loop: abs starts at absolute+count-1, dst pre-decremented; per block descending:
  abs->x/y/z.setAbs(dst rows) (componentwise fabs, 4 comps), abs->w = 0 (4 comps);
  adjustment computed from dst BEFORE dst->w changes (helper seam, arg &context->unk10);
  dst->w.setAdd(dst->w, adjustment) then dst->w.add(dst->w) (w doubled after the add).
- state.unk20 = work; final program call (&result, program, &bounds) last.

Port elements: recip = 1.0/context_w (f32 ✓); bounds_radius = (recip as f64 * radius_const)
as f32 ✓ f64 seam. Note: canon forms bounds before the loops, port forms the value when
building the outcome after the loops — pure value, no intervening read of bounds, recip and
the constant cannot be mutated by the loops, and the value reaches the final program seam
identically; not an observable trace difference. bulk = n & !3, while-loop step 4 pushing
transpose4 (component mapping identical to canon transpose ✓). Tail guarded by `n - i > 0` ✓
(the n-i==0 no-op case preserved); substitution idx[1]=i for rem 1, idx[2]=i for rem 2,
idx[3]=i for rem 3 ✓ exactly the canon fallthrough pattern; slots past n are out-of-bounds
reads in canon (undefined values — out of scope per RULES), port substitutes caller padding /
0 via .get(), pattern of which slots are replaced matches.
Reverse loop (0..count).rev() with absolute[d] paired to blocks[d] in lockstep ✓; abs x/y/z =
fabs per component ✓, abs w = [0;4] ✓; adjustment called on the pre-update block copy ✓;
w = add4(w, adj) then add4(w, w) ✓, written back to blocks[d].w ✓. count=0 → no iterations ✓
(canon loop condition likewise false). run_program(&outcome) is the last action ✓.
**Verdict: PASS.**

## Row 00a99b30 — support-vertex sample (sample_support_vertex)

Canon elements:
- negDir.setNeg4(direction): all 4 comps negated; shapeA support query with negDir first.
- dirB._setRotatedInverseDir(rotation, direction): t(0)=r(0,0)v0+r(1,0)v1+r(2,0)v2;
  t(1)=r(0,1)v0+r(1,1)v1+r(2,1)v2; t(2)=r(0,2)v0+r(1,2)v1+r(2,2)v2; t(3)=0 — sums
  left-to-right. shapeB support query with dirB second.
- vertexBinA._setTransformedPos(transform, vertexBinB): d(i)=t(i,0)v0+t(i,1)v1+t(i,2)v2+t(i,3)
  for i=0..2 (translation term added last); d(3)=0.
- diff.setSub4(vertexA, vertexBinA) 4 comps; dist = dot3 = ((dx*dirx + dy*diry) + dz*dirz).
- if (dist > sample.w): sample.normal = direction (4 comps); sample.vertexA = vertexA;
  sample.vertexB = vertexBinB; then sample.normal(3) = dist — in that order.

Port elements: neg_dir = scale4(direction, -1.0) — multiplication by -1.0 is value-identical
to negation for every f32 (incl. signed zero / NaN sign) ✓; support_a called first ✓.
rotate_inverse on row-major Mat3: comp0 = m0v0+m3v1+m6v2 = r(0,0)v0+r(1,0)v1+r(2,0)v2 ✓,
comp1 = m1v0+m4v1+m7v2 ✓, comp2 = m2v0+m5v1+m8v2 ✓, association left-to-right ✓;
then dir_b[3] = 0.0 ✓ (canon w=0). support_b called second ✓. vertex_b_in_a =
rotate(...) then add4(translation): per-component association ((products) + translation[i])
matches canon's trailing t(i,3) term ✓; then vertex_b_in_a[3] = 0.0 ✓ (canon w=0).
diff 4 comps ✓; dist same dot3 association ✓; strict `>` against separating_normal[3] ✓;
update order: separating_normal = direction, vertex_a_in_a, vertex_b_in_b, then
separating_normal[3] = dist ✓.
**Verdict: PASS.**

## Hygiene checks
- No decompiler identifiers (FUN_ / DAT_ / Cls_ patterns) in b034_havok_misc.rs,
  b034_havok_misc_tests.rs, b034_mopp_aabb_vm.rs, b034_mopp_box_vm.rs, b034_mopp_find_all.rs
  (grep, no hits).
- All four audited rows live in b034_havok_misc.rs, as VV-06 recorded.

## Scoped test (run by RA-06, this audit)
Run 2026-12-07 in the vv-06 clone @ 8e32e00: flock -w 1800 ~/workspace/.cargo-build.lock,
CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=.ra06-target inside the clone (deleted
afterwards; git status clean), cargo from rustup toolchain 1.99.1 (cargo not on the shell
PATH; toolchain bin dir prepended explicitly):
`cargo test -p fo3_physics b034` → **12 passed / 0 failed** (lib tests; includes
invert_nonsymmetric_block, invert_identity, plane_draw_corners, transpose_five_vertices,
support_sample_updates_only_when_farther, AABB-VM 3, box-VM 2, find-all 2; other test
binaries 0 matched the filter). This independently reproduces VV-06's reported 12/0.
FULLTEST not run (owner stop order).

## Bottom line
4 rows re-audited: **4 PASS / 0 MISMATCH** — 00a987c0, 00a8fe00, 00a92560, 00a99b30.
All four VV-06 fixes verified element-by-element against the canon source body:
the Matrix6 elimination factor reads column c / component j (canon (j, c)); the plane-draw
rotation follows the canon setRotated sequence on all 4 components with the f64 scale seam
and the zero-length normalize semantics; the transpose bounds radius uses the f64 seam
product; the support sample zeroes dirB.w and the transformed vertex w. Together with
VV-06's 5 as-drafted rows, the canon file's 9 ledger-G032 rows now all have an independent
judge's PASS (flip conditions (a) element re-audit record = this file, (b) scoped test green
= above, (c) judge ≠ implementer = RA-06 ≠ VV-06/B034-FIN). No code edited, no commit made,
ledgers / STEP2-STATUS.md / PC integrate tree untouched.
