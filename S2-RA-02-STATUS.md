# S2-RA-02-STATUS — Independent re-audit lane RA-02 (did NOT implement the code judged)

- Canon file: src/f3staging/f3blk_005c0000_o2_2.cpp
- Ledger: audit/chunks/ledger-G013.tsv
- Target rows (exactly 5): 005c6320, 005c89c0, 005c8b90, 005d25a0, 005dbc20
- Final form audited: vm-drafts/vv-01f @ ff95333 (byte-identical to PC-integrated form per coordinator SHA-256 note)
  - Port files: crates/fo3_navigation/src/b022_search.rs, b022_search_b.rs, b022_search_c.rs, b022_search_d.rs
- Method: element-v1 records built independently from ledger canon traces + canon source bodies, compared element by element against the final port form. Prior records (VV-01, VV-01F2, VV-01G) read but verdicts formed independently.
- No code edited, no commits. Read-only audit + scoped test run only.

## Progress
- [x] RULES.md + VERIFICATION.md read
- [x] Ledger traces for all 5 rows extracted
- [x] Canon bodies read in full (005c8b90 L10-76, 005c89c0 L78-167, 005c6320 L180-633, 005dbc20 L818-950, 005d25a0 L952-1156)
- [x] Port final form read in full (b022_search.rs / _b.rs / _c.rs / _d.rs)
- [x] Scoped test run (cargo test -p fo3_navigation, flock, JOBS=2, private target) — see below
- [x] Final verdicts — see below

## Element records (canon <-> port) — working notes

### 005c8b90 — record field setter (b022_search.rs set_record_fields)
Canon: (1) record.m_04 = value; (2) smart-pointer assign: IF(old != new){ IF(old) DecRef(old); ptr = new; IF(new) IncRef(new); }.
Port: m04 written first; IF(record.m08 != object){ dec_ref(old) if Some; m08 = object; inc_ref(new) if Some; } — order and conditions 1:1. DecRef/IncRef bodies are named seams (callee-side smart-pointer behaviour). Test set_record_refcount_order checks order + same-pointer no-op.

### 005c89c0 — handle-pair cleanup (b022_search.rs cleanup_handle_pair)
Canon: IF(first.ptr && first.ptr->manager) Remove(first); IF(second.ptr && second.ptr->manager) Remove(second); Reset(first); Reset(second). Reset: IF(ptr){ old=ptr; IF(InterlockedDecrement(&old->references)==0) Destroy(); ptr=0; }.
Port: same two guarded removes in same order; reset_handle: references -= 1; IF(==0) destroy seam; then handle=None. Decrement, zero-test, destroy, nulling — order 1:1.

### 005dbc20 — A* hash insert (b022_search.rs astar_insert)
Canon: bucket = key % 2039 (fixed); head match: IF(cost > weight){ rNode=head; queue-remove(rNode); rNode->cost=weight; RET UPDATED } ELSE RET UNCHANGED (rNode untouched); else walk next-chain identically; not found: carve fresh node (parent/costCur/prevLink/fCost/listNode/key/next all zeroed by the fresh constructor), key=key, cost=weight, next=*slot, *slot=node, RET CREATED.
Port: ASTAR_BUCKET_COUNT = 2039 fixed, table built with 2039 buckets; UPDATED path sets out_node BEFORE queue_remove, then writes cost (canon order); UNCHANGED returns without touching out_node; walk order identical; create path writes AStarNode::fresh() in port code itself (all modeled fields zero) before key/cost/next writes, prepends at bucket head. 1:1.

### 005d25a0 — POV smoother search (b022_search_b.rs pov_search; helpers in b022_search.rs)
Canon: probe fail -> false; underwater -> hit.z = target.z, true; delta = target - origin; normalize: IF(length > 1e-06f) scale by 1/length ELSE (0,0,0); spread: IF(radius*radius > sqrLength(delta)) spread = Length(delta) * (double)0.9f ELSE radius * (double)0.9f (double multiply, truncate to float on assignment); advance = direction * spread; lateral = Cross(upAxis, direction); offsets grouped ((lateral*spread)*0.5f) +/- (advance*0.5f) for arc case, ((lateral*radius)*0.9f) non-arc, Negate(lateral) for right side; 4 probes in order left-start, left-end, right-start, right-end sharing one probeDistance; IF(!endArc): save hit.z, height-adjust call with (FLT_MAX, FLT_MAX, &saved), hit.z = saved; RET true.
Port: norm3 implements the 1e-06 threshold and (0,0,0) else-branch exactly; spread computed as (x as f64 * 0.9f32 as f64) as f32 in both branches (double promotion + truncation); offset grouping ((lateral*spread)*0.5), ((lateral*radius)*0.9), negation via *-1.0 before the same grouping; probe order and shared probe_distance match; adjust seam called with (f32::MAX, f32::MAX) and saved/restored hit z. 1:1.
Note: the up-axis vector is an extern constant whose value is not defined in this canon file; the port uses [0,0,1]. Not verifiable from this canon file alone (same caveat recorded by VV-01); not a demonstrated difference.

### 005c6320 — neighbor expansion (b022_search_c.rs types/constants + b022_search_d.rs expand_neighbors)
Canon elements checked one by one against port:
- Layer loop from parent bucket to count; node loop in bucket order. Port: enumerate().skip(start_layer), bucket order. Match.
- Self skip / parent skip by pointer identity, any layer. Port: identity-token equality, any layer. Match.
- Slope skip: vertical(z*z) > horizontal(SqrLengthXY) * F * F, F = extern double global at 0x00dc8080; units.json ties that address to the MSVC double encoding 0x3FF3333340000000 = 1.2000000476837158 (double promotion of float 1.2). Port: (vertical as f64) > (horizontal as f64) * GRADIENT_SLOPE * GRADIENT_SLOPE with GRADIENT_SLOPE = 1.2000000476837158. Match (value independently decoded during this audit).
- Tangents call, n == 0 skip. Port: tangents seam, empty skip. Match (callee is another row; seam).
- Wedge (parent only): plus = link.forward; direction==0 -> Left(angleVec(4.712389f)) else Right; wedge Contains(tangent.from) skip. Port: vec2_from_angle(4.712389) ((f64 cos/sin) cast to f32, matching canon (float)cos/sin), vec2_left/vec2_right formulas match canon Left/Right component order; wedge_contains reproduces canon Contains first/last selection by direction, span via the double-accumulated dot in x and cross in y, relative-angle components in canon order; final span test is the callee seam. Match.
- cross1/cross2 initialised from the extern zero point; delta = ((b.pos + to.ToPoint(b.radius)) - a.pos) - from.ToPoint(a.radius). Port: [0,0,0] init, identical delta grouping. Match.
- Edge-cross block (parent kind != 3 && node kind == 0): toNode.z = 0, edgeA.z = 0, edgeB.z = 0, cross1 = edgeA x delta, cross2 = edgeB x delta, IF(cross1.z > 1.0f && cross2.z > 1.0f) skip. Port identical, threshold 1.0f32. Match.
- Second cross test (same guard): endpoint==0 -> IF(cross2.z < thresholdB) skip ELSE IF(cross1.z < thresholdB) skip, thresholdB = extern double global at 0x00e00da8. VV-01G evidence re-checked independently in this audit: units.json ties 0x00e00da8 both to the threshold global name and to the MSVC double encoding 0xBFB99999A0000000; decoding that pattern gives -0.10000000149011612 (also the double promotion of float -0.1). Port: CROSS_THRESHOLD_B: f64 = -0.10000000149011612 compared as (cross.z as f64) < CROSS_THRESHOLD_B, same branch structure/order; bit-pattern test asserts to_bits() == 0xBFB99999A0000000. Match.
- parentEntry: no parent -> cache lookup, fail -> return false for the whole function; root/tag copied, flags = -1, position = cache position. Parent -> own link location. Port identical (cache seam returns root/tag/position).
- arcFactor = 1.0f initial; parent-only: arc traverse (fail -> debug draw failure slot, skip), IF(|entry.z - a.z| >= 180.0f) skip, arcFactor call, IF(== FLT_MAX) (debug draw factor-max slot, skip). Port identical; HEIGHT_LIMIT = 180.0; f32::MAX comparison.
- Exit projection (fail -> debug draw failure slot, skip); IF(|exit.z - b.z| >= 180.0f) skip; segmentFactor call; IF(== FLT_MAX) (debug draw factor-max slot, skip); debug draws on success (arc draw only when parent, then segment draw, success slot). Port identical positions/order, DRAW_FAILURE / DRAW_FACTOR_MAX / DRAW_SUCCESS are distinct slots in canon order.
- Cost: cost = query cost; IF(parent) cost += arcLengthFactor(parent radius) * (node.extraCost + arcFactor + segmentFactor); cost += Length(exit.position - entry.position). Port identical grouping/order.
- Insert switch: case 0 -> register(result, node, endpoint, layer) then FALLS THROUGH to case 1: locationA = entry, locationB = exitLocation, from/to = tangent from/to, SetCost(cost), output Add. Case 1 alone: same minus register. Other actions: nothing. Port: action 0 -> register_result then pushes result with location_a/location_b/from/to/cost set; action 1 -> push only; other -> nothing. Fallthrough reproduced. Match.
- Return true at end. Port: true. Match.
Seam-contract observations (callee rows, not this function's own computation): the tangents seam receives the two nodes (circles derivable from position+radius); the cache seam encapsulates the cache call. These do not change any element computed inside this function.

## Scoped test (run by this lane, 2026-12-07)
- Command: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=<clone>/target_priv_ra02 (private, deleted after the run), cargo test -p fo3_navigation, in vm-drafts/vv-01f @ ff95333.
- Result: **15 passed / 0 failed** (unit tests), doc-tests 0/0. Relevant green tests: astar_create_update_unchanged, cleanup_pair_order, set_record_refcount_order, pov_search_underwater_shortcut, pov_arc_radius_swap, cross_threshold_b_bit_pattern, expand_skips_self_and_steep_and_registers.
- Clone working tree clean before and after (git status 0 entries); HEAD ff9533324cbae3fe81d58029d6bca78ce9b53f81. No code edited, no commits made by this lane.
- Decompiler-identifier scan (FUN_ / DAT_ / Cls_) over the four port files: 0 hits.

## Verdicts (independent, element-level)

| VA | Function (descriptive) | Verdict |
|---|---|---|
| 005c6320 | neighbor expansion | **PASS** — full element 1:1 match, including identity skips, slope constant 1.2000000476837158 in double, wedge arithmetic, both cross tests (threshold 1.0f and CROSS_THRESHOLD_B = -0.10000000149011612, bits 0xBFB99999A0000000), parent-entry/cache behaviour, height limit 180.0, debug-draw positions, cost grouping, and switch case 0 -> 1 fallthrough |
| 005c89c0 | handle-pair cleanup | **PASS** — guarded removes in order, then resets with decrement, zero-test destroy, nulling, in canon order |
| 005c8b90 | record field setter | **PASS** — value field first, then smart-pointer assignment with inequality guard, old-decrement before store, new-increment after store |
| 005d25a0 | POV smoother search | **PASS** — normalization threshold 1e-06 with (0,0,0) else-branch, spread double promotion in both branches, canon multiplication grouping on all offsets, probe order, FLT_MAX height adjust. Caveat (not a difference): up-axis value is an extern constant undefined in this canon file; port uses [0,0,1] |
| 005dbc20 | A* hash insert | **PASS** — fixed bucket constant 2039, UPDATED order (out-node set -> queue remove -> cost write), UNCHANGED leaves out-node untouched, fresh-node full zeroing in port code, head prepend |

## Conclusion
All 5 reverted rows PASS the independent element-level re-audit in their final form (vv-01f @ ff95333), and the scoped test is green (15/0) as measured by this lane. The UNPROVEN-MARKER GATE conditions for these 5 rows are now satisfied from this lane's side: (a) element-level re-audit record exists (this file), (b) scoped test measured all-green, (c) judge (RA-02) is independent of the implementers (VV-01F2 / VV-01G). Re-flipping these 5 rows is supported by this audit. This lane did not touch any ledger, STEP2-STATUS.md, or the PC integrate tree.
