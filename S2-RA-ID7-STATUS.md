# S2-RA-ID7 — STATUS (COMPLETE)

Lane: independent re-audit of S2-MECH-ID7-DRAFT, commit 6eff097, branch id7-draft, clone step2-scratch-mech-id7-draft/work.
VM-only; no PC touched. Exe MD5 cca1519163124089e768cfe336c416a5 verified.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-id7/ (my_dis.py/my_dis.txt own capstone disassembly; test_run.log; mut_run.log, mut_run_ui.log).
Blast radius verified: git show --stat = 4 files, +305/−0 exactly as claimed. Warnings in touched files: 0 (all warnings in the scoped run are in untouched files).

## Verdict: 7/7 PASS (overall PASS, with 2 non-behavioural repair items below)

| VA | verdict | evidence (my own disassembly) |
|---|---|---|
| 005224d0 DumpMenuPackingInfo | PASS | call 0x619ed0; mov al,1; ret. Entry 0xf54120: name+8="DumpMenuPackingInfo", opcode+0x10=0x18b, handler+0x20=0x5224d0. Seam: worker called exactly once, returns true (test pins both). Worker doc accurate: 0x619ed0 guards on [0x1075b24] null / first byte 0, else jmp 0x61eb70 = add ecx,0x17c; jmp 0x617a80. |
| 0052e4e0 ClearScreenBlood | PASS | call 0x491eb0; mov al,1; ret. Entry 0xf54698 opcode 0x1ae. Worker doc accurate byte-for-byte: byte [0x106fcf4]!=0 → call 0xaaab30 with ecx=[0x106fd24]+0x9c, then mov [0x106fce8],0; byte 0 → nothing. |
| 0052e620 CloseAllMenus | PASS | call 0x6194f0; mov al,1; ret. Entry 0xf54760 opcode 0x1b3. Worker doc accurate: same 0x1075b24 guard, else jmp 0x61e140. |
| 007f9320 BSMsgDialogSystemUtility | PASS | mov [ecx],0xe20034; ret — draft constant and ledger-G022:271 trace agree with binary. Thunk 0xd981b0 (mov ecx,0x108dd60; jmp) confirmed. |
| 007f9940 BSSysInfoSystemUtility | PASS | mov [ecx],0xe200a8; ret — agrees with binary + ledger-G022:286. Thunk 0xd98220 (mov ecx,0x108eb68; jmp) confirmed. |
| 00849700 NiGeometryGroupManager | PASS (draft right, ledger wrong — see adjudication) | mov [ecx],0xe237f0; mov dword [0x108f4ac],0; ret. Ctor-side 0x8496f0 verified: mov [eax],0xe237f0; mov [0x108f4ac],eax (stores this) — draft's slot claim accurate. |
| 00bd81d0 BSAudioListener | PASS | mov [ecx],0xea89c4; mov [ecx+0x44],0; ret — agrees with binary + ledger-S023:511. Layout reasoning verified: 8-byte port table word + 0x3c reserved = field_0x44 at offset 0x44, pinned by offset_of assertion in the passing test; reserved region untouched asserted. EH funclet caller 0xc80700 jmp confirmed. |

Stride check: next entries at base+0x28 decode sequentially (DamageWeapon 0x18c, ScreenBloodTest 0x1af, ToggleBoundVisGeom 0x1b4) — stride 0x28, name +8, opcode +0x10, handler +0x20 all confirmed. Shared execute 0x51af10 sits at +0x24 in all three entries.

## Tests reproduced by me (VM, flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in my scratch)
- Scoped cargo test -p fo3_gamebryo_core -p fo3_ui --lib identified_id7: 9 passed / 0 failed (5+4), exit 0. Test literals are independent (decimal opcodes 395/430/435, hex table words written separately from the constants).
- Mutations in a throwaway local clone (deleted after): table word 0xe20034→0xe20035 → msg_dialog test FAILED (exit 101); opcode 0x18b→0x18c → script_function_table_opcodes FAILED (exit 101). Tests are not tautological.
- Standalone rustc --test -D warnings on identified_id7.rs (gamebryo): compiles clean, 5/5 pass.

## Repair item 1 — ledger (repair-round-8), adjudicated for 00849700
Draft's twin-symbol-mismatch claim HOLDS. Binary at 00849700 stores 0xe237f0 and clears 0x108f4ac; the ledger trace's constants appear nowhere in the binary as those stores (byte-pattern search for `mov [ecx],0x109df2c` and `mov [0x11f4ab4],…`: 0 hits).
- File/line: ~/workspace/openfallout3/audit/chunks/ledger-G345.tsv, line 204 (VA field 00849700).
- Current text: symbol `?FUN_00a7f820@FUN_00a7f820_Class@@QAEXXZ`, trace `SIG void __thiscall FUN_00a7f820_Class::FUN_00a7f820() ; ASN *reinterpret_cast<int*>(this) = (int)&DAT_0109df2c ; VAR AT_011f4ab4 ; ASN AT_011f4ab4 = 0`.
- Correct content: trace `ASN *reinterpret_cast<int*>(this) = (int)&DAT_00e237f0 ; VAR AT_0108f4ac ; ASN AT_0108f4ac = 0` (symbol is the NiGeometryGroupManager tail, not FUN_00a7f820).
- Sibling finding (same mismatch, not in my 7 rows): line 203 (008496f0, symbol FUN_00a7f810) — binary is `mov [this],0xe237f0; mov [0x108f4ac],this`, ledger trace says DAT_0109df2c / AT_011f4ab4. Recommend the same repair for line 203.

## Repair item 2 — minor doc-comment error in the draft (non-behavioural, finisher should fix)
fo3_ui/src/identified_id7.rs module header (and S2-MECH-ID7-DRAFT-STATUS) claim the shared execute function 0x51af10 is at entry +0x28. Binary: it is at entry +0x24; +0x28 is the next entry's first dword (0 in all three entries). No code, constant, or test is affected; all brief-enumerated table elements (stride, name +8, opcodes, handler +0x20) are correct.

## Remaining-work checklist
- [x] Independent disassembly of all 7 bodies + workers + ctor-side + thunks + table entries
- [x] Ledger three-way comparison for all 7 rows; 00849700 adjudication with exact repair item
- [x] Scoped test reproduction 9/9; two mutations both fail as required
- [x] Blast radius 4 files +305/−0; warnings in touched files 0
- [ ] Finisher: apply repair items 1 (ledger-G345:204, recommend also :203) and 2 (execute-offset comment +0x24)
