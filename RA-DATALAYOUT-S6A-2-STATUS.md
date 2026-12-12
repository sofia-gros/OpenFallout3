# RA-DATALAYOUT-S6A-2 — STATUS (confirmation re-audit of the S6a FIX, READ-ONLY, VM-only)

Lane: RA-DATALAYOUT-S6A-2. Target: FIX commit `75c651a` on branch
`datalayout-s6a-draft` (on top of draft `e6f627a`), worktree
~/workspace/openfallout3/step2-scratch-datalayout-s6a-draft/work.
Canon: f3_decomp @ f5bac1b ✓ (git log verified). Exe MD5
`cca1519163124089e768cfe336c416a5` ✓ (asserted in extract_out header;
no binary-side check was needed for any verdict below — all disputes
resolved from canon text + MSVC layout rules).
No code/ledger/draft modified. PC untouched.
Scratch: ~/workspace/openfallout3/ra-s6a2-scratch/ (my_census_layout.py —
written fresh for this audit; neither the FIX lane's census/extractor
code nor the first audit's my_extract.py was reused).

## HEADLINE VERDICT: NOT fully audit-clean — 2 items FAIL in part

The FIX is real and large: all 19 audit-1 FAIL rows' named defects are
fixed, the hkpSurfaceConstraintInfo change to 64 is CORRECT (item 3),
the PASS-row diff is exactly the claimed mechanisms (item 4), and the
draft-STATUS correction is accurate (item 6). But my independent census
found a **fourth dropped-field class** the FIX extractor *and* its new
census both miss (they reconcile because they share the blind spot —
the same failure pattern as the original draft), affecting 6 structs /
5 rows plus one knock-on; and most residual "holds" are not genuinely
indeterminable — their types are defined in the same canon files, and
the FIX's stated reason for them is factually wrong (item 5).

## Item 1 — the 19 previously FAILed rows now match canon: PASS (as scoped)

Every brief spot value verified in the new extract_out.txt against the
audit-1 canon figures: Dispatcher (G167:13 and G167:14) **3104** ✓,
hkpCollisionDispatcher (G170:14) **4472** ✓, Conversion (G168:19,
G175:6) **20** ✓, hkpListAgent **16** ✓, TransformOutput **96** ✓,
Agent3Funcs **64** ✓, Agent3FunctionTable **64** ✓, S_00d97360_Sector
**512** ✓, FnTable **20** ✓. The generated literal tests assert the
same (gen_port.py dispatcher_literals: agent2Types 1024 @416,
agent3Types 1024 @1440, agents 640 @2464). Caveat carried to item 2:
four of these rows (G172:8, G174:25, G178:10, G178:13) contain *other*
structs hit by the fourth drop class, so the rows are not wholly clean.

## Item 2 — my own text-level census: FAIL (10 fields dropped, 6 structs)

My census (fresh code: brace-matched definition finder, top-level
statement splitter, declarator counter) over all 1,754 selected blocks.
Duplicate-name definitions (5 structs) were resolved individually: in
every case the landed field count matches exactly one canon candidate
body (FUN_00d2def0_cls → the empty shell body; CommandTimingEntry,
FUN_00d33670, Input, FourFloatVector → their later bodies), so the
extractor's selection is consistent with canon throughout.
Adjusted totals: **mine 21,074 declarations found vs 21,064 landed —
10 dropped, 0 extra**. The FIX census reports found=landed for the
affected structs (e.g. `CENSUS struct=856 … found=1 landed=1`), proving
its classifier shares the extractor's blind spot.

The fourth drop class: **declarators that follow a nested type
definition** (`union {…} name;`, `struct {…} name;`,
`struct Info {…} m_info;`) and **fields with an elaborated type
specifier** (`class T* name;`). All verified directly in canon:

| struct (row) | dropped field(s) | landed size | correct size |
|---|---|---|---|
| PointResult (G172:8) | `struct {float x,y,z,w} m_vHitNormal;` | 16 | **32** (all 4 landed float offsets shift +16) |
| ContactWorkspace (G172:8) | knock-on: `results[3]` of PointResult 48→96 | 80 | **128** |
| F3CollisionInputPrefix9cc920 (G174:25) | `class hkpCollisionDispatcher* dispatcher;` | 4 | **8** (tolerance @0→@4) |
| ParticleSystemState (G178:10) | `struct Info {…} m_info;` (Info = 12 B, offsets in its field names 0x3040–0x304b confirm) | 12352 | **12364** |
| ParticleSystemState (G178:13) | same | 12352 | **12364** |
| ScalarScratch (G179:22) | 4 named anonymous-union members `first/a/b/last` (4 B each) | 4 | **20** |
| Scratch (G192:18) | named anonymous unions `shapeEnd`, `outcome` (4 B each) | 4 | **12** |

Note: G179:22 and G192:18 were PASS in audit 1 — this class escaped
both prior passes (audit 1's census evidently shared it too).
Corrective fix is small and mechanical: accept a declarator list after
a nested definition's closing brace, and accept `class`/`struct`
elaborated specifiers as field types; the census classifier must be
fixed by the same change or it will keep certifying the drop.

## Item 3 — hkpSurfaceConstraintInfo adjudication: FIX is right, size = 64

Derivation from canon (hkdisplaycapsule.cpp, file of row G166:5):
- Line 1153 `class hkVector4`, first data member line 1177:
  `__declspec(align(16)) hkReal x;` (then y/z/w plain hkReal).
- MSVC rule: `__declspec(align(16))` on a member raises that member's
  alignment to 16 and the containing struct's alignment to 16.
  hkVector4: x@0, y@4, z@8, w@12, size 16, **align 16** (size unchanged,
  align is what moves).
- hkpSurfaceConstraintInfo (line 1350): hkVector4 m_plane @0 (16),
  hkVector4 m_velocity @16 (16), hkReal ×4 + int @32/36/40/44/48 →
  end 52; struct align = 16 → size = round_up(52, 16) = **64**, all 7
  field offsets exactly as landed (0/16/32/36/40/44/48) ✓.
- The first audit's 52 came from a parser that strips `__declspec`
  wholesale — the same stripping the draft's extractor did; two
  strippers agreeing is not independent evidence.
- Consistency proof: Agent3Funcs (file of G187:3), canon line 1473
  `__declspec(align(16)) hkAgent3::CreateFunc m_createFunc;` — the
  identical member-level mechanism on the first field; 12 fnptr (48 B)
  + 3 bool = 51 → align 16 → 64, the figure audit 1 itself derived and
  the brief instructed me to spot-verify. No uniform MSVC rule yields
  Agent3Funcs 64 and hkpSurfaceConstraintInfo 52. **The declspec-
  preserving parser behaviour is the correct one.**
- Design cross-check: Havok's hkVector4 is a 16-byte-aligned SIMD type
  across the SDK; a 52-byte stride would misalign m_plane in any array
  of hkpSurfaceConstraintInfo. In slice files where hkVector4's body is
  the `__m128` form it lands align 16 naturally.

Consequences for other hkVector4/align-16 containers: I ran a
propagation check over all 1,754 landed structs — every struct
containing a member whose (same-file) type has align 16 has align 16
recorded and 16-aligned member offsets, with **one metadata-only
exception**: CollisionCacheState (G186:23, hkptransformagent.cpp:915)
records align 4 although its first member is the align-16
FourFloatVector; strict MSVC gives align 16. No size/offset
consequence: its size is 48 under either alignment (members end at
46), m_vSeparatingNormal sits @0, and its one embedding
(Output.m_fTimeOfImpact @12320) is 16-aligned. The FIX §4(b) list is
otherwise complete — no other size changes the align rule should have
caused. (File 33's own hkVector4 landing align 4 is that file's
4-float body under the same-file rule, not a propagation miss.)

## Item 4 — the 34 previously PASSed rows: PASS

Element-level diff of extract_out.txt e6f627a → 75c651a (my own diff,
not the FIX's table): **0 fields removed; exactly 127 fields added**;
globals byte-identical (357); enums byte-identical (3/8). 754 in-place
field changes, all classified: 685 offset-only shifts (inserted fields,
vptr exposure, align padding) and 69 size changes, every one traceable
to the FIX's named mechanisms — previously-held fields resolved by the
ValueWrapper / hkPadSpu one-member-wrapper rules, enum-constant array
lengths (arr 0→256 etc.), `mutable` resolution, embedded-struct growth
from the align/fnptr fixes (CollisionState 96→112, CacheState 28→32,
hkContactPoint 16→32, DispatchEntry element 16→20), and
Agent3Entry.m_funcs' bogus draft size 3→64. No type-string changes, no
unexplained edits. This matches FIX §4 (a)–(e) exactly.

## Item 5 — residual holds (19 offset −1 / 9 size −1): FAIL in part

Counts verified exact: 19 fields offset −1, 9 structs size −1 ✓.
But the named reasons do not hold up. Only **one** hold is fully
genuine: S_00d43030_Symmetric (G186:23) — canon
`template <class AGENT> struct S_00d43030_Symmetric : AGENT`, base is a
template parameter, size instantiation-dependent ✓.

Determinable from the same canon files, contrary to FIX §5's
"a type not defined in any of the 53 canon files":
- **hkpShapeType / CollisionShapeType (14 of the 19 fields; structs
  IntegerPair ×2 [G174:25, G194:12], ShapeInheritance, AgentEntry,
  Agent3Entry [G187:3])**: both are plain enums defined *earlier in
  the same files* (hkppredgskfagent…rtm.cpp:438; hkpagent1nmachine_gs_
  nogs_variant.cpp:2154; hkpiterativelinearcastagent…rtm_variant.cpp:
  1169). MSVC enum = 4 B, and the slice itself lands other enum fields
  at 4 (hkpStatus, MemoryState). IntegerPair = 8; AgentEntry/Agent3Entry
  then close too (their remaining held fields are knock-ons with sizes
  already recorded: hkBool 1, AgentFuncs 20, Agent3Funcs 64). The
  extractor evidently resolves only row-landed enums — a grammar
  limitation, not indeterminacy.
- **S_00d42d60_Dispatcher (G186:23)**: `char unk5a0[0x9ac - 0x5a0]` is
  literal arithmetic = 1036; the field names themselves confirm the
  offsets (unk5a0 @0x5A0, next field @0x9AC). Fully determinable:
  size 3756, m_agent2Funcs @2476.
- **hkArray<hkpBvAgentEntryInfo> / m_cachedAabb (G167:15)** and
  **ContactDataPhysicsMaterial (G194:12)**: hkArray's template body is
  in the same file (hkpbvtreeagent_gs…cpp:1431; hkArray stand-ins land
  at 12 in other files) and ContactDataPhysicsMaterial is defined in
  the same file (hkpagent1nmachine_gs_nogs_variant.cpp:2500) — the
  stated reason is wrong for both; I did not fully derive their sizes
  (template instantiation / base-class chain), so I classify these two
  as "reason misstated, determinability arguable", not as proven
  determinable.

These rows remain *partial* (landed elements correct, held elements
named) — but they should be recorded as extractor limitations with
correct reasons, not as genuine indeterminacy.

## Item 6 — draft-STATUS correction section: PASS

Read in full against the artefacts: original text preserved (the
original "size 52" test claim still stands above the CORRECTION
heading); every corrected claim checks out — Dispatcher 3104 with the
416/1024@416/1024@1440/640@2464 breakdown ✓, G167:13 1056→3104 ✓,
hkpSurfaceConstraintInfo 52→64 with the hkdisplaycapsule.cpp:1177
citation ✓ (and per item 3 the correction is substantively right),
hold counts 113/38 → 19/9 ✓ as counts, census 23,059 → 23,186 ✓
(21,064 + 1,754 + 357 + 3 + 8 = 23,186), md5s match the committed
files exactly (extract_out `5366883d5261c16b5d2b9da441e62f56`,
havok_filescope_data.rs `442dc153ad5484f38d5c50caea1e30b9`) ✓.
One inherited inaccuracy: the correction's hold-reason summary repeats
§5's "not defined in the 53 canon files" phrasing (item 5).

## Tests

No cargo/rustc exists on this VM shell (same limitation audit 1 hit),
so the FIX's "48 passed" is unverified by me. Supporting evidence:
both artefact md5s match the FIX's claimed values, and gen_port.py's
literal tests assert the adjudicated values (surface_constraint_info:
size 64, align 16, offsets 0/16/32/36/40/44/48; dispatcher: 3104 with
the table offsets). The manifest test binds manifest ↔ extractor
output only — as audit 1 noted, it cannot catch extractor ↔ canon
drops, and item 2 is exactly such a drop.

## Overall verdict

**DL-S6a's 53 rows are NOT yet fully audit-clean.** What is settled:
all 19 audit-1 FAIL rows' named defects are fixed and canon-true;
hkpSurfaceConstraintInfo = 64 is correct and audit 1's 52 is
superseded; the 34 PASS rows changed only by the claimed mechanisms;
the correction record is honest. What remains, all small and
mechanical: (i) the fourth drop class — 10 fields in 6 structs
(PointResult + ContactWorkspace knock-on, F3CollisionInputPrefix9cc920,
ParticleSystemState ×2, ScalarScratch, Scratch) across rows G172:8,
G174:25, G178:10, G178:13, G179:22, G192:18, with the census classifier
needing the same fix or it will re-certify the drop; (ii) the
determinable holds (enum-typed fields in G174:25/G187:3/G194:12,
unk5a0 in G186:23) either landed or re-reasoned — only
S_00d43030_Symmetric is a verified genuine hold; (iii) one align
metadata value (CollisionCacheState, G186:23: 4 → 16, no layout
consequence). Rows G167:15 and G194:12 additionally carry the
misstated-reason holds of item 5. No other rows are implicated: the
remaining 43 rows are clean as landed, including their partial-row
holds from audit 1 (trace-only constants), which I did not disturb.
