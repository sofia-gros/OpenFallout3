# S2-RA-SHORT-3 — Independent re-audit of SHORT slice 3 (22 rows)

Status: DONE 2026-12-06. Auditor did NOT write the implementation.
Subject: commit b0f7e6524e1f8794149ec206320d5ab26cc9dcc2 on port/s2-w116 (PC, verified HEAD via git log), base 6a0fa42. 3 files, 665 insertions — matches impl record.
Canon exe MD5 (VM copy p12-3-scratch/Fallout3.exe): cca1519163124089e768cfe336c416a5 — VERIFIED.
Method: own capstone sweep (scratch disasm.py) of all 22 implemented VAs + 20 reject-sample VAs; code read from the commit diff on PC; ledger rows read directly; PC cargo tests reproduced (private CARGO_TARGET_DIR target-ra-short3, jobs=2, windowless).

## (a) Row traces — 22/22 PASS

Every binary body below is from MY disassembly; every port element checked against it (offset, width, form, sub/immediate, fld/fstp pairing, ret form is calling-convention and not modelled in Rust signatures per established slice precedent — unread stack args on ret 8 rows #524 noted, computation identical).

| # | VA | Binary (mine) | Port element | Verdict |
|---|----|---------------|--------------|---------|
| 502 | 0095b100 | mov eax,[ecx+0xc]; ret | HkpMalleableConstraintDataState.constraint_data i32 @0x0c, load | PASS |
| 512 | 0097dd30 | lea eax,[ecx+0x10]; ret | HkpTransformShapeState.field_0x10 i32 @0x10, &ref | PASS |
| 515 | 00985220 | mov al,[esp+4]; mov [ecx+0x1e23],al; ret 4 | HkpCollisionDispatcherState.byte_0x1e23 u8, pad 7715=0x1e23, arg byte store | PASS |
| 516 | 00986c50 | lea eax,[ecx+0x44]; ret | field_0x44 i32 @0x44 (pad 68), &ref | PASS |
| 522 | 009917f0 | mov eax,[ecx+0xa4]; sub eax,1; ret | field_0xa4 i32 @0xa4, wrapping_sub(1) | PASS |
| 524 | 0099efc0 | mov eax,[ecx+4]; ret 8 | HkpShapeContainerState.field_0x04 i32 @0x04, load | PASS |
| 528 | 009a7e90 | mov eax,[ecx+0x18]; ret | field_0x18 i32 @0x18, load | PASS |
| 533 | 009b0560 | mov eax,[ecx+0xc]; ret | same field as #502 via field_0x0c_value() — identical body, identical result | PASS |
| 544 | 009ddca0 | lea eax,[ecx+0x18]; ret | HkpGenericConstraintDataState.field_0x18 @0x18, &ref | PASS |
| 554 | 009e2840 | fld dword [ecx+0x14]; ret | HkpCylinderShapeState.cylinder_radius f32 @0x14 | PASS |
| 556 | 009e7910 | mov eax,[ecx+0x4c]; ret | field_0x4c i32 @0x4c, load | PASS |
| 602 | 00a45fd0 | mov eax,[ecx+0x18]; ret | HkpMoppCachedShapeMediatorState.field_0x18 @0x18 | PASS |
| 609 | 00a567c0 | lea eax,[ecx+0x14]; ret | NiMaterialResourceState.field_0x14 i32 @0x14, &ref | PASS |
| 617 | 00a6a9f0 | fld dword [esp+4]; fstp dword [ecx+8]; ret 4 | HkpLinearParametricCurveState.set_value f32 @0x08 — fld-arg/fstp-[ecx+8] pair exact | PASS |
| 640 | 00a75280 | fldz; ret | zero_float() -> 0.0f (+0.0; ledger G263:8-adjacent row names GetZeroFloat, trace RET 0.0f — verified in ledger) | PASS |
| 641 | 00a75290 | fld dword [ecx+8]; ret | value() f32 @0x08 — same field as #617 setter | PASS |
| 649 | 00a84ea0 | mov eax,[ecx+0xc]; ret | HkpMoppShapeMediatorState.field_0x0c @0x0c | PASS |
| 650 | 00a977c0 | mov eax,[ecx+0x1c]; ret | NiMaterialResourceState.field_0x1c i32 @0x1c | PASS |
| 656 | 00ac53d0 | mov ax, word [ecx+0x80]; ret (66 8b 81 …) | BsStripPsSysDataState.field_0x80 i16 @0x80, 16-bit load (mov ax form, not movzx — port returns the 16-bit value, width exact) | PASS |
| 680 | 00b8e650 | lea eax,[ecx+0xc8]; ret | BsResizableTriShapeState.bound_0xc8 [u8;16] @0xc8 (pad 200), &ref | PASS |
| 708 | 00c24260 | lea eax,[ecx+8]; ret | NiTextureState.field_0x08 i32 @0x08, &ref | PASS |
| 709 | 00c24290 | mov eax,[ecx+0x28]; ret | HkaWaveletCompressedAnimationState.field_0x28 i32 @0x28 | PASS |

Row verdict: **22/22 PASS.** No failing element found. Struct pads sum exactly to each offset in all 17 structs; all field widths match access widths (dword=i32/f32, word=i16, byte=u8).

## (b) Test adequacy — PASS (all 22 rows pinned)

Reproduced on PC (private target dir): fo3_gamebryo_core **847 passed / 0 failed** (matches claim); fo3_physics **54 lib + 1 + 2 + 0 + 0 = 57 total / 0 failed** (impl reported "54 lib" — the full-crate figure measured here is 57, consistent).
Every implemented row's test sets a distinguishable non-default literal (e.g. 0x0badf00d, -555444333, 0xa5 then 0x3c byte stores, 2.75f, -13.5f, -12345 i16), asserts the accessor result against that independent literal, AND asserts the field's pointer-difference offset and struct size. Expectations are literals, never computed from the structure under test. #522 additionally pins wrap (i32::MIN -> i32::MAX); #640 pins +0.0 sign (fldz vs -0.0 distinguishable); #617/#641 share one test but the field offset is independently pointer-asserted, so a consistent wrong offset in setter+getter would still fail. **No row's test would survive a wrong offset, width, or value.** Test-adequacy verdict: PASS.

## (c) Reject sampling — PASS (20 sampled, all classes; counts verified)

Claimed 205 = EXCL-NAME 121 + EXCL-CLASS 62 + OUT-CALL 12 + OUT-BOUNDARY 8 + OUT-DUP 2. Recounted from the impl file's reject list: totals reconcile exactly (grep counts exceed by 1 per class only because the summary sentence names each class once); 227 bullet rows = 22 impl + 205 rejects.
Sampled from my own disassembly + ledger reads (20 rows):
- EXCL-NAME: #501 (mov eax,0xd; ret — free const), #561 (mov eax,[0x11697d8] — absolute global), #534 (byte store to absolute [0x1061950]), #597 (add dword [0x116c254],1), #646 (fld arg; fstp [eax+4] — out-pointer via eax). All binary-confirmed free/global shapes with no grounded identity.
- EXCL-CLASS: #513 (mov eax,[ecx]; mov edx,[ecx+4] — ledger G349 owner FUN_00cf6f80_cls, staging blk file), #549 (fld/fstp [ecx+0x18] pair — ledger owner FnvCpu stand-in class, staging), #565 (byte store [ecx+0x61] — ledger owner StandIn495), #598 (mov eax,[ecx+0x10]; and 0x7fffffff), #608 (mov eax,[ecx+0xc], G349 stand-in), #639 (byte store [ecx+0xc], G351 stand-in), #654 (movzx eax, word [ecx+0x48] — ledger owner S_00ab3dc0, staging), #703 (mov eax,[ecx+0x14278] — ledger owner class "S", staging). All confirmed stand-in owners in staging/blk canon files — a modelled home would require an invented class, as claimed.
- OUT-CALL: #668 (call 0xb275f0; ret 4), #691 (call 0xbd6800; fld [eax+0x11c]; ret) — calls confirmed in binary.
- OUT-BOUNDARY: #712 (cmp dword [ebp-1],0x59; ret — mid-body fragment), #714 (retf 0xfbaa at VA — fragment bytes). Confirmed.
- OUT-DUP: **VERIFIED directly in the ledger files.** VA 00c7e3b0 occurs exactly twice, both in ledger-G043.tsv (file lines 56 and 59), same symbol AnimationOwner::FUN_00c7e3b0 under two different canon files (actor_o2_nood_variant.cpp / _rtm_variant.cpp); no other ledger contains it. Binary body (call 0xc24b70; add esp,8; ret) confirmed identical for #721/#722 and is not a SHORT sub-shape. Claim TRUE (wording note: the pair is two rows in one ledger file, not two different ledger files).
- Minor label quibble (not a false reject): #688 (mov eax,ecx; mov byte [eax+0x30],0) is labelled EXCL-NAME, but its ledger owner is stand-in class "S" (S023) — EXCL-CLASS would fit equally; the row is unimplementable under the lane's grounded-identity criterion either way.
- Modelled-statics note (per brief, without re-litigating the lane's brief): the absolute-address EXCL-NAME rows (#534, #561, #597, and their siblings) are shapes an address-keyed memory model of the SHORT-1 precedent could mechanically hold; they were rejected for want of a grounded *name/identity*, not for want of a modelling mechanism. The stated reject reason ("no grounded identity; any descriptive name would be invented") is factually accurate for every sampled row.

Reject verdict: **PASS** — no sampled reject was found actually implementable under the lane's stated grounded-class criterion; no false reject found.

## Hygiene
- No decompiler identifiers (FUN_/DAT_) anywhere in the added code or comments (checked both diffs).
- Warnings in touched files: **0** (fresh cargo check, target-ra-short3b: no warning references havok_accessors.rs or short_accessors.rs; all warnings are pre-existing in other files — fo3_esm, other gamebryo/physics files, slotmap manifest note).
- No ledger rows flipped, STEP2-STATUS.md untouched by the impl commit (diff = 3 source files only) — consistent with impl record.

## Overall verdict
(a) Row traces: **22/22 PASS**. (b) Test adequacy: **PASS**. (c) Rejects incl. OUT-DUP: **PASS** (205 count reconciles; 20 sampled, all reasons binary/ledger-confirmed; one minor label quibble on #688 and the modelled-statics observation above, neither affecting the disposition).
Slice S2-MECH-SHORT-3 is cleared for its 22 rows to be flipped on this evidence.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-short-3/ (disasm.py, code/gb_show.txt, code/phys_show.txt, test_out.txt, check_out.txt).
