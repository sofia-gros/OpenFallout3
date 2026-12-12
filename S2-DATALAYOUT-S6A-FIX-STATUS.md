# S2-DATALAYOUT-S6A-FIX — STATUS (complete)

Lane: S2-DATALAYOUT-S6A-FIX (VM only, PC untouched — owner gaming, PC use banned).
Target: DL-S6a draft commit `e6f627a`, branch `datalayout-s6a-draft`,
worktree ~/workspace/openfallout3/step2-scratch-datalayout-s6a-draft/work.
Audit: RA-DATALAYOUT-S6A (34 PASS / 19 FAIL; extractor silently dropped
three classes of field declarations, 93 fields, ≥36 wrong struct sizes).
**Fix commit: `75c651a` on top of e6f627a, local only, no push.**
Exe MD5 asserted by the extractor: `cca1519163124089e768cfe336c416a5` ✓.

## Result in one paragraph

All three dropped classes now land, plus three further drop mechanisms
found and fixed while re-diffing (see §2). A text-level field census —
the completeness check whose absence caused the defect — now runs over
every selected block and reconciles **exactly: 21,064 declarations
found = 21,064 landed + 0 held**. 127 previously dropped fields landed;
no previously landed field was removed; all 19 audit FAIL rows now
match the audit's canon-derived values. Residual holds shrank from
113 offset-−1 fields / 38 size-−1 structs to **19 / 9**, every one a
named record with a specific in-file reason (§5). One PASS-row element
changed against the audit's own spot-check value — hkpSurfaceConstraintInfo
52 → 64 — for a canon reason documented in §4; it needs the parent's /
re-audit's attention because it also corrects a draft literal test.

## 1. Grammar changes (tools-datalayout-s6a/extract_filescope.py)

The three audit classes:

1. **Multi-dimensional arrays** — the declarator grammar now takes a
   sequence of `[...]` dimensions and lands the field with the product
   (`agent2Types[32][32]` → array_len 1024). Typedef array multipliers
   take the same product form.
2. **Hex array lengths** — dimensions accept `0x…` literals
   (`char pad[0x10]` → 16). Dimension expressions that are a plain
   (possibly `::`-scoped) identifier resolve through a new per-file
   constant table built from every enum body in the file (named and
   anonymous, with expression evaluation and auto-increment) plus
   static-const integers: `m_kVertices[ConvexContactManifold::MAX_VERTICES]`
   → 16 (MAX_POINTS=4, MAX_VERTICES=MAX_POINTS*4 in-file),
   `m_bigBlockDataArray[BIG_BLOCKS_SLOTS]` → 128. Arithmetic-over-literal
   lengths keep the previous recorded-unknown behaviour (arr=None).
3. **Function-pointer members and `::`-scoped types** — statements are
   no longer skipped for containing `(` or `::`. A function-pointer
   declarator `TYPE (*name)(args)` (incl. calling-convention tokens,
   `int (__thiscall* GetValue)(...)`) lands as a 4-byte field whose
   recorded type is the declarator with the name removed. Scoped types
   resolve by last segment: in-file typedef first (the `hkAgent3::*Func`
   names are function-pointer typedefs → 4 bytes), then enum names
   (`hkAgent3::Symmetric` → 4), then block names with the existing
   same-file preference (`SegmentSegmentClosestPoint::VectorPairResult`).

Supporting changes the re-diff proved necessary:

4. **`__declspec(align(N))` preserved**: strip_declspec used to erase
   declspecs wholesale; it now converts `__declspec(align(N))` to a
   marker token applied at field level and at block level (both
   `struct __declspec(align(16)) Name` and `__declspec(align(16)) struct
   Name` forms). This is what makes Agent3Funcs 64 (audit's figure) —
   and hkVector4 align 16 (§4).
5. **Statement splitting**: a braced unit (method/constructor body) not
   followed by `;` is now flushed as its own statement. Previously the
   next field declaration was swallowed into the method's statement and
   dropped with it (e.g. `hkBool::m_bool` after three inline methods,
   ContactPointPair::m_kPoint after its constructor, Agent3Funcs'
   m_createFunc after its constructor, hkSimplexSolverInfo's
   m_supportPlanes[4] after an inline method). This also exposes
   virtual declarations that follow a constructor body, so two
   stand-in RefObj structs now correctly get a vptr (offsets +4).
6. **One-member template wrappers**: a single-parameter template whose
   in-file body is exactly one field of the parameter type
   (ValueWrapper<TYPE> { TYPE m_kStorage; }) resolves to its argument's
   size. Only previously-unresolvable types can change; pointer
   arguments already resolved to 4 by the existing rule and still do.
7. **`mutable` is stripped** as a cv-qualifier in type resolution
   (`mutable hkInt16` now sizes as hkInt16).
8. Keyword-skip ordering: `typedef` (and the other FIELD_SKIP forms)
   are checked **before** the fnptr pattern — an in-struct
   function-pointer *typedef* (`typedef int (*CreateFunc)(...)` inside
   S_00d44b00_Disp) is a type definition, not a field; an early version
   of this fix landed it as a phantom field and the re-diff caught it.

Reproducibility: extractor re-run reproduces extract_out.txt
byte-identically (md5 `5366883d5261c16b5d2b9da441e62f56`); generator
re-run reproduces havok_filescope_data.rs byte-identically
(md5 `442dc153ad5484f38d5c50caea1e30b9`).

## 2. Completeness proof (the census)

A census classifier independent of the field grammar counts field
declarations per selected block at text level (top-level statements;
nested definitions, methods/constructors, typedef/static/friend forms
excluded; each comma-separated declarator counts once; fnptr
declarators count once). The extractor emits a CENSUS line per
selected struct and a CENSUS_TOTAL line, and **exits non-zero if any
block fails to reconcile**:

```
CENSUS_TOTAL found=21064 landed=21064 held=0
```

found == landed + held exactly, per struct (1,754/1,754 blocks) and in
total. A declaration the grammar still cannot convert produces a named
HOLD line (block, field name, reason, statement text) in
extract_out.txt — with the current grammar there are **0** such holds;
the only remaining indeterminates are landed field records whose type
is not defined in the 53 canon files (offset −1, §5). Element totals:
21,064 fields + 1,754 structs + 357 globals + 3 enums + 8 enum values
= **23,186** (draft claimed 23,059).

## 3. Per-row re-diff (old e6f627a → fixed)

All 19 FAIL rows come clean; every audit worked example verified
against the new output: Dispatcher (G167:13/14) 3104, hkpCollisionDispatcher
(G170:14) 4472, Conversion (G168:19, G175:6) 20, FUN_00dacc70_vt
(G174:19/21) 20, hkpListAgent 16, TransformOutput 96, S_00d97360_Sector
512, Agent3Funcs 64, Agent3FunctionTable 64, FnTable 20, ScalarSolverData
336 → **384** (pair landed; VectorPairResult = 48 via the wrapper rule).
Globals and enums are byte-identical to the draft (357 / 3 / 8).

| row | before | structs | fields old→new | known-offset old→new | size−1 structs old→new |
|---|---|---:|---:|---:|---:|
| G166:5 | PASS | 4 | 16→17 | 16→17 | 0→0 |
| G167:13 | FAIL | 4 | 108→110 | 108→110 | 0→0 |
| G167:14 | FAIL | 5 | 117→119 | 117→119 | 0→0 |
| G167:15 | PASS | 5 | 11→11 | 7→9 | 3→1 |
| G168:19 | FAIL | 88 | 271→277 | 271→277 | 0→0 |
| G169:10 | FAIL | 10 | 29→30 | 29→30 | 0→0 |
| G170:14 | FAIL | 104 | 903→911 | 903→911 | 0→0 |
| G171:9 | PASS | 10 | 22→22 | 22→22 | 0→0 |
| G172:6 | PASS | 26 | 58→60 | 56→60 | 1→0 |
| G172:8 | FAIL | 31 | 82→83 | 82→83 | 0→0 |
| G173:9 | PASS | 70 | 229→230 | 229→230 | 0→0 |
| G174:9 | PASS | 57 | 243→243 | 243→243 | 0→0 |
| G174:11 | FAIL | 57 | 244→247 | 238→247 | 4→0 |
| G174:19 | FAIL | 19 | 62→70 | 62→70 | 0→0 |
| G174:21 | FAIL | 25 | 130→138 | 130→138 | 0→0 |
| G174:23 | PASS | 1 | 0→0 | 0→0 | 0→0 |
| G174:25 | FAIL | 35 | 101→108 | 66→106 | 11→1 |
| G175:6 | FAIL | 16 | 49→53 | 49→53 | 0→0 |
| G176:7 | PASS | 31 | 88→89 | 88→89 | 0→0 |
| G177:4 | PASS | 2 | 3→3 | 3→3 | 0→0 |
| G177:6 | PASS | 9 | 32→32 | 32→32 | 0→0 |
| G177:8 | PASS | 21 | 74→74 | 74→74 | 0→0 |
| G178:10 | FAIL | 39 | 125→127 | 125→127 | 0→0 |
| G178:13 | FAIL | 71 | 216→218 | 216→218 | 0→0 |
| G179:20 | PASS | 54 | 240→240 | 240→240 | 0→0 |
| G179:22 | PASS | 68 | 435→436 | 435→436 | 0→0 |
| G180:9 | FAIL | 61 | 691→700 | 691→700 | 0→0 |
| G181:6 | PASS | 31 | 89→89 | 89→89 | 0→0 |
| G182:8 | PASS | 36 | 80→81 | 80→81 | 0→0 |
| G183:21 | FAIL | 108 | 438→446 | 438→446 | 0→0 |
| G184:7 | PASS | 19 | 44→45 | 44→45 | 0→0 |
| G184:9 | PASS | 39 | 106→106 | 106→106 | 0→0 |
| G185:9 | PASS | 11 | 25→25 | 25→25 | 0→0 |
| G186:23 | FAIL | 108 | 3656→3664 | 3654→3662 | 2→2 |
| G187:3 | FAIL | 30 | 218→236 | 176→226 | 8→3 |
| G187:5 | PASS | 7 | 13→13 | 13→13 | 0→0 |
| G188:3 | PASS | 1 | 2→2 | 2→2 | 0→0 |
| G189:4 | PASS | 15 | 35→35 | 35→35 | 0→0 |
| G190:7 | PASS | 15 | 185→186 | 185→186 | 0→0 |
| G191:7 | PASS | 26 | 107→107 | 107→107 | 0→0 |
| G192:18 | PASS | 61 | 300→302 | 300→302 | 0→0 |
| G193:3 | PASS | 4 | 9→9 | 9→9 | 0→0 |
| G194:10 | PASS | 34 | 1574→1574 | 1574→1574 | 0→0 |
| G194:12 | FAIL | 52 | 1608→1626 | 1591→1623 | 7→2 |
| G194:16 | PASS | 18 | 317→317 | 317→317 | 0→0 |
| G195:5 | FAIL | 22 | 1634→1635 | 1634→1635 | 0→0 |
| G196:11 | PASS | 54 | 1879→1879 | 1874→1879 | 2→0 |
| G197:10 | PASS | 42 | 351→351 | 351→351 | 0→0 |
| G197:12 | PASS | 18 | 178→178 | 178→178 | 0→0 |
| G198:5 | PASS | 19 | 97→97 | 97→97 | 0→0 |
| G198:7 | PASS | 52 | 3368→3368 | 3368→3368 | 0→0 |
| G199:3 | PASS | 6 | 34→34 | 34→34 | 0→0 |
| G199:7 | PASS | 3 | 11→11 | 11→11 | 0→0 |

## 4. PASS-row changes (explicit list, per the brief's requirement 3)

No previously landed field changed value in place except through the
mechanisms below; every changed PASS-row struct is listed. All were
verified against the canon text individually.

**(a) Newly landed fields in the struct itself** (dropped by the old
statement splitter or the old grammar; the audit's census shared the
splitter defect, so its PASS verdicts missed these):
G166:5 hkSimplexSolverInfo +m_supportPlanes[4] (16→64);
G172:6 CollisionAgentContext +m_pCollisionDispatcher, ContactPointPair
+m_kPoint (8→48); G173:9 Vt +fn (fnptr, 64→68); G176:7 hkBool +m_bool
(0→1); G179:22 Agent +unk40 (size unchanged, absorbed by tail padding);
G182:8 CollisionSphereData +m_kSpheres; G184:7 SpawnedObject
+m_iElementCount; G190:7 SourceDispatch +GetValue (fnptr member);
G192:18 hkpAgent3FuncsD331 +m_pCreateFunc, CollisionState +vector0
(96→112, with LargeOutput/Output/FUN_00d33670 knock-ons).

**(b) Canon `__declspec(align(16))` now honored** (block-level on the
vector/matrix stand-ins in these files, or member-level): alignment
4→16, sizes unchanged except tail padding. G172:6 CapsuleMat3,
CapsuleTransform; G173:9 Mat4, Xf, ContactMatrix, PlainMatrix,
AlignedPairData, Result, OutputA, OutputB, Locals, Rows, NativeMat3,
NativeTransform; G174:9 GskOutputF3, GskTmp, ContactPointPairF3
(40→48 tail padding); G176:7 SphCap_TransformF, Group1, Group2,
hkMatrix3, hkRotation, hkTransform, hkpCapsuleShape,
ClosestPointLineSegResult; G177:8 Vec_9c9910; G184:9 S_00d374f0_Ray,
NativeMat3, NativeTransform; G187:5 ContactOps; G192:18 Transform,
Contact, Basis, Context, ProcessInput (align only, size 0/64
unchanged), CacheState (28→32 tail padding via FourFloatVector align);
G197:10 Workspace, hkMatrix3, hkRotation, hkTransform,
hkpGskManifoldWork; G197:12 SeparatingNormal.

**(c) vptr exposed by the statement-split fix**: G181:6
S_00d37e60_RefObj (virtual destructor follows the constructor body;
4→8, derived S_00d37e60_Agent / TriAgent / TriAgent2 /
hkpMultiSphereTriangleAgent +4 knock-ons); G185:9 S_00d42790_RefObj
(`virtual void v00() = 0;` after the constructor body; 4→8, derived
S_00d42790_Agent and FUN_00d42790 knock-ons).

**(d) Previously-held elements now determined**: G167:15
hkReferencedObject (−1→4, `mutable` resolution) and hkMemory (−1→2584,
BIG_BLOCKS_SLOTS=128 from an in-file anonymous enum); G196:11 StepTimes
(−1→16) and PairContext (−1→96) via the ValueWrapper rule.

**(e) The one conflict — hkpSurfaceConstraintInfo 52 → 64 (G166:5).**
The audit spot-checked 52 ✓, but that value was produced by the
audit's own parser, which strips `__declspec` exactly like the draft's.
The canon text (hkdisplaycapsule.cpp:1177) declares hkVector4's first
member as `__declspec(align(16)) hkReal x;`; under the slice's 32-bit
MSVC rules that makes hkVector4's alignment 16 and this struct's size
64 (all 7 field offsets are unchanged: 0/16/32/36/40/44/48). The
identical mechanism is required for the audit's own canon-derived
Agent3Funcs = 64 (51 bytes of members, align(16) on the first field),
so no uniform rule yields both 52 and 64; I kept the uniform MSVC
rule and corrected the generated literal test to 64 / align 16. If
the parent rules the other way, the single change is to drop the
field-level align marker — Agent3Funcs/Agent3FunctionTable would then
land at 52 instead of the audit's 64. Flagged for re-audit.

FAIL-row structs whose landed elements changed beyond the audit's
named drops are all knock-ons of the same mechanisms (bases/embedded
structs of the corrected dispatchers, hkReferencedObject vptr in
G174:25/G187:3/G194:12, the GskAgentInput base growth in G174:25 —
24→112 via CollisionAgentContext −1→80 and hkStepInfo resolution —
and G174:25's GskAgentInput m_pStepInfo field itself, which the audit
did not name but which the census proves is a canon declaration).

## 5. Residual holds (named, with reasons)

9 structs remain size −1 and 19 fields offset −1 (draft: 38 / 113).
Every one is a landed, named field record; the indeterminacy is a type
not defined in any of the 53 canon files:
- hkpShapeType / CollisionShapeType (header enums): G187:3
  ShapeInheritance, AgentEntry, Agent3Entry; G174:25 + G194:12
  IntegerPair.
- ContactDataPhysicsMaterial: G194:12 CollisionCacheState.
- hkArray<hkpBvAgentEntryInfo> (template, not a one-member wrapper)
  and its knock-on hkAabb offset: G167:15 hkpBvTreeAgent.
- S_00d42d60_Dispatcher (G186:23): one expression-length array
  (`char unk5a0`, arr recorded 0) ahead of landed fields.
- S_00d43030_Symmetric (G186:23): base name `AGENT` has no block in
  the file (pre-existing scoped/unresolved-base hold).
No HOLD lines were emitted (held=0): no declaration failed to convert.

## 6. Draft STATUS corrections

Appended a CORRECTION section to S2-DATALAYOUT-S6A-DRAFT-STATUS.md
(original text preserved): the false G167:14 "1056; includes the
agent2Types/agent3Types fields" claim → Dispatcher 3104 with the field
offsets; G167:13's "1056 bytes" → 3104; the hkpSurfaceConstraintInfo
literal 52 → 64 with the canon citation; hold counts 113/38 → 19/9;
element census 23,059 → 23,186; test count 47 → 48; new md5s.

## 7. Tests

`cargo test -p fo3_physics` (flock -w 1800 ~/workspace/.cargo-build.lock,
CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under the lane scratch):
**48 passed, 0 failed** (45 lib + 1 + 2 doc/bin targets; draft: 47).
The manifest test walks the new extract_out.txt and asserts every
per-struct field count and every field/global/enum element — the new
fields are covered by it automatically. Literal tests: hkpSurfaceConstraintInfo
updated (64, align 16, offsets unchanged), Dispatcher literal added
(3104; agent2Types 1024 @416, agent3Types 1024 @1440, agents 640 @2464),
ShapeBuffer and hkpStatus literals unchanged and passing.
**Warnings in touched files: 0** (havok_filescope_data.rs, lib.rs);
the run's warnings are all pre-existing in untouched files
(mopp/, stdcall_noops.rs, fo3_esm, fo3_gamebryo_core), as in the draft.

## 8. Files

- Commit `75c651a` (branch datalayout-s6a-draft, local only):
  tools-datalayout-s6a/extract_filescope.py (grammar + census),
  tools-datalayout-s6a/extract_out.txt (regenerated),
  tools-datalayout-s6a/gen_port.py (literal tests),
  crates/fo3_physics/src/havok_filescope_data.rs (regenerated).
- Correction appended to ~/workspace/openfallout3/S2-DATALAYOUT-S6A-DRAFT-STATUS.md.
- Scratch (diff tooling, baseline copies): ~/workspace/openfallout3/s6a-fix-scratch/.
