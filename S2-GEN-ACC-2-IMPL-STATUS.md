# S2-GEN-ACC-2-IMPL STATUS
Lane: S2-GEN-ACC-2-IMPL (ACC-2, 50 rows, ledger-S018, canon file src/f3staging/f3blk_00720000_o2.cpp, first half of the block)
Worktree: A:\Project\openfo3-s2-w31, branch port/s2-w31, expected HEAD 853c0cb (GEN-ACC-1) — VERIFIED (git status clean, git log head 853c0cb, branch port/s2-w31)
Exe MD5 re-verified VM copy: cca1519163124089e768cfe336c416a5 OK
Scratch: ~/workspace/openfallout3/step2-scratch-gen-acc-2/ (sweep_own.py + own_sweep.json, confirm_probable.py, confirm_a410.py)
Telemetry before work: RAM free 64.2%, A: free 107 GB, C: free 30.9 GB (above the 30 GB floor), GPU 42 C — all within limits.

## Scope
50 rows from prep primary_rows.tsv slice ACC-2 (VA 0x00721a50–0x0073b4b0), all ledger-S018.tsv, canon file f3blk_00720000_o2.cpp.
Class identity source: step2-scratch-classid-acc/classid.tsv (ACC-2 = 47 IDENTIFIED / 3 PROBABLE / 0 UNIDENTIFIED).
Parameters (disp / constant / channel / ret-imm) come ONLY from my own exe sweep (STEP 0 below), never from tables on trust.

## Ledger baseline (live count, before coding)
- ledger-S018.tsv: 659 data rows — 未実装 586, 現代化層 68, データ差異 3, 移植側のみ 2, 合格 0.
- All 50 ACC-2 candidate rows: verdict 関数がない未実装. None already-合格 / 現代化層. None excluded up front on verdict grounds.

## Stages
- [x] Inputs read (PREP-REPORT, CLASSID-REPORT + classid.tsv, RULES, brief template, ACC-1 precedent status); exe MD5 verified; ledger baseline counted
- [x] STEP 0 per-row table (own exe sweep + classid identity + port type)
- [x] PROBABLE-row confirmations (3 rows: 0x0072a410, 0x0073b340, 0x0073b3a0 — all CONFIRMED, see below)
- [x] Crate-home decision recorded with evidence
- [x] Worktree HEAD/status verified on PC (853c0cb, clean)
- [x] Implementation + honest unit tests
- [x] Scoped cargo check per touched crate (private target A:\tmp\s2t-w31)
- [x] Local commit on port/s2-w31 + hash + full row list recorded here immediately

## STEP 0 — per-row table
Own capstone sweep of the exe (sweep_own.py / own_sweep.json): every row's skeleton + parameter below is from the binary bytes I read this lane; all 50 match the classid/prep parameters, with two refinements the tables lacked: 0x0072b240 is movsx from a WORD (i16->i32) while 0x0073b1b0 is movsx from a BYTE (i8->i32); the 0x00727070 global pointee bits are 0xff7fffff (-f32::MAX, read from the exe data section this lane).
Return types from the ledger SIG (element set): mov eax rows = i32 except 0x0073b230 = u32; mov al rows = u8 except 0x00729ae0 and 0x0073b340 = i8 (SIG char); movsx rows = i32; fld rows = f32.
Port type: NEW structs in the new module (see Crate home) — no landed type exists for any of these classes (tree-wide grep for the class names and for actor/creature types: zero hits).

| ledger line | VA | exe skeleton + param (own sweep) | classid identity (conf) | port shape |
|---|---|---|---|---|
| 22 | 0x00721a50 | fld1 ; ret 8 | MagicCaster (IDENTIFIED) | method, 2 i32 args, -> f32 = 1.0 |
| 146 | 0x00727070 | fld dword [0x00db7260] ; ret 8 (pointee bits 0xff7fffff) | BaseProcess (IDENTIFIED) | method, 2 i32 args, -> f32 = -f32::MAX |
| 155 | 0x007271a0 | mov eax, 0x101 ; ret 0x18 | BaseProcess (IDENTIFIED) | method, 6 i32 args, -> i32 = 0x101 |
| 157 | 0x007271c0 | fldz ; ret 0x0c | BaseProcess (IDENTIFIED) | method, 3 i32 args, -> f32 = 0.0 |
| 188 | 0x007281f0 | mov al, [ecx+0x1a8] ; ret | Character (IDENTIFIED) | byte field 0x1a8 -> u8 |
| 190 | 0x00728210 | fld dword [ecx+0x1ac] ; ret | Character (IDENTIFIED) | float field 0x1ac -> f32 |
| 191 | 0x00728220 | mov al, [ecx+0x1a9] ; ret | Character (IDENTIFIED) | byte field 0x1a9 -> u8 |
| 220 | 0x00729ae0 | mov al, [ecx+0x1a0] ; ret | Creature (IDENTIFIED) | signed byte field 0x1a0 -> i8 (SIG char) |
| 250 | 0x0072a410 | mov ax, 5 ; ret 4 | PlayerCharacter tail member (PROBABLE -> CONFIRMED, see below) | method on PlayerTailData, 1 i32 arg, -> u16 = 5 |
| 270 | 0x0072b060 | mov eax, [ecx+0x1c0] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x1c0 -> i32 |
| 276 | 0x0072b240 | movsx eax, word [ecx+0x2e4] ; ret | HighProcess (IDENTIFIED) | sign-extended word field 0x2e4 -> i32 |
| 277 | 0x0072b250 | mov eax, [ecx+0x2e8] ; ret | HighProcess (IDENTIFIED) | dword field 0x2e8 -> i32 |
| 341 | 0x007306f0 | mov eax, [ecx+0x3a4] ; ret | HighProcess (IDENTIFIED) | dword field 0x3a4 -> i32 |
| 343 | 0x00730710 | mov eax, [ecx+0x3a8] ; ret | HighProcess (IDENTIFIED) | dword field 0x3a8 -> i32 |
| 440 | 0x0073aea0 | fld dword [ecx+0xa4] ; ret | LowProcess (IDENTIFIED) | float field 0xa4 -> f32 |
| 442 | 0x0073aec0 | mov eax, [ecx+0x58] ; ret | LowProcess (IDENTIFIED) | dword field 0x58 -> i32 |
| 451 | 0x0073afc0 | fld dword [ecx+0xac] ; ret | LowProcess (IDENTIFIED) | float field 0xac -> f32 |
| 453 | 0x0073afe0 | mov eax, [ecx+0x1b8] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x1b8 -> i32 |
| 454 | 0x0073aff0 | mov eax, [ecx+0x160] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x160 -> i32 |
| 457 | 0x0073b030 | mov al, [ecx+0x168] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x168 -> u8 |
| 459 | 0x0073b050 | mov eax, [ecx+0x114] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x114 -> i32 |
| 460 | 0x0073b060 | mov al, [ecx+0x124] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x124 -> u8 |
| 461 | 0x0073b070 | mov al, [ecx+0x125] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x125 -> u8 |
| 463 | 0x0073b0a0 | mov al, [ecx+0x126] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x126 -> u8 |
| 464 | 0x0073b0b0 | mov al, [ecx+0x127] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x127 -> u8 |
| 465 | 0x0073b0c0 | mov al, [ecx+0x128] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x128 -> u8 |
| 468 | 0x0073b100 | fld dword [ecx+0x1d0] ; ret | MiddleHighProcess (IDENTIFIED) | float field 0x1d0 -> f32 |
| 471 | 0x0073b140 | mov al, [ecx+0x1d8] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x1d8 -> u8 |
| 472 | 0x0073b150 | fld dword [ecx+0x1d4] ; ret | MiddleHighProcess (IDENTIFIED) | float field 0x1d4 -> f32 |
| 475 | 0x0073b1b0 | movsx eax, byte [ecx+0x13c] ; ret | MiddleHighProcess (IDENTIFIED) | sign-extended byte field 0x13c -> i32 |
| 477 | 0x0073b1d0 | mov eax, [ecx+0x164] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x164 -> i32 |
| 480 | 0x0073b200 | mov eax, [ecx+0x158] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x158 -> i32 |
| 482 | 0x0073b220 | mov eax, [ecx+0x15c] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x15c -> i32 |
| 483 | 0x0073b230 | mov eax, [ecx+0x16c] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x16c -> u32 (SIG unsigned int) |
| 485 | 0x0073b250 | mov al, [ecx+0x17c] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x17c -> u8 |
| 486 | 0x0073b260 | fld dword [ecx+0x170] ; ret | MiddleHighProcess (IDENTIFIED) | float field 0x170 -> f32 |
| 488 | 0x0073b280 | fld dword [ecx+0x174] ; ret | MiddleHighProcess (IDENTIFIED) | float field 0x174 -> f32 |
| 490 | 0x0073b2a0 | mov al, [ecx+0xe0] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0xe0 -> u8 |
| 493 | 0x0073b2d0 | mov al, [ecx+0x188] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x188 -> u8 |
| 495 | 0x0073b2f0 | mov eax, [ecx+0x224] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x224 -> i32 |
| 498 | 0x0073b320 | mov al, [ecx+0x18d] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x18d -> u8 |
| 500 | 0x0073b340 | mov al, [ecx+0x18b] ; ret | MiddleHighProcess (PROBABLE -> CONFIRMED, see below) | signed byte field 0x18b -> i8 (SIG char) |
| 505 | 0x0073b3a0 | mov al, [ecx+0x18c] ; ret | MiddleHighProcess (PROBABLE -> CONFIRMED, see below) | byte field 0x18c -> u8 |
| 506 | 0x0073b3b0 | mov eax, [ecx+0x1ac] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x1ac -> i32 |
| 508 | 0x0073b3d0 | mov al, [ecx+0x228] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x228 -> u8 |
| 509 | 0x0073b3e0 | mov al, [ecx+0x1d9] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x1d9 -> u8 |
| 512 | 0x0073b410 | mov al, [ecx+0x19c] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x19c -> u8 |
| 514 | 0x0073b430 | mov al, [ecx+0x19d] ; ret | MiddleHighProcess (IDENTIFIED) | byte field 0x19d -> u8 |
| 515 | 0x0073b440 | mov eax, [ecx+0x10c] ; ret | MiddleHighProcess (IDENTIFIED) | dword field 0x10c -> i32 |
| 520 | 0x0073b4b0 | fld dword [ecx+0x238] ; ret | MiddleHighProcess (IDENTIFIED) | float field 0x238 -> f32 |

STEP 0 RESULT: implement 50 / exclude 0 (all 3 PROBABLE rows confirmed below; no UNIDENTIFIED rows in this slice).

## PROBABLE confirmations (executed this lane, binary-first; scripts in scratch)
- 0x0073b340 (line 500) + 0x0073b3a0 (line 505) — specified step: check the corresponding slot in the BSFaceGenAnimationData vtable. EXECUTED (confirm_probable.py): the BSFaceGenAnimationData vtable (COL-backed, at 0xdfb61c) holds the two VAs at consecutive slots 50/51, neighboured by that class's own getters in the 0x586310–0x588090 region — so the BSFaceGen presence is a genuine second vtable occurrence (an identical-body fold of two byte getters), not a scan over-extension. The MiddleHighProcess vtable (at 0xe1685c) holds them at slots 420 and 285, neighboured by the process getter cluster (0x73b330, 0x73afa0/0x73afb0, 0x73b360/0x73b380/0x73b390). The two hierarchies share no base (hierarchy.json: BSFaceGenAnimationData descends from the NiObject line; MiddleHighProcess from BaseProcess/LowProcess/MiddleLowProcess). For THIS ledger row the canon file is the AI-process file f3blk_00720000, and +0x18b/+0x18c complete the flag cluster whose +0x18d sibling (0x0073b320) is IDENTIFIED MiddleHighProcess. OUTCOME: CONFIRMED as MiddleHighProcess for the S018 rows; the fold is recorded here for RA.
- 0x0072a410 (line 250) — specified step: full trace of edi at the caller call site to name the member object. EXECUTED (confirm_a410.py): the sole caller (in the PlayerCharacter method at 0x00770a10) sets edi = ecx (the PlayerCharacter this) in its prologue and, immediately before the call, sets ecx = lea [edi + 0x7b0] with one stack argument pushed — so the callee's this is the member subobject at offset 0x7B0 of PlayerCharacter. The decomp's PlayerCharacter layout names that member `tail` (a tail-data block; the caller is a serialized-size computation that adds this method's return + 6 into the size total). OUTCOME: CONFIRMED — implemented as a method on a PlayerTailData struct (the PlayerCharacter tail member), returning the constant word 5 with the one-argument stdcall shape (ret 4) reproduced in the signature.

## Crate home
Initial decision (superseded by the coordinator steer below): new module in fo3_gamebryo_core, on the extra_data.rs precedent, after a tree-wide grep found no existing type for any of these classes. One file was staged on the PC under that plan and has been removed again (never committed; git status verified clean of it).

COORDINATOR STEER (received mid-lane, 2026-12-05): S2-GEN-ACC-3-IMPL landed the second half of this same canon block (ledger-S018 lines 522–635) in a NEW module `crates/fo3_combat/src/ai_process.rs` (commit 40a3662 on port/s2-w32, base INT-12), as #[repr(C)] state structs carrying only proven fields at proven offsets. To keep the block in ONE home, ACC-2 is placed in the same crate + module path/name, in ACC-3's conventions, so integration is a union of two halves of one file.
DECISION: ACCEPTED — no contradiction with my step-0 evidence (the block is one canon file; my earlier "no home exists" finding stands, and fo3_combat::ai_process is the home ACC-3 created for exactly this file's classes). Implementation follows ACC-3's landed conventions exactly, read from w32 this lane: structs named `<Class>State`, #[repr(C)], pub typed fields `field_0xNNN` with `_pad_0xNNN` gaps, manual Default (all-zero) with the same comment, getters `field_0xNNN()` (sign/zero extension where the body performs it), one `pub mod ai_process;` line in fo3_combat's lib.rs. My MiddleHighProcessState / HighProcessState field sets are disjoint from ACC-3's (verified offset-by-offset), so the union merge only merges field lists + impl blocks. Constant/stdcall rows (no proven fields) become methods on unit state structs (BaseProcessState, MagicCasterState, PlayerTailData) with the SIG's argument shape (ret-imm/4 parameters), since vtable membership (classid M1) proves the this-pointer the decomp SIG omits.
Files on PC (SHA-256 verified after scp): crates/fo3_combat/src/ai_process.rs (new, 582 lines, 50 accessors + 8 tests) + crates/fo3_combat/src/lib.rs (+1 line). Generated by scratch emit_rust2.py from params.json, which is parsed from my own exe sweep (generate.py) — no hand-typed parameters.

## Stages (continued)
- [x] Implementation + honest unit tests written and placed (fo3_combat::ai_process)
- [x] Scoped cargo check/test for fo3_combat (private target A:\tmp\s2t-w31): telemetry first (RAM free 64.9%, A: 106.7 GB, C: 30.9 GB, GPU 41 C — within limits); `cargo test -p fo3_combat ai_process` (CARGO_BUILD_JOBS=3) — 9 passed, 0 failed (the one `unused import` warning is pre-existing in another fo3_combat file; ai_process.rs has no imports). No cargo/rustc process was running against w31 immediately before commit.
- [x] Local commit on port/s2-w31 + hash + full row list recorded here immediately

## Commit
COMMITTED: **9c12fe2** on port/s2-w31 (base 853c0cb). 2 files changed, 583 insertions: crates/fo3_combat/src/ai_process.rs (new) + crates/fo3_combat/src/lib.rs (+1 line). Tree clean after commit. No ledger rows flipped by this lane.

## Implemented rows (50) — ledger-S018.tsv, canon file src/f3staging/f3blk_00720000_o2.cpp
Format: line · VA · exe skeleton + parameter (own sweep) · identity · port accessor in fo3_combat::ai_process.
- 22 · 0x00721a50 · fld1 ; ret 8 · MagicCaster · MagicCasterState::constant_float_one (2 i32 args) -> f32 = 1.0
- 146 · 0x00727070 · fld dword [abs] ; ret 8, pointee bits 0xff7fffff · BaseProcess · BaseProcessState::constant_negative_float_max (2 i32 args) -> f32
- 155 · 0x007271a0 · mov eax, 0x101 ; ret 0x18 · BaseProcess · BaseProcessState::constant_int_257 (6 i32 args) -> i32
- 157 · 0x007271c0 · fldz ; ret 0x0c · BaseProcess · BaseProcessState::constant_float_zero (3 i32 args) -> f32 = 0.0
- 188 · 0x007281f0 · mov al, [ecx+0x1a8] · Character · CharacterState::field_0x1a8 -> u8
- 190 · 0x00728210 · fld dword [ecx+0x1ac] · Character · CharacterState::field_0x1ac -> f32
- 191 · 0x00728220 · mov al, [ecx+0x1a9] · Character · CharacterState::field_0x1a9 -> u8
- 220 · 0x00729ae0 · mov al, [ecx+0x1a0] · Creature · CreatureState::field_0x1a0 -> i8
- 250 · 0x0072a410 · mov ax, 5 ; ret 4 · PlayerTailData (PROBABLE, confirmed) · PlayerTailData::constant_word_five (1 i32 arg) -> u16 = 5
- 270 · 0x0072b060 · mov eax, [ecx+0x1c0] · MiddleHighProcess · MiddleHighProcessState::field_0x1c0 -> i32
- 276 · 0x0072b240 · movsx eax, word [ecx+0x2e4] · HighProcess · HighProcessState::field_0x2e4 -> i32 (i16 sign-extended)
- 277 · 0x0072b250 · mov eax, [ecx+0x2e8] · HighProcess · HighProcessState::field_0x2e8 -> i32
- 341 · 0x007306f0 · mov eax, [ecx+0x3a4] · HighProcess · HighProcessState::field_0x3a4 -> i32
- 343 · 0x00730710 · mov eax, [ecx+0x3a8] · HighProcess · HighProcessState::field_0x3a8 -> i32
- 440 · 0x0073aea0 · fld dword [ecx+0xa4] · LowProcess · LowProcessState::field_0xa4 -> f32
- 442 · 0x0073aec0 · mov eax, [ecx+0x58] · LowProcess · LowProcessState::field_0x58 -> i32
- 451 · 0x0073afc0 · fld dword [ecx+0xac] · LowProcess · LowProcessState::field_0xac -> f32
- 453 · 0x0073afe0 · mov eax, [ecx+0x1b8] · MiddleHighProcess · MiddleHighProcessState::field_0x1b8 -> i32
- 454 · 0x0073aff0 · mov eax, [ecx+0x160] · MiddleHighProcess · MiddleHighProcessState::field_0x160 -> i32
- 457 · 0x0073b030 · mov al, [ecx+0x168] · MiddleHighProcess · MiddleHighProcessState::field_0x168 -> u8
- 459 · 0x0073b050 · mov eax, [ecx+0x114] · MiddleHighProcess · MiddleHighProcessState::field_0x114 -> i32
- 460 · 0x0073b060 · mov al, [ecx+0x124] · MiddleHighProcess · MiddleHighProcessState::field_0x124 -> u8
- 461 · 0x0073b070 · mov al, [ecx+0x125] · MiddleHighProcess · MiddleHighProcessState::field_0x125 -> u8
- 463 · 0x0073b0a0 · mov al, [ecx+0x126] · MiddleHighProcess · MiddleHighProcessState::field_0x126 -> u8
- 464 · 0x0073b0b0 · mov al, [ecx+0x127] · MiddleHighProcess · MiddleHighProcessState::field_0x127 -> u8
- 465 · 0x0073b0c0 · mov al, [ecx+0x128] · MiddleHighProcess · MiddleHighProcessState::field_0x128 -> u8
- 468 · 0x0073b100 · fld dword [ecx+0x1d0] · MiddleHighProcess · MiddleHighProcessState::field_0x1d0 -> f32
- 471 · 0x0073b140 · mov al, [ecx+0x1d8] · MiddleHighProcess · MiddleHighProcessState::field_0x1d8 -> u8
- 472 · 0x0073b150 · fld dword [ecx+0x1d4] · MiddleHighProcess · MiddleHighProcessState::field_0x1d4 -> f32
- 475 · 0x0073b1b0 · movsx eax, byte [ecx+0x13c] · MiddleHighProcess · MiddleHighProcessState::field_0x13c -> i32 (i8 sign-extended)
- 477 · 0x0073b1d0 · mov eax, [ecx+0x164] · MiddleHighProcess · MiddleHighProcessState::field_0x164 -> i32
- 480 · 0x0073b200 · mov eax, [ecx+0x158] · MiddleHighProcess · MiddleHighProcessState::field_0x158 -> i32
- 482 · 0x0073b220 · mov eax, [ecx+0x15c] · MiddleHighProcess · MiddleHighProcessState::field_0x15c -> i32
- 483 · 0x0073b230 · mov eax, [ecx+0x16c] · MiddleHighProcess · MiddleHighProcessState::field_0x16c -> u32
- 485 · 0x0073b250 · mov al, [ecx+0x17c] · MiddleHighProcess · MiddleHighProcessState::field_0x17c -> u8
- 486 · 0x0073b260 · fld dword [ecx+0x170] · MiddleHighProcess · MiddleHighProcessState::field_0x170 -> f32
- 488 · 0x0073b280 · fld dword [ecx+0x174] · MiddleHighProcess · MiddleHighProcessState::field_0x174 -> f32
- 490 · 0x0073b2a0 · mov al, [ecx+0xe0] · MiddleHighProcess · MiddleHighProcessState::field_0xe0 -> u8
- 493 · 0x0073b2d0 · mov al, [ecx+0x188] · MiddleHighProcess · MiddleHighProcessState::field_0x188 -> u8
- 495 · 0x0073b2f0 · mov eax, [ecx+0x224] · MiddleHighProcess · MiddleHighProcessState::field_0x224 -> i32
- 498 · 0x0073b320 · mov al, [ecx+0x18d] · MiddleHighProcess · MiddleHighProcessState::field_0x18d -> u8
- 500 · 0x0073b340 · mov al, [ecx+0x18b] · MiddleHighProcess (PROBABLE, confirmed) · MiddleHighProcessState::field_0x18b -> i8
- 505 · 0x0073b3a0 · mov al, [ecx+0x18c] · MiddleHighProcess (PROBABLE, confirmed) · MiddleHighProcessState::field_0x18c -> u8
- 506 · 0x0073b3b0 · mov eax, [ecx+0x1ac] · MiddleHighProcess · MiddleHighProcessState::field_0x1ac -> i32
- 508 · 0x0073b3d0 · mov al, [ecx+0x228] · MiddleHighProcess · MiddleHighProcessState::field_0x228 -> u8
- 509 · 0x0073b3e0 · mov al, [ecx+0x1d9] · MiddleHighProcess · MiddleHighProcessState::field_0x1d9 -> u8
- 512 · 0x0073b410 · mov al, [ecx+0x19c] · MiddleHighProcess · MiddleHighProcessState::field_0x19c -> u8
- 514 · 0x0073b430 · mov al, [ecx+0x19d] · MiddleHighProcess · MiddleHighProcessState::field_0x19d -> u8
- 515 · 0x0073b440 · mov eax, [ecx+0x10c] · MiddleHighProcess · MiddleHighProcessState::field_0x10c -> i32
- 520 · 0x0073b4b0 · fld dword [ecx+0x238] · MiddleHighProcess · MiddleHighProcessState::field_0x238 -> f32

## Excluded rows (0)
None. All 47 IDENTIFIED rows implemented; all 3 PROBABLE rows passed their specified confirmation steps (recorded above) and were implemented; the slice contains no UNIDENTIFIED rows.

## Ledger defects found
None in the ACC-2 slice: all 50 rows' ledger traces agree with the binary bodies I swept (the one known trace artefact in this slice, line 146's rendering of the .rdata float address as a function-style name, was already recorded by the prep lane as D2; the binary parameter — pointee bits 0xff7fffff — is what the port implements). No ledgers edited.
