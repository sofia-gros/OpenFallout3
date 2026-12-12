# S2-RA-42 — independent re-audit of row 009949b0 (sweep_raycast)

Lane: RA-42 (independent re-audit, step 2 phase ②; judge ≠ implementer —
this lane did not write the code). Date: 2026-12-07.
Row: 009949b0, ledger-G200, file
src/havok/physics/collide/broadphase/3axissweep/hkp3axissweep.cpp
(canon variant file: hkp3axissweep_gs_nogs_variant.cpp).
Final form under audit: commit 17fba73 in clone vm-drafts/vv-26
(crates/fo3_physics/src/wb4_p.rs, module wb4_p), parent 52e8abf.
Owner pre-authorization (2026-12-07 14:57 JST) noted; no execution-risk
stop occurred during this lane.

## Canon trace (re-derived by this lane from the full canon body)

Canon body: SweepSpace::FUN_00d16300 in
f3_decomp/src/havok/physics/collide/broadphase/3axissweep/
hkp3axissweep_gs_nogs_variant.cpp (lines 1764–1986, 2,770 bytes),
plus in-file helpers convertRayKeys (1713), searchEndpoints (1610),
sweepBound / sweepSub / sweepMin (1593–1596), rayAllocate (1709),
rayFloatAllocation (1740). Endpoint record: position u16 + handle
u16 = 4 bytes (line 1542), so canon's ±4-byte cursor steps are
±1 endpoint entry. All elements below were read from this body by
this lane, not copied from the implementer's trace.

## Element-by-element verdict

### Ray-key conversion (convertRayKeys)
| Canon element | Port (sweep_ray_keys) | Match |
|---|---|---|
| normalized = (center+origin) componentwise, then × reciprocalExtent, all 4 components, add-all then multiply-all | identical loops/order | ✓ |
| clip: if !(v < cap) v = cap, all 4; then if !(v > 0.0) v = 0.0, all 4 (negated comparisons, NaN → clipped) | identical, constants 65532.0 / 0.0 | ✓ |
| v += bias (all 4); key = (u16)(bits(v) >> 7) | `to_bits() >> 7) as u16`, bias 65536.0 | ✓ |

Grounding spot-check (this lane, independently): the two constants
are read from DAT_01060dd0 (cap vector) and DAT_01060db0 (bias
vector) in the original binary. I parsed the PE headers of
~/workspace/openfallout3/work/p3/Fallout3.exe (image base 0x400000,
8 sections), mapped both VAs through the section table, and read
16 bytes at each: 0x01060dd0 → (65532.0, 65532.0, 65532.0, 65532.0);
0x01060db0 → (65536.0, 65536.0, 65536.0, 65536.0). The grounding
method (read the referenced data addresses in the original exe) is
sound and the values are exactly the clean repeated 4-component
values claimed. One immaterial record inaccuracy: VV-26F's status
says ".rdata"; both addresses in fact fall inside the ".data"
section per the PE section table. The values are unaffected.

### Endpoint searches (searchEndpoints ×3)
| Canon element | Port (search_endpoints) | Match |
|---|---|---|
| idx sequence 0x11, 0x22, 0x44 (idx += idx), axes 0,1,2 in order; axesToScan resolved before the loop | identical (u8 idx doubling gives the same three values) | ✓ |
| branch: key < mid.position (mid = axis[size>>1]) | `key < axis[(count>>1)].position`, key = low[ordinal] | ✓ |
| forward: p from index 1; block loop while p < begin+size−4 && p[3].position <= key, toggling handles of p,p+1,p+2,p+3 in order, p += 4 | `while p < count−4 && axis[p+3].position <= key`, toggles p+j (j=0..4) in order, p += 4 | ✓ |
| forward single loop: while p.position <= key, toggle, ++p; return p (first endpoint past the key) | identical | ✓ |
| backward: p from index size−2; block loop while p >= begin+4 && p[−3].position > key, toggling handles of p,p−1,p−2,p−3 in order, p −= 4 | identical (toggles p−j, j=0..4) | ✓ |
| backward single loop: while p.position > key, toggle, −−p; return p+1 | identical | ✓ |
| flag field zeroed in 16-byte blocks, (numNodes>>4)+1 blocks, before the searches | `vec![0u8; ((num_nodes>>4)+1)*16]` before the searches | ✓ |

### Fraction array + overlap scan (previously verified phase)
- cnt[q] = 1.0f for all rays before the scan: port `vec![1.0f32; …]` ✓.
- Alteration check against the VV-26-verified draft at 52e8abf
  (git show of the base function): the scan's statements are
  unchanged in computation — same word-group walk ((numNodes>>2)+1
  words, node += 4 per word), same per-byte skip test, same
  flag == 0x77 test, same non-marker predicate, same per-ray
  conditional-min update form (`if d < acc { acc = d }`), same
  intersect-call sequence (node order 0..3 within a group, ray order
  0..rayCount−1). VV-26F changed only the input wiring, and each
  change moves toward canon's own structure: the byte field is now
  the internally built flag array (canon's `a`) instead of a
  caller-supplied slice; the marker predicate is now
  handle_word & 1 == 0 (canon's isMarker = (unsigned)handle & 1)
  instead of a caller bool slice; the intersect seam now receives
  the node's handle word (canon passes node[j].handle) instead of
  the node index; the accumulator is the internal cnt (canon's cnt)
  instead of best_out directly. **Scan phase confirmed not altered
  in computation.**
- Recorded nuance (pre-existing, not introduced by VV-26F): the
  conditional-min form differs from canon's sweepMin assignment
  only if the intersect seam returns NaN (canon would store NaN
  into cnt; the port keeps the previous value). The form is
  byte-identical to the VV-26-verified draft, a NaN hit fraction is
  outside the seam's defined output, and any NaN-scaledDiff path
  downstream reaches canon reading its uninitialised step variable
  (undefined behaviour in canon, outside the 100% target per the
  owner's UB rule). Not a mismatch introduced or changed by this
  commit; noted for the record.

### Per-ray endpoint walk
| Canon element | Port | Match |
|---|---|---|
| a[0] = 0x88 after the scan, before ray 0 (overwrites any search toggles of flag 0) | `flags[0] = 0x88` at the same point | ✓ |
| per ray: scaledDiff = cnt[ray]; c[k] = nextEndpoint[k]; destination = 4 words at positions + ray*stride; direction = destination − origin (all 4 components) | identical | ✓ |
| zeroOut = direction[k] * reciprocalExtent[k]; s = fabsf(zeroOut); cursorSteps = (center[k]+origin[k]) * reciprocalExtent[k] | identical (f32 abs = fabsf) | ✓ |
| near-zero: s < cursorSteps * 1.1920928955078125e-07 \|\| s < sweepBound(destination[k], center[k], reciprocalExtent[k]) * 1.1920928955078125e-07 → inverse = 0.0, bias = −2.0; short-circuit order as written; sweepBound = (x+offset)*scale | identical expression, order and ε constant; port's `((destination+center) * reciprocal) * ε` is the same association as sweepBound(...) * ε | ✓ |
| else: step = +4; allocator = 1.0f / zeroOut; if zeroOut < 0: step = −4 and c[k] moves 4 bytes back (1 entry); inverse = allocator; bias = allocator * (cursorSteps − tolerance) (sweepSub) | identical; port step in entries (inv/4), c[k] −= 1 on negative | ✓ |
| distances[k] = (float)(int)c[k].position * inverse[k] − bias[k], k=0,1,2 | `(position as i32) as f32 * inverse[k] − bias[k]` | ✓ |
| closest-axis tree: d0<d1 ? (d0<d2 ? 0 : 2) : (d1<d2 ? 1 : 2), ties to the higher axis; curMask = distances[axis]; if curMask > scaledDiff break | structurally identical, same tie behaviour | ✓ |
| sweepCursor = 1 << (axis+4) (0x10/0x20/0x40) | `1u8 << (axis+4)` | ✓ |
| inner do-while: handle = c[axis].handle; flags[handle] ^= sweepCursor; if flags[handle] >= 0x70: handle == 0 → distances[axis] = 2.0, break inner; else if node handle word even → dimensions = intersect(nodeHandleWord, ray); if !(scaledDiff < dimensions) scaledDiff = dimensions (assignment form, NaN behaviour included) | identical, including the canon assignment form in the walk (contrast the scan's conditional form, above) | ✓ |
| advance: pos read from the current endpoint; c[axis] += step bytes; if (u16)pos != new position → distances[axis] recomputed from the new position, break inner; else inner loop repeats (duplicate-position endpoints) | identical; port compares u16 positions, recomputes identically | ✓ |
| between rays (ray < rayCount−1): words from a to a + ((nodeCount>>2)*4)+4 bytes, stepping 2 words; per word: low = w & 0x0f0f0f0f; w = (low << 4) \| low | identical count ((num_nodes>>2)+1 words), 2-word stride, mask 0x0f0f0f0f, (low<<4)\|low, little-endian word access; the unconditional second word of the final pair mirrors canon's unconditional flagEnd[1] access and stays inside the port's allocation (((n>>4)+1)*16 ≥ ((n>>2)+1)*4 for all n; boundary cases n=13,14,15 checked) | ✓ |
| frees of cnt then a at the end (allocator layer) | Vec drop; no observable computation differs | ✓ (seam) |
| per-ray result: canon returns through the collector side of the intersect seam; port writes best_out[ray] = scaledDiff at the end of each ray | documented seam equivalent, same convention as the verified draft | ✓ (seam) |

### The near-zero step question (judged as instructed)
Canon leaves inv[k] unset on the near-zero branch; the port
initialises the step array to +4. VV-26F argues this is
unobservable. This lane's trace confirms the argument is airtight
for every input on which canon's own behaviour is defined:

1. A near-zero axis has inverse = 0.0 and bias = −2.0, so its
   distance is (float)(int)position * 0.0 − (−2.0) = exactly 2.0
   at walk entry, and it is recomputed to exactly 2.0 after every
   advance (same formula), and set to exactly 2.0 by the handle-0
   sentinel path as well.
2. scaledDiff invariant: cnt starts at 1.0 and the scan only takes
   minima; the walk only assigns dimensions when
   !(scaledDiff < dimensions), i.e. dimensions ≤ scaledDiff. So
   scaledDiff is non-increasing and ≤ 1.0 for all non-NaN values.
3. The selection tree always selects an axis whose distance is a
   minimum of the three (verified branch by branch, including tie
   paths). The step variable of the selected axis is read only
   after the `curMask > scaledDiff` check fails to break. If the
   near-zero axis is selected, curMask = 2.0 > scaledDiff (≤ 1.0),
   so the loop breaks before any step read; if it is not selected,
   its step is not read. This also holds when another axis's
   distance is NaN: the false comparisons route selection to
   axis 2 or to a non-near-zero axis, and in the one sub-case where
   the near-zero axis 2 is selected its curMask is still 2.0 and
   the break fires first.
4. The only route to reading the unset step is scaledDiff = NaN
   (an intersect seam return of NaN), under which canon itself
   reads uninitialised memory — undefined behaviour in the
   original, which the owner's rule places outside the 100%
   target.

**Judged: the unobservability argument is airtight; the port's +4
initialisation is not a mismatch.**

### Lineage warning check (InsertPair 00991c00 regression)
Confirmed clean. This clone's history (git log --all) contains no
b053 commit. crates/fo3_physics/src/nb5_e.rs — which carries
insert_pair — entered at 97c2002 (WV-RES NB5 physics drafts) and
has not been modified since; the version on disk at 17fba73 is the
nb5_e draft (grow-check `cap < n` with doubled capacity, resize,
two shift loops with `key1 <= entries[p].key` then
`key2 < entries[q].key`, returns (index2, index1)). 17fba73's
parent is 52e8abf as claimed, and 17fba73 touches exactly one file
(wb4_p.rs, +386/−25).

## Scoped test run (this lane, fresh clone)
- Fresh clone: git clone --local from vm-drafts/vv-26 →
  vm-drafts/ra-42, HEAD verified at 17fba73 (parent 52e8abf).
- Command shape: cargo test -p fo3_physics --lib <module filter>,
  under flock -w 1800 ~/workspace/.cargo-build.lock,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=
  ~/workspace/openfallout3/ra-42-target, cargo 1.99.1 from
  /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin
  prepended to PATH. Target dir deleted after the run (verified
  absent).
- Results: wb4_p 10 passed / 0 failed (including the 7 new tests:
  sweep_ray_keys_clip_and_bias, search_endpoints_forward_and_backward,
  search_endpoints_block_loops, sweep_raycast_scan_and_walk,
  sweep_raycast_flag_remap_between_rays,
  sweep_raycast_near_zero_axis_and_sentinel,
  sweep_raycast_negative_direction); wb4_d 3/0; wb4_f 3/0;
  wb4_n 4/0; wb3_e 3/0. **Total scoped: 23 passed / 0 failed** —
  matches the claimed wb4/wb3 baseline of 23/23.
- FULLTEST was not run (owner stop order).

## Verdict

**PASS** — row 009949b0 (sweep_raycast), final form commit 17fba73.
Every judged element matches the canon computation trace: ray-key
conversion with the exe-grounded constants 65532.0 / 65536.0
(independently re-read from the original binary by this lane), the
three searchEndpoints calls (idx 0x11/0x22/0x44, forward/backward
block-of-four plus single scans, first-past-key returns), fraction
init 1.0, flags[0] = 0x88, the full per-ray walk (direction /
inverse / bias, the near-zero-axis inverse=0 / bias=−2 rule with
ε=1.1920928955078125e-07, negative-direction step −4 with the
one-endpoint-back adjustment, the closest-axis comparison tree,
flag toggling with the ≥0x70 completion test, the handle-0
sentinel distance 2.0, the duplicate-position inner loop), and the
between-ray flag remap ((w & 0x0f0f0f0f) duplicated into the high
nibble, two words at a time). The documented near-zero step
divergence is proven unobservable on all canon-defined inputs.
The previously verified scan phase was not altered in computation.
The clone's lineage is clean of the b053 InsertPair regression.

**With this PASS, file hkp3axissweep.cpp stands at 20/20 rows
verified and is merge-ready.**

No ledger edits, no flips, no code fixes, no pushes by this lane.
