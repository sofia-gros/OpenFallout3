# S2-RA-NEXTWAVE-B004 — STATUS (independent re-audit, FINAL)

Lane: RA for NEXTWAVE-B004 (VM only, read-only draft tree; no PC work).
Date: 2026-12-06 12:03–12:20 JST. Draft tree: branch nextwave-b004-draft @ 3154ea6
(commits e6b9507 + 3154ea6 over base da77641), working tree clean before and after this audit.
Method: rows.json traces re-verified against audit/chunks ledger field 5 (exact match, all 80
rows; 3 apparent diffs were line-offset artefacts, confirmed equal at the correct lines), then
every implemented row compared element-by-element against its ledger trace (condition
evaluation + order, iteration count/order, assignment/computation/call order, side effects,
constants). Landed code audited in full.

## Headline verdicts
- Implemented rows audited: 64 → **PASS (flip-eligible) 56**, **FAIL 7**, **faithful-to-trace
  but flip-blocked 1** (G098:9, ledger attribution).
- Named holds audited: 16 → all 16 honestly reasoned, **0 flip-eligible**.
- Test adjudication: **TEST-DEFECT** (see §3). Implementation is trace-faithful.
- Scoped tests re-run by this lane under flock (private CARGO_TARGET_DIR
  step2-scratch-nextwave-b004/ra-target, CARGO_BUILD_JOBS=2):
  fo3_gamebryo_core lib 1013/0, fo3_physics lib 57/1, fo3_physics integration 1+2 passed,
  doc-tests 0. **Totals 1073 passed / 1 failed** — exactly FIN's numbers; the single failure
  is the adjudicated test (left: 5, right: 10). Log: step2-scratch-nextwave-b004/ra-cargo-test.log.

## 1. Per-row verdicts — PASS / flip-eligible (56)
Each row below matched its ledger trace on every element (branches, order, constants,
call sequence, side effects); model/seam abstractions are the bundle's established kind
(opaque vtable ids, seam callees) and carry no computation difference.
- ledger-G063:50 (niunionbv clone ctor) · ledger-G063:141 (nitrigon normal)
- ledger-G065:19 (extra-data binary search; empty-key pre-lock return, lock release on hit
  before return and after loop on miss, (high+low)>>1, diff sign order — all exact)
- ledger-G067:5 (bound update; (orientation*centre)*scale association matches trace)
  · ledger-G067:11 (global string table init, 0x2100, null→global=0)
  · ledger-G067:14 (ambient-light clone-create) · ledger-G067:17 (fixed-string assign:
  AddString BEFORE old-handle decrement, empty-handle guard — exact)
  · ledger-G067:21 (binary extra-data create, +0x10 then +0xc store order)
  · ledger-G067:45 (extra-data create, 12 bytes) · ledger-G067:188 (billboard create:
  base ctor arg 0, angle 0.0, mode 9) · ledger-G067:385 (geometry ProcessClone; skin
  map-hit/Clone+ProcessClone branches and shader D3D/share branches in trace order)
- ledger-G068:60 (LOD Write, position += written) · ledger-G068:73 (InitTrigTables;
  512 iterations, sin-then-cos store, angle=(float)(angle+fStep). Constants: g_fTwoPi is the
  named 2π global; g_fAngleStep=1/512 is corroborated independently of the draft by canon
  f3_decomp nipsyssphereemitter.cpp, which indexes these tables by angle*(512/g_fTwoPi)
  & 0x1ff — fixing the step at two_pi/512) · ledger-G068:86 (WriteCoords x then y)
  · ledger-G068:87 (controller chain walk) · ledger-G068:191 (property-state assign,
  7 slots, DecRef-before-store / IncRef-after on changed slots only)
  · ledger-G068:363 (screen-elements ctor) · ledger-G068:409 (shader constant map entry
  ctor; all 15 field assignments in trace order. Note: the two vtable stamps — NiRefObject
  then NiShaderConstantMapEntry — are not represented in this row's model struct; final-state
  fields all match. Coordinator may treat the vtable omission as model-standard, as vtable
  identities are opaque ids throughout this bundle)
  · ledger-G069:198 · ledger-G069:214 (strip data; u16 truncation of strips*2+triangles
  exact, incl. wrapping) · ledger-G069:234 · ledger-G069:269 (skin merge pass — pair scan,
  score=thisCount−size+otherCount, equal-count score forced −1, merge/restart, swap-delete,
  subset sweep without index advance, grouping + descending class sort: all exact)
  · ledger-G069:270 (skin LoadBinary) · ledger-G069:293 (InitFromData; +0x40=a2 / +0x44=a1
  swapped order preserved) · ledger-G069:370 · ledger-G069:378
  · ledger-G070:19 (vert-weights gate 0x05000010, pre-load only on old path)
  · ledger-G071:27 (strip GenerateNormals; winding swap, degenerate skip, pointer advance
  per strip, trailing call arg 2) · ledger-G071:28 (RecalculateNormals; shared-normal lists
  iterated backward via pre-decrement, count==vertices gate)
  · ledger-G071:29 (pixel AllocateBuffers; stride (s+3)&~3, offsets +4/+8 per count)
  · ledger-G071:32 · ledger-G071:33 (plane ctors) · ledger-G071:35 (UpdateWorldData:
  collision virtual INSTEAD OF UpdateWorldLoc)
  · ledger-G072:243 (FindModifier) · ledger-G072:362 (SetUpdateSkipCounter; (short) cast,
  dealloc, max(skip,1) bounds, per-bound SetCenterAndRadius(zero, 0.0))
  · ledger-G072:548 (BSMultiBoundNode LoadBinary: base load then ResetStreamState, nothing else)
  · ledger-G073:2 (radial-field clone-create, 0x34, +0x30=0.0f)
  · ledger-G073:87 (vortex update; dispatch order influence→count→zero-direction→field
  object→attenuation, attenuated per-particle gates delta_t≠0, dist≠0, limit — exact;
  field-to-system transform/direction unitize are seam inputs in the model)
  · ledger-G074:5 (ReverseBytesInBlocks; count==0 early return, do-while swap order)
  · ledger-G074:18 (mem-object ctor) · ledger-G074:30 (NiFile GetFile factory dispatch)
- ledger-G080:5 (skeleton mapper roots; first-qualifying-pair early exit, bone_b out-of-range
  immediate error+1, no-root error+1, lock=(idx>root) for A then B, message order — exact)
  · ledger-G085:3 (ragdoll shape-data switch 0/8→+0x20, 1/2/6/7→+0x50, default error+null)
  · ledger-G085:5 (constraint validate; lenSq association z*z+(x*x+y*y), 1e-6 gate — exact)
  · ledger-G086:2 (segment closest points — see §3; every branch/code assignment exact)
  · ledger-G093:2 (quaternion axis-angle; 4 writes of axis[i]*s then [3]=cos — exact)
  · ledger-G111:31 (class-enum write; doubled strlen calls per string preserved)
  · ledger-G137:2 (AABB validate; exponent mask 0x7f800000, min>max, axes 0..3 — exact)
  · ledger-G139:2 (motion-state ctor record; base ctor counted twice per trace, b+0x30,
  self-pointer +0xa0) · ledger-G147:3 (align-scene accumulate; idx=min(iIndex, n−1))
  · ledger-G167:11 (bv-tree getPenetrations) · ledger-G167:12 (bv-tree process;
  epsilon=tolerance*0.5, (hits−partners)*128 memory gate, fast vs sort+update branch)
  · ledger-G172:7 (capsule-capsule agent; 3 results, 0xffff create/release lifecycle — exact)
  · ledger-G174:20 (gskf timed step; cached-time gate, normal.w subtract dot+timInfo.w,
  double threshold check, cached=end time set before inner call)
  · ledger-G174:22 (pred-gskf spawn entry; zeroed local, init, AddEntry order)
  · ledger-G177:2 (sphere-agent release-and-delete)

## 2. Per-row verdicts — FAIL (7 rows, not flip-eligible), divergent element named
1. **ledger-G067:4 (nibound debug string) + ledger-G067:9 (nifrustum debug string)** —
   shared helper `format_g` does NOT implement C `%g`. Its fixed-notation branch formats
   with `{:.5}` (5 decimal places) instead of 6 significant digits: e.g. value 12.345678 →
   canon `%g` "12.3457", code "12.34568"; value 1234.5678 → canon "1234.57", code
   "1234.5678". The format strings, field order, and allocation sizes (+0x41 / +0x50) are
   exact, and the landed tests pass only because their literals use values where the two
   rules coincide. Divergent element: the `%g` conversion itself (common.rs format_g).
2. **ledger-G067:94 (dither/culling clone)** — flag (a), see §4.
3. **ledger-G068:315 (beam basis)** — flag (c), see §4 (constants unprovable).
4. **ledger-G068:318 (scm extra-data ctor)** — TWO divergent elements: (i) the trace's
   `m_arrB = FUN_00aa1070(aiCountB * 8)` STORE is missing — the code computes
   `let _arr_b = …` and discards it, so only the allocation side effect is recorded, never
   the field store; (ii) `m_arrA` is stored at byte offset 0x10, the slot the code itself
   comments as a "placeholder" overlapping the fixed-string name area (name assign is
   recorded only as a push into `assigned_names`), so the arrA/name field layout is not
   the trace's distinct fields. Alloc sizes (count*8), zero stores (+0x18/+0x20), counts
   and conditional order are otherwise exact.
5. **ledger-G071:34 (UpdateWorldLoc, divergent row)** — divergent element: the translation
   term's computation order. Trace: `translation + ComputePositionAtTime(scale,
   rotation * other.translation)` — rotation applied to other.translation FIRST, the
   helper then applies scale. Code (Transform::compose):
   `rotation * (other.translation * scale)` — scale applied first. Mathematically equal,
   but the float rounding association differs from the trace; not element-proven.
   (Branch structure — parent / identity-flag (flags>>9)&1 / no-parent — is exact.)
6. **ledger-G111:69 (class-update traverse mark)** — divergent element: the byte write
   target. Trace: `member[definition->fieldOffset] = 0x19` — write at member + fieldOffset.
   Code reads `definition_field_offset()` and then ignores it: both arms of
   `if offset == 0 { *slot = 0x19 } else { *slot = 0x19 }` write at the member slot base.
   The offset element is present in the trace and absent in effect in the code. (Flags
   lookup-called-twice, flags|4 store, name-compare==0 gate are exact.)

## 3. Test adjudication — segment_closest_points_parallel_offset: **TEST-DEFECT**
Verified by this lane directly from audit/chunks/ledger-G086.tsv line 2 (VA 0096f780),
not from FIN's account. Test input: A=(0,0,0), dA=(1,0,0), B=(0,3,0), dB=(1,0,0).
Hand trace through the ledger body:
- kDelta=(0,3,0); fDotDir=1; fDotADelta=0; fDotBDelta=0; fLenSqA=fLenSqB=1;
  denom=|1·1−1·1|=0; s=0·1−0·1=0.
- First branch: IF(denom*s >= denom*denom) → 0>=0 TRUE → code=1, s=1.0f. (The parallel
  case is captured by this degenerate pre-test, exactly as FIN said.)
- t = fDotDir*s − fDotBDelta = 1. IF(t >= fLenSqB) → 1>=1 TRUE → code=4 (ASSIGNMENT,
  overwriting 1), t=1.0f. (No GOTO done on this path.)
- Second s-solve: s = fDotDir*t + fDotADelta = 1. ELIF(s >= fLenSqA) → code |= 1 → **5**,
  s=1.0f.
- Outputs: first point = A+dA·1 = (1,0,0); closestB = B+dB·1 = (1,3,0);
  first−second = (0,−3,0); squared distance = 9.0. Return code **5**.
The landed implementation reproduces every step (including the code=4/8 overwrite and
the OR-ing only on the clamped path, modelled by its `clamped_path` flag mirroring the
trace's GOTO done). The test's expected 10 (=2|8) and its comment "closest s=0,t=0"
describe the geometric answer the trace's degenerate branch never computes.
**Corrected expectation: `assert_eq!(code, 5);`** and the comment should read
"s=1, t=1 via the denom=0 pre-test (code=1, overwritten by t-branch code=4, then
code|=1 → 5); squared_distance 9.0". The squared_distance assertion (9.0) is correct
as-is. This lane did NOT edit either side (adjudication only, per brief).

## 4. The 3 carried RA flags — adjudications
(a) **G067:94 dither-clone unconditional store — DIVERGENT (implementation side).**
Trace (ledger-G067:94): allocation; IF(copy){ctor; vtable stamp; copy->unk18=0} ELSE
copy=0; then `FUN_00a5d7a0(copy, process)` UNCONDITIONALLY; then
`copy->unk18 = unk18` UNCONDITIONALLY (a null copy faults in canon at this store).
Code (clone_rows.rs clone_culling_property): the process call does run with the copy
either way ✓, but the field-18 store is guarded by `if let Some(obj)` — the canon
unconditional store / null-fault behaviour is not reproduced — AND the outcome record
is factually wrong on the null path: `process_clone_called_with_null: false` is
hardcoded, even when allocation failed and the process call WAS made with null.
Row NOT flip-eligible. Fix direction (for a later lane, not done here): record
called-with-null truthfully and model the unconditional store as an attempted-store /
fault marker on the null path.
(b) **G098:9 hklargeblockallocator — implementation FAITHFUL TO THE TRACE; the LEDGER
FILE ATTRIBUTION is the divergent element; row NOT flip-eligible under this identity.**
The implementation reproduces the traced body element-for-element: index=(unsigned)
pointer truncation, index < limit at +0xb0, slot table at +0xac, slot != −1, system
table at +0xa0, non-null system → deliver (system, emitter) and return, otherwise fall
through to the error report. But the traced body is unambiguously a particle-emitter
registration: SIG `FUN_00dd8750_cls(apBlock, auiSize)` over Emitter/System types, and
its fall-through message is "DEFAULT: Trying to add an emitter (%s) to a master
particle system (idx: %d) that hasn't been loaded." Nothing in the body is a
large-block-allocator free. Flipping ledger-G098:9 would certify this body AS
hklargeblockallocator.cpp's missing function, which the trace itself contradicts.
Recommendation: coordinator re-keys/re-attributes this trace to its particle-system
owner before any flip; the code can then flip under the corrected identity without
changes. (Minor model note: the error-event record keeps only `index`; the trace's
error call also carries emitter->name — payload simplification in the seam record.)
(c) **G068:315 AcosClamped constants — GENUINELY UNPROVABLE on VM evidence; row stays
held (not flip-eligible).** The trace gives only data addresses:
`v > DAT_0101a6b0 ? (v < 1.0f ? acos(v) : 0.0f) : DAT_0109bb88`. The draft reads them
as −1 and π "from the helper's structure". This lane searched for extracted values:
no .rdata/data extraction for 0x0101a6b0 or 0x0109bb88 exists in audit/ (rdata tables,
values files) or anywhere else in the workspace; the binary itself is on the PC
(banned this lane). Cross-evidence is suggestive but not proof: ledger-G068:260's
annotator glosses the DIFFERENT address DAT_0109c9c4 as π in the same clamp role, and
DAT_0101a6b0 is used arithmetically in ledger-G353:57 — neither fixes either value.
The beam-basis body itself (all three branches, axis/cross/unitize order, corners
centre ± up/right·(width·0.5), axes order, shared direction unitize, false only when
both normal and target are absent) matches the trace element-for-element; the ONLY
unproven elements are these two constants, and the landed test `acos_clamped_bounds`
asserts the same inferred literals, so it is not independent evidence. Unblock path:
extract the two f32 values at 0x0101a6b0 / 0x0109bb88 from the binary (PC-side or a
data-extraction lane); if they read −1.0f / π, the row flips with no code change.

## 5. Holds (16) — all honestly reasoned, none flip-eligible
Verified against each trace in the ledger (not the draft's prose alone):
- G063:147 — body ends in unmodelled GetSquaredDistanceToTriangle + unrecorded
  DAT_01012070 constant. · G067:316 — trace records only the inner byte swap; loop
  bounds/strides absent. · G068:186 — ~90 registration callees, most address-only
  (trace confirmed: FUN_00a64900(&DAT_…, FUN_…) pairs). · G068:415 — computation
  lives in unmodelled loader/setter/map callees. · G069:113 — two unmodelled
  filename callees are the main side effects + unrecorded renderer global.
  · G069:326 — block decode is the unmodelled FUN_00a8bdf0 helper. · G071:18 —
  reciprocal-sqrt table DAT_011f4aa8 contents are binary data absent from the trace.
  · G072:255 — trace ends mid-loop (last element `particle.velocity += change`,
  no loop tail / remaining branches). · G079:4 — the ledger row itself is an
  UNBOUND-BODY record (no binary instance bound in canon-index; confirmed in the
  ledger text). · G096:2 — every branch's computation is an unmodelled callee.
  · G105:5 — pre-registered queue hold (queue.tsv held=1; body is a constant
  return 1); hold stands until the coordinator lifts it — correctly not drafted.
  · G110:7 — Round501 rounding function unmodelled + a factor constant's value
  unrecorded. · G142:10 — QL eigensolver's pivot-search helper body absent from
  the trace. · G166:2 — solver helpers recorded as prose paraphrase, confirmed in
  the trace tail ("hkSimplexSolverSolve2d (cross-axis solve, sequential fallback…)").
  · G174:10 / G174:24 — bodies dominated by unmodelled agent callees
  (ComputeClosestPoint / ProcessGskCollision etc.) with trace completeness not
  establishable at element level; holding is the honest disposition either way.
No hold was implemented by FIN (diff scope = new modules + 2 lib.rs lines only), and
none is flip-eligible from this audit.

## 6. Flip-eligible list (56) — exact ledger:line identities
ledger-G063:50, ledger-G063:141, ledger-G065:19, ledger-G067:5, ledger-G067:11,
ledger-G067:14, ledger-G067:17, ledger-G067:21, ledger-G067:45, ledger-G067:188,
ledger-G067:385, ledger-G068:60, ledger-G068:73, ledger-G068:86, ledger-G068:87,
ledger-G068:191, ledger-G068:363, ledger-G068:409, ledger-G069:198, ledger-G069:214,
ledger-G069:234, ledger-G069:269, ledger-G069:270, ledger-G069:293, ledger-G069:370,
ledger-G069:378, ledger-G070:19, ledger-G071:27, ledger-G071:28, ledger-G071:29,
ledger-G071:32, ledger-G071:33, ledger-G071:35, ledger-G072:243, ledger-G072:362,
ledger-G072:548, ledger-G073:2, ledger-G073:87, ledger-G074:5, ledger-G074:18,
ledger-G074:30, ledger-G080:5, ledger-G085:3, ledger-G085:5, ledger-G086:2,
ledger-G093:2, ledger-G111:31, ledger-G137:2, ledger-G139:2, ledger-G147:3,
ledger-G167:11, ledger-G167:12, ledger-G172:7, ledger-G174:20, ledger-G174:22,
ledger-G177:2.
NOT flip-eligible: FAIL rows ledger-G067:4, ledger-G067:9, ledger-G067:94,
ledger-G068:315, ledger-G068:318, ledger-G071:34, ledger-G111:69; attribution-blocked
ledger-G098:9; all 16 holds (§5).
Gate note: the flip of ledger-G086:2's row is supported by the element audit; the
bundle's test suite still contains the TEST-DEFECT expectation (§3) — the flip
coordinator should land the corrected test literal (code 5) with the flip, or the
scoped suite stays red for a non-implementation reason.

## 7. Compliance
Read-only audit: draft tree unmodified (git status clean at 3154ea6 after the test
run; test artefacts confined to the private target dir in scratch). No PC work.
No code or test edited — adjudication only, per brief.
