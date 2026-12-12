# S2-GEN-THUNK-7 STATUS — GEN family #3, slice 7 (G-B value-ctor, rows 1–100 of 139)

Lane: S2-GEN-THUNK-7 (generation + implementation, PC, fo3_ui, ledger-S025,
canon f3blk_00c80000)
Scope: G-B value-ctor family, first 100 rows in ledger-line order (of 139
G-B rows; remaining 39 G-B + 1 G-B′ = slice 8, enumerated below).
Baseline: worktree A:\Project\openfo3-s2-w30, branch port/s2-w30,
HEAD verified = 01cb09954a5d9b400ee3db06e10846949ae7cd8a (GEN-THUNK-6),
git status clean. Baseline tests: fo3_ui 65 passed / 0 failed (GEN-THUNK-6
record).
Exe: playercam-work/Fallout3.exe (prep MD5 cca1519163124089e768cfe336c416a5).
Method: generation from exe bytes only (capstone sweep of each body +
ctor bodies), never from ledger traces (defects D1/D2 honoured; all
strings byte-exact from .rdata).

## Stage
Stage: COMPLETE — committed fa190db26fe9f41c711e78d1cefc80842aab15a8
(local only). Full record at the end of this file.
Extraction facts (slice 100): all arg2 are push-imm; names unique (139/139
over the family, 100/100 in slice); string-vs-numeric by name prefix
s/S ⇔ arg2 points at a .rdata cstring — 0 mismatches; no name overlap
with the 522 G-A names; byte-exact shared default string confirmed
("No Default string.  Must be loaded from INIFile", two spaces, 8 rows
in family). Escaping cases present in slice: trailing-backslash defaults
("Data\\", "Saves\\"), an embedded \"%s\" quote string, and one default
containing real CR LF bytes — generator escapes \\, ", CR, LF.
Family naming in port code (no canon addresses allowed): the three
ctor families are named ValueSettingFamily::A (0x0043b7f0, first seen
line 104), ::B (0x00491570, line 248), ::C (0x005752c0, line 705) in
order of first appearance in the slice. Canon distinguishes the
families ONLY by object/collection vtables + singleton globals (above);
no semantic name difference is observable from the exe.

## Expected test count (stated BEFORE running)
Baseline fo3_ui = 65 passed / 0 failed at 01cb099.
New slice-7 tests = 5 (round-trip, duplicate-diagnostic, numeric
readings, byte-exact string defaults incl. the double-space string,
family/table census asserting 100 entries and per-family counts
82/11/7 and per-family registration counts).
EXPECTED post-change: cargo test -p fo3_ui = 70 passed / 0 failed.

## Slice definition (mechanical: sweep skeleton push,push,mov,call,push,call,pop,ret
## = G-B, ordered by ledger line; full 100-row table with per-row parameters
## is appended after extraction, and the final table after commit)
- Slice 7 = G-B rows 1–100, ledger lines 104–711.
- Verdicts (canonical ledger, current): 97 関数あるが中身が違う + 3 関数がない未実装;
  0 合格 (no exclusions).
- Ctor split in slice: 0x0043b7f0 ×82, 0x00491570 ×11, 0x005752c0 ×7.
- Candidate check: 97 differing rows all currently live in
  fo3_ui/src/ini_registry.rs as entries of the INI_REGISTRY / INI_DEFAULTS
  static tables (data only — no runtime construction/registration; that
  absence is exactly the recorded difference). The 3 unimplemented rows
  have port_location '-'. The ini_registry tables are ALSO the port's INI
  file data (Fallout_default.ini defaults), a separate concern used
  elsewhere; they are NOT deleted. The generated form REPLACES the
  differing rows' implementation by adding the exe-exact runtime
  construction + registration (below); no module-shape conflict (the
  tables are data, the generated registration lives with the G-A
  collection machinery). No STOP condition triggered.

## Ctor semantics (disassembly evidence, this lane, from the exe)
All three ctors are instruction-identical in shape (SEH frame; thiscall,
ecx = object; ret 8). Differences are ONLY the three constants:
object vtable, collection-singleton global, collection vtable.
Common trace (all three):
1. [obj+8] = stack arg1 = name pointer (caller pushes name second).
2. [obj+4] = stack arg2 = value word (caller pushes value first):
   a .rdata string pointer for string settings, otherwise the raw
   numeric bits (int / float bit pattern) — same 12-byte layout as G-A
   (vtable @+0, value @+4, name @+8).
3. [obj+0] = family object vtable.
4. Ensure family singleton collection: if the singleton global is null,
   allocate 0x114 bytes via the shared allocator (ecx = shared pool
   object, call 0x86b930), inline-initialise it ([+0x108]=0,
   byte[+4]=0, [+0x10c]=0, [+0x110]=0, [+0]=collection vtable), store to
   the singleton global.
5. Call [collection vtable +4] (Register) with obj; return obj.
Per-ctor constants:
- 0x0043b7f0: obj vtable 0x00db8684; singleton [0x0116d6f4]; collection vtable 0x00db84ec.
- 0x005752c0: obj vtable 0x00de7728; singleton [0x01072b18]; collection vtable 0x00de76f4.
- 0x00491570: obj vtable 0x00db8fd0; singleton [0x0117957c]; collection vtable 0x00db8d44.
Dtor thunks (atexit argument of each body): mov ecx, obj; jmp family dtor.
All three family dtors share one shape: reset obj vtable to the family
vtable; ensure the SAME family singleton; call [collection vtable +8]
(Remove) with obj; reset obj vtable to the shared base vtable; if the
name's first byte is 'S' (0x53), free the name string via the shared
pool. (G-A's dtor is the same shape against the G-A collection.)

## Placement decision (stated BEFORE writing code)
Extend crates/fo3_ui/src/setting_collection.rs (the G-A module).
Evidence: G-B objects have the identical 12-byte GameSetting layout and
the collections expose the identical Register (+4) / Remove (+8) vtable
interface with the same name-keyed map semantics. BUT the G-B ctors do
NOT use the G-A singleton [0x010701a8]: each ctor family has its OWN
singleton collection (distinct global, distinct collection vtable,
0x114-byte allocation vs G-A's 0x120). Placement = same module, three
additional per-family singleton collections reusing the SettingCollection
map machinery.
NEW SEAMS (named explicitly for the RA; none of these existed in G-A):
- SEAM-GB1: three additional singleton collections, one per ctor family,
  lazily created on first use of that family (canon: created inside the
  ctor/dtor via the shared allocator). The port reuses SettingCollection
  for each; the 0x114-byte collection's internal field layout is not
  modelled field-by-field (only Register/Remove observable behaviour).
- SEAM-GB2: per-family exit cleanups: a family's cleanup removes its
  settings from ITS OWN collection (canon dtor), in LIFO order per
  family list — mirroring G-A's run_setting_exit_cleanups but per family.
  Canon dtor side effects with no port-observable counterpart (vtable
  resets, name-string free when name starts with 'S') are not modelled,
  same class as G-A's accepted seams.
- SEAM-GB3: G-B objects are CONSTRUCTED by their initializer (canon ctor
  writes vtable/value/name into zeroed storage); the port represents
  each object as a static GameSetting with the same name/value and an
  initializer that registers it into its family collection and records
  the family exit cleanup. The per-family object vtable identity is
  represented by which family collection/initializer a setting uses,
  not stored in GameSetting (G-A likewise stores no vtable).

## Slice-8 remainder (39 G-B + 1 G-B′, for the successor)
- 39 G-B rows: ledger lines 712–750, ALL ctor 0x005752c0, ALL verdict
  関数あるが中身が違う, all currently in ini_registry.rs tables.
  Full enumeration in the slice-8 table at the end of this file
  (entries 101–139; extraction in gb_all_rows.json in this lane's
  scratch).
- 1 G-B′ row: ledger line 300, VA 0x00c8b9b0, 未実装, ctor 0x00aa5c40(1),
  object 0x0106e594 (from prep sweep).

## COMMIT (local only, no push, no ledger flips)
fa190db26fe9f41c711e78d1cefc80842aab15a8 on branch port/s2-w30, parent =
01cb09954a5d9b400ee3db06e10846949ae7cd8a (GEN-THUNK-6, as required).
1 file changed, 1148 insertions, 0 deletions
(crates/fo3_ui/src/setting_collection.rs only). Tree clean after commit.

## Build / test (PC, w30, CARGO_TARGET_DIR=A:\tmp\s2t-w30, CARGO_BUILD_JOBS=3)
Telemetry before: RAM 48.7% in use, GPU temp ~44 C, A: free 108 GB,
C: free 30.9 GB (both >= 30 GB floor, OK). No cargo/rustc running
against this worktree before the run or before committing.
File transferred by scp, SHA-256 verified identical both sides
(4446351fa944eaf889dddf96a35fcfde51be3279e2be760984e3e2b8f52d6a5c).
cargo check -p fo3_ui: exit 0. cargo test -p fo3_ui: lib 67 + 1 + 2 + 0
= 70 passed / 0 failed total = baseline 65 + 5 new slice-7 tests,
exactly the pre-stated expectation. (The 65 baseline is the package
total across test binaries; lib alone was 62 -> 67.)

## Generation self-check
Generator re-run reproduces the final file byte-for-byte (cmp identical,
SHA-256 4446351fa944eaf889dddf96a35fcfde51be3279e2be760984e3e2b8f52d6a5c).
Independent verify (verify_sample7.py, separate code path) on 9 sampled
rows (indices 0,5,17,33,49,62,78,91,99): object VA, ctor VA, name and
value re-derived from body bytes and compared to the generated file:
9/9 MATCH. Naming grep (FUN_/DAT_/Cls_/GlobalObjectO2): clean.
Fresh vs replaced: 3 rows fresh (unimplemented), 97 rows replaced-
differing (their ini_registry.rs static-table entries remain as INI
file data; the generated runtime construction+registration is the
replacement implementation of these rows).

## Full slice-7 row table (100 rows, ledger-line order)
| # | ledger line | row VA | verdict | ctor (family) | name | value |
|---|---|---|---|---|---|---|
| 1 | 104 | 0x00c85c60 | 関数あるが中身が違う | 0x43b7f0 (A) | uInterior Cell Buffer:General | 0x3 |
| 2 | 106 | 0x00c85cf0 | 関数あるが中身が違う | 0x43b7f0 (A) | sEnvReduceColor:Weather | '255,255,255,255' |
| 3 | 107 | 0x00c85d10 | 関数あるが中身が違う | 0x43b7f0 (A) | sLerpCloseColor:Weather | '255,255,255,255' |
| 4 | 108 | 0x00c85d30 | 関数あるが中身が違う | 0x43b7f0 (A) | sBumpFadeColor:Weather | '255,255,255,255' |
| 5 | 109 | 0x00c85eb0 | 関数あるが中身が違う | 0x43b7f0 (A) | iEntityBatchRemoveRate:HAVOK | 0x64 |
| 6 | 114 | 0x00c861f0 | 関数あるが中身が違う | 0x43b7f0 (A) | sLanguage:General | 'ENGLISH' |
| 7 | 115 | 0x00c86210 | 関数あるが中身が違う | 0x43b7f0 (A) | sFailureMessage:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 8 | 116 | 0x00c86230 | 関数あるが中身が違う | 0x43b7f0 (A) | sSysUtil_Retry:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 9 | 117 | 0x00c86250 | 関数あるが中身が違う | 0x43b7f0 (A) | sSysUtil_AutoSaveWarning:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 10 | 118 | 0x00c86270 | 関数あるが中身が違う | 0x43b7f0 (A) | sSysUtil_GameDataInsufficientSpace:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 11 | 119 | 0x00c86290 | 関数あるが中身が違う | 0x43b7f0 (A) | sSysUtil_GameDataCorrupt:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 12 | 120 | 0x00c862b0 | 関数あるが中身が違う | 0x43b7f0 (A) | sSysUtil_SaveDataCreateNew:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 13 | 121 | 0x00c862d0 | 関数あるが中身が違う | 0x43b7f0 (A) | sSysUtil_SaveDataInsufficientSpace:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 14 | 122 | 0x00c862f0 | 関数あるが中身が違う | 0x43b7f0 (A) | sSysUtil_DiscEject:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 15 | 123 | 0x00c86310 | 関数あるが中身が違う | 0x43b7f0 (A) | sSysUtil_DirtyDisc:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 16 | 124 | 0x00c86330 | 関数あるが中身が違う | 0x43b7f0 (A) | sThumbstick:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 17 | 125 | 0x00c86350 | 関数あるが中身が違う | 0x43b7f0 (A) | sDPad:LANGUAGE | 'No Default string.  Must be loaded from INIFile' |
| 18 | 127 | 0x00c865d0 | 関数あるが中身が違う | 0x43b7f0 (A) | sLocalMasterPath:General | 'Data\\' |
| 19 | 128 | 0x00c865f0 | 関数あるが中身が違う | 0x43b7f0 (A) | sLocalSavePath:General | 'Saves\\' |
| 20 | 129 | 0x00c86630 | 関数あるが中身が違う | 0x43b7f0 (A) | sMasterMismatchWarning:GeneralWarnings | 'One of the files that "%s" is dependent on has changed since the last save.' |
| 21 | 130 | 0x00c86650 | 関数あるが中身が違う | 0x43b7f0 (A) | sGeneralMasterMismatchWarning:GeneralWarnings | 'One or more plugins could not find the correct versions of the master files they depend on. Errors may occur during load or game play. Check the "Warnings.txt" file for more information.\r\n' |
| 22 | 248 | 0x00c8a930 | 関数あるが中身が違う | 0x491570 (B) | iMaxDecalsPerFrame:Display | 0xa |
| 23 | 249 | 0x00c8a950 | 関数あるが中身が違う | 0x491570 (B) | iMaxSkinDecalsPerFrame:Display | 0x3 |
| 24 | 250 | 0x00c8a970 | 関数あるが中身が違う | 0x491570 (B) | uMaxDecals:Decals | 0x64 |
| 25 | 251 | 0x00c8a990 | 関数あるが中身が違う | 0x43b7f0 (A) | uMaxSkinDecals:Decals | 0x18 |
| 26 | 252 | 0x00c8a9b0 | 関数あるが中身が違う | 0x43b7f0 (A) | uMaxSkinDecalPerActor:Decals | 0x3 |
| 27 | 262 | 0x00c8af00 | 関数がない未実装 | 0x43b7f0 (A) | uRefCount:BudgetCaps | 0x2bc |
| 28 | 263 | 0x00c8af20 | 関数あるが中身が違う | 0x43b7f0 (A) | uActorRefCount:BudgetCaps | 0x14 |
| 29 | 264 | 0x00c8af40 | 関数あるが中身が違う | 0x43b7f0 (A) | uActiveRefCount:BudgetCaps | 0x64 |
| 30 | 265 | 0x00c8af60 | 関数あるが中身が違う | 0x43b7f0 (A) | uAnimatedObjectsCount:BudgetCaps | 0x32 |
| 31 | 266 | 0x00c8af80 | 関数あるが中身が違う | 0x43b7f0 (A) | uParticlesCount:BudgetCaps | 0x1388 |
| 32 | 267 | 0x00c8afa0 | 関数あるが中身が違う | 0x43b7f0 (A) | uEmittersCount:BudgetCaps | 0x32 |
| 33 | 268 | 0x00c8afc0 | 関数あるが中身が違う | 0x43b7f0 (A) | uGeometryCount:BudgetCaps | 0x3e8 |
| 34 | 269 | 0x00c8afe0 | 関数あるが中身が違う | 0x43b7f0 (A) | uTriangleCount:BudgetCaps | 0x186a0 |
| 35 | 270 | 0x00c8b000 | 関数あるが中身が違う | 0x43b7f0 (A) | uWaterCount:BudgetCaps | 0xa |
| 36 | 271 | 0x00c8b020 | 関数あるが中身が違う | 0x43b7f0 (A) | uGeometryMemory:BudgetCaps | 0x500000 |
| 37 | 272 | 0x00c8b040 | 関数あるが中身が違う | 0x43b7f0 (A) | uTextureMemory:BudgetCaps | 0x1400000 |
| 38 | 273 | 0x00c8b060 | 関数あるが中身が違う | 0x43b7f0 (A) | uWaterMemory:BudgetCaps | 0x500000 |
| 39 | 274 | 0x00c8b080 | 関数あるが中身が違う | 0x43b7f0 (A) | uLightCount:BudgetCaps | 0xa |
| 40 | 275 | 0x00c8b0a0 | 関数あるが中身が違う | 0x43b7f0 (A) | uLightExcessGeometry:BudgetCaps | 0x64 |
| 41 | 276 | 0x00c8b0c0 | 関数あるが中身が違う | 0x43b7f0 (A) | uDecalCount:BudgetCaps | 0x1f4 |
| 42 | 277 | 0x00c8b0e0 | 関数あるが中身が違う | 0x43b7f0 (A) | uHavokTriCount:BudgetCaps | 0x1388 |
| 43 | 278 | 0x00c8b100 | 関数あるが中身が違う | 0x43b7f0 (A) | uRefCountInterior:BudgetCaps | 0x3e8 |
| 44 | 279 | 0x00c8b120 | 関数あるが中身が違う | 0x43b7f0 (A) | uActorRefCountInterior:BudgetCaps | 0x14 |
| 45 | 280 | 0x00c8b140 | 関数あるが中身が違う | 0x43b7f0 (A) | uActiveRefCountInterior:BudgetCaps | 0x64 |
| 46 | 281 | 0x00c8b160 | 関数あるが中身が違う | 0x43b7f0 (A) | uAnimatedObjectsCountInterior:BudgetCaps | 0x32 |
| 47 | 282 | 0x00c8b180 | 関数あるが中身が違う | 0x43b7f0 (A) | uParticlesCountInterior:BudgetCaps | 0x1388 |
| 48 | 283 | 0x00c8b1a0 | 関数あるが中身が違う | 0x43b7f0 (A) | uEmittersCountInterior:BudgetCaps | 0x32 |
| 49 | 284 | 0x00c8b1c0 | 関数あるが中身が違う | 0x43b7f0 (A) | uGeometryCountInterior:BudgetCaps | 0x3e8 |
| 50 | 285 | 0x00c8b1e0 | 関数あるが中身が違う | 0x43b7f0 (A) | uTriangleCountInterior:BudgetCaps | 0x186a0 |
| 51 | 286 | 0x00c8b200 | 関数あるが中身が違う | 0x43b7f0 (A) | uWaterCountInterior:BudgetCaps | 0xa |
| 52 | 287 | 0x00c8b220 | 関数あるが中身が違う | 0x43b7f0 (A) | uGeometryMemoryInterior:BudgetCaps | 0xa00000 |
| 53 | 288 | 0x00c8b240 | 関数あるが中身が違う | 0x43b7f0 (A) | uTextureMemoryInterior:BudgetCaps | 0x6400000 |
| 54 | 289 | 0x00c8b260 | 関数あるが中身が違う | 0x43b7f0 (A) | uWaterMemoryInterior:BudgetCaps | 0xa00000 |
| 55 | 290 | 0x00c8b280 | 関数あるが中身が違う | 0x43b7f0 (A) | uLightCountInterior:BudgetCaps | 0xa |
| 56 | 291 | 0x00c8b2c0 | 関数あるが中身が違う | 0x43b7f0 (A) | uDecalCountInterior:BudgetCaps | 0x1f4 |
| 57 | 292 | 0x00c8b2e0 | 関数あるが中身が違う | 0x43b7f0 (A) | uHavokTriCountInterior:BudgetCaps | 0x1388 |
| 58 | 293 | 0x00c8b5a0 | 関数あるが中身が違う | 0x43b7f0 (A) | uLoadedAreaNonActorMemoryBudgetCap:BudgetCaps | 0xb100000 |
| 59 | 294 | 0x00c8b5c0 | 関数あるが中身が違う | 0x43b7f0 (A) | uWastelandLODBudgetAdjustment:BudgetCaps | 0x1400000 |
| 60 | 295 | 0x00c8b5e0 | 関数あるが中身が違う | 0x43b7f0 (A) | uCityLODBudgetAdjustment:BudgetCaps | 0x500000 |
| 61 | 296 | 0x00c8b600 | 関数あるが中身が違う | 0x43b7f0 (A) | uActorMemoryBudgetCap:BudgetCaps | 0xa00000 |
| 62 | 306 | 0x00c8c550 | 関数がない未実装 | 0x491570 (B) | iSize W:Display | 0x280 |
| 63 | 307 | 0x00c8c570 | 関数がない未実装 | 0x491570 (B) | iSize H:Display | 0x1e0 |
| 64 | 308 | 0x00c8c6d0 | 関数あるが中身が違う | 0x491570 (B) | iShadowMode:Display | 0x3 |
| 65 | 309 | 0x00c8c850 | 関数あるが中身が違う | 0x491570 (B) | iWaterReflectWidth:Water | 0x200 |
| 66 | 310 | 0x00c8c870 | 関数あるが中身が違う | 0x491570 (B) | iWaterReflectHeight:Water | 0x200 |
| 67 | 311 | 0x00c8c930 | 関数あるが中身が違う | 0x43b7f0 (A) | iBlendType:BlurShader | 0x2 |
| 68 | 312 | 0x00c8c9a0 | 関数あるが中身が違う | 0x43b7f0 (A) | iBlurTexSize:BlurShader | 0x100 |
| 69 | 313 | 0x00c8cca0 | 関数あるが中身が違う | 0x43b7f0 (A) | iBlendType:BlurShaderHDR | 0x2 |
| 70 | 314 | 0x00c8ccc0 | 関数あるが中身が違う | 0x43b7f0 (A) | iNumBlurpasses:BlurShaderHDR | 0x2 |
| 71 | 315 | 0x00c8d640 | 関数あるが中身が違う | 0x491570 (B) | iActorShadowCountExt:Display | 0x2 |
| 72 | 316 | 0x00c8d6c0 | 関数あるが中身が違う | 0x491570 (B) | iShadowMapResolution:Display | 0x100 |
| 73 | 317 | 0x00c8d800 | 関数あるが中身が違う | 0x43b7f0 (A) | iLastHDRSetting | 0xffffffff |
| 74 | 318 | 0x00c8d900 | 関数あるが中身が違う | 0x491570 (B) | sD3DDevice:Display | '' |
| 75 | 361 | 0x00c8edd0 | 関数あるが中身が違う | 0x43b7f0 (A) | uMaxExteriorWaterReflections:Water | 0x2 |
| 76 | 363 | 0x00c8eee0 | 関数あるが中身が違う | 0x43b7f0 (A) | uSurfaceFPS:Water | 0xc |
| 77 | 364 | 0x00c8ef00 | 関数あるが中身が違う | 0x43b7f0 (A) | uNearWaterRadius:Water | 0x3e8 |
| 78 | 378 | 0x00c8f0d0 | 関数あるが中身が違う | 0x43b7f0 (A) | sSurfaceTexture:Water | 'water' |
| 79 | 577 | 0x00c954a0 | 関数あるが中身が違う | 0x43b7f0 (A) | uQuadraticMethod:bLightAttenuation | 0x2 |
| 80 | 602 | 0x00c96f70 | 関数あるが中身が違う | 0x43b7f0 (A) | iMaxGrassTypesPerTexure:Grass | 0x2 |
| 81 | 603 | 0x00c96f90 | 関数あるが中身が違う | 0x43b7f0 (A) | iGrassDensityEvalSize:Grass | 0x2 |
| 82 | 604 | 0x00c96fe0 | 関数あるが中身が違う | 0x43b7f0 (A) | iLandBorder1R:Landscape | 0xff |
| 83 | 605 | 0x00c97000 | 関数あるが中身が違う | 0x43b7f0 (A) | iLandBorder1G:Landscape | 0xff |
| 84 | 606 | 0x00c970a0 | 関数あるが中身が違う | 0x43b7f0 (A) | sDefaultLandDiffuseTexture:Landscape | 'DirtWasteland01.dds' |
| 85 | 607 | 0x00c970c0 | 関数あるが中身が違う | 0x43b7f0 (A) | sDefaultLandNormalTexture:Landscape | 'DirtWasteland01_N.dds' |
| 86 | 620 | 0x00c97b80 | 関数あるが中身が違う | 0x43b7f0 (A) | iMinGrassSize:Grass | 0x50 |
| 87 | 622 | 0x00c97db0 | 関数あるが中身が違う | 0x43b7f0 (A) | iWaterNoiseResolution:Water | 0x100 |
| 88 | 671 | 0x00c9b650 | 関数あるが中身が違う | 0x43b7f0 (A) | sFileTypeGame:Voice | 'mp3' |
| 89 | 672 | 0x00c9b670 | 関数あるが中身が違う | 0x43b7f0 (A) | sFileTypeSource:Voice | 'wav' |
| 90 | 673 | 0x00c9b690 | 関数あるが中身が違う | 0x43b7f0 (A) | sFileTypeLip:Voice | 'lip' |
| 91 | 674 | 0x00c9b6b0 | 関数あるが中身が違う | 0x43b7f0 (A) | sFileTypeLTF:Voice | 'ltf' |
| 92 | 703 | 0x00c9d220 | 関数あるが中身が違う | 0x43b7f0 (A) | iMaxViewCasterPicksHavok:Interface | 0xa |
| 93 | 704 | 0x00c9d240 | 関数あるが中身が違う | 0x43b7f0 (A) | iMaxViewCasterPicksGamebryo:Interface | 0xa |
| 94 | 705 | 0x00c9d430 | 関数あるが中身が違う | 0x5752c0 (C) | sHitSpot:HIT | 'Bip01 Spine2' |
| 95 | 706 | 0x00c9d450 | 関数あるが中身が違う | 0x5752c0 (C) | sHitStart:HIT | 'Bip01 Spine1' |
| 96 | 707 | 0x00c9d470 | 関数あるが中身が違う | 0x5752c0 (C) | sRHand:HIT | '1.0, 1.0' |
| 97 | 708 | 0x00c9d490 | 関数あるが中身が違う | 0x5752c0 (C) | sRForeArm:HIT | '1.0, 1.0' |
| 98 | 709 | 0x00c9d4b0 | 関数あるが中身が違う | 0x5752c0 (C) | sRUpperArm:HIT | '0.2, 0.5' |
| 99 | 710 | 0x00c9d4d0 | 関数あるが中身が違う | 0x5752c0 (C) | sLHand:HIT | '1.0, 1.0' |
| 100 | 711 | 0x00c9d4f0 | 関数あるが中身が違う | 0x5752c0 (C) | sLForeArm:HIT | '1.0, 1.0' |

## Slice-8 remainder (full enumeration, 39 G-B + 1 G-B prime)
| # | ledger line | row VA | verdict | ctor (family) | name | value |
|---|---|---|---|---|---|---|
| 101 | 712 | 0x00c9d510 | 関数あるが中身が違う | 0x5752c0 (C) | sLUpperArm:HIT | '0.2, 0.5' |
| 102 | 713 | 0x00c9d530 | 関数あるが中身が違う | 0x5752c0 (C) | sSpine2:HIT | '0.5, 0.7' |
| 103 | 714 | 0x00c9d550 | 関数あるが中身が違う | 0x5752c0 (C) | sSpine1:HIT | '0.6, 0.8' |
| 104 | 715 | 0x00c9d570 | 関数あるが中身が違う | 0x5752c0 (C) | sBody:HIT | '1.0, 1.0' |
| 105 | 716 | 0x00c9d590 | 関数あるが中身が違う | 0x5752c0 (C) | sHead:HIT | '0.4, 0.6' |
| 106 | 717 | 0x00c9d5b0 | 関数あるが中身が違う | 0x5752c0 (C) | sHitSpot:QUADHIT | 'Bip01 Head' |
| 107 | 718 | 0x00c9d5d0 | 関数あるが中身が違う | 0x5752c0 (C) | sHitStart:QUADHIT | 'Bip01 Head' |
| 108 | 719 | 0x00c9d5f0 | 関数あるが中身が違う | 0x5752c0 (C) | sRCalf:QUADHIT | '1.0, 1.0' |
| 109 | 720 | 0x00c9d610 | 関数あるが中身が違う | 0x5752c0 (C) | sRThigh:QUADHIT | '1.0, 1.0' |
| 110 | 721 | 0x00c9d630 | 関数あるが中身が違う | 0x5752c0 (C) | sRForeArm:QUADHIT | '1.0, 1.0' |
| 111 | 722 | 0x00c9d650 | 関数あるが中身が違う | 0x5752c0 (C) | sRUpperArm:QUADHIT | '1.0, 1.0' |
| 112 | 723 | 0x00c9d670 | 関数あるが中身が違う | 0x5752c0 (C) | sLCalf:QUADHIT | '1.0, 1.0' |
| 113 | 724 | 0x00c9d690 | 関数あるが中身が違う | 0x5752c0 (C) | sLThigh:QUADHIT | '1.0, 1.0' |
| 114 | 725 | 0x00c9d6b0 | 関数あるが中身が違う | 0x5752c0 (C) | sLForeArm:QUADHIT | '1.0, 1.0' |
| 115 | 726 | 0x00c9d6d0 | 関数あるが中身が違う | 0x5752c0 (C) | sLUpperArm:QUADHIT | '1.0, 1.0' |
| 116 | 727 | 0x00c9d6f0 | 関数あるが中身が違う | 0x5752c0 (C) | sSpine2:QUADHIT | '1.0, 1.0' |
| 117 | 728 | 0x00c9d710 | 関数あるが中身が違う | 0x5752c0 (C) | sSpine1:QUADHIT | '1.0, 1.0' |
| 118 | 729 | 0x00c9d730 | 関数あるが中身が違う | 0x5752c0 (C) | sBody:QUADHIT | '1.0, 1.0' |
| 119 | 730 | 0x00c9d750 | 関数あるが中身が違う | 0x5752c0 (C) | sHead:QUADHIT | '0.3, 0.9' |
| 120 | 731 | 0x00c9d770 | 関数あるが中身が違う | 0x5752c0 (C) | sHead:DEFAULT | '1.0, 1.0' |
| 121 | 732 | 0x00c9d790 | 関数あるが中身が違う | 0x5752c0 (C) | sBody:DEFAULT | '1.0, 1.0' |
| 122 | 733 | 0x00c9d7b0 | 関数あるが中身が違う | 0x5752c0 (C) | sSpine1:DEFAULT | '1.0, 1.0' |
| 123 | 734 | 0x00c9d7d0 | 関数あるが中身が違う | 0x5752c0 (C) | sSpine2:DEFAULT | '1.0, 1.0' |
| 124 | 735 | 0x00c9d7f0 | 関数あるが中身が違う | 0x5752c0 (C) | sLUpperArm:DEFAULT | '1.0, 1.0' |
| 125 | 736 | 0x00c9d810 | 関数あるが中身が違う | 0x5752c0 (C) | sLForeArm:DEFAULT | '1.0, 1.0' |
| 126 | 737 | 0x00c9d830 | 関数あるが中身が違う | 0x5752c0 (C) | sLHand:DEFAULT | '1.0, 1.0' |
| 127 | 738 | 0x00c9d850 | 関数あるが中身が違う | 0x5752c0 (C) | sLThigh:DEFAULT | '1.0, 1.0' |
| 128 | 739 | 0x00c9d870 | 関数あるが中身が違う | 0x5752c0 (C) | sLCalf:DEFAULT | '1.0, 1.0' |
| 129 | 740 | 0x00c9d890 | 関数あるが中身が違う | 0x5752c0 (C) | sLFoot:DEFAULT | '1.0, 1.0' |
| 130 | 741 | 0x00c9d8b0 | 関数あるが中身が違う | 0x5752c0 (C) | sRUpperArm:DEFAULT | '1.0, 1.0' |
| 131 | 742 | 0x00c9d8d0 | 関数あるが中身が違う | 0x5752c0 (C) | sRForeArm:DEFAULT | '1.0, 1.0' |
| 132 | 743 | 0x00c9d8f0 | 関数あるが中身が違う | 0x5752c0 (C) | sRHand:DEFAULT | '1.0f, 1.0' |
| 133 | 744 | 0x00c9d910 | 関数あるが中身が違う | 0x5752c0 (C) | sRThigh:DEFAULT | '1.0, 1.0' |
| 134 | 745 | 0x00c9d930 | 関数あるが中身が違う | 0x5752c0 (C) | sRCalf:DEFAULT | '1.0, 1.0' |
| 135 | 746 | 0x00c9d950 | 関数あるが中身が違う | 0x5752c0 (C) | sRFoot:DEFAULT | '1.0, 1.0' |
| 136 | 747 | 0x00c9d970 | 関数あるが中身が違う | 0x5752c0 (C) | sTail:DEFAULT | '1.0, 1.0' |
| 137 | 748 | 0x00c9d990 | 関数あるが中身が違う | 0x5752c0 (C) | sShield:DEFAULT | '1.0, 1.0' |
| 138 | 749 | 0x00c9d9b0 | 関数あるが中身が違う | 0x5752c0 (C) | sQuiver:DEFAULT | '1.0, 1.0' |
| 139 | 750 | 0x00c9d9d0 | 関数あるが中身が違う | 0x5752c0 (C) | sPonyTail:DEFAULT | '1.0, 1.0' |
| G-B prime | 300 | 0x00c8b9b0 | 関数がない未実装 | 0x00aa5c40 (variant, push imm only) | (object 0x0106e594, arg 1, from prep sweep) | 1 |

## Stage
Stage: COMPLETE (committed locally, no push, no ledger flips).
