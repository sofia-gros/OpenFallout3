# RA-DATALAYOUT-S6A — STATUS (independent re-audit, READ-ONLY, VM-only)

Lane: RA-DATALAYOUT-S6A. Target: S2-DATALAYOUT-S6A-DRAFT commit `e6f627a`,
branch `datalayout-s6a-draft`. Canon: f3_decomp @ f5bac1b ✓ (git log verified).
Exe MD5 `cca1519163124089e768cfe336c416a5` ✓ (md5sum verified).
No code/ledger/draft modified. PC untouched.
Scratch: ~/workspace/openfallout3/ra-s6a-scratch/ (my_extract.py, my_diffs.txt, repro/).

## HEADLINE VERDICT: FAIL — 34 PASS / 19 FAIL rows

The draft's extractor **silently drops three classes of canon field
declarations**, so 93 fields are absent from the manifest entirely (not
recorded, not held) and at least 36 landed struct sizes are wrong —
including the brief's own spot-check struct. Everything the draft *did*
transcribe reproduces exactly (see item 2), and membership, holds
arithmetic, reproducibility and the manifest test are all sound; the
failure is transcription completeness of the extractor's field grammar.

### The three dropped-field classes (canon evidence: field census over all 1,754 selected blocks, ra-s6a-scratch)

1. **Multi-dimensional arrays** — `unsigned char agent2Types[32][32];`
   The field regex accepts only one `[N]`; the expression-length fallback
   requires the statement to end after the first `]`, so `[32][32]`
   fields vanish. All dims here are numeric (or in-file constants) —
   fully determinable.
2. **Hex-length arrays** — `char pad[0x10];` The regex accepts only
   decimal `\d+`; the fallback explicitly excludes `0x…` lengths from
   being recorded as unknown-size fields. Determinable.
3. **Function-pointer members and `::`-scoped field types** —
   `void (*convert)();`, `hkAgent3::DestroyFunc m_destroyFunc;`
   Statements containing `(` or `::` are skipped wholesale. Function
   pointers are 4 bytes under the slice's own 32-bit rules; the
   `hkAgent3::*Func` typedefs are function-pointer typedefs defined in
   the same canon files. Determinable.

### Worked counterexamples (draft size → canon size)

- G167:14 `Dispatcher`: draft **1056** → canon **3104**
  (104×u32 = 416 + agent2Types[32][32] = 1024 + agent3Types[32][32] =
  1024 + agents[32]×20 = 640; canon body
  hkpbvtreeagent_ehsc_noehsc_variant.cpp:602-637). The draft STATUS
  claim "Dispatcher (1056; includes the agent2Types[32][32] and
  agent3Types[32][32] fields)" is **false**: neither field exists in
  extract_out.txt (grep: 0 hits). The brief's spot-check expectation
  "Dispatcher 1056 (with tables)" is likewise wrong against canon.
- G167:13 `CollisionDispatcher`: 1056 → **3104** (same two tables,
  m_ucAgent2TypeTable / m_ucAgent3TypeTable); its derived `Dispatcher`
  in the same row inherits the wrong size.
- G170:14 `hkpCollisionDispatcher`: 3352 → **4472** (m_agentTable[35][32]).
- G168:19 / G175:6 `Conversion`: 2 → **20** (4 fnptr + 2 bool).
- G174:19 / G174:21 `FUN_00dacc70_vt`: 2 → **20** (4 fnptr + 2 u8);
  same rows also drop `FUN_00dacaf0`.pad[0x24]+field30[0x10] and
  `FUN_00dacb60_class`.m_pad00[0x32].
- G180:9 `FnTable`: 2 → **20**; plus CollisionDispatcher.table[32][32],
  S_00d44b00_Disp tblA/tblB, S_00d44b00_Entry fnptr `fn`.
- G169:10 `hkpListAgent`: 0 → **16** (char m0[0x10]).
- G172:8 `TransformOutput`: 0 → **96** (float rows[3][8]).
- G195:5 `S_00d97360_Sector`: 0 → **512** (char m_data[0x200]).
- G187:3 `Agent3Funcs`: 3 → 12 fnptr-typedef fields + 3 bool,
  align(16) on first field (canon size 64); G194:12
  `Agent3FunctionTable` same shape. G174:11 `ScalarSolverData` drops
  `SegmentSegmentClosestPoint::VectorPairResult pair;` (type defined
  in-file at line 1155).

Knock-on: any struct embedding/basing an affected struct inherits the
wrong size (e.g. G167:13 Dispatcher via CollisionDispatcher base).

## Item verdicts

1. **Membership + reconciliation — PASS.** Independently recounted from
   final_groups.json: S6a = G166–G199 block = 53 rows exactly as listed;
   S6b (G302–G312) = 23; S6c = 11 group rows (G083:5/6, G091:17,
   G345:99/101/210/308/349/410, S021:515, S022:498) + residual
   G349:409 (present in DL-RESIDUAL) = 12; 53+23+12 = 88, disjoint;
   all groups in final_groups.json sum to 286 ✓.
2. **Element diff — FAIL.** My independent parser/layout engine
   (ra-s6a-scratch/my_extract.py) reproduced **all transcribed
   elements with 0 diffs**: 1,754 structs, 20,937 fields, 357 globals,
   3 enums / 8 values (= 23,059) — the draft's arithmetic is exact.
   Spot checks: hkpSurfaceConstraintInfo **52** ✓ (fields @
   0/16/32/36/40/44/48), AgentFunctions **20** ✓, ShapeBuffer **512** ✓,
   hkpStatus **0/1/2** ✓ — but Dispatcher **1056 ✗ (canon 3104)** and
   93 dropped fields / ≥36 wrong struct sizes across 19 rows (above).
   "0 differing among transcribed" is true and misleading: the
   transcription itself is incomplete.
3. **Method decisions — (a) PASS** same-file-preferred resolution is
   correct per SPEC §2.1(a): hkVector4 bodies genuinely differ per
   file (1-field __m128 form, 4-float form, empty stand-in form all
   occur among the 53 files) and the same-file body is each row's
   layout statement. **(b) PASS** access labels as fields: reproduced —
   hkpSurfaceConstraintInfo = 52 only with label-stripping.
   **(c) PASS** pattern-based stand-in detection: ShapeBuffer,
   SpawnedObject, Simplex/SimplexVertex keep their names in the
   manifest (grep-verified). **(d) PASS** HK_STATUS_3D_FAILURE is
   present in the manifest enum and the literal test.
4. **Holds — counts PASS, completeness FAIL.** Recounted from data
   lines only: 113 fields offset −1 ✓, 38 structs size −1 ✓, 117
   unmatched ✓, of which exactly **34 are the literal `__declspec`**
   token in trace STRUCTS lists (recounted from rows286.tsv) ✓.
   Prose holds verified genuinely indeterminable from canon files:
   G166:5 epsilons/gates are trace-only constants (trace text checked);
   G167:13/14 capacity 0x80000080 / category 0x17 are trace-only;
   G167:15 gate globals DAT_01061950 / DAT_011693e0 occur in the canon
   file only in function bodies, **0 extern declarations** (grep) —
   hold justified. BUT the held set is not the whole indeterminable/
   omitted set: the 93 dropped fields (item 2) are in **no** hold
   class — silently absent, and most are fully determinable.
5. **Reproducibility — PASS.** Re-ran extractor + generator from
   committed copies in ra-s6a-scratch/repro/: extract_out.txt md5
   `c0cb6a6ec7ca5d9abc8ef326256c5af5` and havok_filescope_data.rs md5
   `047d810dce7e151841cb405458ad573f`, byte-identical before/after and
   matching the draft's claimed values. Census recount from data
   lines only: 1754/20937/357/3/8 = 23,059 ✓.
6. **Test completeness — PASS as written, scope-limited.** Read the
   test: `manifest_matches_extractor_output` walks every STRUCT/FIELD/
   GLOBAL/ENUM/ENUMVAL line, asserts per-struct `fields.len() ==
   nfields` before the per-field walk, compares every field's
   name/type/arr/offset/size, every global's VA/name/type, every enum
   value, and asserts total field count — no subset comparison.
   Caveat: it binds manifest ↔ extractor output only; it cannot catch
   extractor ↔ canon errors, which is exactly where this draft fails.
   I could not re-run cargo myself (no cargo binary on this VM shell);
   the draft's reported green run (47 passed) is unverified by me, but
   the byte-identical reproduction in item 5 makes the test's outcome
   over the committed artefacts deterministic.

## Per-row table (53)

FAIL rows name the dropped element(s); all other landed elements in
FAIL rows reproduced exactly. PASS = every landed element reproduced
and no dropped field found in any selected block of the row.

| row | verdict | evidence |
|---|---|---|
| G166:5 | PASS | hkpSurfaceConstraintInfo 52 ✓, hkpStatus 0/1/2 ✓, 18 globals ✓ |
| G167:13 | **FAIL** | CollisionDispatcher drops m_ucAgent2TypeTable[32][32], m_ucAgent3TypeTable[32][32]: 1056 vs canon 3104; derived Dispatcher inherits |
| G167:14 | **FAIL** | Dispatcher drops agent2Types[32][32], agent3Types[32][32]: 1056 vs canon 3104 (AgentFunctions 20 ✓, ShapeBuffer 512 ✓) |
| G167:15 | PASS | 5 structs, MemoryState/MemoryFill enums reproduced; gate-global hold verified |
| G168:19 | **FAIL** | Conversion drops 4 fnptr members (convert/create/copy/destroy): 2 vs canon 20 |
| G169:10 | **FAIL** | hkpListAgent drops char m0[0x10]: 0 vs canon 16 |
| G170:14 | **FAIL** | hkpCollisionDispatcher drops m_agentTable[35][32] (3352 vs 4472); CollisionDispatcher + S_00d43dc0_Dispatcher drop m_agent2/3TypeMap[32][32]; DispatcherS drops pad000[0x1a0] + both maps |
| G171:9 | PASS | |
| G172:6 | PASS | |
| G172:8 | **FAIL** | TransformOutput drops float rows[3][8]: 0 vs canon 96 |
| G173:9 | PASS | |
| G174:9 | PASS | |
| G174:11 | **FAIL** | ScalarSolverData drops `SegmentSegmentClosestPoint::VectorPairResult pair;` (in-file type, line 1155): field absent, size 336 wrong |
| G174:19 | **FAIL** | FUN_00dacc70_vt drops 4 fnptr (2 vs 20); FUN_00dacaf0 drops pad[0x24], field30[0x10]; FUN_00dacb60_class drops m_pad00[0x32] |
| G174:21 | **FAIL** | same three structs as G174:19 |
| G174:23 | PASS | SpawnedObject fallback landing reproduced |
| G174:25 | **FAIL** | MeshVertexBasisData drops m_kVertices[ConvexContactManifold::MAX_VERTICES] entirely — not even recorded as an unknown field (struct already held −1, but the field record itself is missing) |
| G175:6 | **FAIL** | Conversion drops 4 fnptr members: 2 vs canon 20 |
| G176:7 | PASS | |
| G177:4 | PASS | |
| G177:6 | PASS | |
| G177:8 | PASS | |
| G178:10 | **FAIL** | TargetAgent drops char m_pAccessManager[0x10]; hkThreadMemory drops char pad[0x10] |
| G178:13 | **FAIL** | same two structs as G178:10 |
| G179:20 | PASS | |
| G179:22 | PASS | |
| G180:9 | **FAIL** | CollisionDispatcher drops table[32][32]; S_00d44b00_Disp drops tblA/tblB[32][32]; FnTable drops 4 fnptr (2 vs 20); S_00d44b00_Entry drops fnptr `fn` |
| G181:6 | PASS | |
| G182:8 | PASS | |
| G183:21 | **FAIL** | S_00d45970_/S_00d45c50_/S_00d45dd0_Dispatcher drop m_agent2/3TypeMap[32][32] (first two also drop char unk000[0x1a0]) |
| G184:7 | PASS | |
| G184:9 | PASS | |
| G185:9 | PASS | |
| G186:23 | **FAIL** | Body drops pad[0x14], pad2[0x18]; S_00d43030_Dispatcher + TransformClosestDispatcher drop both [32][32] tables; S_00d42d60_Dispatcher (held −1) also missing unk000[0x1a0] + m_agent2TypeMap records |
| G187:3 | **FAIL** | Agent3Funcs drops 11 hkAgent3::*Func fnptr-typedef fields (3 vs canon 64 w/ align(16)); Agent3FuncsIntern drops m_symmetric; IterativeSweep_CollisionDispatcher drops m_types/m_predictiveTypes[32][32] |
| G187:5 | PASS | |
| G188:3 | PASS | |
| G189:4 | PASS | |
| G190:7 | PASS | |
| G191:7 | PASS | |
| G192:18 | PASS | |
| G193:3 | PASS | |
| G194:10 | PASS | |
| G194:12 | **FAIL** | Agent3FunctionTable drops 11 hkAgent3::*Func fields (3 vs canon 64); SymmetricAgent3FunctionTable drops m_eSymmetric |
| G194:16 | PASS | |
| G195:5 | **FAIL** | S_00d97360_Sector drops char m_data[0x200]: 0 vs canon 512 |
| G196:11 | PASS | |
| G197:10 | PASS | |
| G197:12 | PASS | |
| G198:5 | PASS | |
| G198:7 | PASS | |
| G199:3 | PASS | |
| G199:7 | PASS | |

## Bottom line for the parent

Do NOT flip these 19 rows. The fix is in the extractor's field grammar
only: accept multi-dimensional arrays (product of dims), accept hex
array lengths, accept function-pointer member declarators, and resolve
`::`-scoped field types (at minimum the in-file fnptr typedefs) — then
re-run, re-diff, and re-audit the changed rows. The other 34 rows, the
membership/reconciliation, holds arithmetic, reproducibility and the
manifest test are all verified sound and need no rework.
