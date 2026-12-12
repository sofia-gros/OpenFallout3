# RA-DATALAYOUT-S6A-3 — STATUS (independent re-audit of S6a FIX2, READ-ONLY, VM-only)

Lane: RA-DATALAYOUT-S6A-3. Target: FIX2 commit `69298e7` on branch
`datalayout-s6a-draft` (on top of FIX `75c651a`, draft `e6f627a`).
My clone: ~/workspace/openfallout3/ra-s6a3-scratch/clone (git clone
--local from the S6a draft worktree; identity set). Audited branch
never modified. PC untouched (owner gaming — PC banned).
Canon: f3_decomp @ f5bac1b ✓ (git log verified). Exe MD5
`cca1519163124089e768cfe336c416a5` ✓ (md5sum verified).
Scratch: ~/workspace/openfallout3/ra-s6a3-scratch/ (my_census.py,
debug_block.py, match_names.py — all written fresh for this audit;
neither FIX2's extractor/census nor RA-1/RA-2 code was reused).

## HEADLINE VERDICT: FAIL — a FIFTH dropped-field class remains

Both adjudications go to FIX2 (item 1) and the bitfield change is
fully verified (item 2); items 3, 4, 5 pass; tests and
reproducibility reproduce exactly (item 6, in part). But my
independent census — whose coverage definition (below) explicitly
includes **declarator-less anonymous unions/structs** — finds that
class dropped by BOTH the FIX2 extractor and its census (the same
shared-blind-spot failure pattern as classes 1–4): **70 declarations
in 18 structs**, with size/offset knock-ons in 14 of the 53 rows.
FIX2's headline "declared 21,074 = landed 21,074, dropped 0" is
false under the complete coverage definition: **declared 21,144**.

## CENSUS COVERAGE DEFINITION (stated BEFORE counting, per brief)

A "declaration" is one data-member declarator in a selected canon
block body, counted by my own fresh parser (brace-matched block
finder + top-level statement splitter). The count includes EVERY
declarator form: plain named fields and comma-separated declarator
lists (each declarator once); arrays of any dimension count and any
length form (decimal, hex `0x…`, identifier, scoped identifier,
constant-expression lengths) — one declaration regardless of
dimensions; function-pointer members `TYPE (*name)(args)` incl.
calling conventions; `::`-scoped, template-instantiated and
elaborated types (`class T* name;`); qualifier-prefixed fields
(`mutable`, `const`, `__declspec(align(N))`-marked); bitfields incl.
zero-width; declarators following a nested type definition
(`union {…} name;`, `struct Info {…} m_info;` — the nested type's own
members belong to the nested block, not the outer); **members of
anonymous unions/structs nested WITHOUT a declarator
(`union { TYPE a; TYPE b; };`) — those inner members ARE members of
the outer block under MSVC and count there (recursively, including
anonymous structs inside anonymous unions)**; a slot is counted for
an anonymous block only when it carries a declarator name.
Excluded: method/ctor/dtor declarations and definitions, typedefs
(incl. in-struct fnptr typedefs), static members, friend
declarations, access labels, nested type definitions with no
declarator, enum definitions inside a block.

## Item 1 — ADJUDICATION A: ParticleSystemState = 12368. FIX2 is CORRECT; RA-2's 12364 is superseded

Canon (hkpspheretriangleagent.cpp, file of G178:10; rtm twin same):
- `SpawnedParticle` = 3× `hkVector4q`; hkVector4q holds an `__m128`
  member → align 16, size 16; SpawnedParticle = 48, align 16.
- ParticleSystemState members: ptr @0, 3 int, `SpawnedParticle
  m_particles[256]` @16 → 16 + 12288 = 12304; unk3010 @12304
  (0x3010 ✓ name confirms), unk3014/18/1C, `hkVector4q m_3020`
  @12320 (0x3020 ✓, 16-aligned), m_3030 @12336, unk3034/38/3C →
  `Info m_info` @12352 (0x3040 ✓).
- Info = 12 exactly (its field names span 0x3040–0x304b; includes the
  NibblePair member at the FIX2 bitfield size 1). Members end at
  12352 + 12 = **12364**.
- Struct align = 16 (hkVector4q member + SpawnedParticle array).
  MSVC tail rounding: round_up(12364, 16) = **12368**.
- RA-2's 12364 is 12352 + 12 with NO tail rounding — the same
  omission RA-2 itself corrected in audit-1's 52 for
  hkpSurfaceConstraintInfo (52 → 64 by exactly this rule, upheld in
  RA-2 item 3). No uniform MSVC rule yields hkpSurfaceConstraintInfo
  64 and ParticleSystemState 12364. **Ruling: 12368.** Landed record
  verified: size=12368 align=16, m_info @12352 size 12 ✓.

## Item 2 — ADJUDICATION B: bitfield packing — PASS (all 37 structs)

My own keyed semantic diff 75c651a → 69298e7 (keyed by
(file, name, occurrence), idx-renumber-proof): **36 structs with
field-level changes + 1 align-only change (Output, file 33) = 37
changed, 7 added, 0 removed** — exactly FIX2's §5 accounting.
Bitfield-affected subset (18): NibblePair ×2 (files 22/23),
DimNibbles ×4 (4/17/27/29), FUN_00d2eb50_nib + FUN_00d2eb50_cls
(file 4), S00d44fd0_Nib + S00d44fd0_Cache (file 26), Features +
ConvexFeaturePairCache (file 33), Info ×2 (files 22/23, 14→12),
Simplex ×4 (files 4/17/27/29 — member-size only), Buffer_d3b260
(file 10 — member-size only).
Canon check: I grepped ALL bitfield declarations in the 53 slice
files — every one is a **paired 4-bit field of a 1-byte type**
(`unsigned char lo : 4; unsigned char hi : 4;`, hkUint8
m_ucFeatureTypeA/B : 4, Features a/b, m_ucLowNibble/m_ucHighNibble).
MSVC: consecutive bitfields of one declared type share allocation
units of the type's size → each pair = 1 byte. All landed values
match: pairs 2→1; Info 14→12; ConvexFeaturePairCache (file 33)
14→12 with m_features @10 size 1 and m_auiShapeKeys @12→@11 ✓
(verified field-by-field). The file-12/16 ConvexFeaturePairCache
bodies (hkUint8 pair @10 after 8+1+1 bytes) are absorbed — 12 under
both packings — and correctly show no change. **All 37 verified
against canon: PASS.**

## Item 3 — 4th-drop-class landings: PASS (all six)

Verified in extract_out.txt against canon:
- PointResult (G172:8) **32** ✓ — m_vHitNormal (nested struct
  {float x,y,z,w}) @0 size 16, floats @16/20/24/28.
- ContactWorkspace (G172:8) **128** ✓ — results[3] 96 @0,
  verticesA @96.
- ParticleSystemState m_info added @12352 size 12 ✓ (both files).
- ScalarScratch (G179:22) **20** ✓ — first @0, a @4, radius @8,
  b @12, last @16 (unions WITH declarators — distinct from item 6's
  class).
- Scratch (G192:18) **12** ✓ — stamp @0, shapeEnd @4, outcome @8.
- F3CollisionInputPrefix9cc920 (G174:25) **8** ✓ — `class
  hkpCollisionDispatcher* dispatcher` @0, tolerance @4.

## Item 4 — resolved holds: PASS; remaining hold genuine

- Enums at 4 bytes ✓: IntegerPair (G174:25 and G194:12) **8**;
  ShapeInheritance (G187:3) **8**; AgentEntry **32** (m_typeA/B @0/@4,
  hkBool @8, AgentFuncs 20 @12); Agent3Entry **80** (Agent3Funcs 64
  @16, align 16) — all verified field-by-field.
- Expression-length array: `char unk5a0[0x9ac - 0x5a0]` = **1036**
  @1440 in S_00d42d60_Dispatcher (G186:23), m_agent2Funcs @2476,
  struct **3756** ✓.
- hkArray: hkpBvTreeAgent (G167:15) **64** ✓ (base 8,
  m_collisionPartners 12 @8, m_cachedAabb 32 @32, align 16).
- ContactDataPhysicsMaterial: CollisionCacheState (G194:12) **96** ✓,
  CollisionContactResults 12352 → **12400** ✓.
- Remaining hold — **genuinely undecidable, verified**:
  S_00d43030_Symmetric (G186:23) is the ONLY size-−1 struct
  slice-wide (0 fields offset −1). Canon hkptransformagent.cpp:1413:
  `template <class AGENT> struct S_00d43030_Symmetric : AGENT` — the
  base is the template parameter; size is instantiation-dependent
  and no in-file instantiation determines it. Named reason confirmed.

## Item 5 — align correction + multiple-base blocks: PASS

- CollisionCacheState (G186:23): align **4 → 16**, size 48 and all
  offsets unchanged ✓ (verified in extract_out).
- 7 newly-landed multiple-base blocks ✓ — my diff's added set is
  exactly FIX2's list: FilterS 16, CollisionFilter 16,
  S_00d43dc0_CollisionFilter 16 (G170:14); S_00da40e0_Filter 16,
  Filter1n 16 in both G194:10 and G194:12 files. Structs
  1,754 → **1,761** ✓.

## Item 6 — extended census: FAIL. Tests/reproducibility: PASS

**Census claim FAIL.** FIX2 claims declared 21,074 = landed 21,074,
dropped 0. My independent census (definition above; my parser's own
bugs were found and fixed during the audit — forward declarations,
calling-convention fnptrs, declspec parens, label handling — each
verified against canon text) reconciles every selected block except
the class below: **declared 21,144, landed 21,074, dropped 70**.

**The fifth drop class: declarator-less anonymous unions/structs.**
A statement `union { … };` with NO declarator after the closing
brace is parsed by the FIX2 grammar as a nested type definition
with no member, and its members vanish; the FIX2 census classifier
counts the same statement as 0 — the shared blind spot again.
Under MSVC the anonymous union's members are members of the
enclosing struct and occupy space at the union's alignment.
18 structs (landed → correct):

| struct (row) | dropped members | landed | correct |
|---|---|---|---|
| Input_d2e9 (G168:19, G180:9, G183:21, G186:23) + S_00d2f000_Input (G168:19) | union { __m128 m_vComponents; Key_d2e9 m_key; } | 96 / align 4 | **112 / align 16** (Key_d2e9 = 16, align(16) in-file; union @80, unk60 @96) |
| AlignedPairData (G174:25) | m_vert[4], m_uiVertexIndices (used directly by canon `zeroVerts()`) | 4 | **8** (union @4) |
| SweepFactors (G174:21) | two whole anonymous unions (ticks/a, laterTicks/b) | 0 | **8** |
| FourFloatVector (G178:13's file) | union { __m128 m; float f[4]; } | 0 | **16** |
| S_00d3d520_Out (G178:13) | union { V4 normal; struct {nx,ny,nz,distance}; } | 16 | **32** |
| hkVector4 (G182:8's file) | union { __m128 m_vComponents; struct {x,y,z,w;}; } | 0 | **16** |
| Contact228 (G183:21) | union { Vector228 position; struct {px,py,pz,distance}; } | 16 | **32** |
| V378 (G184:9) | union { __m128 v; struct {x,y,z,w;}; } | 0 | **16** |
| hkAabbUint32 (G191:7) | two anonymous unions (expansion min/shift + shape key; max corner + maxX/Y/Z…) | 12 | **32** |
| CacheState (G192:18) | union { float time; unsigned int timeBits; } | 32 (also embeds size-0 FourFloatVector) | union @32; totals shift |
| StateRecord (G192:18) | union { int packed; struct {countdown, count, unk0f}; } | 12 | union @0 (4) + cache @4 |
| S_cfe020_Entry (G196:11) | union { int unk04; struct { idxA; idxB; }; } | 124, 31 fields | size 124 coincidentally right; **34 fields** (unk04/idxA/idxB missing) |
| Output_s (G197:12) | union { __m128 v; struct {nx,ny,nz,dist…}; } | 0 | **16** |
| Vec (G198:7's file) | union { __m128 value; struct {x,y,z,w;}; struct {ix,iy,iz,iw;}; } | 0 | **16** |

Knock-ons (landed sizes wrong because they embed the above by
value): ConvexContactManifold (G174:25) 20 → **36**
(m_akContactPoints[4] of 8-byte AlignedPairData); Transform
(G178:13) 0 → 64 and Shape/ClosestPointOutput in the same file;
hkTransform + hkContactPoint (G182:8) 0 → 64 / 32; F3ClosestCollector
(G183:21) contact field 16 → 32; Segment378 / Ray378 / Contact378 /
Scratch378 (G184:9); Transform / Contact / Basis / Output /
FUN_00d33670 / Agent (G192:18); Transform / Shape / VertexData
(G198:7). (Same-name bodies in other files — AlignedPairData in
G172:8/G173:9, Vec in G197:10 — are different canon bodies and are
correct as landed; my census matched them.)

Element totals restated: landed elements = 21,074 + 1,761 + 357 +
3 + 8 = **23,203** ✓ as a count of what landed; canon-declared
elements = 23,203 + 70 = **23,273**.

**Tests PASS (reproduced by me):** `cargo test -p fo3_physics`
(flock, CARGO_BUILD_JOBS=2, private target dir, toolchain 1.99.1 —
the earlier audits lacked a VM cargo; this one ran): **49 passed,
0 failed** (46 lib + 1 + 2) ✓. Warnings in touched files
(havok_filescope_data.rs, lib.rs): **0** on forced recompile ✓
(18 warnings elsewhere in the run are pre-existing/untouched
files). Decompiler identifiers in the generated module: 0 ✓.
**Reproducibility PASS:** re-ran extractor + generator in my clone;
extract_out.txt md5 `3701a17073ecd70a7aac372a7da748ed` and
havok_filescope_data.rs md5 `f3121ef534abf0f873d67b57adf197bf`,
byte-identical to FIX2's claimed values, git status clean ✓.
Caveat (as RA-1/RA-2 noted): the manifest test binds manifest ↔
extractor output only; it cannot catch extractor ↔ canon drops —
item 6's class is exactly such a drop, and the extractor's own
census shares it.

## Item 7 — the 19 FAIL rows and 34 PASS rows: PASS as scoped

- 19 previously-FAIL rows: all named defects remain fixed at FIX2 —
  spot values verified in the current extract_out: Dispatcher
  **3104** (G167:13 derived and G167:14, agent tables @416/@1440),
  hkpCollisionDispatcher **4472**, Agent3Funcs **64** ✓.
- 34 previously-PASS rows: my 75c651a → 69298e7 diff shows changes
  confined to FIX2's claimed mechanisms (bitfield packing, the
  item-3/4/5 landings, 7 multiple-base blocks) — no unexplained
  edits, 0 structs removed, globals byte-identical (357), enums
  byte-identical (3/8) ✓.
- BUT the fifth class (item 6) hits rows in both groups, so
  "previously PASS/FAIL" status does not decide flip eligibility;
  the row list below does.

## Flip-eligible (fully-landed) DL-S6a rows: 39 of 53

NOT flip-eligible (14) — fifth-class struct or knock-on in row:
G168:19, G174:21, G174:25, G178:13, G180:9, G182:8, G183:21,
G184:9, G186:23, G191:7, G192:18, G196:11, G197:12, G198:7.
(G186:23 is excluded on its Input_d2e9 alone; its
S_00d43030_Symmetric hold is genuine and would not by itself
block the row's landed elements.)
The other **39 rows are fully landed and flip-eligible**: every
element reproduced against canon by my census and the targeted
checks above, including both adjudications.

## Bottom line for the parent

Do NOT flip the 14 listed rows. Everything FIX2 claimed to fix is
verified fixed — both adjudications in FIX2's favour, bitfields,
holds, align, multiple-base blocks, tests, reproducibility. The
one remaining defect is a fifth extractor/census blind spot of the
same shape as the previous four: **declarator-less anonymous
unions/structs** (`union { … };` with no declarator). The fix is
mechanical: treat such a statement's members as members of the
enclosing block (union size/alignment = its largest member's,
recursively for nested anonymous structs), in BOTH the grammar and
the census classifier; then re-run and re-audit the 14 rows.
