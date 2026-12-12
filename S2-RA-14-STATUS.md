# S2-RA-14 STATUS — independent re-audit of hkmatrix4.cpp class-(b) rows (ledger-G091)

Lane: RA-14 (independent re-audit; did NOT implement the code judged).
Scope: ONLY the 4 class-(b) rows fixed by VV-25F in
`src/havok/common/base/math/matrix/hkmatrix4.cpp`.
Target: `vm-drafts/vv-25/repo` @ commit d944c5f (read-only),
file `crates/fo3_physics/src/b052_matrix4.rs`.
Canon: `f3_decomp/src/havok/common/base/math/matrix/hkmatrix4.cpp` (555 lines,
read in full by RA-14) + ledger-G091 `canon_trace` for each row.
Method: RA-14 derived every canon trace itself from the canon body
(including the Dot4 shuffle arithmetic and the SwapFields transpose),
then compared element-by-element against the final port code.
Note: an execution-risk notice was attached to this lane's own
`git clone --local` output (the project's own output). Per the owner's
pre-authorization of 2026-12-07 14:57 JST and the standing rule of
2026-11-26, work proceeded; nothing was parked.

## Independent canon derivations (RA-14, from the canon body)

### Dot4 (helper of 00de8da0)
p = mul_ps(first, second) (elementwise products p0..p3).
shuffle(p,p,0x4e): imm 0x4e = lanes [2,3,0,1] ⇒ [p2,p3,p0,p1].
halves = that + p ⇒ h = [p2+p0, p3+p1, p0+p2, p1+p3].
shuffle(h,h,0xb1): imm 0xb1 = lanes [1,0,3,2] ⇒ [h1,h0,h3,h2].
sum = that + h; store_ss takes lane 0 ⇒ h1 + h0 = (p3+p1) + (p2+p0).
IEEE-754 addition is exactly commutative, so this is bit-identical to
(p0+p2) + (p1+p3). Association is NOT the left-to-right ((p0+p1)+p2)+p3.

### SwapFields (called by 00de8da0 on a copy of *left)
vectors v0..v3 = the four __m128 rows of the copy.
unpacklo(a,b) = [a0,b0,a1,b1]; unpackhi(a,b) = [a2,b2,a3,b3];
movelh(a,b) = [a0,a1,b0,b1]; movehl(a,b) = [b2,b3,a2,a3].
low01  = [v0.0, v1.0, v0.1, v1.1];  high01 = [v0.2, v1.2, v0.3, v1.3]
low23  = [v2.0, v3.0, v2.1, v3.1];  high23 = [v2.2, v3.2, v2.3, v3.3]
out[0] = movelh(low01, low23)  = [v0.0, v1.0, v2.0, v3.0]  (flat L0,L4,L8,L12)
out[1] = movehl(low23, low01)  = [v0.1, v1.1, v2.1, v3.1]  (flat L1,L5,L9,L13)
out[2] = movelh(high01, high23)= [v0.2, v1.2, v2.2, v3.2]  (flat L2,L6,L10,L14)
out[3] = movehl(high23, high01)= [v0.3, v1.3, v2.3, v3.3]  (flat L3,L7,L11,L15)
⇒ SwapFields output, read flat, is exactly the 4x4 transpose:
out[c*4+r] = in[r*4+c]. (The `context` argument is unused in the body.)

## Per-row verdicts

### 00de8ce0 — PASS
Canon: for columns 0,1,2,3 in order: col_k = _mm_sub_ps(col_k, rhs->col_k)
(elementwise over the column's 4 floats); RET rhs.
Port `subtract_assign`: flat loop i=0..16, data[i] -= other.data[i];
returns *other. The flat layout is the column-major contiguous layout
(col_k = data[4k..4k+4]); each element is subtracted exactly once from
its own counterpart, no element depends on another, so the flat order
reproduces every element value; RET element restored as a value copy of
rhs (same convention as the class-(a) add_assign row 00de8c90).

### 00de8d30 — PASS
Canon: for m_00, m_10, m_20, m_30 in order: reload v = *apVector;
m_X = _mm_mul_ps(_mm_shuffle_ps(v, v, 0), m_X); RET apVector.
Shuffle imm 0 broadcasts v[0] to all 4 lanes, so each element of m_X is
multiplied by apVector[0].
Port `scale_rows_by_first`: per row 0..4 reloads v = vector[0], then
multiplies data[row*4+col] by v for col 0..4; returns the input vector
reference. Per-row reload preserved (so even the aliasing trace, where
apVector points into the matrix, matches canon); RET apVector restored.

### 00de8da0 — PASS
Canon: columns = copy of *left; columns.SwapFields (transpose, derived
above); destination = this as float*; input = right as float*;
for row 0..4, for column 0..4:
destination[row*4+column] = Dot4(input + row*4, &columns + column*4),
with the Dot4 association derived above.
Port: `dot4` = (a[0]*b[0] + a[2]*b[2]) + (a[1]*b[1] + a[3]*b[3]) —
the canon (p0+p2)+(p1+p3) association. New `multiply`: snapshots left,
applies `transpose_to` to the snapshot (transpose_to's 16 assignments
were checked index-by-index against the SwapFields result above —
identical), then `multiply_with_swapped_columns` writes
out[row*4+column] = dot4(right row slice, swapped column slice) in the
same row-major loop order. The transpose is now performed internally;
no pre-swapped seam input remains on this path.

### 00de8e50 — PASS
Canon: local t; CALL t.FUN_00de8da0(*this, b); *this = t (copy of all
four columns in order).
Port `multiply_assign`: left = *matrix snapshot; t = [0;16];
multiply(&left, right, &mut t); matrix.data = t. The swapped_left seam
parameter is gone; *this is the left operand (snapshot taken before the
compute, equivalent to canon passing *this by reference into a function
that writes only into the separate local t); final assignment copies
all 16 elements. Temp-then-assign shape matches.

## Hygiene checks
- No decompiler identifiers (FUN_/DAT_/VA strings) in b052_matrix4.rs or
  b052_matrix4_tests.rs (grep, 0 hits).
- No callers of the changed signatures outside the b052_matrix4 module
  and its tests (grep over crates/, 0 hits).

## Test record (RA-14's own run)
Fresh LOCAL clone `~/workspace/openfallout3/vm-drafts/ra-14/repo`
(local clone of vv-25/repo, branch nextwave-b052-draft, HEAD d944c5f,
working tree clean, origin re-pointed, never pushed).
Command (exactly as prescribed by S2-VV-25-STATUS.md):
`flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2
CARGO_TARGET_DIR=<clone>/target-ra14 cargo test -p fo3_physics b052_matrix4`
(cargo from the rustup 1.99.1 toolchain bin dir).
Result: **6 passed; 0 failed; 0 ignored** (40 other lib tests filtered
out; integration binaries ran 0 under the filter). Exit code 0.
target-ra14 deleted after the run.

## Conclusion
All 4 class-(b) rows PASS on RA-14's independent element-level
confirmation. Combined with VV-25's 12 class-(a) rows (test leg supplied
by VV-25F and independently re-run green by RA-14 above), the file
hkmatrix4.cpp (16/16 rows) is fully flip-ready; coordinator routes it
to merge.
