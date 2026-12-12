# S2-VV-25F STATUS — hkmatrix4.cpp verification finisher (successor to VV-25)

File: src/havok/common/base/math/matrix/hkmatrix4.cpp (ledger-G091, 16 rows)
Clone: ~/workspace/openfallout3/vm-drafts/vv-25/repo (local clone, b052 @ aeba64f,
identity sofia-gros <sofiagros4@gmail.com>, never pushed)
Owner pre-authorization 2026-12-07 14:57 JST covers git/edit/build/test here.

## Clone state verified (2026-12-07)
- HEAD aeba64f "B052 draft: … matrix4 (80 rows)", working tree clean, identity set.
- Draft present: crates/fo3_physics/src/b052_matrix4.rs + b052_matrix4_tests.rs.

## Canon re-verification by VV-25F (before applying fixes)
Canon read in full (555 lines). Confirmed each of VV-25's 4 differing traces:
- 00de8ce0: subtracts m_kColumn0..3 in order via _mm_sub_ps, `return rhs;`.
- 00de8d30: per row m_00,m_10,m_20,m_30 in order: reload v=*apVector,
  m_X = mul(shuffle(v,v,0), m_X); `return apVector;`.
- Dot4 (used by 00de8da0): product p; halves = add(shuffle(p,p,0x4e), p)
  ⇒ halves[0]=p2+p0, halves[1]=p3+p1; sum = add(shuffle(halves,halves,0xb1),
  halves) ⇒ sum[0] = halves[1]+halves[0] = (p1+p3)+(p0+p2), bit-identical to
  (p0+p2)+(p1+p3) by exact IEEE commutativity of addition. Association differs
  from the draft's ((p0+p1)+p2)+p3 — fix as specified.
- 00de8da0: Matrix4Q columns(*left) copy, columns.SwapFields (in-function 4x4
  transpose), then destination[row*4+column] = Dot4(right row, columns column)
  for row 0..4, column 0..4. Draft took the swapped matrix as a seam input.
- 00de8e50: t.FUN_00de8da0(*this, b); *this = t. Draft multiply_assign had an
  extra swapped_left parameter instead of *this as the left operand.

## Fixes applied (crates/fo3_physics/src/b052_matrix4.rs)
1. dot4 (00de8da0): body now `(a[0]*b[0] + a[2]*b[2]) + (a[1]*b[1] + a[3]*b[3])`
   — canon (p0+p2)+(p1+p3) association.
2. subtract_assign (00de8ce0): now returns `*other` (Matrix4), mirroring
   add_assign — canon RET rhs restored.
3. scale_rows_by_first (00de8d30): now returns the input vector reference
   `&[f32; 4]` — canon RET apVector restored.
4. multiply (00de8da0): new entry point — snapshots left, transpose_to on the
   snapshot (canon's in-function SwapFields transpose), then the existing
   swapped-columns loop with the fixed dot4. multiply_assign (00de8e50)
   rewired to canon shape: left = *matrix snapshot, temp via multiply,
   matrix.data = temp; the swapped_left seam parameter is gone.
   multiply_with_swapped_columns kept for the existing tests.
   No other callers of the changed signatures exist in the tree (grep-verified);
   existing tests ignore the new return values.

## Test record
Scoped test run 2026-12-07 (VV-25F), exactly as VV-25 prescribed:
`flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2
CARGO_TARGET_DIR=<clone>/target-vv25 cargo test -p fo3_physics b052_matrix4`
(cargo from /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin)
Result: **6 passed; 0 failed; 0 ignored** (b052_matrix4_tests: scalar_pair,
transpose round-trip, clear/add/subtract, scale_rows, fourth_column_near,
dot+multiply-with-identity-swapped). 40 other lib tests filtered out by the
scope filter; integration test binaries ran 0 under the filter. Exit code 0.
target-vv25 deleted after the run. This supplies the missing test leg for
the 12 (a) rows.

## Commit
Local commit **d944c5f** "VV-25F: hkmatrix4 fixes (G091)" on branch
nextwave-b052-draft (parent aeba64f), 1 file changed (+22/−8). Working tree
clean after commit. Never pushed.

## Verdicts
- (a) 12 rows matched as drafted (VV-25 element-v1 record): flip-ready pending
  the scoped test leg below.
  00454410(00de9130), 00de8910, 00de8c50, 00de8c90, 00de8ea0, 00de8f10,
  00de8f30, 00de8fa0, 00de9010, 00de9080, 00de90f0, 00de9270.
- (b) 4 rows fixed by VV-25F (00de8ce0, 00de8d30, 00de8da0, 00de8e50):
  NOT flip-ready — separate independent re-audit required.
- (c) holds: none.
