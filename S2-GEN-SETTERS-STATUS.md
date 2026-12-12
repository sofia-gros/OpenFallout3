# S2-GEN-SETTERS-STATUS — arg-store/const setter family (206 rows, GEN-FAMILIES-3 family #1)

Lane: S2-GEN-SETTERS-IMPL (PC implementation/generation, int6 lineage direct, no ledger flips; RA follows per batch)
Worktree: A:\Project\openfo3-s2-w52, branch port/s2-w52, base int6 HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (to verify)
Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified cca1519163124089e768cfe336c416a5 OK (2026-12-05)
Scratch: ~/workspace/openfallout3/step2-scratch-gen-setters/
Family (from FAMILY-CENSUS-3.md §5a, binary-measured): 5 exact skeletons —
 A: `mov eax,MEM; mov MEM,eax; ret IMM` x54
 B: `mov al,MEM; mov MEM,al; ret IMM` x50
 C: `fld MEM; fstp MEM; ret IMM` x36
 D: `mov MEM,IMM; ret` x43
 E: bool-flag `cmp MEM,IMM; je IMM; or MEM,IMM; ret IMM` x23
Params = (arg slot/stack offset, field offset, width, immediate where present, ret imm).

## Stages
- [x] Inputs read (FAMILY-CENSUS-3, GEN-THUNK-1 discipline: generation replaces WRITING, never CHECKING — every row element-reviewed against binary)
- [x] Candidate table (206 rows below; all 206 re-verified 未実装 in canonical ledgers, none already-合格; binary skeleton re-verified per row from exe bytes)
- [x] Owner identification pass (#28): RTTI vtable + CHD base-resolution -> 129 identified / 8 ambiguous folds excluded / 60 no-vtable excluded / 9 global-store deviations excluded
- [x] Binary parameter extraction: capstone per row; A/B/C arg slot always [esp+4], ret imm 4; D ret 0; E and-branch verified complementary (bit single, mask = ~bit) for all 23 E rows (incl. word/dword widths)
- [x] Worktree A:\Project\openfo3-s2-w52 created (local clone of openfo3-int6), branch port/s2-w52, HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 verified, git identity set
- [x] Baselines (PC, A:\tmp\s2t-w52, CARGO_BUILD_JOBS=2, before editing): fo3_combat 98 passed/0 failed; fo3_esm 366/0; fo3_gamebryo_core 278/0; fo3_physics 21/0; fo3_navigation 2/0
- [x] Generate code + per-skeleton discriminating tests (28 new per-struct test fns; expectations from binary-extracted params. First run caught one bad hand-computed float constant in MY tests — 0xc0a0_0000 for -5.25, correct bits 0xc0a8_0000 — fixed in the tests only; the generated code was right)
- [x] Post-change tests: fo3_combat 106/0 (+8), fo3_esm 377/0 (+11), fo3_gamebryo_core 285/0 (+7), fo3_physics 22/0 (+1), fo3_navigation 3/0 (+1) — delta = exactly the 28 new test fns, 0 failures
- [x] Commits (local only, no push). Split per crate (not per skeleton: each State struct mixes skeletons, so per-crate commits are the reviewable unit). Process check immediately before committing: cargo/rustc processes present on the PC belonged to other lanes (started 20:30, after this lane's post-change run had finished with POSTCHANGE DONE); no cargo/rustc against w52 was running.
  - d7a884d16c70c1890bcc6c4710aea5ab20a458d6 fo3_combat (95 rows)
  - 17e097c41916c0c27dd3b6a094e6d68d240af833 fo3_esm (22 rows)
  - c3d003ff33b741f15a9a0a24bc9d41b67582224d fo3_gamebryo_core (10 rows)
  - da1d54eefafea7097ccdcbc79088afc69a00344d fo3_physics (1 row)
  - b87c2ab65b36a2e1841fbdcb1421454ca41aad21 fo3_navigation (1 row)
  Tree clean after commits (git status --porcelain empty).

## Progress notes
- Generation done locally (129 setters + per-struct tests) in scratch tree/; layout verifier: no lost fields, no type changes, no overlaps vs the base files.
- 4 pre-existing size assertions updated for structs that grew by newly proven fields: TesGrassState 0x64->0x68, TesObjectTreeState 0x84->0x8c, MobileObjectState 0x2c->0x80, DetailedActorPathHandlerState 0xdf->0xe0 (alignment after adding its dword field). BsTempEffectState converted from unit struct to field-carrying struct (its only use was inside form_accessors.rs; its constant test updated to ::default()).
- Baselines running on PC since ~20:12 JST (target A:\tmp\s2t-w52): fo3_combat 98 passed / 0 failed; fo3_esm 361 passed / 0 failed; fo3_gamebryo_core + fo3_physics + fo3_navigation still running at last check.

## Candidate table
(being built in scratch; appended below when extraction completes)
## Progress notes
- Generation done locally (129 setters + per-struct tests) in scratch tree/; layout verifier: no lost fields, no type changes, no overlaps vs the base files.
- 4 pre-existing size assertions updated for structs that grew by newly proven fields: TesGrassState 0x64->0x68, TesObjectTreeState 0x84->0x8c, MobileObjectState 0x2c->0x80, DetailedActorPathHandlerState 0xdf->0xe0 (alignment after adding its dword field). BsTempEffectState converted from unit struct to field-carrying struct (its only use was inside form_accessors.rs; its constant test updated to ::default()).
- Baselines running on PC since ~20:12 JST (target A:\tmp\s2t-w52): fo3_combat 98 passed / 0 failed; fo3_esm 361 passed / 0 failed; fo3_gamebryo_core + fo3_physics + fo3_navigation still running at last check.

## Candidate table (206 rows; full machine table: step2-scratch-gen-setters/family206_lines.json)
Classification after binary re-verification + RTTI/CHD owner identification (#28):
- IDENTIFIED (unique defining owner proven by RTTI vtable + class-hierarchy): 129 rows -> generated
- EXCLUDED global-store deviation: 9 rows (body stores to an absolute global address, not a this-member; skeleton deviation recorded per row)
- EXCLUDED ambiguous ICF fold: 8 rows (VA present in vtables of unrelated hierarchies; no single defining owner provable)
- EXCLUDED no-vtable: 60 rows (no RTTI vtable entry; owner only a decomp stand-in name; identity unprovable -> never generated under a guessed owner)

| ledger:line | VA | skel | verdict | owner (RTTI) | params | disposition |
|---|---|---|---|---|---|---|
| G014:27 | 005e3000 | D_const | 関数がない未実装 | - | off=0x18 w=1 imm=1 bit=None ret=0 | EXCLUDED no-vtable |
| G014:296 | 005fc770 | D_const | 関数がない未実装 | - | off=0x24 w=2 imm=65535 bit=None ret=0 | EXCLUDED no-vtable |
| G017:284 | 0069e400 | D_const | 関数がない未実装 | - | off=0x118 w=1 imm=0 bit=None ret=0 | EXCLUDED no-vtable |
| G018:105 | 0070c860 | B_arg8 | 関数がない未実装 | Actor | off=0x138 w=1 imm=None bit=None ret=4 | GENERATE |
| G018:118 | 0070c930 | A_arg32 | 関数がない未実装 | Actor | off=0x198 w=4 imm=None bit=None ret=4 | GENERATE |
| G019:162 | 007526d0 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x134 w=1 imm=None bit=None ret=4 | GENERATE |
| G019:205 | 00754e20 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x1da w=1 imm=None bit=None ret=4 | GENERATE |
| G020:147 | 0076b3e0 | A_arg32 | 関数がない未実装 | PlayerCharacter | off=0x150 w=4 imm=None bit=None ret=4 | GENERATE |
| G020:148 | 0076b3f0 | A_arg32 | 関数がない未実装 | - | off=0x154 w=4 imm=None bit=None ret=4 | EXCLUDED ambiguous-fold |
| G020:184 | 0076cc00 | B_arg8 | 関数がない未実装 | - | off=0x6b8 w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G020:206 | 0076d2d0 | B_arg8 | 関数がない未実装 | PlayerCharacter | off=0x644 w=1 imm=None bit=None ret=4 | GENERATE |
| G020:222 | 0076db40 | D_const | 関数がない未実装 | - | off=0x7a4 w=1 imm=0 bit=None ret=0 | EXCLUDED no-vtable |
| G020:374 | 0077b310 | A_arg32 | 関数がない未実装 | PlayerCharacter | off=0x918 w=4 imm=None bit=None ret=4 | GENERATE |
| G020:376 | 0077b330 | A_arg32 | 関数がない未実装 | PlayerCharacter | off=0x690 w=4 imm=None bit=None ret=4 | GENERATE |
| G020:378 | 0077b350 | A_arg32 | 関数がない未実装 | PlayerCharacter | off=0x694 w=4 imm=None bit=None ret=4 | GENERATE |
| G021:328 | 007ddb80 | B_arg8 | 関数がない未実装 | - | off=0x76 w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G022:19 | 007e1220 | A_arg32 | 関数がない未実装 | DetailedActorPathHandler | off=0x60 w=4 imm=None bit=None ret=4 | GENERATE |
| G022:271 | 007f9320 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=14811188 bit=None ret=0 | EXCLUDED no-vtable |
| G022:286 | 007f9940 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=14811304 bit=None ret=0 | EXCLUDED no-vtable |
| G022:287 | 007f9950 | D_const | 関数がない未実装 | BSSysInfoSystemUtility | off=0x4 w=4 imm=16 bit=None ret=0 | GENERATE |
| G022:314 | 007faff0 | D_const | 関数がない未実装 | - | off=0x21 w=1 imm=1 bit=None ret=0 | EXCLUDED no-vtable |
| G025:148 | 0090c750 | C_argf32 | 関数がない未実装 | - | off=0x84 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G025:149 | 0090c760 | C_argf32 | 関数がない未実装 | - | off=0x88 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G030:141 | 009f22d0 | B_arg8 | 関数がない未実装 | - | off=0x61 w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G041:13 | 0050c9d0 | D_const | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| G041:62 | 00830d10 | A_arg32 | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| G041:231 | 00ad5a40 | D_const | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| G069:50 | 0082a040 | A_arg32 | 関数がない未実装 | - | off=0x3b8 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G072:2 | 0041eae0 | A_arg32 | 関数がない未実装 | - | off=0x10 w=4 imm=None bit=None ret=4 | EXCLUDED ambiguous-fold |
| G074:14 | 00456780 | D_const | 関数がない未実装 | - | off=0x4 w=4 imm=0 bit=None ret=0 | EXCLUDED ambiguous-fold |
| G204:4 | 00985220 | B_arg8 | 関数がない未実装 | - | off=0x1e23 w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G261:3 | 0073afb0 | C_argf32 | 関数がない未実装 | LowProcess | off=0xa8 w=4 imm=None bit=None ret=4 | GENERATE |
| G263:5 | 00a6a9f0 | C_argf32 | 関数がない未実装 | - | off=0x8 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G289:8 | 008f8400 | B_arg8 | 関数がない未実装 | - | off=0xbe w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G289:10 | 008f8440 | C_argf32 | 関数がない未実装 | hkpMotion | off=0xcc w=4 imm=None bit=None ret=4 | GENERATE |
| G312:4 | 00451790 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=14404152 bit=None ret=0 | EXCLUDED no-vtable |
| G345:102 | 004023c0 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=14367024 bit=None ret=0 | EXCLUDED no-vtable |
| G345:313 | 00423f40 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=14382936 bit=None ret=0 | EXCLUDED no-vtable |
| G345:354 | 004280b0 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=0 bit=None ret=0 | EXCLUDED no-vtable |
| G345:369 | 00ad3ad0 | A_arg32 | 関数がない未実装 | - | off=0x84 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G346:25 | 0073b1a0 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x68 w=4 imm=None bit=None ret=4 | GENERATE |
| G346:51 | 00adeb50 | A_arg32 | 関数がない未実装 | - | off=0x90 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G346:119 | 00af22c0 | A_arg32 | 関数がない未実装 | - | off=0x6c w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G347:17 | 0073aed0 | A_arg32 | 関数がない未実装 | LowProcess | off=0x58 w=4 imm=None bit=None ret=4 | GENERATE |
| G347:58 | 00b222f0 | B_arg8 | 関数がない未実装 | - | off=0x2 w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G347:63 | 00b22ca0 | B_arg8 | 関数がない未実装 | - | off=0x5c w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G347:112 | 00b30c70 | A_arg32 | 関数がない未実装 | - | off=0x7c w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G347:158 | 00b35560 | A_arg32 | 関数がない未実装 | - | off=0x80 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G347:256 | 00aaa8d0 | B_arg8 | 関数がない未実装 | NiPSysModifier | off=0x14 w=1 imm=None bit=None ret=4 | GENERATE |
| G347:275 | 00b86380 | A_arg32 | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| G348:187 | 00424900 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=14383256 bit=None ret=0 | EXCLUDED no-vtable |
| G349:5 | 00456960 | B_arg8 | 関数がない未実装 | - | off=0xc w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G349:150 | 00959c80 | C_argf32 | 関数がない未実装 | - | off=0xf8 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G349:176 | 00c242b0 | A_arg32 | 関数がない未実装 | - | off=0x28 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G349:242 | 0044e820 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=14399740 bit=None ret=0 | EXCLUDED no-vtable |
| G349:363 | 009e27d0 | C_argf32 | 関数がない未実装 | - | off=0x18 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G349:366 | 009e2810 | C_argf32 | 関数がない未実装 | - | off=0x10 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G349:368 | 009e2830 | C_argf32 | 関数がない未実装 | - | off=0x14 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G351:113 | 00a68e20 | D_const | 関数がない未実装 | - | off=0xc w=4 imm=0 bit=None ret=0 | EXCLUDED no-vtable |
| G351:362 | 00d98200 | D_const | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| G351:390 | 00a75260 | B_arg8 | 関数がない未実装 | - | off=0xc w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| G352:239 | 00456750 | D_const | 関数がない未実装 | - | off=0x0 w=4 imm=14406616 bit=None ret=0 | EXCLUDED no-vtable |
| S002:66 | 00422820 | E_boolflag | 関数がない未実装 | - | off=0xc w=1 imm=None bit=1 ret=4 | EXCLUDED no-vtable |
| S002:68 | 00422850 | E_boolflag | 関数がない未実装 | - | off=0xc w=1 imm=None bit=2 ret=4 | EXCLUDED no-vtable |
| S002:77 | 004229d0 | E_boolflag | 関数がない未実装 | - | off=0x18 w=2 imm=None bit=1 ret=4 | EXCLUDED no-vtable |
| S002:78 | 004229f0 | E_boolflag | 関数がない未実装 | - | off=0x18 w=2 imm=None bit=512 ret=4 | EXCLUDED no-vtable |
| S002:221 | 004272d0 | D_const | 関数がない未実装 | - | off=0x10 w=1 imm=0 bit=None ret=0 | EXCLUDED ambiguous-fold |
| S002:409 | 00432c90 | E_boolflag | 関数がない未実装 | - | off=0x30 w=4 imm=None bit=1 ret=4 | EXCLUDED no-vtable |
| S002:451 | 00433fe0 | B_arg8 | 関数がない未実装 | - | off=0xb5 w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| S004:124 | 004a56f0 | D_const | 関数がない未実装 | BGSMovableStatic | off=0x50 w=4 imm=0 bit=None ret=0 | GENERATE |
| S004:308 | 004ae3d0 | A_arg32 | 関数がない未実装 | TESGrass | off=0x50 w=4 imm=None bit=None ret=4 | GENERATE |
| S004:314 | 004ae430 | E_boolflag | 関数がない未実装 | TESGrass | off=0x64 w=1 imm=None bit=1 ret=4 | GENERATE |
| S004:316 | 004ae460 | E_boolflag | 関数がない未実装 | TESGrass | off=0x64 w=1 imm=None bit=2 ret=4 | GENERATE |
| S004:318 | 004ae490 | E_boolflag | 関数がない未実装 | TESGrass | off=0x64 w=1 imm=None bit=4 ret=4 | GENERATE |
| S004:437 | 004b4470 | D_const | 関数がない未実装 | - | off=0x178 w=4 imm=0 bit=None ret=0 | EXCLUDED ambiguous-fold |
| S004:471 | 004b65d0 | D_const | 関数がない未実装 | TESObjectCLOT | off=0x54 w=4 imm=3 bit=None ret=0 | GENERATE |
| S004:495 | 004b7c40 | E_boolflag | 関数がない未実装 | - | off=0x84 w=1 imm=None bit=8 ret=4 | EXCLUDED no-vtable |
| S004:554 | 004bafc0 | C_argf32 | 関数がない未実装 | TESObjectTREE | off=0x6c w=4 imm=None bit=None ret=4 | GENERATE |
| S004:556 | 004bafe0 | C_argf32 | 関数がない未実装 | TESObjectTREE | off=0x70 w=4 imm=None bit=None ret=4 | GENERATE |
| S004:558 | 004bb000 | C_argf32 | 関数がない未実装 | TESObjectTREE | off=0x74 w=4 imm=None bit=None ret=4 | GENERATE |
| S004:560 | 004bb020 | C_argf32 | 関数がない未実装 | TESObjectTREE | off=0x78 w=4 imm=None bit=None ret=4 | GENERATE |
| S004:562 | 004bb040 | C_argf32 | 関数がない未実装 | TESObjectTREE | off=0x7c w=4 imm=None bit=None ret=4 | GENERATE |
| S004:565 | 004bb090 | C_argf32 | 関数がない未実装 | TESObjectTREE | off=0x84 w=4 imm=None bit=None ret=4 | GENERATE |
| S004:566 | 004bb0b0 | C_argf32 | 関数がない未実装 | TESObjectTREE | off=0x88 w=4 imm=None bit=None ret=4 | GENERATE |
| S005:208 | 004d3320 | E_boolflag | 関数がない未実装 | - | off=0x24 w=1 imm=None bit=1 ret=4 | EXCLUDED no-vtable |
| S005:239 | 004d3b40 | E_boolflag | 関数がない未実装 | - | off=0x24 w=1 imm=None bit=16 ret=4 | EXCLUDED no-vtable |
| S007:25 | 00501140 | E_boolflag | 関数がない未実装 | - | off=0x4c w=1 imm=None bit=8 ret=4 | EXCLUDED no-vtable |
| S009:85 | 00544670 | D_const | 関数がない未実装 | BGSHeadPart | off=0x44 w=1 imm=0 bit=None ret=0 | GENERATE |
| S009:338 | 0054e900 | A_arg32 | 関数がない未実装 | TESCreature | off=0x140 w=4 imm=None bit=None ret=4 | GENERATE |
| S009:340 | 0054e920 | A_arg32 | 関数がない未実装 | TESCreature | off=0x144 w=4 imm=None bit=None ret=4 | GENERATE |
| S009:363 | 00550750 | A_arg32 | 関数がない未実装 | TESCreature | off=0x118 w=4 imm=None bit=None ret=4 | GENERATE |
| S009:366 | 00550ec0 | D_const | 関数がない未実装 | TESEyes | off=0x30 w=1 imm=0 bit=None ret=0 | GENERATE |
| S009:399 | 005522b0 | D_const | 関数がない未実装 | TESHair | off=0x48 w=1 imm=0 bit=None ret=0 | GENERATE |
| S009:470 | 00555590 | A_arg32 | 関数がない未実装 | TESNPC | off=0x1b4 w=4 imm=None bit=None ret=4 | GENERATE |
| S009:522 | 0055a020 | A_arg32 | 関数がない未実装 | - | off=0x194 w=4 imm=None bit=None ret=4 | EXCLUDED ambiguous-fold |
| S010:419 | 0057f110 | D_const | 関数がない未実装 | - | off=0x24 w=1 imm=0 bit=None ret=0 | EXCLUDED no-vtable |
| S011:153 | 0x00587ff0 | B_arg8 | 関数がない未実装 | BSFaceGenAnimationData | off=0x18c w=1 imm=None bit=None ret=4 | GENERATE |
| S011:427 | 0x005998b0 | B_arg8 | 関数がない未実装 | BSFaceGenNiNode | off=0xd6 w=1 imm=None bit=None ret=4 | GENERATE |
| S011:429 | 0x005998d0 | B_arg8 | 関数がない未実装 | BSFaceGenNiNode | off=0xd8 w=1 imm=None bit=None ret=4 | GENERATE |
| S011:431 | 0x005998f0 | B_arg8 | 関数がない未実装 | BSFaceGenNiNode | off=0xd5 w=1 imm=None bit=None ret=4 | GENERATE |
| S012:63 | 005a3b30 | E_boolflag | 関数がない未実装 | - | off=0x1c w=4 imm=None bit=1048576 ret=4 | EXCLUDED no-vtable |
| S012:95 | 005a4a00 | E_boolflag | 関数がない未実装 | - | off=0x1c w=4 imm=None bit=16384 ret=4 | EXCLUDED no-vtable |
| S012:312 | 005af390 | D_const | 関数がない未実装 | BSTempEffect | off=0x14 w=1 imm=1 bit=None ret=0 | GENERATE |
| S012:391 | 005b84d0 | A_arg32 | 関数がない未実装 | - | off=0x104 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| S013:7 | 00600960 | D_const | 関数がない未実装 | - | off=0x4 w=4 imm=14437824 bit=None ret=0 | EXCLUDED no-vtable |
| S013:375 | 006154f0 | D_const | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| S013:376 | 00615500 | D_const | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| S013:625 | 0061e1f0 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0xf0 w=4 imm=None bit=None ret=4 | GENERATE |
| S015:83 | 006a8d70 | B_arg8 | 関数がない未実装 | MobileObject | off=0x7f w=1 imm=None bit=None ret=4 | GENERATE |
| S015:128 | 006b1a70 | D_const | 関数がない未実装 | MagicHitEffect | off=0x1c w=4 imm=0 bit=None ret=0 | GENERATE |
| S015:129 | 006a05b0 | A_arg32 | 関数がない未実装 | - | off=0x48 w=4 imm=None bit=None ret=4 | EXCLUDED ambiguous-fold |
| S015:130 | 006bc580 | A_arg32 | 関数がない未実装 | - | off=0x4c w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| S015:230 | 006a7210 | D_const | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| S015:279 | 006a8f80 | E_boolflag | 関数がない未実装 | - | off=0x294 w=4 imm=None bit=1048576 ret=4 | EXCLUDED no-vtable |
| S016:330 | 006d45c0 | D_const | 関数がない未実装 | - | off=0xe w=1 imm=1 bit=None ret=0 | EXCLUDED no-vtable |
| S016:331 | 006d45d0 | D_const | 関数がない未実装 | - | off=0xf w=1 imm=1 bit=None ret=0 | EXCLUDED no-vtable |
| S017:494 | 006f7f30 | A_arg32 | 関数がない未実装 | Actor | off=0x13c w=4 imm=None bit=None ret=4 | GENERATE |
| S017:495 | 006f7f40 | B_arg8 | 関数がない未実装 | - | off=0x11a w=1 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| S017:605 | 006fa6a0 | E_boolflag | 関数がない未実装 | - | off=0x294 w=4 imm=None bit=262144 ret=4 | EXCLUDED no-vtable |
| S018:177 | 00727ad0 | C_argf32 | 関数がない未実装 | - | off=0x34 w=4 imm=None bit=None ret=4 | EXCLUDED no-vtable |
| S018:189 | 00728200 | C_argf32 | 関数がない未実装 | Character | off=0x1ac w=4 imm=None bit=None ret=4 | GENERATE |
| S018:192 | 00728230 | B_arg8 | 関数がない未実装 | Character | off=0x1a9 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:219 | 00729ad0 | B_arg8 | 関数がない未実装 | Creature | off=0x1a0 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:340 | 007306e0 | A_arg32 | 関数がない未実装 | HighProcess | off=0x3a4 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:342 | 00730700 | A_arg32 | 関数がない未実装 | HighProcess | off=0x3a8 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:434 | 0073ae10 | E_boolflag | 関数がない未実装 | LowProcess | off=0x30 w=1 imm=None bit=2 ret=4 | GENERATE |
| S018:437 | 0073ae50 | E_boolflag | 関数がない未実装 | LowProcess | off=0x30 w=1 imm=None bit=16 ret=4 | GENERATE |
| S018:439 | 0073ae80 | E_boolflag | 関数がない未実装 | LowProcess | off=0x30 w=1 imm=None bit=4 ret=4 | GENERATE |
| S018:441 | 0073aeb0 | C_argf32 | 関数がない未実装 | LowProcess | off=0xa4 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:444 | 0073aef0 | E_boolflag | 関数がない未実装 | LowProcess | off=0x30 w=1 imm=None bit=1 ret=4 | GENERATE |
| S018:446 | 0073af20 | E_boolflag | 関数がない未実装 | LowProcess | off=0x30 w=1 imm=None bit=32 ret=4 | GENERATE |
| S018:448 | 0073af50 | E_boolflag | 関数がない未実装 | LowProcess | off=0x30 w=1 imm=None bit=128 ret=4 | GENERATE |
| S018:450 | 0073af80 | E_boolflag | 関数がない未実装 | LowProcess | off=0x30 w=1 imm=None bit=8 ret=4 | GENERATE |
| S018:452 | 0073afd0 | A_arg32 | 関数がない未実装 | MiddleLowProcess | off=0xb4 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:455 | 0073b000 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x160 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:456 | 0073b020 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x1bc w=4 imm=None bit=None ret=4 | GENERATE |
| S018:458 | 0073b040 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x168 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:466 | 0073b0e0 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x130 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:470 | 0073b130 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x1d8 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:476 | 0073b1c0 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x13c w=1 imm=None bit=None ret=4 | GENERATE |
| S018:478 | 0073b1e0 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x164 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:479 | 0073b1f0 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x158 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:481 | 0073b210 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x15c w=4 imm=None bit=None ret=4 | GENERATE |
| S018:484 | 0073b240 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x16c w=4 imm=None bit=None ret=4 | GENERATE |
| S018:487 | 0073b270 | C_argf32 | 関数がない未実装 | MiddleHighProcess | off=0x170 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:489 | 0073b290 | C_argf32 | 関数がない未実装 | MiddleHighProcess | off=0x174 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:491 | 0073b2b0 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0xe0 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:492 | 0073b2c0 | D_const | 関数がない未実装 | MiddleHighProcess | off=0x180 w=1 imm=1 bit=None ret=0 | GENERATE |
| S018:494 | 0073b2e0 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x188 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:496 | 0073b300 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x224 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:497 | 0073b310 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x18d w=1 imm=None bit=None ret=4 | GENERATE |
| S018:499 | 0073b330 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x18b w=1 imm=None bit=None ret=4 | GENERATE |
| S018:503 | 0073b380 | D_const | 関数がない未実装 | MiddleHighProcess | off=0x18c w=1 imm=0 bit=None ret=0 | GENERATE |
| S018:507 | 0073b3c0 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x228 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:510 | 0073b3f0 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x1d9 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:511 | 0073b400 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x19c w=1 imm=None bit=None ret=4 | GENERATE |
| S018:513 | 0073b420 | B_arg8 | 関数がない未実装 | MiddleHighProcess | off=0x19d w=1 imm=None bit=None ret=4 | GENERATE |
| S018:516 | 0073b450 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x10c w=4 imm=None bit=None ret=4 | GENERATE |
| S018:517 | 0073b460 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x1a4 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:521 | 0073b4c0 | C_argf32 | 関数がない未実装 | MiddleHighProcess | off=0x23c w=4 imm=None bit=None ret=4 | GENERATE |
| S018:523 | 0073b4e0 | C_argf32 | 関数がない未実装 | MiddleHighProcess | off=0x234 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:526 | 0073b510 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x244 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:528 | 0073b530 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x248 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:530 | 0073b550 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x24c w=4 imm=None bit=None ret=4 | GENERATE |
| S018:532 | 0073b570 | A_arg32 | 関数がない未実装 | MiddleHighProcess | off=0x250 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:540 | 0073b610 | A_arg32 | 関数がない未実装 | HighProcess | off=0x394 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:542 | 0073b630 | B_arg8 | 関数がない未実装 | HighProcess | off=0x2ec w=1 imm=None bit=None ret=4 | GENERATE |
| S018:547 | 0073b6a0 | B_arg8 | 関数がない未実装 | HighProcess | off=0x449 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:549 | 0073b6c0 | A_arg32 | 関数がない未実装 | HighProcess | off=0x364 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:551 | 0073b6e0 | A_arg32 | 関数がない未実装 | HighProcess | off=0x304 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:555 | 0073b760 | B_arg8 | 関数がない未実装 | HighProcess | off=0x324 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:557 | 0073b780 | C_argf32 | 関数がない未実装 | HighProcess | off=0x308 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:559 | 0073b7a0 | C_argf32 | 関数がない未実装 | HighProcess | off=0x328 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:561 | 0073b7c0 | B_arg8 | 関数がない未実装 | HighProcess | off=0x341 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:563 | 0073b7e0 | C_argf32 | 関数がない未実装 | HighProcess | off=0x32c w=4 imm=None bit=None ret=4 | GENERATE |
| S018:565 | 0073b800 | B_arg8 | 関数がない未実装 | HighProcess | off=0x36c w=1 imm=None bit=None ret=4 | GENERATE |
| S018:568 | 0073b840 | C_argf32 | 関数がない未実装 | HighProcess | off=0x334 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:570 | 0073b860 | C_argf32 | 関数がない未実装 | HighProcess | off=0x370 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:572 | 0073b880 | B_arg8 | 関数がない未実装 | HighProcess | off=0x36d w=1 imm=None bit=None ret=4 | GENERATE |
| S018:574 | 0073b8a0 | D_const | 関数がない未実装 | HighProcess | off=0x398 w=1 imm=0 bit=None ret=0 | GENERATE |
| S018:575 | 0073b8b0 | B_arg8 | 関数がない未実装 | HighProcess | off=0x3b1 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:578 | 0073b8e0 | B_arg8 | 関数がない未実装 | HighProcess | off=0x3c8 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:580 | 0073b900 | A_arg32 | 関数がない未実装 | HighProcess | off=0x3c4 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:581 | 0073b910 | B_arg8 | 関数がない未実装 | HighProcess | off=0x3c9 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:584 | 0073b940 | B_arg8 | 関数がない未実装 | HighProcess | off=0x340 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:587 | 0073b970 | C_argf32 | 関数がない未実装 | HighProcess | off=0x2c0 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:594 | 0073b9e0 | A_arg32 | 関数がない未実装 | HighProcess | off=0x348 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:596 | 0073ba00 | B_arg8 | 関数がない未実装 | HighProcess | off=0x3d8 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:598 | 0073ba20 | C_argf32 | 関数がない未実装 | HighProcess | off=0x2f0 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:600 | 0073ba40 | C_argf32 | 関数がない未実装 | HighProcess | off=0x3bc w=4 imm=None bit=None ret=4 | GENERATE |
| S018:602 | 0073ba60 | C_argf32 | 関数がない未実装 | HighProcess | off=0x3c0 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:604 | 0073ba80 | B_arg8 | 関数がない未実装 | HighProcess | off=0x35c w=1 imm=None bit=None ret=4 | GENERATE |
| S018:609 | 0073bad0 | B_arg8 | 関数がない未実装 | HighProcess | off=0x435 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:612 | 0073bb00 | A_arg32 | 関数がない未実装 | HighProcess | off=0x444 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:614 | 0073bb20 | D_const | 関数がない未実装 | HighProcess | off=0x414 w=4 imm=0 bit=None ret=0 | GENERATE |
| S018:616 | 0073bb40 | B_arg8 | 関数がない未実装 | HighProcess | off=0x434 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:619 | 0073bb70 | C_argf32 | 関数がない未実装 | HighProcess | off=0x408 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:620 | 0073bb80 | C_argf32 | 関数がない未実装 | HighProcess | off=0x440 w=4 imm=None bit=None ret=4 | GENERATE |
| S018:622 | 0073bbd0 | B_arg8 | 関数がない未実装 | HighProcess | off=0x410 w=1 imm=None bit=None ret=4 | GENERATE |
| S018:625 | 0073bc00 | D_const | 関数がない未実装 | HighProcess | off=0x40c w=4 imm=0 bit=None ret=0 | GENERATE |
| S018:627 | 0073bc20 | D_const | 関数がない未実装 | HighProcess | off=0x368 w=4 imm=0 bit=None ret=0 | GENERATE |
| S023:149 | 00bc8600 | D_const | 関数がない未実装 | - | off=0x0 w=None imm=None bit=None ret=None | EXCLUDED global-store |
| S023:292 | 00bcecb0 | B_arg8 | 関数がない未実装 | BSWin32FileCache | off=0x45 w=1 imm=None bit=None ret=4 | GENERATE |
| S023:512 | 00bd81f0 | C_argf32 | 関数がない未実装 | BSAudioListener | off=0x40 w=4 imm=None bit=None ret=4 | GENERATE |
| S023:513 | 00bd8200 | A_arg32 | 関数がない未実装 | - | off=0x44 w=4 imm=None bit=None ret=4 | EXCLUDED ambiguous-fold |
| S023:514 | 00bd8210 | C_argf32 | 関数がない未実装 | BSAudioListener | off=0x3c w=4 imm=None bit=None ret=4 | GENERATE |

## Implemented rows (129) — implemented in the 5 commits below; NO ledger rows flipped (RA follows per batch)

- G018:105 | 0070c860 | B_arg8 | owner Actor | field 0x138
- G018:118 | 0070c930 | A_arg32 | owner Actor | field 0x198
- G019:162 | 007526d0 | B_arg8 | owner MiddleHighProcess | field 0x134
- G019:205 | 00754e20 | B_arg8 | owner MiddleHighProcess | field 0x1da
- G020:147 | 0076b3e0 | A_arg32 | owner PlayerCharacter | field 0x150
- G020:206 | 0076d2d0 | B_arg8 | owner PlayerCharacter | field 0x644
- G020:374 | 0077b310 | A_arg32 | owner PlayerCharacter | field 0x918
- G020:376 | 0077b330 | A_arg32 | owner PlayerCharacter | field 0x690
- G020:378 | 0077b350 | A_arg32 | owner PlayerCharacter | field 0x694
- G022:19 | 007e1220 | A_arg32 | owner DetailedActorPathHandler | field 0x60
- G022:287 | 007f9950 | D_const | owner BSSysInfoSystemUtility | field 0x4
- G261:3 | 0073afb0 | C_argf32 | owner LowProcess | field 0xa8
- G289:10 | 008f8440 | C_argf32 | owner hkpMotion | field 0xcc
- G346:25 | 0073b1a0 | A_arg32 | owner MiddleHighProcess | field 0x68
- G347:17 | 0073aed0 | A_arg32 | owner LowProcess | field 0x58
- G347:256 | 00aaa8d0 | B_arg8 | owner NiPSysModifier | field 0x14
- S004:124 | 004a56f0 | D_const | owner BGSMovableStatic | field 0x50
- S004:308 | 004ae3d0 | A_arg32 | owner TESGrass | field 0x50
- S004:314 | 004ae430 | E_boolflag | owner TESGrass | field 0x64
- S004:316 | 004ae460 | E_boolflag | owner TESGrass | field 0x64
- S004:318 | 004ae490 | E_boolflag | owner TESGrass | field 0x64
- S004:471 | 004b65d0 | D_const | owner TESObjectCLOT | field 0x54
- S004:554 | 004bafc0 | C_argf32 | owner TESObjectTREE | field 0x6c
- S004:556 | 004bafe0 | C_argf32 | owner TESObjectTREE | field 0x70
- S004:558 | 004bb000 | C_argf32 | owner TESObjectTREE | field 0x74
- S004:560 | 004bb020 | C_argf32 | owner TESObjectTREE | field 0x78
- S004:562 | 004bb040 | C_argf32 | owner TESObjectTREE | field 0x7c
- S004:565 | 004bb090 | C_argf32 | owner TESObjectTREE | field 0x84
- S004:566 | 004bb0b0 | C_argf32 | owner TESObjectTREE | field 0x88
- S009:85 | 00544670 | D_const | owner BGSHeadPart | field 0x44
- S009:338 | 0054e900 | A_arg32 | owner TESCreature | field 0x140
- S009:340 | 0054e920 | A_arg32 | owner TESCreature | field 0x144
- S009:363 | 00550750 | A_arg32 | owner TESCreature | field 0x118
- S009:366 | 00550ec0 | D_const | owner TESEyes | field 0x30
- S009:399 | 005522b0 | D_const | owner TESHair | field 0x48
- S009:470 | 00555590 | A_arg32 | owner TESNPC | field 0x1b4
- S011:153 | 0x00587ff0 | B_arg8 | owner BSFaceGenAnimationData | field 0x18c
- S011:427 | 0x005998b0 | B_arg8 | owner BSFaceGenNiNode | field 0xd6
- S011:429 | 0x005998d0 | B_arg8 | owner BSFaceGenNiNode | field 0xd8
- S011:431 | 0x005998f0 | B_arg8 | owner BSFaceGenNiNode | field 0xd5
- S012:312 | 005af390 | D_const | owner BSTempEffect | field 0x14
- S013:625 | 0061e1f0 | A_arg32 | owner MiddleHighProcess | field 0xf0
- S015:83 | 006a8d70 | B_arg8 | owner MobileObject | field 0x7f
- S015:128 | 006b1a70 | D_const | owner MagicHitEffect | field 0x1c
- S017:494 | 006f7f30 | A_arg32 | owner Actor | field 0x13c
- S018:189 | 00728200 | C_argf32 | owner Character | field 0x1ac
- S018:192 | 00728230 | B_arg8 | owner Character | field 0x1a9
- S018:219 | 00729ad0 | B_arg8 | owner Creature | field 0x1a0
- S018:340 | 007306e0 | A_arg32 | owner HighProcess | field 0x3a4
- S018:342 | 00730700 | A_arg32 | owner HighProcess | field 0x3a8
- S018:434 | 0073ae10 | E_boolflag | owner LowProcess | field 0x30
- S018:437 | 0073ae50 | E_boolflag | owner LowProcess | field 0x30
- S018:439 | 0073ae80 | E_boolflag | owner LowProcess | field 0x30
- S018:441 | 0073aeb0 | C_argf32 | owner LowProcess | field 0xa4
- S018:444 | 0073aef0 | E_boolflag | owner LowProcess | field 0x30
- S018:446 | 0073af20 | E_boolflag | owner LowProcess | field 0x30
- S018:448 | 0073af50 | E_boolflag | owner LowProcess | field 0x30
- S018:450 | 0073af80 | E_boolflag | owner LowProcess | field 0x30
- S018:452 | 0073afd0 | A_arg32 | owner MiddleLowProcess | field 0xb4
- S018:455 | 0073b000 | A_arg32 | owner MiddleHighProcess | field 0x160
- S018:456 | 0073b020 | A_arg32 | owner MiddleHighProcess | field 0x1bc
- S018:458 | 0073b040 | B_arg8 | owner MiddleHighProcess | field 0x168
- S018:466 | 0073b0e0 | A_arg32 | owner MiddleHighProcess | field 0x130
- S018:470 | 0073b130 | B_arg8 | owner MiddleHighProcess | field 0x1d8
- S018:476 | 0073b1c0 | B_arg8 | owner MiddleHighProcess | field 0x13c
- S018:478 | 0073b1e0 | A_arg32 | owner MiddleHighProcess | field 0x164
- S018:479 | 0073b1f0 | A_arg32 | owner MiddleHighProcess | field 0x158
- S018:481 | 0073b210 | A_arg32 | owner MiddleHighProcess | field 0x15c
- S018:484 | 0073b240 | A_arg32 | owner MiddleHighProcess | field 0x16c
- S018:487 | 0073b270 | C_argf32 | owner MiddleHighProcess | field 0x170
- S018:489 | 0073b290 | C_argf32 | owner MiddleHighProcess | field 0x174
- S018:491 | 0073b2b0 | B_arg8 | owner MiddleHighProcess | field 0xe0
- S018:492 | 0073b2c0 | D_const | owner MiddleHighProcess | field 0x180
- S018:494 | 0073b2e0 | B_arg8 | owner MiddleHighProcess | field 0x188
- S018:496 | 0073b300 | A_arg32 | owner MiddleHighProcess | field 0x224
- S018:497 | 0073b310 | B_arg8 | owner MiddleHighProcess | field 0x18d
- S018:499 | 0073b330 | B_arg8 | owner MiddleHighProcess | field 0x18b
- S018:503 | 0073b380 | D_const | owner MiddleHighProcess | field 0x18c
- S018:507 | 0073b3c0 | B_arg8 | owner MiddleHighProcess | field 0x228
- S018:510 | 0073b3f0 | B_arg8 | owner MiddleHighProcess | field 0x1d9
- S018:511 | 0073b400 | B_arg8 | owner MiddleHighProcess | field 0x19c
- S018:513 | 0073b420 | B_arg8 | owner MiddleHighProcess | field 0x19d
- S018:516 | 0073b450 | A_arg32 | owner MiddleHighProcess | field 0x10c
- S018:517 | 0073b460 | A_arg32 | owner MiddleHighProcess | field 0x1a4
- S018:521 | 0073b4c0 | C_argf32 | owner MiddleHighProcess | field 0x23c
- S018:523 | 0073b4e0 | C_argf32 | owner MiddleHighProcess | field 0x234
- S018:526 | 0073b510 | A_arg32 | owner MiddleHighProcess | field 0x244
- S018:528 | 0073b530 | A_arg32 | owner MiddleHighProcess | field 0x248
- S018:530 | 0073b550 | A_arg32 | owner MiddleHighProcess | field 0x24c
- S018:532 | 0073b570 | A_arg32 | owner MiddleHighProcess | field 0x250
- S018:540 | 0073b610 | A_arg32 | owner HighProcess | field 0x394
- S018:542 | 0073b630 | B_arg8 | owner HighProcess | field 0x2ec
- S018:547 | 0073b6a0 | B_arg8 | owner HighProcess | field 0x449
- S018:549 | 0073b6c0 | A_arg32 | owner HighProcess | field 0x364
- S018:551 | 0073b6e0 | A_arg32 | owner HighProcess | field 0x304
- S018:555 | 0073b760 | B_arg8 | owner HighProcess | field 0x324
- S018:557 | 0073b780 | C_argf32 | owner HighProcess | field 0x308
- S018:559 | 0073b7a0 | C_argf32 | owner HighProcess | field 0x328
- S018:561 | 0073b7c0 | B_arg8 | owner HighProcess | field 0x341
- S018:563 | 0073b7e0 | C_argf32 | owner HighProcess | field 0x32c
- S018:565 | 0073b800 | B_arg8 | owner HighProcess | field 0x36c
- S018:568 | 0073b840 | C_argf32 | owner HighProcess | field 0x334
- S018:570 | 0073b860 | C_argf32 | owner HighProcess | field 0x370
- S018:572 | 0073b880 | B_arg8 | owner HighProcess | field 0x36d
- S018:574 | 0073b8a0 | D_const | owner HighProcess | field 0x398
- S018:575 | 0073b8b0 | B_arg8 | owner HighProcess | field 0x3b1
- S018:578 | 0073b8e0 | B_arg8 | owner HighProcess | field 0x3c8
- S018:580 | 0073b900 | A_arg32 | owner HighProcess | field 0x3c4
- S018:581 | 0073b910 | B_arg8 | owner HighProcess | field 0x3c9
- S018:584 | 0073b940 | B_arg8 | owner HighProcess | field 0x340
- S018:587 | 0073b970 | C_argf32 | owner HighProcess | field 0x2c0
- S018:594 | 0073b9e0 | A_arg32 | owner HighProcess | field 0x348
- S018:596 | 0073ba00 | B_arg8 | owner HighProcess | field 0x3d8
- S018:598 | 0073ba20 | C_argf32 | owner HighProcess | field 0x2f0
- S018:600 | 0073ba40 | C_argf32 | owner HighProcess | field 0x3bc
- S018:602 | 0073ba60 | C_argf32 | owner HighProcess | field 0x3c0
- S018:604 | 0073ba80 | B_arg8 | owner HighProcess | field 0x35c
- S018:609 | 0073bad0 | B_arg8 | owner HighProcess | field 0x435
- S018:612 | 0073bb00 | A_arg32 | owner HighProcess | field 0x444
- S018:614 | 0073bb20 | D_const | owner HighProcess | field 0x414
- S018:616 | 0073bb40 | B_arg8 | owner HighProcess | field 0x434
- S018:619 | 0073bb70 | C_argf32 | owner HighProcess | field 0x408
- S018:620 | 0073bb80 | C_argf32 | owner HighProcess | field 0x440
- S018:622 | 0073bbd0 | B_arg8 | owner HighProcess | field 0x410
- S018:625 | 0073bc00 | D_const | owner HighProcess | field 0x40c
- S018:627 | 0073bc20 | D_const | owner HighProcess | field 0x368
- S023:292 | 00bcecb0 | B_arg8 | owner BSWin32FileCache | field 0x45
- S023:512 | 00bd81f0 | C_argf32 | owner BSAudioListener | field 0x40
- S023:514 | 00bd8210 | C_argf32 | owner BSAudioListener | field 0x3c
