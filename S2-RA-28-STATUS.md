# S2-RA-28 — independent re-audit of row 00991ee0 (axis_sweep_query_pairs)

Lane: RA-28 (independent re-audit, step 2 phase ②; judge ≠ implementer —
this lane did not write the fix). Date: 2026-12-07.
Row: 00991ee0, ledger-G200, file
src/havok/physics/collide/broadphase/3axissweep/hkp3axissweep.cpp
(canon variant file: hkp3axissweep_gs_ehsc_nogs_noehsc_variant.cpp).
Final form under audit: commit 52e8abf in clone vm-drafts/vv-26
(crates/fo3_physics/src/wb4_n.rs, axis_sweep_query_pairs).
Owner pre-authorization (2026-12-07 14:57 JST) noted; no execution-risk
stop occurred during this lane.

## Canon trace (element-v1), read directly from f3_decomp

Canon body: S4ef0Owner::FUN_00d14ef0 in
f3_decomp/src/havok/physics/collide/broadphase/3axissweep/
hkp3axissweep_gs_ehsc_nogs_noehsc_variant.cpp (lines 3120–3221), with
yzDisjoint defined on S4ef0Node at lines 2854–2862 of the same file.

### The disjointness test (the element the fix concerns)

S4ef0Node layout (all u16, in order): m_usValue00, m_usValue02,
m_usValue04, m_usValue06, m_usValue08, m_usValue0A, then m_handle (u32).

yzDisjoint(other), verbatim element sequence:
1. minA = *(u32*)&m_usValue00 — one 32-bit load spanning two u16 halves:
   low half = m_usValue00, high half = m_usValue02.
2. minB = *(u32*)&other.m_usValue00 (same layout).
3. maxA = *(u32*)&m_usValue04 — low = m_usValue04, high = m_usValue06.
4. maxB = *(u32*)&other.m_usValue04.
5. maxA -= minB; maxB -= minA — unsigned 32-bit subtraction, wrapping,
   performed on the PACKED words, so a borrow out of the low 16-bit
   half propagates into the high half.
6. maxA |= maxB; maxA &= 0x80008000; return maxA (nonzero = disjoint).
   Mask constant: 0x80008000 (bit 15 of each 16-bit half).

Field semantics (from the refNode construction in the same body):
m_usValue00 = Y-axis lower-bound position, m_usValue02 = Z-axis
lower-bound position, m_usValue04 = Y-axis upper-bound position,
m_usValue06 = Z-axis upper-bound position. So the packed min word is
(minY | minZ<<16) and the packed max word is (maxY | maxZ<<16).

### Surrounding query loop (call/branch order)

1. size = node collection element count; TempBitField storage(size);
   bit field zeroed in 16-byte vector blocks, loop count (size>>7)+1
   iterations (c = size>>7 down to 0 inclusive).
2. ConvertAabbToInt(owner, aabb) → aabbInt (min corners &0xfffe,
   max corners |1, per axis in x,y,z order).
3. ep = &axis0[1]. If getNumMarkers() != 0: pos = minX >> (16 −
   markerCapacity); ONLY if pos > 0: marker = markers[pos−1];
   flip(marker.m_usIndex); flip each of marker's object indices in
   forward pointer order (loop counter descends, pointer ascends);
   node = nodes[marker.m_usIndex]; ep = &axis0[node.m_usValue08 + 1];
   clear loop ep < &axis0[node.m_usValue0A], clearing ep->value for
   entries with !(key & 1); then ep reset to &axis0[node.m_usValue08+1].
4. Flip scan 1: while ep->key < minX: flip(ep->value), ep++ (all keys).
5. Flip scan 2: while ep->key < maxX: flip(ep->value) only if
   !(key & 1), ep++.
6. refNode bounds, axis 1 (Y) first, then axis 2 (Z); per axis two
   LowerBoundEntry(start+1, end−2, key) calls in min-then-max order:
   low field = LB(min) − start; high field = LB(max) − (start+1).
7. Pair walk: pair.m_kPointA = 0 set ONCE before the walk;
   bitFieldEnd = bitField + (logicalSize>>5) + 1; per 32-node word:
   bits = *bp; if !bits continue; do { if (bits & 0xf) { test bits
   1, 2, 4, 8 in that order against n[0..3]: if !yzDisjoint(refNode)
   && !isMarker() { pair.m_kPointB = n[k].m_handle; PushPair } }
   n += 4; bits >>= 4 } while (bits); nodes += 32, bp++.
   PushPair: grow (FUN_00901f10, elem size 8) only when
   count == capacity, then store, then count++.
   isMarker() = m_handle & 1. Short-circuit order in the emission
   test: yzDisjoint evaluated first, isMarker second.

## Port trace (final form, commit 52e8abf) and element correspondence

Port: wb4_n::axis_sweep_query_pairs(num_nodes, aabb_int, marker,
endpoints_x, lower_bounds, nodes, pairs_out). Node tuple fields as
used by this function: .0 = handle (emitted value), .2 = minY,
.3 = maxY, .4 = minZ, .5 = maxZ, .6 = marker flag.

| Canon element | Port element | Match |
|---|---|---|
| minA = Value00 \| Value02<<16 (minY low, minZ high) | min_self = node.2 \| node.4<<16 | ✓ |
| maxA = Value04 \| Value06<<16 (maxY low, maxZ high) | max_self = node.3 \| node.5<<16 | ✓ |
| minB = ref Value00 \| Value02<<16 | min_ref = lo1 \| lo2<<16 (axis 1 lo low, axis 2 lo high) | ✓ |
| maxB = ref Value04 \| Value06<<16 | max_ref = hi1 \| hi2<<16 | ✓ |
| maxA -= minB (u32 wrapping, borrow crosses halves) | max_self.wrapping_sub(min_ref) | ✓ |
| maxB -= minA (u32 wrapping) | max_ref.wrapping_sub(min_self) | ✓ |
| (maxA \| maxB) & 0x80008000, nonzero = disjoint | (… \| …) & 0x8000_8000 != 0 | ✓ |
| emission iff !disjoint && !isMarker, disjoint first | if !disjoint && !is_marker (is_marker is a pure field read computed just before; no side effect, no observable order change) | ✓ |
| bit-field zeroing (size>>7)+1 blocks | zero-initialised Vec<u32> bit field (allocation seam; zeroing effect identical) | ✓ (seam) |
| marker block gated by pos > 0, flip marker, flip objects forward, clear !(key&1) in [Value08+1, Value0A), ep reset to Value08+1 | marker supplied as Option seam (pos computation is the caller's); flips in forward order, clear loop same condition/range, ep reset same | ✓ (seam) |
| flip scan 1: key < minX, flip all | while ep key < aabb_int.0[0]: flip all | ✓ |
| flip scan 2: key < maxX, flip only !(key&1) | identical condition/order | ✓ |
| refNode: axis 1 then axis 2, LB min then max per axis | lower_bounds(1, …) then lower_bounds(2, …), each returning (lo, hi) — the (lo,hi) pair is produced inside the LowerBoundEntry seam; both values used in canon field positions | ✓ (seam) |
| word walk: (size>>5)+1 words, skip zero words, nibble gate bits&0xf, bits 1/2/4/8 in order, n += 4, bits >>= 4, nodes += 32 per word | for w in 0..(num_nodes>>5)+1; while word != 0 { if word&0xf { k = 0..4 in order } n += 4; word >>= 4 } base += 32 | ✓ |
| pair A = 0 (set once), B = node handle, grow-check then store then count++ | pairs_out.push(node.0); A=0 is implicit in the Vec<u16> seam, Vec growth replaces the explicit grow-check | ✓ (seam) |

The pre-fix draft's per-axis form (node.2 > hi1 || node.3 < lo1 ||
node.4 > hi2 || node.5 < lo2) is gone; commit 52e8abf changes only
this test plus adds the regression test (verified from the commit
diff: 1 file, wb4_n.rs).

No differing elements found. No decompiler-derived identifiers in the
changed port code (the added comment is Japanese prose naming no
FUN_/DAT_ symbols).

## Regression test coverage (query_pairs_packed_disjoint)

Independently recomputed both formulations in Python for the test's
exact inputs:

- Packed-only-disjoint case: node (7,0,28390,49965,3806,55327,0),
  ref axis1 (lo,hi) = (29057,57394), axis2 = (30550,64987).
  Per-axis form: NOT disjoint (28390 ≤ 57394, 49965 ≥ 29057,
  3806 ≤ 64987, 55327 ≥ 30550) → old code would emit the pair.
  Packed form: (maxSelf−minRef) = 0x60c951ac; (maxRef−minSelf) =
  0xeefd714c; OR & 0x80008000 = 0x80000000 ≠ 0 → disjoint (the high
  half difference 64987−3806 = 61181 has bit 15 set). Port result:
  empty — matches packed, disagrees with per-axis. The test therefore
  genuinely pins the packed semantics against the per-axis form.
- Normal overlap case: node (7,0,100,200,100,200,0), ref (50,250) on
  both axes: packed differences 150 | 150<<16 in both directions,
  mask result 0 → not disjoint under both formulations; port emits
  [7]. ✓

Coverage limits (noted, not a mismatch): the test does not include a
case where the low-half subtraction borrows into the high half, nor
the reverse disagreement direction (per-axis disjoint but packed
overlap). The implementation itself is a single wrapping u32
subtraction, so borrow behaviour is structurally identical to canon;
these would be stronger tests but their absence does not weaken the
element-level verdict on the code.

## Scoped test run (this lane, fresh clone)

- Fresh clone: git clone --local from vm-drafts/vv-26 →
  vm-drafts/ra-28, checkout 52e8abf (log confirms 52e8abf).
- Command: cargo test -p fo3_physics wb4_n, under
  flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR=~/workspace/openfallout3/ra-28-target,
  cargo env per brief (PATH/RUSTUP_HOME/CARGO_HOME under
  ~/workspace). ~14 min of the wall time was waiting for the shared
  flock; compile itself finished in 1m 35s.
- Result: wb4_n filter — 4 passed, 0 failed (atom_scheme_contact,
  query_pairs_packed_disjoint, chain_path_direct,
  eigen_identity_path); 227 filtered out. The two integration test
  binaries matched 0 tests under the filter (0 passed, 0 failed).
- Private target dir deleted after the run (verified absent).

## Verdict

**PASS** — row 00991ee0, final form commit 52e8abf. The packed
disjointness test matches canon element by element (packing layout
minY/minZ and maxY/maxZ halves, wrapping u32 subtraction with
cross-half borrow, mask 0x80008000, OR order, disjoint-then-marker
short-circuit), the surrounding query loop's call and branch order
matches, and the regression test demonstrably discriminates the
packed form from the per-axis form. Scoped test: 4 passed / 0 failed.

No ledger edits, no flips, no pushes by this lane.
