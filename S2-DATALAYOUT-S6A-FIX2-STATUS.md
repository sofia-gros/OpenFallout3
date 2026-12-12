# S2-DATALAYOUT-S6A-FIX2 — STATUS (complete)

Lane: S2-DATALAYOUT-S6A-FIX2 (VM only, PC untouched — owner gaming, PC use banned).
Target: DL-S6a FIX commit `75c651a`, branch `datalayout-s6a-draft`,
worktree ~/workspace/openfallout3/step2-scratch-datalayout-s6a-draft/work.
Audit: RA-DATALAYOUT-S6A-2 (FIX confirmed on the 19 FAIL rows and on
hkpSurfaceConstraintInfo = 64, but a fourth drop class, mis-reasoned
residual holds, and one align metadata value remained).
**Fix commit: `69298e7` on top of 75c651a, local only, no push.**
Exe MD5 asserted by the extractor: `cca1519163124089e768cfe336c416a5` ✓.
Scratch: ~/workspace/openfallout3/s6a-fix2-scratch/ (baseline copies of
extract_out.txt / havok_filescope_data.rs at 75c651a, semantic diff
tooling, cargo target dir).

## Result in one paragraph

All four audit items are closed. The fourth drop class (declarators
after nested type definitions + elaborated-specifier fields) lands:
10 fields in 6 structs, with the census classifier fixed by the same
change and reconciling **found 21,074 = landed 21,074 + held 0,
dropped = 0** slice-wide. Every mis-reasoned residual hold is resolved
from the same canon files (enums at 4, literal-arithmetic array
length, hkArray, ContactDataPhysicsMaterial via multiple-inheritance
parsing): residual holds fell from 19 offset-−1 fields / 9 size-−1
structs to **0 / 1** — the one remaining size-−1 struct is
S_00d43030_Symmetric, whose base is a template parameter, the only
genuinely indeterminable hold (verified in-file). CollisionCacheState
(G186:23) align is corrected 4 → 16 with no size/offset change. One
figure in the audit (and in my brief) does **not** survive in-file
verification: ParticleSystemState is **12368, not 12364** — evidence
in §1.

## 1. Fourth drop class (audit item 2 / brief item 1)

Mechanism, verified by reproducing the drop with the 75c651a grammar:
`top_statements` flushed a braced unit at its closing `}` whenever the
next character was not `;`, splitting `union {...}` from its
declarator `first;`; the lone declarator then parsed as a typeless
statement and vanished, and the census classifier counted it the same
way (shared blind spot, exactly as the audit diagnosed). The
elaborated form failed separately: `class hkpCollisionDispatcher*
dispatcher;` — the elaborated-specifier pattern required whitespace
before the declarator, so the statement fell into the `class` keyword
skip.

Fixes (tools-datalayout-s6a/extract_filescope.py):
- `top_statements` no longer flushes a statement whose head before
  `{` is a plain struct/union/class/enum definition head.
- `parse_fields` handles a nested-definition statement via a shared
  `split_nested` helper: each declarator after the closing brace is a
  field whose type is the nested type — the given name for a named
  definition (`struct Info {...} m_info;`), a registered synthetic
  block for an anonymous one (`PointResult_m_vHitNormal_NestedStruct`,
  `ScalarScratch_first_NestedUnion`, …; synthetic blocks join the
  layout fixpoint but are never selected/emitted as structs).
- The elaborated-specifier pattern now captures the declarator
  verbatim after the type name (pointer may be attached).
- `census_declarations` counts the same declarator forms through the
  same `split_nested` helper.

Per-struct evidence (canon → landed):

| struct (row) | canon evidence | landed |
|---|---|---|
| PointResult (G172:8) | hkpcapsulecapsuleagent_gs…cpp:432 `struct { float x,y,z,w; } m_vHitNormal;` then 4 floats | m_vHitNormal @0 size 16; floats @16/20/24/28; **size 32** |
| ContactWorkspace (G172:8) | same file:453 `PointResult results[3]; Vec4 verticesA[2];` | results 96 @0, verticesA @96; **size 128** |
| F3CollisionInputPrefix9cc920 (G174:25) | hkppredgskfagent…rtm.cpp:1032 `class hkpCollisionDispatcher* dispatcher; float tolerance;` | dispatcher @0, tolerance @4; **size 8** |
| ParticleSystemState (G178:10, G178:13) | hkpspheretriangleagent.cpp:280 / rtm twin `struct Info {...} m_info;` | m_info @12352 size 12; **size 12368** (see below) |
| ScalarScratch (G179:22) | hkpconvexlistagent_rtm_variant.cpp:1079 four `union {...} first/a/b/last;` + `float radius;` | first @0, a @4, radius @8, b @12, last @16; **size 20** |
| Scratch (G192:18) | hkpconvexlistagent3.cpp:1091 local struct: `stamp` + `union {...} shapeEnd;` + `union {...} outcome;` | stamp @0, shapeEnd @4, outcome @8; **size 12** |

**ParticleSystemState 12368 vs the audit's 12364 (flagged for the
parent / re-audit).** The audit's derivation ("Info = 12 B … 12352 →
12364") adds Info's bytes without tail rounding. In-file: the
struct's alignment is 16 — canon hkVector4q (hkpspheretriangleagent
.cpp:222) holds an `__m128 m_vComponents;` member, SpawnedParticle
(3× hkVector4q) is align 16, and m_3020 lands @0x3020 = 12320. MSVC
therefore rounds 12352 + 12 = 12364 up to **12368**. Info = 12 itself
is confirmed (§4): its field-name offsets 0x3040–0x304b span exactly
12 bytes. No uniform MSVC rule yields both align 16 (which the
audit's own propagation check relies on for this file's vector
types) and a non-multiple-of-16 size.

Census proof (extended classifier, extractor-enforced, exit non-zero
on any mismatch): `CENSUS_TOTAL found=21074 landed=21074 held=0`;
21064 (FIX census) + 10 (fourth class) = 21,074 ✓; per-block
reconciliation 1,761/1,761 blocks.

## 2. Residual holds resolved (audit item 5 / brief item 2)

The FIX's stated reason ("not defined in any of the 53 canon files")
was wrong for every item below; each was verified in-file by me
before landing:

(a) **Enums at 4.** `enum CollisionShapeType` at
hkppredgskfagent…rtm.cpp:438 and hkpagent1nmachine_gs_nogs_variant
.cpp:2154; `enum hkpShapeType` at hkpiterativelinearcastagent…
rtm_variant.cpp:1169 — all plain enums defined earlier in the same
files as their fields. Their bodies failed the emitted-enum parse
(enumerator values are name references, e.g.
`HK_FIRST_SHAPE_TYPE = HK_SHAPE_SPHERE`), so the names never reached
the type resolver. The extractor now collects every enum *name*
defined in a canon file for sizing (emission list unchanged: 3 enums
/ 8 values). Landed: IntegerPair (G174:25 and G194:12) **8**;
ShapeInheritance (G187:3) **8**; AgentEntry **32** (types @0/@4,
hkBool @8, AgentFuncs 20 @12); Agent3Entry **80** (Agent3Funcs 64
@16, align 16). 14 held fields + their knock-ons cleared.

(b) **Constant-expression array lengths.** `parse_dim` now evaluates
constant expressions over hex/dec literals and in-file constants via
the existing expression evaluator. S_00d42d60_Dispatcher (G186:23,
hkptransformagent.cpp:214): `char unk5a0[0x9ac - 0x5a0]` = 1036 @1440
(the field names themselves confirm @0x5A0 → next @0x9AC);
m_agent2Funcs[64] @2476; struct **3756**, align 4. No other
expression-length field in the slice changed value (semantic diff,
§5).

(c) **hkArray (G167:15).** hkArray's template body is in the same
file (hkpbvtreeagent_gs…cpp:1431): members `T* m_data; int m_size;
int m_capacityAndFlags;` — layout 12/4 independent of T. The template
resolver now also uses the template's own block layout when it is
already determined without the argument (the one-member-wrapper rule
is tried first, unchanged). hkpBvTreeAgent: base hkpCollisionAgent 8,
m_collisionPartners 12 @8, m_cachedAabb (hkAabb = 2× hkVector4 in
that file, 32/16) @32 → **64**, align 16.

(d) **ContactDataPhysicsMaterial (G194:12).** Defined in-file
(hkpagent1nmachine_gs_nogs_variant.cpp:2500) as
`__declspec(align(16)) class ContactDataPhysicsMaterial : public
PhysicsMaterial`, but PhysicsMaterial (line 2494) has **two** bases
(`ContactImpulseInfo, hkContactPointMaterial`) and the old
single-base grammar matched no block for it at all. The block
grammar now accepts several plain bases (MSVC multiple inheritance,
bases laid out in declaration order); scoped/template bases still
leave a block unparsed, as before. Derivation: ContactImpulseInfo 4
(hkReal) @0 + hkContactPointMaterial 4 @4 + hkReal m_uiUserData @8 →
PhysicsMaterial 12; ContactDataPhysicsMaterial = base 12 +
UserData m_aiContactData[7] (in-file typedef hkUint32) 28 @12 → 40,
align 16 → **48**. CollisionCacheState (G194:12): m_kProperties 48
@48 → **96**; its container CollisionContactResults grows by the
same 48 (12352 → 12400; previously it had silently used the other
file's 48-byte CollisionCacheState through the global fallback).

(e) **Remaining hold — verified genuine.** S_00d43030_Symmetric
(G186:23): canon `template <class AGENT> struct
S_00d43030_Symmetric : AGENT` — the base is the template parameter,
size instantiation-dependent. It is now the **only** size-−1 struct
(0 fields offset −1 slice-wide).

Side effect of the multiple-base grammar (canon-true, listed for the
re-audit): seven blocks whose headers carry several plain bases
previously matched no block and now land, all trace-selected in
their rows — G170:14: FilterS 16, CollisionFilter 16,
S_00d43dc0_CollisionFilter 16; G194:10 and G194:12:
S_00da40e0_Filter 16, Filter1n 16 (e.g. canon
`struct S_00da40e0_Filter : S_00da40e0_FilterHolder,
S_00da40e0_ShapeCollectionFilter`). Structs 1,754 → **1,761**.

## 3. Align metadata (audit item 3 / brief item 3)

CollisionCacheState (G186:23, hkptransformagent.cpp:915): align
**4 → 16**, size 48 and every field offset unchanged. Mechanism:
same-file resolution now uses the definition nearest *preceding*
the referencing block (these canon files concatenate variant
sections that redefine a name; the old first-definition-wins rule
took the 4-float FourFloatVector at line 244, while the definition
in scope at line 915 is the `struct __declspec(align(16))
FourFloatVector { __m128 ... }` at line 849 — the very block the row
selects and lands at align 16). Propagation: its one embedding
struct Output (same row) now also records align 16 (size 12368
unchanged; m_fTimeOfImpact @12320 is 16-aligned, as the audit
noted). The semantic diff (§5) shows no other struct's layout
changed from the resolution-rule change.

## 4. Bitfield packing (mechanism required by §1's Info = 12)

Found while verifying Info: the extractor laid each bitfield out as
a full field, so NibblePair was 2, not 1. MSVC allocation is now
implemented (consecutive bitfields of one declared type share
allocation units of the type's size; a non-fitting bitfield starts
a new unit; zero-width forces a boundary). All slice instances are
paired 4-bit `unsigned char` fields in 13 blocks (NibblePair,
DimNibbles, Features, FUN_00d2eb50_nib, S00d44fd0_Nib, Buffer_d3b260's
direct pair, …): those blocks go 2 → 1; knock-ons are absorbed
except ConvexFeaturePairCache (G186:23) 14 → 12 (m_features 2→1 at
@10, m_auiShapeKeys @12→@11) and Info 14 → 12 in both sphere-triangle
files. Simplex (×3 files) and FUN_00d2eb50_cls / S00d44fd0_Cache
change only the nibble member's recorded size; their totals are
unchanged. This corrects pre-FIX2 landed values, so it is listed
explicitly for the re-audit rather than folded in silently.

## 5. Semantic diff vs 75c651a (my own comparison, idx-renumber-proof)

Keyed by (file, name, occurrence): 0 structs removed, 7 added (§2e),
37 changed — every one accounted for above: §1 (6 structs +
ContactWorkspace), §2 (IntegerPair ×2, ShapeInheritance, AgentEntry,
Agent3Entry, S_00d42d60_Dispatcher, hkpBvTreeAgent,
CollisionCacheState (G194:12), CollisionContactResults), §3
(CollisionCacheState (G186:23) align, Output align), §4 (13 bitfield
blocks + Info ×2 + ConvexFeaturePairCache (G186:23) + absorbed
containers). Globals byte-identical (357); enums byte-identical
(3 / 8). Element totals: 21,074 fields + 1,761 structs + 357 globals
+ 3 enums + 8 enum values = **23,203** (FIX claimed 23,186).

Per-row changes (structs / fields / known-offset / size-−1):
G167:15 5/11→11 known, size-−1 1→0; G170:14 structs 104→107;
G172:8 fields 83→84; G174:25 fields 108→109, known 106→109, size-−1
1→0; G178:10 fields 127→128; G178:13 fields 218→219; G179:22 fields
436→440; G186:23 known 3662→3664, size-−1 2→1; G187:3 known 226→236,
size-−1 3→0; G192:18 fields 302→304; G194:10 structs 34→36;
G194:12 structs 52→54, known 1623→1626, size-−1 2→0. All other rows
unchanged.

## 6. Draft STATUS correction

A CORRECTION 2 section is appended to
~/workspace/openfallout3/S2-DATALAYOUT-S6A-DRAFT-STATUS.md (all
original and FIX-correction text preserved): the fourth drop class,
the ParticleSystemState 12368 derivation, the hold-reason
corrections (the "not defined in any of the 53 canon files" phrasing
was wrong), the align fix, the bitfield and multiple-base
mechanisms, and the recounted census/holds (21,074 found = landed,
0 dropped; holds 0 offset-−1 / 1 size-−1; 23,203 elements).

## 7. Tests

`cargo test -p fo3_physics` (flock -w 1800
~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR under the lane scratch, toolchain 1.99.1):
**49 passed, 0 failed** (46 lib + 1 + 2; FIX: 48). The manifest test
walks the new extract_out.txt and asserts every per-struct field
count and every field/global/enum element. New literal test
`nested_declarator_literals` asserts PointResult 32 (m_vHitNormal
@0/16), ContactWorkspace 128, F3CollisionInputPrefix9cc920 8
(dispatcher @0, tolerance @4), IntegerPair 8, ScalarScratch 20
(5 fields; found by layout signature because its port-side name is
blanked by the pre-existing display rule), ParticleSystemState
12368 with m_info @12352 size 12.
**Warnings in touched files: 0** (havok_filescope_data.rs, lib.rs —
verified on a forced recompile; all warnings in the run are
pre-existing in untouched files: mopp/, stdcall_noops.rs, fo3_esm,
fo3_gamebryo_core).
Reproducibility: extractor re-run reproduces extract_out.txt
byte-identically (md5 `3701a17073ecd70a7aac372a7da748ed`); generator
re-run reproduces havok_filescope_data.rs byte-identically
(md5 `f3121ef534abf0f873d67b57adf197bf`). Decompiler identifiers in
the generated module: 0 hits (grep-verified); synthetic nested type
names are descriptive (parent_field_NestedStruct/NestedUnion).

## 8. Files

- Commit on branch `datalayout-s6a-draft` (on top of 75c651a, local
  only): tools-datalayout-s6a/extract_filescope.py (nested
  declarators + elaborated specifiers in grammar and census,
  bitfield allocation, constant-expression dimensions, enum-name
  sizing, argument-independent template resolution, multiple plain
  bases, nearest-preceding same-file resolution),
  tools-datalayout-s6a/extract_out.txt (regenerated),
  tools-datalayout-s6a/gen_port.py (nested-declarator literal test),
  crates/fo3_physics/src/havok_filescope_data.rs (regenerated).
- CORRECTION 2 appended to S2-DATALAYOUT-S6A-DRAFT-STATUS.md.
- This STATUS: ~/workspace/openfallout3/S2-DATALAYOUT-S6A-FIX2-STATUS.md.

## Open item for the parent / re-audit

ParticleSystemState = **12368** (this lane, MSVC align-16 tail
rounding) vs **12364** (RA-DATALAYOUT-S6A-2 and the FIX2 brief).
The discrepancy is documented with canon evidence in §1; if the
parent rules for 12364, the change would require dropping tail
rounding for align-16 structs, which would contradict the slice's
hkpSurfaceConstraintInfo = 64 adjudication (52 → 64 by the same
rounding rule).
