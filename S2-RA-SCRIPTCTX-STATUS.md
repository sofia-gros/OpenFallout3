# S2-RA-SCRIPTCTX STATUS — FINISHER-READY
Lane: S2-RA-SCRIPTCTX (independent re-audit of S2-MECH-SCRIPTCTX-DRAFT, commit 428fa55, branch scriptctx-draft)
Done: 2026-12-06. VM-only, PC untouched. Scratch: step2-scratch-ra-scriptctx/ (own capstone CFG disassembly
radis.py + dis_all.txt, throwaway clone work/ for tests/mutations, private target dir).

## Overall verdict: FAIL — 45/48 PASS, 3 FAIL
The draft's three "ledger-arbitration" claims are all inverted: in every case the LEDGER trace was
correct and the DRAFT is wrong (rows 004a5a30, 005438a0, 00515d40) or the ledger already agreed (005a2ed0).
No repair-round-8 ledger items arise; instead a draft fix round is required (below).

## FAIL rows (element-level evidence from binary, exe MD5 cca1519163124089e768cfe336c416a5)
1. **004a5a30 BGSMovableStatic — FAIL (code + non-discriminating test).**
   Binary: base call 0x454550 arg = cast+0x14 (lea ecx,[esi+0x14]) — that part of the claim holds.
   Fields: `mov dl,[edi+0x54]; cmp dl,[esi+0x68]` then `mov eax,[edi+0x50]; cmp eax,[esi+0x64]` —
   ASYMMETRIC: this+0x54 vs other+0x68 (byte), this+0x50 vs other+0x64 (dword). It is the only
   asymmetric row of the 48 (verified by scan). Ledger-S004.tsv line 129 records exactly this
   (`IF(unk54 != object->unk68)` / `IF(unk50 != object->unk64)`) — ledger CORRECT.
   Draft compares t@0x68/o@0x68 and t@0x64/o@0x64 (this-side shifted +0x14 without basis) — WRONG.
   Test `movable_static_shifted_offsets` never varies the this side: binary-faithful code passes
   it 28/28 (mutation C), so the test cannot catch this error.
2. **005438a0 BGSEntryPointFunctionDataOneValue — FAIL (code + wrong-direction tests).**
   Binary tail: fld [this+4]; fld [other+4]; fucompp; fnstsw ax; test ah,0x44; jp -> return true.
   Flag truth table (C0/C2/C3 -> AH&0x44 -> PF): other>this 0x00 PF=1 true; other<this 0x00 PF=1 true;
   equal 0x40 PF=0 false; unordered/NaN 0x44 PF=1 **true**. I.e. symmetric `!=`, NaN -> differs.
   Ledger-S009.tsv line 62 `IF(value!=cast->value)` CORRECT. Draft `fv(o) > fv(t)` one-sided,
   NaN -> false — WRONG on other<this and on NaN.
3. **00515d40 TESGlobal — FAIL (same float error).**
   Binary at 00515d80: fld [edi+0x24] (this); fld [esi+0x24] (other); fucompp; test ah,0x44; jp ->
   true-block. Same truth table: symmetric `!=`, NaN -> true. (Byte +0x20 and base-first order OK.)
   Ledger-S007.tsv line 492 `IF(unk24!=other->unk24)` CORRECT. Draft one-sided — WRONG.
   Tests `global_float_one_sided` / `entry_point_rows` assert the wrong semantics as literals
   (other<this -> false; NaN -> false): they ARE discriminating, but against the binary —
   mutation A (binary-faithful `!=` in both rows) fails exactly those two tests at the
   "other is smaller" assertions (form_compare_more_tests.rs:119 and :155).

## Ledger-arbitration verdicts (task item 3)
(a) REFUTED as a ledger correction — binary confirms the ledger; draft fix needed, no ledger item.
(b) REFUTED — raw bytes re-verified (fucompp dae9, fnstsw dfe0, test ah,0x44 f6c444, jp 7a) at
    005438ce-005438d5 and 00515d86-00515d8d; NaN -> TRUE, not false. Ledger correct; no ledger item.
(c) 005a2ed0 sete inversion CONFIRMED in binary (call 0x4a8e40 at +0x3c; test al,al; sete al at
    005a2f17) and draft code `!component_differs` matches — row PASS. But it is NOT a ledger
    correction: ledger-S012.tsv line 57 already reads `IF(unk3C.FUN_004a8e40(...)) RET false; RET true`.
    No ledger item.

## Required draft fix round (replaces the requested repair-round-8 ledger items)
- FIX-1 004a5a30: code -> by(t,0x54)!=by(o,0x68); dw(t,0x50)!=dw(o,0x64). Add this-side tests
  (a.put_byte(0x54,1) differs; a.put_dword(0x50,1) differs; o-only changes at 0x54/0x50 do NOT differ).
- FIX-2 005438a0: code -> fv(o,0x04) != fv(t,0x04) (Rust f32 != gives NaN->true, matching fucompp/jp).
  Tests: other<this -> true; NaN on either side -> true; equal -> false.
- FIX-3 00515d40: code -> fv(o,0x24) != fv(t,0x24); tests as FIX-2 (keep byte +0x20 case).
- Draft STATUS "Trace corrections from binary" section must be withdrawn for (a) and (b).

## PASS evidence (45 rows)
- All 48 cast-target type descriptors independently extracted from the binary (RTDynamicCast push
  pairs) and matched to the draft's TD table 48/48, incl. from-TDs: TESForm f46078 (most),
  BGSEntryPointFunctionData f5a8b8 (3 rows), BaseFormComponent f46040 (004ffd60),
  TESPackageData f66908 (005aae40). Null cast -> true in every row.
- Helpers verified from binary, every call site individually: 0x49fa20 = count of nodes with
  item!=0 (DOOR +0x88, called on both chains, counts compared); 0x544690 = chain contains item
  (arg is &item, dereferenced; DOOR +0x88 loop; HeadPart 00544740 inlines identical logic incl.
  tail-node item==0 stop, no count pre-check — draft matches); 0x645c20 = item==0 && next==0
  (CameraPath 005063f0 walk + post-check — draft matches element-for-element); 0x454550 = base
  compare seam (null arg -> true; builds temp forms and compares — seam modelling sound).
- In-family wiring CONFIRMED: 004a4060 calls 0x4b9d50 (TESObjectMISC row) at 004a408f with
  this=caller's this, arg=cast result; draft wires tes_object_misc_differs directly. ✓
- Per-row field/region/order checks (binary vs draft) PASS for: 004a37e0 (d50,d54,memcmp 58/4),
  004a4060 (d a8,ac after MISC), 004a5d30 (memcmp 48/8), 004a74e0 base-only, 004ab850 (base,
  vtbl+0x0c component calls 14c/158/164, memcmp 18/0x134), 004ad690 (base arg = cast+0x0c, base-only),
  004addb0 (base,d84), 004af140/004af600/004afa00/004afe10/004b66c0/004b9d50/004ba350/0050af70/
  0050bad0/00545040 base-only, 004b39c0 (d74,d78,vtbl+0x140 getter cmp,d80,base LAST),
  004b4380 (base,d38), 004b4590/004b4ea0 (memcmp 178/4), 004b5f00 (memcmp c0/2), 004b7450
  (byte94,d8c,d90), 004b81d0 (d78,7c,80,byte84,list88 count+membership w/ tail-empty stop),
  004bf9d0 (memcmp 18/8), 004c35a0 (memcmp 18/0x98), 004d2b40 (memcmp 1c/3,byte1f,d18,list20
  pairwise-equal), 004ffd60 (dwords 4..0x10 x4, no base), 005062c0 (d30,34,38), 005063f0 (comp18
  via 0x5ade30, byte28, list20 empty-aware walk), 005077c0 (memcmp 38/0x28), 00509890 (memcmp
  1c/0x30), 0050c0c0 (memcmp 18/8), 00541590 (words 50..5a x5,d48,bytes45/44/46,words4c/4e/5a,
  d5c/60/64, base LAST), 00543b10 (d4, no base), 00543cf0 (name ptr +4 null logic + strcmp
  0x404050, comp +8 via 0x517360, word 5c, no base), 00544740 (base,byte44,list48 membership),
  00548c90 (base,d13c,comp 40/90/d0/f4/118,d140), 0054a1c0 (byte18, base LAST), 0054d370 (memcmp
  44/0x1c), 005510b0 (byte30 bits0/1/2, bits1-2 double-NOT = plain bit compare), 00552490 (byte48),
  00552710 (comp30,bytes38/39/3a,word3c,byte3e), 005a2ed0 (sete-inverted comp3c), 005aae40
  (bytes 4,5, no base).

## Tests / blast radius
- Baseline reproduced in throwaway clone (flock, CARGO_BUILD_JOBS=2, private target dir):
  28 passed / 0 failed, 42 filtered — matches claim. Warnings in touched files: 0 (only the 2
  pre-existing fo3_esm warnings elsewhere).
- Mutation A (floats -> symmetric !=): global_float_one_sided + entry_point_rows FAIL — tests bite,
  in the wrong direction (see FAIL rows 2-3).
- Mutation B (flip 005a2ed0 sete, remove `!`): actor_value_info_inverted_tail FAILS — inverted-tail
  test is discriminating and correct.
- Mutation C (004a5a30 -> binary offsets): all 28 PASS — movable-static test is NOT discriminating
  on this-side offsets (see FAIL row 1).
- Blast radius: commit 428fa55 = 4 new files + 6-line lib.rs module registration, insertions only. ✓
