# S2-VV-26F — hkp3axissweep.cpp (ledger-G200) held row 009949b0 implementation

Lane: VV-26F (implementation, step 2 phase ②). Date: 2026-12-07.
File: src/havok/physics/collide/broadphase/3axissweep/hkp3axissweep.cpp
Row: 009949b0 sweep_raycast — the named hold (c) from S2-VV-26-STATUS.md.
Canon body read in full: the 2,770-byte function in
f3_decomp/src/havok/physics/collide/broadphase/3axissweep/
hkp3axissweep_gs_nogs_variant.cpp (SweepSpace raycast method), plus its
in-file helpers (ray key conversion, endpoint search) in the same file.

## Verdict class

**(b) implemented by this lane — NOT flip-ready.** This lane wrote the
implementation; per the unproven-marker gate it needs a separate lane's
independent element-level re-audit plus scoped-test confirmation before
any ledger flip. No ledger rows were flipped by this lane.

## What was done

The wb4_p draft's `sweep_raycast` delegated the entire second phase to
unimplemented `ray_setup` / `walk` closures. Both closures are gone.
The function now takes the canon inputs directly (center offset,
reciprocal extent, tolerance, ray origin, per-ray destinations, the
three axis endpoint arrays, node handle words, intersect seam, best
output) and computes everything itself. The already-matching scan
phase (VV-26 verdict) is intact in computation: same word-group walk,
same 0x77 byte test, same per-ray minimum update; it now reads the
internally built flag field instead of a caller-supplied byte slice,
and passes the node's handle word to the intersect seam, as canon
does. New public items in wb4_p: `SweepAxisEndpoint { position,
handle }`, `sweep_ray_keys`, `search_endpoints`. No other callers of
the old signature existed in the tree.

## Element trace (canon → port, 1:1)

### Ray key conversion (helper, called once)
- normalized[k] = (center[k] + origin[k]) * reciprocalExtent[k],
  k = 0..3, add-all then multiply-all. Port: identical order.
- Clip: if !(v < 65532.0) v = 65532.0 for all 4; then if !(v > 0.0)
  v = 0.0 for all 4. Port: identical, including the negated
  comparisons (NaN → clipped). Constants grounded from the original
  binary's data at the two referenced addresses: cap = 65532.0,
  bias = 65536.0 (read from work/p3/Fallout3.exe .rdata; both are
  clean repeated 4-component values).
- v[k] += 65536.0 for all 4; key[k] = (u16)(bits(v[k]) >> 7).
  Port: `to_bits() >> 7` truncated to u16, identical.

### Byte field + endpoint searches
- Flag field zeroed in 16-byte blocks, (numNodes>>4)+1 blocks.
  Port: `vec![0u8; ((num_nodes>>4)+1)*16]`.
- idx sequence 0x11, 0x22, 0x44 (idx += idx), axis order 0,1,2;
  nextEndpoint[k] = searchEndpoints(axis k, sweepKeys, k, flags, idx).
  Port: identical.
- searchEndpoints: mid = axis[count>>1]; if key < mid.position:
  forward — block loop from index 1 while p < count-4 &&
  axis[p+3].position <= key, toggling handles p,p+1,p+2,p+3 in
  order, p += 4; then single loop while axis[p].position <= key,
  toggle, ++p; return p. Else: backward — block loop from
  count-2 while p >= 4 && axis[p-3].position > key, toggling
  handles p,p-1,p-2,p-3 in order, p -= 4; then single loop while
  axis[p].position > key, toggle, --p; return p+1. Port:
  element-for-element identical (isize indices for pointers).

### Fraction array + overlap scan (phase kept from the draft)
- cnt[q] = 1.0 for all rays. Port: internal Vec filled with 1.0.
- Scan: word groups of 4 nodes up to (numNodes>>2)+1 words; a group
  with no 0x77 byte is skipped; per node with flag == 0x77 and
  node handle word even (non-marker): for each ray,
  d = intersect(handleWord, ray); if d < cnt[ray] cnt[ray] = d.
  (Canon phrases the skip as a triple-word test with the
  (w + 0x01010101) & 0x08080808 trick; VV-26 already established the
  draft's per-byte form has the same observable intersect-call
  sequence, and the task instruction was to keep this phase intact.)

### Per-ray endpoint walk (newly implemented)
- Before the ray loop: flags[0] = 0x88. Port: identical, same point
  in the sequence (after the scan, before ray 0).
- Per ray, in order: scaledDiff = cnt[ray]; c[k] = nextEndpoint[k];
  destination = destinations[ray]; direction[k] = destination[k] -
  origin[k] (all 4 components; 0..2 used below).
- Per axis k = 0,1,2, in order:
  - zeroOut = direction[k] * reciprocalExtent[k]; s = |zeroOut|;
    cursorSteps = (center[k] + origin[k]) * reciprocalExtent[k].
  - Near-zero rule: if s < cursorSteps * 1.1920928955078125e-07 ||
    s < ((destination[k] + center[k]) * reciprocalExtent[k]) *
    1.1920928955078125e-07 → inverse[k] = 0.0, bias[k] = -2.0.
    (Short-circuit order as canon.)
  - Else: step = +4; allocator = 1.0 / zeroOut; if zeroOut < 0:
    step = -4 and c[k] moves one endpoint back; inverse[k] =
    allocator; bias[k] = allocator * (cursorSteps - tolerance).
  - Note on the step variable: canon leaves it unset on the
    near-zero branch, but a near-zero axis's distance is exactly
    2.0, which is above any reachable scaledDiff (≤ 1.0), so such
    an axis is never selected and its step is never read. Port
    initialises the step to +4 and documents this; unobservable.
- distances[k] = (float)(int)c[k].position * inverse[k] - bias[k],
  k = 0,1,2.
- Walk loop: closest-axis selection with canon's exact comparison
  tree (d0<d1 ? (d0<d2 ? 0 : 2) : (d1<d2 ? 1 : 2), ties falling to
  the higher axis); curMask = distances[axis]; if curMask >
  scaledDiff, break. sweepCursor = 1 << (axis+4) (0x10/0x20/0x40).
  Inner loop (canon do-while): handle = c[axis].handle;
  flags[handle] ^= sweepCursor; if flags[handle] >= 0x70:
  - if handle == 0: distances[axis] = 2.0, break inner;
  - else if nodes[handle] handle word is even (non-marker):
    dimensions = intersect(nodeHandleWord, ray);
    if !(scaledDiff < dimensions) scaledDiff = dimensions
    (canon assignment form, NaN behaviour included).
  Then pos = c[axis].position; c[axis] advances by step/4 entries
  (±1); if pos != new endpoint's position: distances[axis] =
  (float)(int)newPosition * inverse[axis] - bias[axis], break
  inner; otherwise the inner loop repeats at the same position
  (duplicate-position endpoints).
- Port output: best_out[ray] = scaledDiff at the end of each ray
  (canon returns results through the collector side of the
  intersect seam; best_out is the port's observable equivalent,
  matching the draft's convention).
- Between rays (ray < rayCount-1): flag remap over
  ((numNodes>>2)+1) words, stepping two words at a time: for each
  word, low = word & 0x0f0f0f0f; word = (low << 4) | low.
  Port: identical, little-endian word access (canon target is
  little-endian).

### Seams / assumptions recorded
- Allocation (thread-stack allocator, +16 rounding, free order) is
  allocator-layer: port uses Vec; no observable computation differs.
- The scan's axes override (scan.axes when present) is resolved by
  the caller: the port receives the three axis arrays directly.
- Endpoint arrays are assumed well-formed as in canon (sentinel
  entries at both ends; stepping stays in range). Malformed arrays
  are canon UB territory and out of scope.
- No canon identifiers (FUN_/DAT_/Cls_ forms) appear in the port
  code or comments (checked in the commit diff).

## Tests

VM cargo discipline (flock -w 1800 ~/workspace/.cargo-build.lock,
CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=vm-drafts/vv-26-target-f,
deleted after the run):

- cargo test -p fo3_physics --lib wb4_p → 10 passed, 0 failed
  (7 new: sweep_ray_keys_clip_and_bias,
  search_endpoints_forward_and_backward, search_endpoints_block_loops,
  sweep_raycast_scan_and_walk, sweep_raycast_flag_remap_between_rays,
  sweep_raycast_near_zero_axis_and_sentinel,
  sweep_raycast_negative_direction — that is 7 new tests plus the 3
  pre-existing wb4_p tests).
- Neighbouring sweep modules: wb4_d 3 passed, wb4_f 3 passed,
  wb4_n 4 passed, wb3_e 3 passed — 0 failed.
- Total scoped: 23 passed / 0 failed.
- First wb4_p run had 1 failure in sweep_raycast_scan_and_walk:
  the test's hand-trace (not the implementation) mispredicted the
  search return index — the search returns the first endpoint past
  the key (index 2, position 100), so the walk exits the node
  without a second intersect. Test expectation corrected to the
  canon trace and the remap test redesigned so its walk actually
  runs (distances 0.25 ≤ best 0.9); re-run all green.
- FULLTEST was not run (owner stop order).

## Commit

- Clone: ~/workspace/openfallout3/vm-drafts/vv-26 (as set up by
  VV-26 @ 52e8abf; verified clean before work; never pushed).
- Commit: 17fba73 "VV-26F: hkp3axissweep 009949b0 sweep_raycast walk
  (G200)" — one file changed (crates/fo3_physics/src/wb4_p.rs,
  +386/−25).

## Summary

Held row 009949b0 is now implemented in full (class (b)): ray-key
conversion, three endpoint searches, fraction array, kept scan
phase, the per-ray endpoint walk with the near-zero-axis rule,
closest-axis stepping, flag toggling, the 0x88 marker, and the
per-ray flag remap. It awaits an independent re-audit lane before
any flip; this lane makes no flip-readiness claim.
