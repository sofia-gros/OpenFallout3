# S2-DATALAYOUT-S6A-FIX3 — STATUS (complete)

Lane: S2-DATALAYOUT-S6A-FIX3 (VM only, PC untouched — owner gaming, PC use banned).
Target: FIX2 commit `69298e7`, branch `datalayout-s6a-draft`,
worktree ~/workspace/openfallout3/step2-scratch-datalayout-s6a-draft/work
(git identity sofia-gros / sofiagros4@gmail.com).
Audit: RA-DATALAYOUT-S6A-3 — FAIL: a fifth dropped-field class:
declarator-less anonymous unions/structs.
**Fix commit: `5e05cd5` on top of 69298e7, local only, no push.**
Exe MD5 asserted by the extractor: `cca1519163124089e768cfe336c416a5` ✓.
Scratch: ~/workspace/openfallout3/s6a-fix3-scratch/ (baseline copies of
extract_out.txt / havok_filescope_data.rs at 69298e7, semantic-diff
tooling, verify_ra3.py, crosscheck_siblings.py + its output, cargo
target dir).

## Result in one paragraph

The fifth drop class is fixed in BOTH the extractor grammar and the
census classifier. The 70 dropped declarations land, with all
knock-on size/offset corrections: the census now reconciles
**declared 21,144 = landed 21,144, dropped 0, held 0** — RA-3's
independent declared figure exactly. All 14 RA-3 rows are corrected.
Two of RA-3's own figures do not survive canon verification and are
corrected here with evidence (§3): S_cfe020_Entry is **128**, not
124; and the class's knock-ons reach two rows outside RA-3's 14 via
the pipeline's own resolution rules (G187:5, and one value inside
flip-eligible G194:12). Landing the class also required making the
layout fixpoint's recordings non-sticky; that exposed and corrected
two latent FIX2 cross-file-fallback errors (hkpGskfAgent,
WorldOperationEntry), both canon-verified in §4. Tests: **50 passed,
0 failed**, warnings 0 in touched files, reproducibility
byte-identical.

## Census coverage definition (stated BEFORE counting, per brief)

A "declaration" is one data-member declarator in a selected canon
block body, counted by a text-level statement classifier over the
block body. The count includes EVERY declarator form seen in the
S6a history: plain named fields and comma-separated declarator
lists (each declarator once); arrays of any dimension count and any
length form (decimal, hex `0x…`, identifier, scoped identifier,
constant-expression lengths) — one declaration regardless of
dimensions; function-pointer members `TYPE (*name)(args)` incl.
calling conventions; `::`-scoped, template-instantiated and
elaborated types (`class T* name;`); qualifier-prefixed fields
(`mutable`, `const`, `__declspec(align(N))`-marked); bitfields incl.
zero-width; declarators following a nested type definition
(`union {…} name;`, `struct Info {…} m_info;` — the nested type's
own members belong to the nested block, not the outer); members of
anonymous unions/structs WITH a declarator (the declarator is the
member; inner members belong to the nested block); **members of
anonymous unions/structs nested WITHOUT a declarator
(`union { TYPE a; TYPE b; };`) — those inner members ARE members of
the outer block under MSVC and count there (recursively, including
anonymous structs inside anonymous unions)**; slot records (HOLD
lines) for declarations the grammar cannot convert.
Excluded: method/ctor/dtor declarations and definitions, typedefs
(incl. in-struct fnptr typedefs), static members, friend
declarations, access labels, nested type definitions with no
declarator (other than the declarator-less anonymous blocks above,
whose members count in the enclosing block), enum definitions
inside a block.

**Completeness proof** (extractor-enforced, exit non-zero on any
per-block mismatch): `CENSUS_TOTAL found=21144 landed=21144 held=0`;
per-block reconciliation 1,761/1,761 blocks. 21,074 (FIX2 census) +
70 (fifth class) = **21,144** ✓ — RA-3's declared total confirmed,
no difference. Element totals: 21,144 fields + 1,761 structs + 357
globals + 3 enums + 8 enum values = **23,273** (= RA-3's
canon-declared element total). All 21,144 fields have computed
offsets (fields_known_offset = 21,144); the one remaining size-−1
struct is the pre-existing genuine hold S_00d43030_Symmetric
(G186:23, template-parameter base), untouched.

## 1. The fix (tools-datalayout-s6a/extract_filescope.py)

- `parse_fields`: a statement whose nested definition has NO name
  and NO declarator tail and is a union/struct is no longer skipped
  as a pure definition. Its body is registered as a synthetic block
  (name = parent + `_AnonUnion_`/`_AnonStruct_` + body digest — the
  FIX2 synthetic-block mechanism), its inner fields/holds are parsed
  recursively (so anonymous structs inside anonymous unions work),
  inner HOLDs merge into the enclosing block's holds, and a marked
  placeholder field of the synthetic type is landed in the enclosing
  block. Field tuples carry a sixth element marking such
  placeholders. A NAMED declarator-less definition stays a pure
  type definition (no member), as before.
- Layout: the placeholder is sized/offset by the existing fixpoint
  exactly like a normal member — the anonymous block occupies space
  at its own size/alignment (union = largest member's, recursively;
  the synthetic block's kind carries this). Emission
  (`expand_fields`) expands each placeholder into the synthetic
  block's laid fields, recursively, with offsets rebased onto the
  placeholder's offset. Census landed = expanded field count.
- `census_declarations`: the same statement form now counts its
  inner declarations in the enclosing block, recursively — the
  classifier and the grammar were fixed by the same change, so the
  shared blind spot cannot silently return on one side.
- Fixpoint recordings are no longer first-success-sticky (§4).

## 2. Per-struct before/after (vs 69298e7, keyed semantic diff)

Keyed by (file, name, occurrence): **0 structs added, 0 removed, 54
changed** — every change is a fifth-class struct, a same-row
knock-on, or one of the three §4 collateral corrections. Globals
byte-identical (357); enums byte-identical (3/8).

Direct fifth-class structs (landed → correct), verified
value-by-value against RA-3's table and the canon text:

| struct (row) | dropped members landed | before | after |
|---|---|---|---|
| Input_d2e9 (G168:19, G180:9, G183:21, G186:23) + S_00d2f000_Input (G168:19) | m_vComponents, m_key (union @80) | 96 / align 4, 24 fields | **112 / align 16, 26 fields** (unk60 @96 ✓) |
| AlignedPairData (G174:25) | m_vert[4], m_uiVertexIndices (union @4) | 4, 3 fields | **8, 5 fields** |
| SweepFactors (G174:21) | ticks/a, laterTicks/b (two whole anonymous unions) | 0, 0 fields | **8, 4 fields** (offs 0/0/4/4) |
| FourFloatVector (G178:13's file) | m, f[4] | 0, 0 fields | **16 / align 16, 2 fields** |
| S_00d3d520_Out (G178:13) | normal, nx/ny/nz/distance | 16, 1 field | **32, 6 fields** |
| hkVector4 (G182:8's file) | m_vComponents, x/y/z/w | 0, 0 fields | **16 / align 16, 5 fields** (offs 0/0/4/8/12) |
| Contact228 (G183:21) | position, px/py/pz/distance | 16, 1 field | **32, 6 fields** |
| V378 (G184:9) | v, x/y/z/w | 0, 0 fields | **16 / align 16, 5 fields** |
| hkAabbUint32 (G191:7) | two anonymous unions' members (9) | 12, 1 field | **32, 10 fields** |
| CacheState (G192:18) | time, timeBits (union @32) | 32, 7 fields | **112, 9 fields** |
| StateRecord (G192:18) | packed, countdown/count/unk0f (union @0) | 12, 1 field | **16, 5 fields** (cache @4) |
| S_cfe020_Entry (G196:11) | unk04, idxA, idxB (union @4) | 124, 31 fields (all post-union fields shifted −4) | **128, 34 fields** — see §3 |
| Output_s (G197:12) | v, nx/ny/nz/dist | 0, 0 fields | **16 / align 16, 5 fields** |
| Vec (G198:7's file) | value, x/y/z/w, ix/iy/iz/iw | 0, 0 fields | **16 / align 16, 9 fields** |

Knock-ons (embed a corrected struct by value), all in RA-3's 14
rows: ConvexContactManifold (G174:25) 20 → **36**;
AlignedPairData (G178:13) 16 → 48, ClosestPointOutput 4 → 32,
Shape 20 → 80, Transform 0 → **64** (G178:13);
CollisionScratch 8 → 112, ContactPointPair 8 → 48, hkContactPoint
0 → **32**, hkMotionState 0 → 64, hkSphere 0 → 16, hkTransform
0 → **64** (G182:8); F3ClosestCollector 32 → **48** (contact field
16 → 32 @16) (G183:21); Contact378 16 → 48, Output378 44 → 80,
OutputBase378 8 → 32, Ray378 8 → 48, Scratch378 80 → 128,
Segment378 0 → 32 (G184:9); BoundingVolumeData 24 → 44,
hkpCollidableq 56 → 76 (G191:7); Agent 24 → 28, Basis 0 → 48,
Contact 0 → 32, Context 64 → **128**, FUN_00d33670 48 → 4224,
Output 64 → 12432, ProcessInput 64 → **128**, Transform 0 → **64**
(G192:18); Shape 32 → 64, VertexData 16 → 288, VecOps 0 → 16
(G198:7).

Unchanged as required: AlignedPairData in G172:8 (48) and G173:9
(32), Vec in G197:10 (16, 4 fields) — different canon bodies,
byte-identical to FIX2. Every other struct in the 39 flip-eligible
rows is byte-identical to FIX2 except WorldOperationEntry (§4).

## 3. Where RA-3's table itself is corrected (canon wins)

**S_cfe020_Entry (G196:11): correct size is 128, not 124.**
RA-3 (and the FIX3 brief, following it) said "size 124
coincidentally right; land the fields". Canon
(hkpagentnnmachine.cpp:1098–1139): `int unk00;` @0, then
`union { int unk04; struct { unsigned short idxA; unsigned short
idxB; }; };` @4 (4 bytes), then `int unk08;` … `volatile int
unk7c;`. The field names encode their hex offsets — unk08 @0x08,
unk18 @0x18 = 24, unk7c @0x7c = 124 with size 4 → the struct is
**128** bytes with 34 member declarations. The FIX2 record's 124
was not a coincidence: with the union dropped (0 bytes), every
field after it sat −4 (unk08 @4, ownerA @12, unk7c @120), which is
exactly how 124 arose. Landing the union's 4 bytes moves all of
them onto their name-encoded offsets. The 3 missing fields
(unk04/idxA/idxB) are landed as instructed; the size follows canon.

## 4. Collateral corrections from the fixpoint-stickiness fix

Landing the fifth class perturbed the fixpoint's recording order
and exposed a pre-existing defect: the rounds recorded each block's
FIRST successful layout and never revised it, and an early round
can compute a block through the cross-file global fallback before
its own file's definition of a member type is known (concrete
first-run symptoms: L16/L64/Workspace in G179:22 came out align 4
through file G172:6's Vec4 (16/4) while their own file's Vec4 is
16/16; Context/ProcessInput in G192:18 align 4 through another
file's Transform). Recordings now replace stale entries and the
loop runs until a full round changes nothing (a true fixpoint).
Consequences, all verified:

- G179:22 L-series/Workspace final values are **byte-identical to
  FIX2** (align 16 restored — canon: `union Vec4 { __m128 quad;
  struct { float x,y,z,w; }; }` at hkpconvexlistagent_rtm_variant
  .cpp:764, so Vec4/L16 are 16/16).
- G192:18 Context/ProcessInput: size 128 (fifth-class knock-on via
  same-file Transform 64) with align **16** (not 4) — canon:
  FourFloatVector is `struct __declspec(align(16))` with an
  `__m128` member (hkpconvexlistagent3.cpp:884), Transform (line
  895) is 64/16, and the field names extra60/extra7c confirm
  offsets 96/124.
- **hkpGskfAgent 256 → 96 and hkpPredGskfAgent 256 → 96
  (G174:25)** — a latent FIX2 error corrected: FIX2 recorded
  m_kContactManifold with size 208 (a cross-file body); canon
  (hkppredgskfagent…rtm.cpp:883) defines ConvexContactManifold in
  the same file (= 36 after this fix), base ends @48 → 84 → align
  16 → **96**.
- **WorldOperationEntry 12368 → 12416 (G194:12)** — the one value
  change inside the 39 flip-eligible rows, a latent FIX2 error
  corrected: canon (hkpagent1nmachine_gs_nogs_variant.cpp:2584)
  `struct WorldOperationEntry : public CollisionContactResults`
  takes its base from the SAME file, whose CollisionContactResults
  is 12400 (landed by FIX2, verified by RA-3 item 4); FIX2 had
  resolved the base to the G194:10 file's 12352 body. 12400 + 4 →
  align 16 → **12416**, own field m_akContactRecords @12400.
- **ContactOps 0 → 32 (G187:5)** — a genuine fifth-class knock-on
  in a row RA-3 counted as unaffected: its only field's type
  hkContactPoint is defined in its own file
  (hkpiterativelinearcastagent_rtm_variant.cpp:81) as 2× hkVector4;
  that file's hkVector4 is an anonymous-union body, so with
  hkVector4 0 → 16 the chain lands hkContactPoint 32/16 and
  ContactOps **32**. (The row's hkVector4/hkContactPoint are
  in-file but unselected, which is why RA-3's per-selected-block
  census did not list the row.)

## 5. Cross-check of sibling slices (report only — no edits outside S6a)

Method: the corrected census classifier was extracted verbatim
from the fixed extractor (ast-level function lift, no re-typed
copy) and run over every named block in the canon files of the
other DATALAYOUT slices (scopes per step2-scratch-datalayout-prep/
SPEC.md §5, resolved through final_groups.json + rows286.tsv,
files deduplicated). Counts are declarator-less-anonymous-block
members per slice, at file level (all named blocks in the slice's
canon files — whether a given member falls inside a sibling
slice's own selection is that slice's determination):

| slice | scope | files | anon-block members | blocks containing them |
|---|---|---:|---:|---:|
| DL-S1 (INI) | DL-INI-ROW 17 + DL-INI-REGSET 2 | 3 | **0** | 0 |
| DL-S2 (CONST) | DL-CONST 48 rows | 45 | **134** | 19 |
| DL-S3 (TABLES) | DL-TABLE-NUM 17 + DL-TABLE 17 + DL-STRING 1 + DL-ENUM 2 (3 non-file row paths skipped) | 25 | **83** | 23 |
| DL-S4 (LAYOUT-NAMED) | DL-LAYOUT-NAMED 42 rows (1 non-file path skipped) | 35 | **35** | 9 |
| DL-S5 (HAVOK-FILEDATA) | DL-HAVOK-FILEDATA 45 rows | 45 | **40** | 9 |
| DL-S6b (FILESCOPE G302–G312) | 23 rows | 23 | **52** | 13 |

Per-file detail is in s6a-fix3-scratch/crosscheck_out.txt (e.g.
DL-S6b: hkpworldoperationutil.cpp 21 in 6 blocks, its rtm twin 23
in 5, hkpcontinuousgsk.cpp 8 in 2; DL-S5: hkpgenericconstraintdata
.cpp 17 in 4). **Conclusion for the parent: the fifth class is
present in every sibling scope except DL-S1 — DL-S2/S3/S4/S5/S6b
should each expect their own fix of the same shape** (for the
filescope-style slices S5/S6b the members sit in the very blocks
those slices land; for S2/S3 the counts are file-level presence in
files those slices read for constants/tables).

## 6. Tests

`cargo test -p fo3_physics` (flock -w 1800
~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR under the lane scratch, toolchain 1.99.1):
**50 passed, 0 failed** (47 lib + 1 + 2; FIX2: 49). The manifest
test walks the new extract_out.txt and asserts every per-struct
field count and every field/global/enum element. New literal test
`anon_union_literals` (in gen_port.py) pins: hkVector4 (G182:8)
16/16 with fields m_vComponents/x/y/z/w at 0/0/4/8/12; Input
(Input_d2e9, G168:19) 112/16 with m_vComponents @80 and unk60 @96;
SweepFactors 8 with offsets 0/0/4/4; hkAabbUint32 32;
S_cfe020_Entry 128 with 34 fields (unk04 @4, idxA @4, idxB @6,
unk7c @124 — found by layout signature, its port-side name is
blanked by the display rule); Vec (G198:7) 16/16 with 9 fields.
**Mutation evidence**: the hkVector4 size expectation in the
generated test was mutated 16 → 15 and `anon_union_literals`
FAILED with an assertion panic at the mutated line; the file was
then restored by re-running the generator (byte-identical, below)
and the full suite re-run green.
**Warnings in touched files: 0** (havok_filescope_data.rs, lib.rs —
verified on a forced recompile; all warnings in the run are
pre-existing in untouched files: mopp/, stdcall_noops.rs, fo3_esm,
fo3_gamebryo_core).
Reproducibility: extractor re-run reproduces extract_out.txt
byte-identically (md5 `c6b8ac5ac55d3fbf8f4088c91a2dba06`);
generator re-run reproduces havok_filescope_data.rs byte-identically
(md5 `7bb3d1c5955fed5d801ac28486c2f443`). Decompiler identifiers in
the generated module: 0 hits (grep-verified); synthetic type names
are descriptive (parent_AnonUnion_<digest> / _AnonStruct_<digest>)
and never emitted as fields or structs.

## 7. Files

- Commit `5e05cd5` on branch `datalayout-s6a-draft` (on top of
  69298e7, local only): tools-datalayout-s6a/extract_filescope.py
  (declarator-less anonymous blocks in grammar + census, placeholder
  expansion at emission, non-sticky fixpoint recordings),
  tools-datalayout-s6a/extract_out.txt (regenerated),
  tools-datalayout-s6a/gen_port.py (anon_union_literals test),
  crates/fo3_physics/src/havok_filescope_data.rs (regenerated).
- CORRECTION 3 appended to
  ~/workspace/openfallout3/S2-DATALAYOUT-S6A-DRAFT-STATUS.md (all
  original, FIX and FIX2 text preserved).
- This STATUS: ~/workspace/openfallout3/S2-DATALAYOUT-S6A-FIX3-STATUS.md.

## Note for the parent / re-audit

The 14 RA-3 rows are fully landed and flip-eligible after this
fix, with two amendments to RA-3's own account: S_cfe020_Entry's
correct size is 128 (canon field-name offsets, §3), and G187:5 +
G194:12 each carry one corrected value (§4) — G194:12 was on
RA-3's flip-eligible list with a latent wrong value (12368) that
this fix corrects to the canon 12416, so its flip should cite the
corrected value. No other flip-eligible row's landed values
changed.
