# S2-RR-NISKIN STATUS — per-row RE-REVIEW of the NISKIN scope after RULE VIOLATION #2 (VM lane, read-only review)

Lane: S2-RR-NISKIN. No builds, no tests, no code changes, NO flips made in
this lane — the coordinator applies re-flips from the certified lists below.

Scope under review: the 56 rows flipped by S2-BATCH-3 (w29 @ 7d2e099,
crates fo3_gamebryo_core + fo3_nif) and REVERTED to pending under
RULE VIOLATION #2 (rule-guard 2026-12-05 01:19 JST; see the correction
entry at the top of Per-file state in STEP2-STATUS.md). The 3
modernization rows (niskinpartition 0045f2e0 / 00475640, nigeometry
0084b560) were never claimed, never flipped, and are NOT in this scope.

Build/test evidence: STANDS and is not re-litigated here — S2-BATCH-3 at
w29 @ 7d2e099: `cargo check -p fo3_gamebryo_core` exit 0,
`cargo check -p fo3_nif` exit 0, `cargo test -p fo3_gamebryo_core`
4 passed / 0 failed, `cargo test -p fo3_nif` 3 passed / 0 failed
(S2-BATCH-3-STATUS.md, Item 3); VM check PASS S2-CK-BATCH-B2 at the same
HEAD. Every row below therefore stands or falls ONLY on whether the
independent re-audit record (S2-RA-NISKIN-STATUS.md, audit of d240a12;
the FIX1 delta at 7d2e099 is 2 lines, semantics unchanged per
S2-W2-NISKIN-FIX1-STATUS.md) proves EVERY element of that row.

## Method / gate applied

The 56 flipped rows were enumerated from the lane's own ledger extracts
(step2-scratch-niskin/ledger-G069-mine.tsv: niskinpartition 32 missing +
1 divergent, modernization excluded; ledger-G067-mine.tsv: nigeometry
22 missing + 1 divergent, modernization excluded) and cross-checked
against S2-BATCH-3-STATUS.md Item 3 ("56 rows: niskinpartition 32 missing
+ 1 divergent; nigeometry 22 missing + 1 divergent").

UNPROVEN-MARKER GATE, applied strictly per the task brief: a row
re-flips ONLY if the re-audit record shows complete per-element proof
for that row. Any row whose record carries unproven / modelled /
modeled / disclosed / not-element-proven items STAYS PENDING with the
items named. Rows the re-audit only existence-mapped (named port
function located, no element comparison) or that fall outside its deep
spot-check set are spot-check-only / not individually audited and STAY
PENDING — the same disposition the coordinator applied to the remaining
PARTICLE and NIAVOBJECT rows (STEP2-STATUS.md, Per-file state). When in
doubt, the row stays pending.

What the re-audit record actually contains (S2-RA-NISKIN-STATUS.md):
- Divergent rows: "full element comparison (2/2 PASS)" — element lists
  given for both rows.
- Missing rows: "existence mapped for all 54; deep spot-checks (17)
  PASS" — element-level detail is given ONLY for the spot-checked rows
  named in that section; the remaining rows are covered by one sentence:
  "Remaining rows mapped to named port functions by the lane's module
  layout" — existence only, no element comparison.
- A closing section: "Modelled / unproven items (listed as such; do NOT
  block PASS at the element level, but are not canon-proven)" — under
  the gate, these DO block the affected rows.

## Counts

- **RE-FLIP: 13 rows** (1 divergent + 12 missing)
- **STAY PENDING: 43 rows** (1 divergent + 42 missing)
- Total reviewed: 56. Modernization rows in scope: 0.

---

## (a) RE-FLIP list — 13 rows, every element proven by the re-audit record

Build/test for all rows below: S2-BATCH-3 PASS at w29 @ 7d2e099
(citation above). Re-audit citations are to S2-RA-NISKIN-STATUS.md.

### Divergent (1)

1. **0084e3b0** — niskinpartition.cpp, Partition::LoadBinary (divergent).
   RA "Divergent rows — full element comparison": header order
   vertices/triangles/bones/strips/weights-per-vertex (5×u16), bone
   palette u16×bones, hasVertexMap gate >= 0x0a000112 else true, vertex
   map u16×vertices, flat weight count = weightsPerVertex × vertices,
   hasWeights gate, flat f32 weights, strips==0 → tri length =
   triangles×3 else strip lengths read then sum, hasTriList gate, flat
   u16 tri list, hasBonePalette read UNCONDITIONALLY, flat u8 bone
   indices × weight count — "All elements match ledger trace and
   f3_decomp body". Binary arbitration: gate immediate 0x0a000112 found
   at 0x84e4a7 / 0x84e529 / 0x84e613 inside the binary function, "exactly
   the 3 canon gates; port constants identical". No modelled/unproven
   item in the RA record touches this row (the fixed-string item is in
   the nigeometry LoadBinary, row 0084b7b0).

### Missing — niskinpartition / skin_partition.rs deep spot-checks (9)

2. **0084d090** — GetStripIndexCount. RA spot-check: "sum over
   num_strips" — the row's entire canon body (ledger trace: sum of
   m_pusStripLengths over m_usStrips, return sum). No modelled item.
3. **0084d6c0** — NormalizeWeights. RA spot-check: "sum, 1/sum, scale" —
   complete element set of the body. No modelled item.
4. **0084d780** — ContainsSortedSubset. RA spot-check: "two-pointer walk,
   exact early-outs". No modelled item.
5. **0084d850** — MergeIterator::GetNext. RA spot-check: "smaller-first,
   equal advances both". No modelled item.
6. **0084e2b0** — FindMatchingItem. RA spot-check: "flag==key gate, match
   sets flags[i]=1, returns i, else -1". No modelled item.
7. **0084e700** — WriteToStream. RA spot-check: "field order + has-flags
   from Option presence + flat counts, exact vs trace". No modelled
   item.
8. **0084dc00** — weight-map node setter. RA spot-check: "key at +4 slot,
   weight at +8 slot". No modelled item.
9. **00870bf0** — Destroy. RA spot-check: "double RemoveAll + buffer free
   + flags&1 result". No modelled item. (Distinct from the two
   modernization Destroy shells 0045f2e0 / 00475640, which are not in
   this scope.)
10. **009b0770** — SetSortingCamera. RA spot-check: "stores camera" —
    the row's entire body. No modelled item.

### Missing — nigeometry / geometry.rs deep spot-checks (3)

11. **0084a950** — NiGeometry::OnVisible. RA spot-check: "append" — the
    row's entire body. No modelled item.
12. **00854e20** — CopyMemberData. RA spot-check: "zero 7 leading words
    → base copy → return self". No modelled item.
13. **0043f8d0** — ThreeByThreeMatrix multiply. RA spot-check: "standard
    3×3 product, all 9 entries". No modelled item.

---

## (b) STAY-PENDING list — 43 rows, unproven/modelled items named

### B1. Divergent row with a modelled element (1)

14. **0084b7b0** — nigeometry.cpp, NiGeometry::LoadBinary material part
    (divergent). The RA full-element comparison passes the material /
    shader / data-dirty elements, BUT the RA "Modelled / unproven items"
    section names this row's legacy-shader element: "Legacy shader
    fixed-string read: port reads u32 length + bytes for ReadFixedString;
    the callee body is not present in the nistream decomp unit, so the
    length-prefix format is modelled on the standard NiStream convention,
    not independently proven." The rule-guard's violation #2 entry names
    this same item ("the LoadBinary fixed string format (modelled by
    NiStream convention, no independent proof)"). One unproven element
    is enough under the gate: STAYS PENDING.

### B2. Deep spot-checked rows carrying modelled/unproven items (6)

15. **00840280** — shared-data accessor. RA spot-check itself flags it:
    "(returns &'static shared data — modelled, see below)"; modelled
    list: "canon returns the raw global pointer &g_011f5b1c; port returns
    &'static SkinPartitionSharedData (contents not binary-verified)".
    Named in the guard's violation #2 entry. STAYS PENDING.
16. **0084b220** — ReplaceModelData. RA spot-check: "data-gated;
    collision reset pair before swap — modelled resets, see below";
    modelled list: "CollisionObjectState reset_simple/reset_with_state
    only record calls (canon ReplaceModelData calls collision vtable
    Unk25/Unk24 with a zeroed 9-byte state)" — the runtime collaborators
    are recording state structs, not real objects. Named in the guard's
    violation #2 entry. STAYS PENDING.
17. **0084b2b0** — UpdateWorldBound. RA spot-check gives the early-out
    and branch structure, but the modelled list names two of this row's
    elements: "UpdateWorldBound skin branch: canon does
    bound.TransformPoint(world transform); port computes
    rotation*(center*scale)+translation with radius unchanged
    (point-transform semantics modelled)" and "Bound-changed test (canon
    FUN_00a92660) modelled as full bound equality". STAYS PENDING.
18. **0084afd0** — RegisterStreamables. RA spot-check bullet (shared
    with 0084b010): "order/base-gates match; geometry-data presence
    guarded in port where canon dereferences unconditionally — modelled
    nuance, identical when data present". Additionally the modelled list
    names this row's seam: "StreamState/SaveStreamState are
    queue/recording seams for Register/Link/Save" and "PropertyState/
    controller chains are stubs". STAYS PENDING.
19. **0084b010** — IsEqualTo. Same RA bullet as 0084afd0: the
    geometry-data-presence guard is a "modelled nuance" vs canon's
    unconditional dereference — element behaviour differs when data is
    absent, and that case is not canon-proven. STAYS PENDING.
20. **0084b710** — LinkObject. RA spot-check describes the assignment
    order (base link, then two sequential pop-front GetLoadedObject
    assignments: data, skin), but the modelled list names the seam this
    row runs through: "StreamState/SaveStreamState are queue/recording
    seams for Register/Link/Save" — the port's stream collaborator for
    Link is a recording seam, not the real object, so the row's stream
    interaction is not canon-proven. Under the doubt rule this row STAYS
    PENDING.

### B3. Existence-mapped only — no per-element re-audit record (36)

For every row below, the RA record's only coverage is the sentence
"Remaining rows mapped to named port functions by the lane's module
layout (partition build/remap/triangle-list/merge/populate/reduce/LOD/
mapping families in skin_partition.rs; geometry clone/transform/
pre-display/viewer family in geometry.rs)". Existence of a port function
is not element proof; these rows were never deep spot-checked. Each
STAYS PENDING for that named reason (spot-check-only scope / not
individually audited), pending a future full per-item re-audit.

niskinpartition.cpp (22):
21. **0084d5c0** — Equals. Existence-mapped only.
22. **0084d630** — (S_00a82050 class method). Existence-mapped only.
23. **0084d7f0** — ContainsAllValues. Existence-mapped only.
24. **0084d8e0** — BuildVertexRemapTable. Existence-mapped only.
25. **0084da00** — BuildTriangleList. Existence-mapped only.
26. **0084dad0** — (S class method, 00a824d0). Existence-mapped only.
27. **0084db30** — MergeGroupWeights. Existence-mapped only.
28. **0084dc20** — PoolFreeUIntNode. Existence-mapped only.
29. **0084dcb0** — (00a826b0 shell method). Existence-mapped only.
30. **0084dd20** — (00a82710 shell method). Existence-mapped only.
31. **0084dd80** — GetMergeCount. Existence-mapped only.
32. **0084de00** — Merge (ListMerge). Existence-mapped only.
33. **0084dea0** — (00a82890 shell method). Existence-mapped only.
34. **0084dee0** — PopulateSkinData. Existence-mapped only.
35. **0084e350** — AppendMatchingIndices. Existence-mapped only.
36. **0084e9e0** — (00a833a0 class ctor). Existence-mapped only.
37. **0084e9f0** — ReduceGroupWeights. Existence-mapped only.
38. **0084f370** — (Saver 00a83ce0 method). Existence-mapped only.
39. **0084f3e0** — BuildBoneLODControllerSets. Existence-mapped only.
40. **0084f9e0** — BuildTriangleSetMapping. Existence-mapped only.
41. **0084fdb0** — (SkinPartitionOwner 00a846e0 method).
    Existence-mapped only.
42. **00851500** — InitFromData. Existence-mapped only.

nigeometry.cpp (14):
43. **006ce510** — (NiObjectNET stub method 00a7fdc0).
    Existence-mapped only.
44. **00827410** — (NiAVObject clone method 00a5ac90).
    Existence-mapped only.
45. **0083a420** — (00a80530 shell). Existence-mapped only.
46. **0084ab00** — (00a7ff60 shell). Existence-mapped only.
47. **0084ab10** — (00a7ff70 geometry transform method).
    Existence-mapped only.
48. **0084b080** — NiGeometry ctor (00a804e0). Existence-mapped only.
49. **0084b1b0** — (00a80610 renderer shell). Existence-mapped only.
50. **0084b1f0** — (00a80650 renderer shell). Existence-mapped only.
51. **0084b3c0** — UpdatePropertiesDownwardPass. Existence-mapped only;
    additionally in the family the RA modelled list covers
    ("PropertyState/controller chains are stubs").
52. **0084b4a0** — UpdateSelectiveUpdateFlags. Existence-mapped only.
53. **0084b4e0** — (00a80930 shell method). Existence-mapped only.
54. **0084b5c0** — ProcessClone. Existence-mapped only.
55. **0084b970** — (GeometryStub stream method 00a80db0).
    Existence-mapped only.
56. **0084ba30** — (ViewerGeometry 00a80e70 method).
    Existence-mapped only.

(List numbering 1–56 runs across sections (a) and (b) so every flipped
row address appears exactly once: 13 in (a), 43 in (b). Descriptive
names above are paraphrases of the ledger signatures in the lane's
ledger extracts; addresses are copied verbatim from those extracts.)

---

## Notes for the coordinator

- No totals in STEP2-STATUS.md were changed by this lane; only the
  one-line summary entry was appended at the top of Per-file state.
- The B3 rows are not alleged to be wrong — the implementation record
  (S2-W2-NISKIN-STATUS.md) maps them and the build/test PASS stands.
  They lack the per-row independent element re-audit the charter
  requires; a future full per-item re-audit lane (the PARTICLE/NIAVOBJECT
  pattern) is the route to flipping them.
- The B1/B2 rows need the named modelled elements resolved (real
  collaborators / binary proof of the fixed-string format and the
  shared-data contents / canon TransformPoint and bound-changed test /
  unguarded dereference semantics) before they can flip.
