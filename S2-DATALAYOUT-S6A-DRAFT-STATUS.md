# S2-DATALAYOUT-S6A-DRAFT — STATUS (finisher-ready)

Lane: S2-DATALAYOUT-S6A-DRAFT (VM only, PC untouched — owner gaming, PC builds/tests banned).
Exe MD5 asserted: `cca1519163124089e768cfe336c416a5` ✓ (~/workspace/openfallout3/p12-3-scratch/Fallout3.exe).
Worktree: ~/workspace/openfallout3/step2-scratch-datalayout-s6a-draft/work, branch `datalayout-s6a-draft`, base da77641, **commit e6f627a** (local only, no push).
Canon tree: ~/workspace/openfallout3/f3_decomp (same as S2/S3/S5).

## Membership — DL-S6a definition (stated BEFORE landing, per brief)

SPEC §5 slice plan splits DL-S6 FILESCOPE-GENERIC (88) by ledger block:
a) G166–G199 named-file rows, b) G302–G312 series, c) staging/other.
**DL-S6a = block (a): the G166–G199 rows of final_groups.json DL-FILESCOPE-GENERIC.**

S6a membership (53 rows, in final_groups.json order):
G166:5, G167:13, G167:14, G167:15, G168:19, G169:10, G170:14, G171:9,
G172:6, G172:8, G173:9, G174:9, G174:11, G174:19, G174:21, G174:23,
G174:25, G175:6, G176:7, G177:4, G177:6, G177:8, G178:10, G178:13,
G179:20, G179:22, G180:9, G181:6, G182:8, G183:21, G184:7, G184:9,
G185:9, G186:23, G187:3, G187:5, G188:3, G189:4, G190:7, G191:7,
G192:18, G193:3, G194:10, G194:12, G194:16, G195:5, G196:11,
G197:10, G197:12, G198:5, G198:7, G199:3, G199:7.

## Reconciliation arithmetic (group total 88)
- final_groups.json DL-FILESCOPE-GENERIC = 87 group rows; + residual DL-RESIDUAL row G349:409 (named in the brief as part of the group total) = **88** ✓ (SPEC §1 table count for DL-FILESCOPE-GENERIC is also 88).
- S6a (this lane, G166–G199) = **53**
- S6b (G302–G312) = **23** (G302:9, G302:14, G302:17, G302:19, G302:43, G302:45, G303:3, G304:3, G304:5, G305:5, G305:8, G306:4, G306:7, G307:4, G308:4, G308:41, G308:43, G309:3, G310:9, G310:12, G311:8, G312:3, G312:22)
- S6c (staging/other) = **12** (G083:5, G083:6, G091:17, G345:99, G345:101, G345:210, G345:308, G345:349, G345:410, S021:515, S022:498 = 11 group rows + residual G349:409 = 12)
- 53 + 23 + 12 = **88** ✓ — no row is in two sub-slices.

## Deliverables (all in commit e6f627a)
- Extractor: `tools-datalayout-s6a/extract_filescope.py` — MD5-asserts the exe, parses the PE section table itself, parses the struct/class/union blocks of each row's canon decomp file (SPEC §2.1 source (a)), computes field offsets/sizes under 32-bit MSVC layout rules (vptr first when polymorphic, base subobject at 0, natural alignment; unions = all fields at 0, size = max member). Grammar lessons applied from the start (S5 FIX/RA-2): plain AND access-specifier inheritance accepted (`: Base`, `: public Base`); scoped bases (`: ns::Base`) stay unparsed (last-component resolution demonstrably produces wrong sizes); expression-length arrays recorded as unknown-size fields (offset −1) instead of being dropped; access labels riding on a field statement (`private: hkReal x;`) are stripped, not treated as skippable statements (this defect initially mis-sized hkVector4 as 12 and was caught by the hkpSurfaceConstraintInfo spot check: 44 → correct 52).
- Type resolution is **same-file preferred** with a lowest-file global fallback, plus same-file typedef resolution (incl. function-pointer typedefs with calling-convention tokens, e.g. the G167:14 DispatchFn → AgentFunctions size 20, Dispatcher size 1056). A plain global first-wins map (S5's method) mis-sizes recurring Havok types whose per-file stand-in bodies differ; the same-file rule follows SPEC §2.1(a) (the row's own file is its layout statement). Also differs from S5 by design: the display-name stand-in test is pattern-based (S5's blanket `^S` test blanked genuine S-initial names — ShapeBuffer, SpawnedObject, Simplex* — in this group).
- Selection (identification only — trace text is never a value source): "STRUCTS in file: …" list names for 49 rows; case-insensitive trace-token intersection for the 4 prose-trace rows (G166:5, G167:13/14/15); titular blocks; base blocks recursively; blocks containing a trace-named enum; SPEC §2.6 recovery fallback (a row selecting nothing and declaring no globals lands its file's named non-stand-in blocks — used by G174:23 → SpawnedObject).
- Generator: `tools-datalayout-s6a/gen_port.py` — every port literal parsed out of extract_out.txt (no hand-typed values). Decompiler identifiers never in port code (grep-verified 0 hits for the decompiler prefix patterns in the generated module; stand-in struct/base names and address-derived type/name strings are blanked to "", S3/S5 precedent).
- Port module: `crates/fo3_physics/src/havok_filescope_data.rs` — `HAVOK_FILESCOPE_DATA` manifest (53 files → 1,754 structs → 20,937 fields + 357 extern globals + 3 enums / 8 enum values). Registered in `crates/fo3_physics/src/lib.rs`. Generated data table is 30,880 lines as a single generated file (S1/S3/S5 precedent for generated tables vs the repo 400-line guideline).

## Reproducibility (SPEC §3, verified)
- Extractor re-run reproduces `extract_out.txt` byte-identically: md5 `c0cb6a6ec7ca5d9abc8ef326256c5af5` before and after re-run ✓.
- Generator re-run reproduces `havok_filescope_data.rs` byte-identically: md5 `047d810dce7e151841cb405458ad573f` before and after re-run ✓.

## Scan bounding statement
- **No disassembly scan is performed by this slice.** Every landed value comes from canon source (a) (struct/enum bodies and extern declarations in the row's canon decomp file) per SPEC §2.1 priority; the traces in this group state no offsets, so no `.text` cross-check was applicable. (Any scan, had one been used, would have been bounded by the next VA of the GLOBAL function set harvested from the whole canon tree — never by the target file's own VAs alone. The extractor header records `TEXT_SCAN none`.)

## Per-row outcome (53/53 accounted; all landed as manifest, holds are sub-elements)
Columns: structs / fields / fields with computed offset / extern globals / enums / unmatched trace names / structs with size −1.

| row | structs | fields | known-offset | globals | enums | unmatched | size−1 structs |
|---|---:|---:|---:|---:|---:|---:|---:|
| G166:5 | 4 | 16 | 16 | 18 | 1 | 0 | 0 |
| G167:13 | 4 | 108 | 108 | 15 | 0 | 0 | 0 |
| G167:14 | 5 | 117 | 117 | 9 | 0 | 0 | 0 |
| G167:15 | 5 | 11 | 7 | 5 | 2 | 0 | 3 |
| G168:19 | 88 | 271 | 271 | 17 | 0 | 2 | 0 |
| G169:10 | 10 | 29 | 29 | 0 | 0 | 0 | 0 |
| G170:14 | 104 | 903 | 903 | 8 | 0 | 12 | 0 |
| G171:9 | 10 | 22 | 22 | 6 | 0 | 0 | 0 |
| G172:6 | 26 | 58 | 56 | 4 | 0 | 4 | 1 |
| G172:8 | 31 | 82 | 82 | 6 | 0 | 1 | 0 |
| G173:9 | 70 | 229 | 229 | 15 | 0 | 1 | 0 |
| G174:9 | 57 | 243 | 243 | 11 | 0 | 2 | 0 |
| G174:11 | 57 | 244 | 238 | 7 | 0 | 10 | 4 |
| G174:19 | 19 | 62 | 62 | 1 | 0 | 1 | 0 |
| G174:21 | 25 | 130 | 130 | 8 | 0 | 1 | 0 |
| G174:23 | 1 | 0 | 0 | 0 | 0 | 1 | 0 |
| G174:25 | 35 | 101 | 66 | 1 | 0 | 11 | 11 |
| G175:6 | 16 | 49 | 49 | 5 | 0 | 0 | 0 |
| G176:7 | 31 | 88 | 88 | 8 | 0 | 3 | 0 |
| G177:4 | 2 | 3 | 3 | 0 | 0 | 0 | 0 |
| G177:6 | 9 | 32 | 32 | 3 | 0 | 0 | 0 |
| G177:8 | 21 | 74 | 74 | 10 | 0 | 0 | 0 |
| G178:10 | 39 | 125 | 125 | 16 | 0 | 1 | 0 |
| G178:13 | 71 | 216 | 216 | 12 | 0 | 1 | 0 |
| G179:20 | 54 | 240 | 240 | 23 | 0 | 3 | 0 |
| G179:22 | 68 | 435 | 435 | 20 | 0 | 2 | 0 |
| G180:9 | 61 | 691 | 691 | 10 | 0 | 1 | 0 |
| G181:6 | 31 | 89 | 89 | 6 | 0 | 0 | 0 |
| G182:8 | 36 | 80 | 80 | 16 | 0 | 1 | 0 |
| G183:21 | 108 | 438 | 438 | 19 | 0 | 5 | 0 |
| G184:7 | 19 | 44 | 44 | 2 | 0 | 1 | 0 |
| G184:9 | 39 | 106 | 106 | 7 | 0 | 2 | 0 |
| G185:9 | 11 | 25 | 25 | 0 | 0 | 1 | 0 |
| G186:23 | 108 | 3656 | 3654 | 8 | 0 | 9 | 2 |
| G187:3 | 30 | 218 | 176 | 3 | 0 | 11 | 8 |
| G187:5 | 7 | 13 | 13 | 2 | 0 | 1 | 0 |
| G188:3 | 1 | 2 | 2 | 1 | 0 | 0 | 0 |
| G189:4 | 15 | 35 | 35 | 1 | 0 | 0 | 0 |
| G190:7 | 15 | 185 | 185 | 6 | 0 | 1 | 0 |
| G191:7 | 26 | 107 | 107 | 5 | 0 | 1 | 0 |
| G192:18 | 61 | 300 | 300 | 6 | 0 | 1 | 0 |
| G193:3 | 4 | 9 | 9 | 1 | 0 | 0 | 0 |
| G194:10 | 34 | 1574 | 1574 | 8 | 0 | 7 | 0 |
| G194:12 | 52 | 1608 | 1591 | 3 | 0 | 12 | 7 |
| G194:16 | 18 | 317 | 317 | 5 | 0 | 0 | 0 |
| G195:5 | 22 | 1634 | 1634 | 0 | 0 | 0 | 0 |
| G196:11 | 54 | 1879 | 1874 | 2 | 0 | 3 | 2 |
| G197:10 | 42 | 351 | 351 | 6 | 0 | 1 | 0 |
| G197:12 | 18 | 178 | 178 | 0 | 0 | 1 | 0 |
| G198:5 | 19 | 97 | 97 | 2 | 0 | 1 | 0 |
| G198:7 | 52 | 3368 | 3368 | 8 | 0 | 1 | 0 |
| G199:3 | 6 | 34 | 34 | 2 | 0 | 0 | 0 |
| G199:7 | 3 | 11 | 11 | 0 | 0 | 0 | 0 |

(Per-row numbers are generated from the committed `tools-datalayout-s6a/extract_out.txt`; totals below are exact data-line counts, header lines excluded — the S5 census lesson.)

## Held sub-elements (named, not counted as diffs)
- **113 fields with offset −1** (of 20,937): their canon type is a stand-in/local/header type whose size cannot be determined from the 53 canon files (concentrated in G174:25: 35, G187:3: 42, G194:12: 17, G174:11: 6, G167:15: 4, G172:6: 2, G186:23: 2, G196:11: 5). Field name/type/array-length are transcribed; offset and the sizes of **38 structs** containing such fields are recorded as −1.
- **117 trace-named names with no block in the row's canon file** (recorded per row in the manifest as unmatched counts; names kept in the extractor output). Of these, 34 are the literal token `__declspec` — a trace-list artifact, not a struct name. The remaining 83 are genuine names whose definitions live in Havok headers / other files not reconstructed in the row's canon file (e.g. ClassMemberDescriptor, CommandTimingEntry, GskAgentInput, hkpCdBody, hkInternalClassMember, hkQuadReal, the hkp*Input/Output header types in G187:3, and per-file stand-in names like S_00d43cd0_Input in G170:14). Full per-row name lists are in the extractor output (`UNMATCHED` lines).
- **Prose-trace constants (G166:5 / G167:13 / G167:14 / G167:15)** — held-named: these rows' traces describe function-body constants and formulas, which are not file-scope layout data and have no canon-file byte source under this slice's method (trace text is identification only, never a value source):
  - G166:5: solver epsilon 1.192092896e-07F, plane-test −0.001f, dynamic-friction gate 0.001f; the support-plane array bound 4 (no array field of that bound exists in the landed hkSimplexSolverInfo block). Landed for this row: hkDisplayCapsule (titular), hkpSurfaceConstraintInfo (52 bytes, all 7 fields), hkpSurfaceConstraintInteraction (16), hkSimplexSolverInfo (16), the hkpStatus enum (0/1/2), 18 extern globals.
  - G167:13: agent stream-name string contents ("BvTreeAgt" / "AgentPtrs" / "Agent", length 8), 128-entry inline hit-key storage capacity encoding, heap free category 0x17, dispatcher type-table index formula, null-agent sentinel function. Landed: 4 structs (incl. CollisionDispatcher/Dispatcher, 1056 bytes), 15 extern globals — including the four monitor section-name globals the trace cites by VA (recorded as VA + type; string contents not extracted in this slice).
  - G167:14: capacityFlags 0x80000080 and free category 0x17 constants. Landed: Dispatcher (1056; includes the agent2Types[32][32] and agent3Types[32][32] fields and the agents[32] AgentFunctions array the trace names), AgentFunctions (20), ShapeBuffer (512), 9 globals.
  - G167:15: cached-AABB gate globals DAT_01061950 / DAT_011693e0 (not declared extern in this row's canon file, so no in-file VA record exists), check-epsilon formula (tolerance × 0.5f), 128-byte per-partner memory estimate. Landed: 5 structs, the MemoryState and MemoryFill enums (enumerator-triggered by the trace's MEMORY_STATE_OUT_OF_MEMORY), 5 globals.
- Per SPEC §2.1 modernisation handling: Havok layouts superseded by the modern physics path are still recorded as manifests — recording is the deliverable for all 53 rows.

## Element census (counted from extractor data lines only)
- Elements: 20,937 fields + 1,754 struct sizes + 357 globals + 3 enums + 8 enum values = **23,059**.
- Before: 23,059 differing (all absent in the BASE port).
- After: **0 differing** among transcribed elements, proven by the test suite below (the manifest test re-reads the committed extractor output and element-diffs every field of every struct — per-record field counts are the extractor's nfields, asserted per struct — plus every global's VA/name/type and every enum value).
- Held elements (named above, not counted as diffs): 113 field offsets, 38 struct sizes, 117 unmatched trace names (34 of them the `__declspec` artifact), and the prose-constant sets of the 4 prose rows.

## Tests actually run (VM, flock + CARGO_BUILD_JOBS=2, private target dir)
- `cargo test -p fo3_physics` → **exit 0; 47 passed, 0 failed** (44 lib + 1 + 2 across the crate's test binaries).
- New DL-S6a tests (4, all ok): manifest-vs-extractor element diff (every field/global/enum value), hkpSurfaceConstraintInfo literals (size 52, all 7 field names + offsets 0/16/32/36/40/44/48), hkpStatus enum literals (0/1/2), ShapeBuffer literals (512, single 512-element field at offset 0).
- Test-completeness note (S3 lesson): the manifest test compares **every** field of every record — struct field counts are asserted against the extractor's per-struct nfields before the per-field walk, so a truncated field list cannot pass.
- One test failure occurred during development and was fixed before commit: the generated test's stand-in blanking rule for `S_<digit>` lacked the word-boundary condition of the generator's regex, blanking the genuine enumerator HK_STATUS_3D_FAILURE; the mirror rule was corrected (boundary condition added) and the suite re-run green.
- Warnings: **0 in all touched files** (havok_filescope_data.rs, lib.rs — verified by grep of the cargo output). Pre-existing warnings in untouched files (fo3_physics stdcall_noops.rs / mopp / world_core, fo3_esm, fo3_gamebryo_core) were left as-is.

---

## CORRECTION (appended by S2-DATALAYOUT-S6A-FIX, 2026-12-06; original claims above preserved, not erased)

Independent re-audit RA-DATALAYOUT-S6A found this draft's extractor silently dropped three classes of canon field declarations (93 fields, ≥36 wrong struct sizes, 19 of 53 rows FAIL). The fix lane re-ran the pipeline with an extended grammar plus a text-level field census. Corrections to the claims above:

- **G167:14 claim FALSE as written**: "Dispatcher (1056; includes the agent2Types[32][32] and agent3Types[32][32] fields and the agents[32] AgentFunctions array the trace names)" — in commit e6f627a neither table field exists in extract_out.txt (the multi-dimensional declarators were dropped). Correct values after the fix: **Dispatcher = 3104** (416 scalar + agent2Types[32][32] = 1024 @416 + agent3Types[32][32] = 1024 @1440 + agents[32]×20 = 640 @2464), AgentFunctions 20, ShapeBuffer 512 (align now recorded as 16 per the canon `struct __declspec(align(16)) ShapeBuffer`).
- **G167:13 claim corrected**: "CollisionDispatcher/Dispatcher, 1056 bytes" → **3104 bytes** each (same two [32][32] tables).
- **hkpSurfaceConstraintInfo literal corrected 52 → 64**: the draft's generated literal test asserted size 52. The canon file's own hkVector4 body (hkdisplaycapsule.cpp:1177) carries `__declspec(align(16))` on its first member, so under the slice's 32-bit MSVC layout rules hkVector4's alignment is 16 and the struct's size rounds 52 → **64** (all 7 field offsets unchanged: 0/16/32/36/40/44/48). The audit's 52 was a parser-reproduction value (its parser strips declspec like the draft's); the same declspec mechanism is what makes Agent3Funcs 64, the audit's own canon-derived figure. The generated literal test now asserts 64 / align 16.
- **Held sub-element counts corrected**: fields with offset −1: 113 → **19**; structs with size −1: 38 → **9**. The remaining holds are named records whose types are not defined in the 53 canon files (hkpShapeType / CollisionShapeType header enums, ContactDataPhysicsMaterial, the non-wrapper template hkArray<...>), one expression-length array (arr recorded as 0), and one unresolved base (AGENT) — see S2-DATALAYOUT-S6A-FIX-STATUS.md.
- **Element census corrected**: 23,059 → **23,186** elements (21,064 fields + 1,754 structs + 357 globals + 3 enums + 8 enum values). 127 previously dropped fields landed; no previously landed field was removed.
- **Per-row table superseded** for the 19 FAIL rows and for every row whose counts changed; the authoritative per-row old→new table is in S2-DATALAYOUT-S6A-FIX-STATUS.md.
- **Tests**: `cargo test -p fo3_physics` now **48 passed, 0 failed** (one literal test added for Dispatcher; the surface-constraint literal updated per above). New extractor/generator md5s: extract_out.txt `5366883d5261c16b5d2b9da441e62f56`, havok_filescope_data.rs `442dc153ad5484f38d5c50caea1e30b9` (both byte-identical on re-run).

---

## CORRECTION 2 (appended by S2-DATALAYOUT-S6A-FIX2, 2026-12-06; all earlier text preserved, not erased)

Re-audit RA-DATALAYOUT-S6A-2 confirmed the FIX (75c651a) on the 19 FAIL rows and adjudicated hkpSurfaceConstraintInfo = 64, but found the slice still not clean. This second fix (on top of 75c651a) corrects the following, each verified in the canon files by the fix lane itself:

- **Fourth drop class — declarators after nested type definitions + elaborated-specifier fields.** The FIX extractor *and* its census shared this blind spot (they reconciled because both missed the same forms): `union {...} name;`, `struct {...} name;`, `struct Info {...} m_info;`, and `class T* name;` (pointer attached to the type name). 10 fields in 6 structs now land: PointResult 16→32 (G172:8, m_vHitNormal @0 size 16) with ContactWorkspace knock-on 80→128; F3CollisionInputPrefix9cc920 4→8 (G174:25, dispatcher @0, tolerance @4); ParticleSystemState (G178:10 + G178:13) gains m_info @12352 size 12; ScalarScratch 4→20 (G179:22, four named anonymous-union members); Scratch 4→12 (G192:18, shapeEnd @4, outcome @8). The census classifier counts the same forms, and the extended census reconciles slice-wide: **found 21,074 = landed 21,074 + held 0, dropped = 0**.
- **ParticleSystemState size: 12368, not the re-audit's 12364.** The re-audit's figure added Info's 12 bytes without tail rounding. The struct's alignment is 16 (canon hkVector4q holds an `__m128` member, hkpspheretriangleagent.cpp:222; m_3020 sits @0x3020), so MSVC rounds 12352 + 12 = 12364 up to **12368**. Info itself is 12 (not the draft's 14): its NibblePair member is two 4-bit `unsigned char` bitfields sharing one byte — see the bitfield item below; Info's field-name offsets 0x3040–0x304b span exactly 12 bytes.
- **Hold-reason corrections.** The FIX §5 / first CORRECTION phrasing "a type not defined in any of the 53 canon files" was **wrong** for the residual holds: hkpShapeType and CollisionShapeType are plain enums defined earlier in the *same* canon files (hkppredgskfagent…rtm.cpp:438, hkpiterativelinearcastagent…rtm_variant.cpp:1169, hkpagent1nmachine_gs_nogs_variant.cpp:2154); hkArray's body is in the same file as its held field (hkpbvtreeagent_gs…cpp:1431); ContactDataPhysicsMaterial is defined in the same file as its held field (hkpagent1nmachine_gs_nogs_variant.cpp:2500), behind a multiple-inheritance base (PhysicsMaterial) the old single-base grammar could not parse at all. All are now resolved and landed (see FIX2 STATUS for per-item evidence): IntegerPair 8 (×2), ShapeInheritance 8, AgentEntry 32, Agent3Entry 80, S_00d42d60_Dispatcher 3756 (the `char unk5a0[0x9ac − 0x5a0]` length is literal arithmetic = 1036; m_agent2Funcs @2476), hkpBvTreeAgent 64 (hkArray 12 @8, hkAabb 32 @32), CollisionCacheState (G194:12) 96 (ContactDataPhysicsMaterial 48 @48), CollisionContactResults knock-on 12352→12400. **The only remaining hold is S_00d43030_Symmetric (G186:23), size −1: its base is the template parameter `AGENT`, genuinely instantiation-dependent.** Residual holds: 19 offset-−1 fields / 9 size-−1 structs → **0 / 1**.
- **Align fix.** CollisionCacheState (G186:23) align recorded 4 → **16** (size 48 and all offsets unaffected): same-file resolution now uses the definition nearest preceding the referencing block, and the FourFloatVector definition in scope at hkptransformagent.cpp:915 is the `__declspec(align(16))` / `__m128` body at line 849. Its one embedding struct (Output, same row) consequently records align 16 as well (size 12368 unchanged).
- **Bitfield packing (mechanism behind Info 14→12).** The extractor previously laid each bitfield out as a full field; MSVC packs consecutive bitfields of one declared type into shared allocation units. All slice instances are paired 4-bit `unsigned char` fields (NibblePair, DimNibbles, Features, and siblings in 13 blocks): those blocks shrink 2→1, with absorbed knock-ons (Simplex totals unchanged; ConvexFeaturePairCache (G186:23) 14→12). Every changed struct is listed in the FIX2 STATUS.
- **Multiple-inheritance grammar (mechanism behind ContactDataPhysicsMaterial).** Headers with several plain bases previously matched no block at all. Seven such blocks now parse and land in rows G170:14 (FilterS, CollisionFilter, S_00d43dc0_CollisionFilter), G194:10 and G194:12 (S_00da40e0_Filter, Filter1n in each): structs 1,754 → **1,761**.
- **Recounted totals after FIX2**: elements = 21,074 fields + 1,761 structs + 357 globals + 3 enums + 8 enum values = **23,203**. Fields with known offset: 21,074 / 21,074. Tests: `cargo test -p fo3_physics` **49 passed, 0 failed** (one literal test added for the nested-declarator class). New md5s (byte-identical on re-run): extract_out.txt `3701a17073ecd70a7aac372a7da748ed`, havok_filescope_data.rs `f3121ef534abf0f873d67b57adf197bf`.

---

## CORRECTION 3 (appended by S2-DATALAYOUT-S6A-FIX3, 2026-12-06; all earlier text preserved, not erased)

Re-audit RA-DATALAYOUT-S6A-3 confirmed everything FIX2 claimed, but found a **fifth drop class** that both the FIX2 extractor and its census shared: **declarator-less anonymous unions/structs** (`union { … };` with NO declarator after the closing brace). Under MSVC such a block's members are members of the enclosing struct (recursively) and the block occupies space at its own size/alignment. 70 declarations in 18 structs were dropped; this fix (on top of 69298e7) corrects the following, each verified against the canon files by the fix lane itself:

- **Mechanism.** parse_fields registers a declarator-less anonymous body as a synthetic block and lands a marked placeholder field of that type (the layout fixpoint places it like a normal member); emission expands the placeholder into its constituent fields (recursively, offsets rebased); inner HOLDs merge into the enclosing block. The census classifier counts the same members in the enclosing block (recursively). The layout fixpoint's recordings are no longer first-success-sticky (see the collateral items below for why this was required and what else it corrected).
- **The 70 declarations land.** Headline values: Input_d2e9 (G168:19, G180:9, G183:21, G186:23) and S_00d2f000_Input 96/align 4 → **112/align 16** (union @80, unk60 @96); AlignedPairData (G174:25) 4 → **8**; SweepFactors (G174:21) 0 → **8**; FourFloatVector (G178:13 file) 0 → **16**; S_00d3d520_Out 16 → **32**; hkVector4 (G182:8) 0 → **16**; Contact228 (G183:21) 16 → **32**; V378 (G184:9) 0 → **16**; hkAabbUint32 (G191:7) 12 → **32**; Output_s (G197:12) 0 → **16**; Vec (G198:7) 0 → **16**; CacheState (G192:18) 32 → **112** (union @32); StateRecord (G192:18) 12 → **16**. Knock-ons land in the same rows (ConvexContactManifold (G174:25) 20 → 36, Transform (G178:13) 0 → 64, hkTransform/hkContactPoint (G182:8) 64/32, the G184:9 *378 family, the G192:18 Transform/Basis/Contact/Output family, G198:7 Transform/Shape/VertexData, G191:7 BoundingVolumeData/hkpCollidableq). Same-name bodies in other files (AlignedPairData in G172:8/G173:9, Vec in G197:10) are different canon bodies and are **unchanged**, as are all other structs in the 39 flip-eligible rows except the two canon-verified collateral corrections below.
- **S_cfe020_Entry (G196:11): 124 → 128, 31 → 34 fields — RA-3's "124 coincidentally right" does not survive canon.** Canon (hkpagentnnmachine.cpp:1098): `int unk00;` then the union { int unk04; struct { idxA; idxB; }; } at offset 4 (4 bytes), then unk08 … `volatile int unk7c`. The field names encode their hex offsets (unk08 @0x08, unk18 @0x18, unk7c @0x7c = 124, size 4 → struct 128). The FIX2 landed record had every field after the union shifted −4 (unk08 @4, unk7c @120) precisely because the dropped union occupied 0 bytes; landing the union's 4 bytes shifts them to their name-encoded offsets. Correct size is **128**.
- **Collateral correction 1 — hkpGskfAgent / hkpPredGskfAgent (G174:25): 256 → 96.** FIX2 recorded m_kContactManifold with size 208 through an early cross-file fallback; canon (hkppredgskfagent…rtm.cpp:883) has the field's type ConvexContactManifold defined in the same file (= 36 after this fix), base ends @48 → 48 + 36 = 84 → align 16 → **96**.
- **Collateral correction 2 — WorldOperationEntry (G194:12): 12368 → 12416.** Canon (hkpagent1nmachine_gs_nogs_variant.cpp:2584): `struct WorldOperationEntry : public CollisionContactResults` — the base is the same-file CollisionContactResults (= 12400 since FIX2), so the entry is 12400 + 4 → align 16 → **12416**. FIX2's 12368 resolved the base to the other file's (G194:10) 12352 body. (This is the one value change inside the 39 flip-eligible rows; it is a canon-proven correction of a latent FIX2 resolution error, exposed — not caused — by this fix.)
- **Collateral correction 3 — ContactOps (G187:5): 0 → 32.** Its field's type hkContactPoint is defined in its own file as 2× hkVector4; with hkVector4 now 16, hkContactPoint is 32/16 and ContactOps is **32**. A genuine fifth-class knock-on (the row's own hkVector4/hkContactPoint are in-file but unselected).
- **Fixpoint stickiness (mechanism behind the collateral items).** The pre-FIX3 fixpoint recorded each block's first successful layout and never revised it; an early round could record a block through the cross-file global fallback before its own file's definition of a member type was known. Landing the fifth class perturbed recording order and exposed this (L16/L64/Workspace in G179:22 first came out align 4 through another file's Vec4; Context/ProcessInput in G192:18 align 4 through another file's Transform). Recordings now update until a full round changes nothing — a true fixpoint. G179:22's final values are byte-identical to FIX2's (align 16 restored); G192:18 Context/ProcessInput keep size 128 with align corrected back to 16.
- **Recounted totals after FIX3**: elements = 21,144 fields + 1,761 structs + 357 globals + 3 enums + 8 enum values = **23,273**. Census (coverage definition in the FIX3 STATUS, stated before counting): **declared 21,144 = landed 21,144, dropped 0, held 0**; all 21,144 fields have computed offsets. Tests: `cargo test -p fo3_physics` **50 passed, 0 failed** (one literal test added for the fifth class; mutation-verified). New md5s (byte-identical on re-run): extract_out.txt `c6b8ac5ac55d3fbf8f4088c91a2dba06`, havok_filescope_data.rs `7bb3d1c5955fed5d801ac28486c2f443`.
- **Cross-check (report only, no sibling edits)**: the corrected census classifier run over the other slices' canon files finds declarator-less-anonymous-block members in DL-S1: **0**; DL-S2: **134** in 19 blocks; DL-S3: **83** in 23 blocks; DL-S4: **35** in 9 blocks; DL-S5: **40** in 9 blocks; DL-S6b: **52** in 13 blocks (file-level presence over all named blocks in each slice's canon files; whether a given member falls inside a sibling slice's own selection is that slice's call — the class is present in every sibling scope except DL-S1, so sibling fixes should be expected).
