# RA-DATALAYOUT-S6A-4 — STATUS (independent confirmation audit of FIX3, READ-ONLY, VM-only)

Lane: RA-DATALAYOUT-S6A-4. Target: FIX3 commit `5e05cd5` on branch
`datalayout-s6a-draft` (on top of FIX2 `69298e7`).
Started 2026-12-06 11:58 JST. Owner pre-authorization: git/build/test
on project worktrees pre-approved (incl. 2026-12-06 11:48 go-ahead);
execution-risk notices on project output will be cited, recorded,
and work continued.
Audited branch never modified; verification in my own clone.
Scratch: ~/workspace/openfallout3/ra-s6a4-scratch/

## Progress
- [x] Read RULES.md, RA-3 STATUS, FIX3 STATUS.
- [ ] Clone + verify HEAD 5e05cd5, canon, exe MD5.
- [x] Item 1: PASS — mechanism + all 18 direct structs + knock-ons
      verified value-by-value against canon (details below).
- [x] Item 2: Adjudication A — FIX3 correct, S_cfe020_Entry = 128.
- [x] Item 3: Adjudication B — all pieces verified from canon (below).
- [x] Item 4: protected bodies byte-identical to FIX2 ✓.
- [x] Item 5: PASS — my census: declared 21,144 = landed 21,144,
      1,761/1,761 blocks, every block matched by exact field-name
      multiset; element total 23,273.
- [x] Item 6: PASS (detail below).

## Item 6 detail — tests, mutation, warnings, reproducibility

- `cargo test -p fo3_physics` (flock, CARGO_BUILD_JOBS=2, private
  CARGO_TARGET_DIR, toolchain 1.99.1): **50 passed, 0 failed**
  (47 lib + 1 + 2; doc-tests 0) — FIX3's claim reproduced exactly,
  incl. the new `anon_union_literals`.
- Reproducibility: extractor re-run byte-identical (md5
  `c6b8ac5ac55d3fbf8f4088c91a2dba06`), generator re-run
  byte-identical (md5 `7bb3d1c5955fed5d801ac28486c2f443`) — both
  equal FIX3's claimed md5s; git status clean after each.
- Decompiler identifiers (FUN_/DAT_) in the generated module: 0.
- MY OWN MUTATION: hkAabbUint32 size 32 → 31 in the generated data
  (a fifth-class value). Compiled the (self-contained) generated
  module standalone with `rustc --test` and ran
  `anon_union_literals`: **FAILED** — panic at
  havok_filescope_data.rs:31207, `left: 31, right: 32`. File then
  restored by re-running the generator (md5 back to
  `7bb3d1c5…`, git clean) and the module's full standalone suite
  re-run: **7 passed, 0 failed**.
  (Standalone rustc was used for the mutation cycle because the
  shared home-FS quota repeatedly exhausted mid-cargo-build —
  os error 122 from other lanes' parallel target dirs, plus one
  lld bus error; the full cargo suite above had already been
  reproduced green before that. The mutation compile is of the
  exact committed file, so the evidence is equivalent.)
- Warnings on touched files: **0** — standalone rustc compile of
  havok_filescope_data.rs emitted 0 warnings in both the mutated
  and restored compiles; lib.rs is not touched by FIX3 (commit
  touches only extract_filescope.py, extract_out.txt, gen_port.py,
  havok_filescope_data.rs). The fo3_physics warnings in the cargo
  run are in untouched files (the only located warning in my log
  was fo3_esm, a different crate).

## Flip eligibility — FINAL

RA-3: 39 eligible + 14 not eligible. Post-FIX3: **53 of 53 rows
flip-eligible.** The 14 RA-3-blocked rows (G168:19, G174:21,
G174:25, G178:13, G180:9, G182:8, G183:21, G184:9, G186:23,
G191:7, G192:18, G196:11, G197:12, G198:7) are fully landed and
canon-verified above. Two rows that RA-3 counted as eligible
carry corrected values and their flips should cite the corrected
figures: **G194:12 — WorldOperationEntry 12416** (not 12368) and
**G187:5 — ContactOps 32** (not 0). G186:23's pre-existing
genuine hold S_00d43030_Symmetric (size −1, template-parameter
base, undecidable in-file) remains; per RA-3's own ruling it does
not block the row's landed elements.

## Bottom line

FIX3 is CONFIRMED at element level on every item: the fifth-class
mechanism and all 18 structs + knock-ons match canon; both
adjudications go to FIX3 (S_cfe020_Entry = 128, RA-3's 124
superseded; fixpoint corrections hkpGskfAgent/hkpPredGskfAgent =
96 and WorldOperationEntry = 12416 canon-verified, ContactOps =
32, G179:22 byte-identical to FIX2, semantic diff exactly
54/0/0 with globals/enums byte-identical); protected bodies
untouched; my independent census reconciles 21,144 = 21,144 over
1,761/1,761 blocks (element total 23,273); tests 50/0 with my own
mutation failing as required; reproducibility byte-identical.
**DL-S6a: 53/53 rows flip-eligible.**
- [ ] Flip-eligible row count for DL-S6a (53 rows).

## Item 5 — MY CENSUS COVERAGE DEFINITION (stated BEFORE counting)

A "declaration" is one data-member declarator in a selected canon
block body, counted by my own fresh parser (brace-matched block
finder + top-level statement splitter; neither the FIX3 extractor
nor RA-3's census code is reused). "Selected" = the (file, name,
occurrence) blocks emitted in extract_out.txt (the selection itself
was audited in RA-1/2/3; this census independently recounts the
DECLARATIONS inside those blocks from canon text). The count
includes EVERY declarator form: plain named fields and
comma-separated declarator lists (each declarator once); arrays of
any dimension count and any length form (decimal, hex, identifier,
scoped identifier, constant-expression) — one declaration
regardless of dimensions; function-pointer members
`TYPE (*name)(args)` incl. calling conventions; `::`-scoped,
template-instantiated and elaborated types (`class T* name;`);
qualifier-prefixed fields (`mutable`, `const`,
`__declspec(align(N))`-marked); bitfields incl. zero-width;
declarators following a nested type definition (`union {…} name;`,
`struct Info {…} m_info;` — the nested type's own members belong
to the nested block, not the outer); **members of anonymous
unions/structs nested WITHOUT a declarator (`union { TYPE a;
TYPE b; };`) — those inner members ARE members of the outer block
under MSVC and count there (recursively, including anonymous
structs inside anonymous unions)**; a slot is counted for an
anonymous block only when it carries a declarator name.
Excluded: method/ctor/dtor declarations and definitions, typedefs
(incl. in-struct fnptr typedefs), static members, friend
declarations, access labels, nested type definitions with no
declarator, enum definitions inside a block.

## Findings (interim, 2026-12-06 ~12:05 JST)

- Clone at 5e05cd5 ✓ (on 69298e7 ✓); canon f3_decomp @ f5bac1b ✓;
  exe MD5 asserted by extractor run ✓.
- Reproducibility: extractor re-run byte-identical, md5
  `c6b8ac5ac55d3fbf8f4088c91a2dba06` = FIX3 claim ✓; generator re-run
  byte-identical, md5 `7bb3d1c5955fed5d801ac28486c2f443` = claim ✓;
  git status clean after both.
- My own keyed semantic diff 69298e7→5e05cd5: **54 changed / 0 added /
  0 removed structs; globals byte-identical (357); enums
  byte-identical (3 enums + 8 values)** ✓ — exactly FIX3's §2/§4
  accounting. Changed set = fifth-class directs + knock-ons +
  hkpGskfAgent/hkpPredGskfAgent + WorldOperationEntry + ContactOps.
- ADJUDICATION A: **FIX3 correct — S_cfe020_Entry = 128.** Canon
  hkpagentnnmachine.cpp:1098: unk00 @0; declarator-less union @4
  {int unk04; struct{ushort idxA; ushort idxB;};} = 4 bytes; field
  names encode hex offsets (unk18 @0x18 … volatile int unk7c @0x7c
  =124, size 4 → 128). Landed: 128, 34 fields, unk04 @4, idxA @4,
  idxB @6, unk7c @124 — every field on its name-encoded offset.
  RA-3's 124 superseded (it was the −4 shift artefact).
- ADJUDICATION B pieces verified from canon so far:
  - hkpGskfAgent/hkpPredGskfAgent (G174:25) **96** ✓: same-file
    ConvexContactManifold (hkppredgskfagent…rtm.cpp:857) = 36
    (3 hkUchar + AlignedPairData[4] @4; AlignedPairData = 8 with
    union @4); base hkpGskBaseAgent ends @48; m_kContactManifold
    @48 size 36 → 84 → align 16 → 96. Pred adds no fields → 96.
  - WorldOperationEntry (G194:12) **12416** ✓: canon
    hkpagent1nmachine_gs_nogs_variant.cpp:2584 derives from the
    SAME file's CollisionContactResults (line 2562), landed 12400;
    own field m_akContactRecords @12400 size 4 → align 16 → 12416.
  - ContactOps (G187:5) **32** ✓: canon
    hkpiterativelinearcastagent_rtm_variant.cpp:208
    `ContactOps { hkContactPoint point; }`; same-file hkContactPoint
    (line ~81) = 2× hkVector4; same-file hkVector4 (line 19) is a
    declarator-less anonymous-union body → 16/16 → point 32 @0.
  - G179:22 **byte-identical to FIX2** ✓: file 25 absent from my
    changed set; L16 16/16, L64 64/16, Workspace 4224/16 in both
    commits; canon Vec4 (hkpconvexlistagent_rtm_variant.cpp:764) is
    a named union over __m128 → 16/16, consistent.
- Item 4 protected bodies ✓: AlignedPairData file 9 (G172:8) = 48,
  file 10 (G173:9) = 32, Vec file 47 (G197:10) = 16/4 fields — all
  unchanged vs 69298e7 (absent from changed set).

## Item 1 detail — direct fifth-class structs vs canon (all PASS)

Canon text read for each; landed FIELD records match exactly:
- Input_d2e9 (hkpbvtreestreamagent.cpp:642): 20 ints, then
  declarator-less union { __m128 m_vComponents; Key_d2e9 m_key; },
  Key_d2e9 is `__declspec(align(16))` (line 634) → union @80 size
  16, unk60 @96 → **112/16, 26 fields** ✓ (also files 26/29/33 via
  my semdiff; same body shape). S_00d2f000_Input (line 890): union
  { __m128 m_q50; S_00d2f000_V4 m_v50; } @80 → 112/16 ✓.
- SweepFactors (hkpgskfagent_rtm_variant.cpp): two declarator-less
  unions {ticks/a}, {laterTicks/b} → **8, offs 0/0/4/4** ✓.
- AlignedPairData (G174:25 file): union { hkUchar m_vert[4];
  hkUint32 m_uiVertexIndices; } @4 → **8, 5 fields** ✓ (canon text
  in hkppredgskfagent…rtm.cpp:857ff, nested in ConvexContactManifold).
- FourFloatVector (file 23, line 483): union { __m128 m; float
  f[4]; }; → **16/16, 2 fields** ✓. S_00d3d520_Out (line 793):
  point @0 (16), union { V4 normal; struct{nx,ny,nz,distance}; }
  @16 → **32, 6 fields** ✓.
- hkVector4 (file 28, hkpheightfieldagent.cpp:386): union
  { N::__m128 m_vComponents; struct{x,y,z,w;}; } → **16/16, 5** ✓.
  Knock-ons: hkTransform = 4× hkVector4 = 64 ✓, hkContactPoint
  32 ✓, hkSphere 16 ✓.
- Contact228 (hkpbvagent.cpp:1894): normal @0 (16), union
  { Vector228 position; struct{px,py,pz,distance}; } @16 →
  **32, 6** ✓; F3ClosestCollector contact 32 @16 → 48 ✓.
- V378 (file 31, line 312): union { __m128 v; struct{x,y,z,w;}; }
  → **16/16, 5** ✓; knock-ons Segment378 32, Ray378 48,
  Contact378 48, OutputBase378 32, Output378 80, Scratch378 128
  are arithmetic consequences in the same file.
- hkAabbUint32 (hkpcollectioncollectionagent3.cpp): min[3] @0;
  union { struct{expMin[3], expShift}; hkpShapeKey; } @12; union
  { max[4]; struct{maxX,maxY,maxZ,expMax[3],expMaxXYZ}; } @16 →
  **32, 10 fields**, every offset as landed ✓. Knock-ons
  BoundingVolumeData 24→44 (fields shift +20) ✓, hkpCollidableq
  56→76 ✓.
- CacheState (hkpconvexlistagent3.cpp:939): first/second
  FourFloatVector 16 each, union { float time; unsigned int
  timeBits; } @32, key @36, ids @48, transform (Basis 48) @64 →
  **112, 9 fields** ✓. StateRecord (line 993): union { int packed;
  struct{short countdown; uchar count; char unk0f;}; } @0, cache
  (12) @4 → **16, 5 fields** ✓. Knock-ons in file: Context 128
  (transform @32 size 64 → extra60 @96 = 0x60 name-encoded ✓),
  Output 12432 (contacts[384]×Contact 32 + CacheState 112),
  FUN_00d33670 4224 (contacts[128]×32 + cache @4112) ✓.
- Output_s (file 48, hkppredgskagent3_gs_nogs_variant.cpp:343):
  union { __m128 v; struct{nx,ny,nz,m_fClosestPointDistanceSquared}; }
  → **16/16, 5** ✓.
- Vec (file 50, line 212): union { __m128 value; struct{x,y,z,w;};
  struct{ix,iy,iz,iw;}; } → **16/16, 9 fields** ✓; knock-ons
  Transform 64 (4× Vec, canon line 230), VertexData 288
  (vertices[16]×16 + normal @256, canon line 3535), VecOps 16 ✓.
- Mechanism (extractor diff): synthetic block registration,
  marked placeholder (6th field-tuple element), recursive
  expand_fields with rebased offsets, inner HOLD merge, census
  classifier changed in the same commit, non-sticky fixpoint
  recordings — all as FIX3 §1 describes ✓.

## Item 5 detail — my census

My fresh parser (ra-s6a4-scratch/my_census.py; coverage definition
above, stated before counting). Five parser bugs of my own were
found and fixed during the audit (nested-class forward
declarations, fields after method bodies, __declspec prefixes,
fnptr-vs-method-parameter ambiguity, same-name block matching) —
each fix verified against canon text. Final: **declared 21,144 =
landed 21,144, dropped 0; per-block reconciliation 1,761/1,761;
all 1,761 blocks matched to a canon block by EXACT field-name
multiset** (stronger than count-only). Element total:
21,144 + 1,761 + 357 + 3 + 8 = **23,273** ✓.
