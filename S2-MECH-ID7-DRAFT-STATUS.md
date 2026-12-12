# S2-MECH-ID7-DRAFT — STATUS (COMPLETE)

Lane: VM-local DRAFT implementation of the 7 rows binary-identified by S2-IDENT-SHORT-REJ-2.
VM-only; no PC (owner gaming, PC ban), no pushes, no ledger edits.
Exe: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 verified.
Workdir: ~/workspace/openfallout3/step2-scratch-mech-id7-draft/work (git clone --local of vm-drafts/BASE, branch id7-draft, identity sofia-gros <sofiagros4@gmail.com>).
Scratch: ~/workspace/openfallout3/step2-scratch-mech-id7-draft/ (disasm_id7.py, dis.txt).
Note: one exec result carrying this project's own output was execution-risk flagged; recorded here and continued per the brief's owner pre-authorization (standing rule 2026-11-26), as in ID16.

## Result
- **Implemented 7 / Held 0.**
- Draft commit (VM-local, branch id7-draft): **6eff097** on top of BASE da77641. 4 files, +305/−0 (2 new modules + one-line lib.rs registrations in each crate).
- Tests actually run (VM, scoped): in-crate `cargo test -p fo3_gamebryo_core -p fo3_ui --lib identified_id7` under flock (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch): **9 passed / 0 failed** (gamebryo_core 5, ui 4). Standalone `rustc --test -D warnings` on both new files: **9 passed / 0 failed, zero warnings**. Warnings in touched files: **0** (the 13 fo3_gamebryo_core / other-crate warnings in the cargo output are pre-existing, in untouched files).
- Expected values are independent literals from the binary (table words, opcodes as decimal 395/430/435, offsets), never computed from the code under test.

## Per-row outcome
| VA | owner | ledger:line | model |
|---|---|---|---|
| 005224d0 | ScriptFunction:DumpMenuPackingInfo | ledger-S008.tsv:63 | fo3_ui/identified_id7.rs: worker seam hook called once, return true; opcode 0x18b pinned |
| 0052e4e0 | ScriptFunction:ClearScreenBlood | ledger-S008.tsv:478 | same shape; opcode 0x1ae pinned |
| 0052e620 | ScriptFunction:CloseAllMenus | ledger-S008.tsv:483 | same shape; opcode 0x1b3 pinned |
| 007f9320 | BSMsgDialogSystemUtility | ledger-G022.tsv:271 | fo3_gamebryo_core/identified_id7.rs: store table word 0xe20034 at offset 0 |
| 007f9940 | BSSysInfoSystemUtility | ledger-G022.tsv:286 | store table word 0xe200a8 at offset 0 (tail state complements the setter state in setter_accessors, which models the offset-0x04 field) |
| 00849700 | NiGeometryGroupManager | ledger-G345.tsv:204 | store table word 0xe237f0 at offset 0, then clear the current-instance slot (global 0x108f4ac, passed as a `&mut usize` seam) |
| 00bd81d0 | BSAudioListener | ledger-S023.tsv:511 | store table word 0xea89c4 at offset 0, then zero the word at offset 0x44 (tail state complements the setter state in setter_accessors, which models the 0x3c/0x40 floats) |

## Bodies re-disassembled from the binary (capstone, image base 0x400000)
- 005224d0: `call 0x619ed0; mov al,1; ret`. ScriptFunction entry at 0xf54120: name ptr +8 → "DumpMenuPackingInfo", opcode +0x10 = 0x18b, func ptr +0x20, shared execute +0x28 = 0x51af10.
- 0052e4e0: `call 0x491eb0; mov al,1; ret`. Entry at 0xf54698: opcode 0x1ae.
- 0052e620: `call 0x6194f0; mov al,1; ret`. Entry at 0xf54760: opcode 0x1b3.
- 007f9320: `mov [ecx],0xe20034; ret`. Singleton thunk at 0xd981b0: `mov ecx,0x108dd60; jmp 007f9320`.
- 007f9940: `mov [ecx],0xe200a8; ret`. Thunk at 0xd98220: `mov ecx,0x108eb68; jmp 007f9940`.
- 00849700: `mov [ecx],0xe237f0; mov dword [0x108f4ac],0; ret`. The global 0x108f4ac is the manager current-instance slot: the construction-side body at 0x8496f0 stores `this` there after installing the same table word. NOTE: the ledger-G345 trace for this VA describes a different body (table word 0x109df2c / global 0x11f4ab4) — the binary governs; the ledger trace is a twin-symbol mismatch.
- 00bd81d0: `mov [ecx],0xea89c4; mov [ecx+0x44],0; ret`. Sole caller: EH cleanup funclet at 0xc80700 tail-jumps here with the subobject pointer.

## Callee / seam notes (finisher-relevant)
- Handler workers are separate rows, modelled as `&mut dyn FnMut()` seam hooks (ID16 precedent); each worker's verified binary behaviour is documented in the handler's doc comment for the lane that implements it:
  - 0x619ed0 (DumpMenuPackingInfo worker): loads the menu-manager global 0x1075b24; no effect when null or its first byte is 0; otherwise tail-jumps to 0x61eb70 (advances the manager by 0x17c, jumps to 0x617a80).
  - 0x6194f0 (CloseAllMenus worker): same guard on 0x1075b24; otherwise tail-jumps to the close-all worker at 0x61e140.
  - 0x491eb0 (ClearScreenBlood worker): when the byte at 0x106fcf4 is non-zero, calls 0xaaab30 with the object at [0x106fd24]+0x9c, then stores 0 into the dword at 0x106fce8; when the byte is 0 it does nothing (counter included).
- BSAudioListener tail state: the port's table word is pointer-sized, so the reserved region is 0x3c bytes, keeping field_0x44 at its binary-proven offset 0x44 (pinned by an offset_of assertion; an earlier 0x40-byte layout failed that assertion at 72 and was corrected).

## Remaining-work checklist
- [x] 2 new modules + lib.rs registrations
- [x] Scoped tests under flock (9/9) + standalone -D warnings (0 warnings)
- [x] Local commit 6eff097 on branch id7-draft (no push)
- [ ] PC-window sync: copy the 4 changed files to the PC tree and re-verify there (file-level, per VM-draft protocol)
- [ ] Follow-up (separate rows): implement workers 0x619ed0 / 0x6194f0 / 0x491eb0 and wire the seam hooks to them
- [ ] Ledger correction candidate: ledger-G345.tsv:204 trace for 00849700 does not match the binary body (see above) — for the ledger owner, not edited here
