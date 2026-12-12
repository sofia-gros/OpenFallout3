# S2-RA-SHORT4 — STATUS (independent re-audit of S2-MECH-SHORT4-DRAFT, commit 217d863)

## OVERALL VERDICT: FAIL — 113 PASS / 28 FAIL of 141 implemented; all 6 holds JUSTIFIED.
Two systematic generator defects, both invisible to the lane's own tests because the tests were generated from the same wrong parameters:
- NULLGET: second-load offset read from the wrong instruction (the `je`, not the second `mov`) → 15 of 20 plain rows model `pointer+0` where the binary reads `pointer+0x8..0x310`.
- FLAGSET: the arg==0 branch-target block (`and [ecx+off], ~mask` — clear the bit) was never modelled; all 13 rows implement only the set branch. Binary AND ledger traces both contain the clear element.

Evidence base: my own capstone disassembly of all 147 bodies (step2-scratch-ra-short4/mydis147.json, mybodies.txt) — instruction-identical to the lane's disasm147.json (0 diffs) — plus my own targeted disassembly of every branch-target block (myblocks.json) and nested blocks (0x82f118/148, 0x82f125/155, 0x4c8f1a/3a, 0x76ffa0–0x76ffcd, callees 0x40aec0, 0x4d3430, 0x4d3450). Binary: p12-3-scratch/Fallout3.exe md5 cca1519163124089e768cfe336c416a5 ✓. PC untouched.

## Per-family verdicts
- BITGET 59/59 PASS (50 plain by scripted parameter sweep; 9 specials manual: 00984190 indexed two-arg ✓, 006f4a40 two-level chase ✓, 006f5f50 kind-set {0x15,0x27,0x30}→bit0x1d else 1 ✓, 004e69d0 + 0054a8f0/910/950 type-guards ✓, 00bc8770/8790 gate==1→bit else (gate!=0) from test/setne block ✓).
- CMPGET 18/18 PASS (17 plain sweep + 0076fed0 manual: byte==0→[+0x5e8] else [+0x1a0] ✓, trace agrees).
- RANGESET 17/17 PASS (bound + base offset + ret 8 all match; sentinel/neighbour tests real).
- FLOAD 14/14 PASS (both offsets per row match; bit-pattern copy via read_f32/write_f32 per RA-SHORT-1 float precedent).
- NULLGET 5/20 PASS — PASS only: 006c6fc0, 006c7e70, 006c7ea0 (binary second load really is [eax+0]) and specials 0082f100/0082f130 (three-stage chains verified block-by-block incl. +0x64/+0x54 and +0x68/+0x58 stages and final xor-0 blocks). FAIL 15 (binary off2 → Rust models +0): 00756610→0x18, 007650b0→0x28, 007706a0→0x10, 00b35590→0x8, 00b35650→0x8, 00b35c70→0x8, 00423840→0x3c, 00432f50→0x194, 005685e0→0x310 (ledger trace S010:129 also states +0x310 explicitly), 00619b50→0x6c, 0063d270→0x80, 006e24c0→0x10, 006f55f0→0xc, 00728c30→0x8, 00731a50→0x2c.
- FLAGSET 0/13 PASS — all FAIL: set branch (width/offset/or-mask) correct, clear branch dropped. (width+off, or-mask/and-mask from binary blocks): 00422820 u8+0xc 1/0xfe; 00422850 u8+0xc 2/0xfd; 004229d0 u16+0x18 1/0xfffe; 004229f0 u16+0x18 0x200/0xfdff; 00432c90 u32+0x30 1/0xfffffffe; 004b7c40 u8+0x84 8/0xf7; 004d3320 u8+0x24 1/0xfe; 004d3b40 u8+0x24 0x10/0xef; 00501140 u8+0x4c 8/0xf7; 005a3b30 u32+0x1c 0x100000/0xffefffff; 005a4a00 u32+0x1c 0x4000/0xffffbfff; 006a8f80 u32+0x294 0x100000/0xffefffff; 006fa6a0 u32+0x294 0x40000/0xfffbffff. Ledger traces state the ELSE AND element explicitly (e.g. S002:66 "ELSE ASN flags &= 0xfe"). The file header's "one-way flag latches" description is wrong vs both binary and ledger.

## ret-N (requirement 3): PASS — all 46 binary ret-N rows have const pairs; every IGNORED_STACK_ARG_BYTES equals the binary ret imm (46/46, no extras, no mismatches); IGNORED counts honest (00984190 = 1 explicit ignored param; used-arg rows = 0).

## Holds (all 6 JUSTIFIED, blockers verified in binary)
- 006f58d0: non-null path `mov eax,[ecx+0x184]→[eax]; mov edx,[eax+0x20]; call edx` — vtable call element, callee unmodelled; trace itself says CALL Flags(). ✓
- 006f7ba0: outer-null path `add ecx,0x40; jmp 0x40aec0` (callee verified real: bit7 of [ecx+0xb]); trace claims extra.FUN_0040aec0(). ✓
- 004c8f00: null path loads [ecx+0x20], non-null tail-`jmp 0x4d3430` (callee verified); null-null → xor 0 at 0x4c8f1a. Trace names secondary->FUN_004d3430(). ✓
- 004c8f20: same shape, `jmp 0x4d3450`; xor-0 at 0x4c8f3a. ✓
- 00625ae0: ledger arbitration — lane RIGHT (repair item below). ✓
- 0076ff90: ledger arbitration — lane RIGHT (repair item below); else path is fs-TLS, unrepresentable in flat model. ✓

## Repair-round-8 ledger items (exact)
1. File `audit/chunks/ledger-S014.tsv`, line 52, VA 00625ae0. Current canon_trace: `SIG unsigned int __fastcall FUN_00625ae0(F3Owner_625ae0* pThis, int iUnused) ; RET Current_625ae0(pThis)`. Wrong: the binary body contains NO call. Correct content: `IF(pThis->field0C) ; RET field0C->field04 ; ENDIF ; ASN DAT_0116d104 = 0 ; RET DAT_0116d104` — body: `mov eax,[ecx+0xc]; test eax,eax; je null; mov eax,[eax+4]; ret`; null block at 0x625aeb: `mov eax,0x116d104; mov dword ptr [0x116d104],0; mov eax,[eax]; ret` (clears the global dword at 0x0116d104 and returns its post-clear value, 0).
2. File `audit/chunks/ledger-G020.tsv`, line 268, VA 0076ff90. Current canon_trace ends: `IF(!thirdPerson5a9) ; RET firstPerson5f0 ; ENDIF ; RET GetBaseNode()`. The `RET GetBaseNode()` element does not exist — no call instruction in the body. Correct else content (byte at +0x5a9 != 0), from 0x76ffa0: `VAR slot ; ASN slot = *(fs:[0x2c] + DAT_01179af4 * 4) ; IF(pThis == slot->field24c) ; RET slot->field248 ; ENDIF ; IF(pThis->field5c) ; RET pThis->field5c->field14 ; ENDIF ; RET 0` — instructions: `mov eax,[0x1179af4]; mov edx,fs:[0x2c]; mov eax,[edx+eax*4]; cmp ecx,[eax+0x24c]; jne 0x76ffbe; mov eax,[eax+0x248]; ret` / at 0x76ffbe: `mov ecx,[ecx+0x5c]; test ecx,ecx; je → xor ecx,ecx; mov eax,ecx; ret; mov ecx,[ecx+0x14]; mov eax,ecx; ret`.

## Tests (requirement 5)
- Reproduced in my throwaway clone (flock, CARGO_BUILD_JOBS=2, private target dir): scoped short4 = 142 passed / 0 failed; full crate lib = 1155 passed / 0 failed — the lane's counts are accurate as run counts.
- But the tests are NOT independent for the two defective families: expectations were generated from the same wrong parameters as the code. Proof mutations (throwaway only, restored after):
  - M1 BITGET 0074a010 shift 9→8 → its test FAILED (bites ✓).
  - M2 RANGESET 00641f80 bound 7→8 → its test FAILED (bites ✓).
  - M3 diagnostic: changing NULLGET 00756610 to the binary-correct +0x18 → lane test FAILED (test writes/reads at +0; encodes the bug).
  - M4 diagnostic: adding the binary-correct clear branch to FLAGSET 004d3b40 → lane test FAILED (test asserts unchanged on enabled=false although sentinel byte 0x34 has bit 0x10 set; binary would clear it to 0x24). Several FLAGSET false-case tests are additionally vacuous (sentinel 0xa5c31234 has the masked bit clear, e.g. 00422820/00432c90/005a3b30).
- Sentinel pre-fill: genuinely present for RANGESET (neighbour sentinels + bound/wrap cases), FLOAD (out pre-fill), FLAGSET set path and NULLGET null path — but at the wrong offset for NULLGET and never with the bit set for FLAGSET clear path.

## Model adjudication (requirement 2)
Address-keyed byte model itself is honestly applied for the 113 PASS rows (no owner-level claims beyond raw offsets/widths; globals modelled as addresses; ret-N recorded as consts per SHORT-1-FIX shape). The 28 FAILs are not model limits — both defects are representable in the model (a nonzero offset; an else write) and were simply dropped/misread. No PASS row's claim exceeds the model.

## Blast radius (requirement 6): PASS
Commit 217d863 touches exactly: new short_rows_4.rs (+973) and lib.rs (+2: blank line + `pub mod short_rows_4;`). Warnings located in touched files = 0 (17 warnings in the build log, all in pre-existing files: stdcall_noops.rs, reserved_noops.rs, fo3_esm image_space.rs). Decompiler-identifier grep (FUN_/DAT_/Cls_/param_) over the new file = 0.
Observation (non-blocking, not a row verdict): the new file is 973 lines, over the repo AGENTS.md 400-line file limit — a finisher may want it split.

## Fix scope for a SHORT4-FIX lane
1. NULLGET: correct off2 on the 15 rows above (read the second mov, insn index 3 in the 5-insn shape); regenerate those tests with the value placed at PTR+off2 and a decoy at PTR+0.
2. FLAGSET: add the else clear write (`field & and_mask`, width-correct) on all 13 rows; fix the header doc ("one-way flag latches" is wrong); regenerate false-case tests with the masked bit SET in the pre-fill.
3. Re-run scoped + full counts; RA re-audit of the 28 rows only.
