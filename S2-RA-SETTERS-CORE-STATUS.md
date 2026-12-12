# S2-RA-SETTERS-CORE — independent re-audit (read-only)

Lane: S2-RA-SETTERS-CORE (VM-side, read-only; NO code/ledger changes)
Scope: 12 rows — fo3_gamebryo_core commit c3d003ff (10), fo3_physics da1d54ee (1), fo3_navigation b87c2ab6 (1), branch port/s2-w52, worktree A:\Project\openfo3-s2-w52
Exe MD5 verified: cca1519163124089e768cfe336c416a5 OK
Scratch: ~/workspace/openfallout3/step2-scratch-ra-setters-core/

Rows in scope (from S2-GEN-SETTERS-STATUS implemented list, filtered to these 3 commits):
- gamebryo_core (10): G022:287 BSSysInfoSystemUtility D_const off 0x4 imm16; G347:256 NiPSysModifier B_arg8 off 0x14; S011:153 BSFaceGenAnimationData B off 0x18c; S011:427 BSFaceGenNiNode B off 0xd6; S011:429 BSFaceGenNiNode B off 0xd8; S011:431 BSFaceGenNiNode B off 0xd5; S015:83 MobileObject B off 0x7f; S023:292 BSWin32FileCache B off 0x45; S023:512 BSAudioListener C off 0x40; S023:514 BSAudioListener C off 0x3c
- physics (1): G289:10 hkpMotion C off 0xcc
- navigation (1): G022:19 DetailedActorPathHandler A off 0x60

## Stages
- [x] Status file created (EARLY-STATUS RULE); inputs read; exe MD5 verified
- [x] Fetch 3 commit diffs fresh via git show (PC SSH) — scratch diff_*.txt
- [x] Capstone disassembly of all 12 canon bodies (audit.py -> disasm.json): 12/12 coverage
- [x] Element comparison: 12/12 PASS (see verdicts in final report / below)
- [x] Owner spot-verify upgraded to full verify (rtti.py): every VA found in the vtable whose COL references the claimed class TD — 9/9 owners
- [x] Size asserts: both CONSISTENT (below)
- [x] Naming grep: clean; tripwires confirmed from diffs (7/1/1 new test fns = +7/+1/+1)
- [x] Verdicts issued: 12/12 PASS

## Verdicts (12/12 PASS)
All canon bodies re-disassembled from the real exe matched the port on (arg slot, field offset, width, imm/arg source, ret imm, skeleton class):
G022:287 D [ecx+4]=0x10 ret0 | G347:256 B [esp+4]->[ecx+0x14] ret4 | S011:153 B 0x18c ret4 | S011:427 B 0xd6 ret4 | S011:429 B 0xd8 ret4 | S011:431 B 0xd5 ret4 | S015:83 B 0x7f ret4 | S023:292 B 0x45 ret4 | S023:512 C fld/fstp 0x40 ret4 | S023:514 C 0x3c ret4 | G289:10 C 0xcc ret4 | G022:19 A dword 0x60 ret4. No divergent elements.

## Size asserts
- MobileObject 0x2c->0x80 CONSISTENT: pre-existing layout preserved (pad to 0x28, field_0x28 f32 untouched); new byte field at canon-proven 0x7f (setter writes [ecx+0x7f]) forces size >= 0x80; new total exactly 0x80.
- DetailedActorPathHandler 0xdf->0xe0 CONSISTENT: pre-existing field_0xde offset preserved (pad split 96+4+122=222 unchanged); growth is repr(C) 4-byte alignment round-up after inserting the canon-proven dword at 0x60, not a layout change.
