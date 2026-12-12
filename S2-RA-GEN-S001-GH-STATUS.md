# S2-RA-GEN-S001-GH — STATUS (independent element re-audit) — COMPLETE

Lane: S2-RA-GEN-S001-GH (VM-side, read-only). Target: commit 171e008bc59f755d65382f1ac9ce9baee28dbc40 on port/s2-w27, parent 231cf08. File: crates/fo3_gamebryo_core/src/extra_data.rs (+283).
Scope: 14 rows — G-H1 dword: ledger lines 693,695,697,699,713,738,791; G-H2 float: 704,705,709,711,715,787,788.
Method: (1) own capstone disassembly of all 14 compare bodies + base-compare callee in the VM exe copy; (2) own kind type-byte re-derivation (cast descriptor → RTTI COL → vtable → ctor type-byte store at +4); (3) port read from the lane scratch copy after proving identity with the commit: PC worktree file SHA256 = 112BB62571C422DC3CCFFF00E63E318C19F133E1E515E6E4E7F31B82C6B5C289 = scratch tree/extra_data.rs SHA256, PC HEAD = 171e008; (4) test-model analysis; (5) naming grep. Own scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-s001-gh/ (audit.py, types.py).
Exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓.

Stages:
- [x] Stage 0: inputs / exe MD5 / ledger rows / lane scratch read
- [x] Stage 1: port source read + helpers/wrappers element check
- [x] Stage 2: binary disassembly of 14 bodies + base compare
- [x] Stage 3: type-byte re-derivation (14)
- [x] Stage 4: 3 binary-over-trace rulings verified
- [x] Stage 5: 9 tests model check + naming grep
- [x] Stage 6: verdict table written

## Binary facts (own derivation, all 14 bodies)

Uniform sequence in every body: push original arg + 0 + base descriptor 0xf46e68 (`.?AVBSExtraData@@`) + kind descriptor + 0 → call 0xc0050a (runtime cast); `test esi,esi / jne` — null cast falls through to `mov al,1; ret` (differs=true). Then `push ebx` (ebx = the ORIGINAL argument, loaded from [esp+8] at entry) + `mov ecx,edi` (this) → call 0x40a130; `test al,al / jne` → return true. Then payload at +0xC.
Base compare 0x40a130 (own disasm, complete): arg null → `mov al,1; ret 4`; else `mov cl,[ecx+4]; cmp cl,[eax+4]; setne al; ret 4` — exactly "null → true, else this type byte != other's type byte", nothing else.
G-H1 tail: `mov eax,[edi+0xc]; cmp eax,[esi+0xc]; setne al` — full 32-bit equality-compare of this vs the CAST result. ✓
G-H2 tail: `fld [edi+0xc]; fld [esi+0xc]; fucompp; fnstsw ax; test ah,0x44; jp → return-true block; else xor al,al (false)`. Case analysis of (ah & 0x44) parity: ordered-equal (C3=1,C2=0) → 0x40, odd parity, PF=0, no jump → false; greater/less → 0x00, PF=1 → true; unordered/NaN (C3=C2=C0=1) → 0x44, even parity, PF=1 → true. Net: differs unless ordered-equal ≡ Rust `f32 !=` (identical-bits NaN → differs; +0.0 vs −0.0 → equal). ✓

## Port element check

- `cast_to_kind(other, kind)`: Some only when `other` present and `other.data_type == kind_type`; None otherwise (incl. None arg) → helpers return true. Matches step (a) within the port's type-byte model (see seam S1).
- `base_differs(other)`: None → true; Some → `self.data_type != entry.data_type`. Matches 0x40a130 exactly.
- `differs_from_kind_dword` / `differs_from_kind_float`: order is cast FIRST (null → return true), then `base_differs(other)` with the ORIGINAL `other` (not the cast value), then payload dword 0 (PAYLOAD_OFFSET = 0xC): dword helper uses u32 `!=` (full 32-bit setne ✓); float helper uses `f32::from_bits(..) != f32::from_bits(..)` (unordered-compare semantics ✓, NOT a bit compare). Receiver-with-differing-type-byte returns differs at step (b) even with equal payloads ✓ (cast inspects only the argument; base compare then compares receiver vs argument type bytes).
- 14 wrappers pass exactly the per-row kind bytes in the table below; dword/float split matches the binary tails row by row.

## Per-row verdicts

| ledger line | VA | kind (exe RTTI descriptor pushed) | type byte: exe ctor store → port | tail: exe → port | verdict |
|---|---|---|---|---|---|
| 693 | 0x0041d0e0 | ExtraOriginalReference (0xf47e90) | 0x20=32 @0x41d0c6 → 32 | cmp/setne → dword | PASS |
| 695 | 0x0041d150 | ExtraOwnership (0xf47324) | 0x21=33 @0x417c5a,0x41d136 → 33 | cmp/setne → dword | PASS |
| 697 | 0x0041d1c0 | ExtraGlobal (0xf47344) | 0x22=34 @0x417d03,0x41d1a6 → 34 | cmp/setne → dword | PASS |
| 699 | 0x0041d230 | ExtraRank (0xf47360) | 0x23=35 @0x417cc9,0x41d216 → 35 | cmp/setne → dword | PASS |
| 713 | 0x0041d5a0 | ExtraScript (0xf47420) | 0x0d=13 @0x417eac,0x41d588 → 13 | cmp/setne → dword | PASS |
| 738 | 0x0041dbd0 | ExtraEncounterZone (0xf47f60) | 0x74=116 @0x41dbb4 → 116 | cmp/setne → dword | PASS |
| 791 | 0x0041e9a0 | ExtraCombatStyle (0xf47638) | 0x69=105 @0x40e5ec → 105 | cmp/setne → dword | PASS |
| 704 | 0x0041d350 | ExtraHealth (0xf47394) | 0x25=37 @0x417bbe → 37 | fucompp → float | PASS |
| 705 | 0x0041d3b0 | ExtraHealthPerc (0xf473b0) | 0x7a=122 @0x410cf0 → 122 | fucompp → float | PASS |
| 709 | 0x0041d4a0 | ExtraTimeLeft (0xf473e8) | 0x27=39 @0x41d489 → 39 | fucompp → float | PASS |
| 711 | 0x0041d520 | ExtraCharge (0xf47404) | 0x28=40 @0x418d7d,0x41d509 → 40 | fucompp → float | PASS |
| 715 | 0x0041d610 | ExtraScale (0xf4743c) | 0x30=48 @0x417c23,0x41d5f9 → 48 | fucompp → float | PASS |
| 787 | 0x0041e7e0 | ExtraRadius (0xf475c4) | 0x5c=92 @0x40dbc9 → 92 | fucompp → float | PASS |
| 788 | 0x0041e840 | ExtraRadiation (0xf475e0) | 0x5d=93 @0x40dc69 → 93 | fucompp → float | PASS |

Type-byte chain per row independently walked: descriptor VA read from the body's own push; descriptor name string read at descriptor+8; COL located via descriptor pointer at COL+12 (e.g. Radiation COL 0xebc0b4, CombatStyle COL 0xebc198); vtable = COL-pointer slot +4 (matches lane vtables, e.g. Ownership 0xdb5850); ctor type-byte store = `mov byte ptr [eax+4], imm8` adjacent to a vtable store/reference for that vtable. All 14 values agree with the lane and the port.

## The lane's 3 binary-over-trace rulings — all VERIFIED from exe bytes

1. 0x0041e840 = radiation: body pushes descriptor 0xf475e0 whose name string is `.?AVExtraRadiation@@` (ledger trace says "Extra1211"). Port: `differs_from_radiation`, type 93, float. ✓ Binary followed correctly.
2. 0x0041e9a0 = combat style: body pushes descriptor 0xf47638 = `.?AVExtraCombatStyle@@` (ledger trace leaves the class unnamed; the second descriptor pair in the following function is ExtraPrimitive, a different function). Port: `differs_from_combat_style`, type 105, dword. ✓
3. 0x0041d4a0 (time left) field compare is FLOAT: tail is `fld/fld/fucompp/fnstsw/test ah,0x44/jp`, identical in shape to the other six H2 bodies; no integer cmp/setne (ledger trace renders `unk0c != ref->unk0c` as an integer inequality). Port: float helper. ✓

## Tests (9 new) — model check

Tests live in the test module with COMPARE_DWORD_TABLE / COMPARE_FLOAT_TABLE enumerating all 14 (type, fn-pointer) pairs.
- `compare_tables_cover_every_row`: 7+7, 14 distinct types. Guards row omission.
- `every_dword_compare_matches_on_equal_payload` / `..._differs_on_unequal_payload`: equal → false; one-bit-low difference and MSB-only difference (0x89AB_CDEF vs 0x09AB_CDEF) → true. Tests the canon full-32-bit equality.
- `every_compare_differs_when_other_absent_or_wrong_kind`: None → true (null-argument / null-cast case ✓); wrong-kind argument (type 0x7E) with EQUAL payload → true (cast-failure case ✓; would fail under a model that skipped the cast and compared payloads only).
- `every_compare_differs_when_receiver_type_differs`: receiver type 0x7E, argument = row kind, equal payloads → true for all 14. This is the discriminating test for step (b) with the original argument: a model that collapsed the base compare away, or compared the receiver against the cast result's type instead, returns false here. ✓
- `every_float_compare_matches_on_equal_value` (1.5 vs 1.5 → false), `..._differs_on_unequal_value` (1.5 vs 1.25 → true).
- `every_float_compare_treats_signed_zeroes_as_equal`: +0.0 bits vs −0.0 bits → false. DISCRIMINATING: a bit-compare implementation returns true and fails this test. ✓
- `every_float_compare_differs_on_nan`: NaN 0x7FC0_0000 vs identical NaN bits → true; NaN vs 1.5 both directions → true. DISCRIMINATING: a bit-compare implementation returns false on the identical-NaN case and fails. ✓
No test found that passes under a wrong (bit-compare / collapsed-base) model for the behaviour it names. Test count cross-check: lane reports 46 passed on PC (37 prior + 9 new); the 9 new test fns above are exactly the ones present in the committed file.

## Naming grep

Whole committed extra_data.rs grepped: no `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, and no canon addresses (0x0041…/0x41d…/0x41e… patterns) in code or comments. PASS.

## Seams

- S1 (NON-BLOCKING): the exe cast is an RTTI dynamic_cast (a subclass-of-kind argument would pass); the port models it as exact type-byte equality. Within the port's model there are no subclasses — BsExtraData is a single struct discriminated by the type byte, and these 14 kinds are leaf extra-data kinds — so no representable value distinguishes the two. Same landed model as the G-C constructors; lane disclosed it. Does not block any row.
- S2 (NON-BLOCKING): `payload_dword(0xC)` indexes the payload vec and would panic on an entry built with an empty payload vec, where the binary reads the field storage unconditionally. Every constructor/accessor path in the tree builds these entries with dword 0 present, and no in-scope caller constructs a payload-less entry; it is a model-representation boundary, not a trace divergence for any of the 14 rows.

## Overall verdict

**PASS — 14/14 rows.** Every element (cast-then-base-then-payload order, original-argument base compare, null handling at both gates, full-32-bit setne for G-H1, x87 unordered-compare ≡ f32 != for G-H2, all 14 kind type bytes, all 3 binary-over-trace rulings) is confirmed against the binary by this lane's own derivation, the 9 tests discriminate the canon trace from the plausible wrong models, and the naming grep is clean. No FAILs; seams S1/S2 are NON-BLOCKING. No code changes, no ledger edits, no flips by this lane.
