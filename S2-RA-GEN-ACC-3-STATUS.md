# S2-RA-GEN-ACC-3 — Independent Element Re-Audit — COMPLETE

- Lane: S2-RA-GEN-ACC-3 (VM-side, read-only re-audit; no code/ledger changes made)
- Subject commit: 40a3662fe6a1a71361ff9024470654c3e059d7b4 on branch port/s2-w32 (PC worktree A:\Project\openfo3-s2-w32), parent 12498f1
- Scope: 56 accessor rows, ledger-S018 lines 522–635
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-acc-3/ (mysweep.py, my_sweep.json, compare.py, compare.json, tests_layout_rtti.py)

## VERDICT: 56 / 56 PASS — no divergent row

## Evidence chain
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (VM copy playercam-work/Fallout3.exe).
- Committed files fetched via git show over ssh-pc.sh; identity proven by git blob SHA-1:
  ai_process.rs blob 1ad0095c1abfb99680d8f0cbad05b10bce3e1c18 (fetched bytes, LF, SHA-256 1f97491e50b6d1ece498c779d3f8db99f97b2e57bc8a50fd8606e40567793b2e) — MATCH.
  lib.rs blob 3b1d54c151705fdfaf42f495d70e5557cb51b937 (SHA-256 681988930d2d6fcd995df92ede8aa2563039809080fcdda64b5cb5a8c616b716) — MATCH.
- Diff scope: exactly 2 files (ai_process.rs new 821 lines; lib.rs +1 line `pub mod ai_process;` — verified by git show --stat and the lib.rs diff hunk).

## 1. Own capstone sweep (all 56 bodies, written fresh, lane's sweep not reused)
Every body is exactly 2 instructions: one load on [ecx+disp] + ret (line 589: ret 4, bytes …c20400; all others end c3).
Census reproduced exactly as claimed: mov eax,dword 22 plain + 1 ret-imm (=23 total), mov al,byte 15, fld dword 14, lea 3, movzx byte 1.
All 56 (VA, skeleton, disp, width) from my sweep == classid.tsv skeleton/param == impl table == port accessor. Base register ecx on all 56. Widths: mov al = 1-byte load, movzx = 1-byte load zero-extended, fld = 4-byte f32 load, mov eax/lea = dword/address.
Row 624 (+0x40c): body is a single `mov eax, dword ptr [ecx+0x40c]; ret` (bytes 8b810c040000c3) — a plain dword load, NO dereference chain. Port keeps it as raw u32. Confirmed as briefed.

## 2. Identities
All 56 rows: classid.tsv identity == impl identity == port struct (HighProcess 45, MiddleHighProcess 11); all IDENTIFIED, all slice ACC-3, all method M1.
Completeness: no other ACC-3 S018 classid row in lines 522–635 is missing from the set.
Independent RTTI spot-verify (own scan: TD name -> COL -> vtable -> slot index), 8 rows, all in the named class's OWN vtable, slot indices matching classid evidence where published:
- 522 (MHP fld) slot 470 ✓ (= classid evidence 470), 534 (MHP movzx) slot 306 ✓ (=306), 631 (MHP mov) slot 162 ✓ (=162)
- 544 (HP lea) slot 279 ✓ (=279), 589 (HP ret4) slot 62 ✓ (=62), 624 (HP +0x40c) slot 417 ✓ (=417), 546 (HP mov al) slot 30, 618 (HP fld) slot 152
Own vtables found: HighProcess 0xe15224, MiddleHighProcess 0xe1685c. No row lacks a vtable basis.

## 3. Struct layout — full mapping checked, no transposition
repr(C) layout simulated from the committed source (pad asserts + alignment): every field's computed offset == its name offset, for all 56.
Field sets are EXACTLY the audited disp sets per class (MiddleHighProcessState 11 fields, total size 0x254; HighProcessState 45 fields, total size 0x44a) — no field at any unproven offset, no audited disp missing, all disps distinct per class.

## 4. Return types vs ledger SIG (all 56 checked against ledger-S018 canon_trace SIG)
int->i32 (20 rows incl. 589 whose SIG is int(int) — port takes `_arg: i32`, body ignores it, ret 4 stack cleanup preserved as the argument), unsigned int->u32 (529, 585, 608), unsigned char->u8 (14 rows), float->f32 (14 rows). All match.
Judgement notes (behaviour-identical, recorded explicitly, not hidden):
- Line 534: SIG says `int`, body is movzx byte->eax. Port returns u32 via zero-extension of a u8 field. Reachable values are 0–255, where i32/u32 bit patterns and values coincide; the canon zero-extension element is reproduced exactly.
- Line 610: SIG says `char`, body is mov al. Port returns u8 = exactly the loaded byte (same as the other 14 mov al rows, SIG unsigned char). The byte value — the body's whole observable — is identical.
- Line 624: SIG is a pointer type (SaveRecord*), body loads the dword itself. Port returns the raw 32-bit value as u32 — the shape the brief prescribes for this row; the value in eax is reproduced bit-exactly.
- Lea rows 544/590/591 (SIG Field0073b670* / void* / Field0073b9b0*): canon returns the raw address this+disp. Port returns &[u8; 4] bound to &self.field — the reference's address is exactly base+disp (proven by the tests, §5) and it exposes precisely the bytes at that address for reading, which is the full observable content of the canon pointer return for these getter bodies. The [u8; 4] extent is a modelling choice; the lea body itself proves only the address, and that element is exact. PASS.

## 5. Tests
56 tests present. Every expectation re-derived from MY sweep + classid (not the impl table): sentinel shapes per skeleton (i32 -1234567; u32 0x89ABCDEF; u8 0xA5; f32 bits 0x3FC00001; row 589 calls with arg 12345 and expects the field value -77; row 624 sentinel 0x1BADB001). All match.
Lea tests assert `addr - base == disp` with the correct disps 0x2f8 / 0x384 / 0x38c — the right shape, values verified against my sweep.

## 6. Naming / scope grep
ai_process.rs: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses in code/comments/tests — clean.
lib.rs: the only change is +`pub mod ai_process;` (clean). FUN_ strings exist in lib.rs's PRE-EXISTING doc comments (parent-commit content, untouched by this commit) — not introduced by the audited change.

## Per-row verdict
All 56 rows PASS (lines 522, 524, 525, 527, 529, 531, 534*, 535, 536, 538, 541, 544†, 546, 548, 550, 554, 556, 558, 560, 562, 564, 566, 569, 571, 573, 576, 577, 579, 582, 583, 585, 586, 589, 590†, 591†, 592, 593, 595, 599, 601, 603, 606, 607, 608, 610*, 611, 613, 617, 618, 623, 624*, 626, 631, 633, 634, 635).
* = judgement note in §4 (type-label nuance / prescribed raw-value shape; computation trace and returned bits identical).
† = lea rows, judgement in §4.
No failing rows. Layout-mapping result: full 56-field mapping exact, no transposed disps.
