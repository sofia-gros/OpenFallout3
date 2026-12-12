# S2-RA-REHOME-SL12 — STATUS / DELIVERABLE (independent element-level re-audit)

Lane: S2-RA-REHOME-SL12 (RA, VM, read-only). Impl under audit: REHOME-SL12 @ eea9c8ece49f2f9cf33a3bfbca880c88b6435d36 on port/s2-w38 (stacked on int6 23d1ba9), one file crates/fo3_gamebryo_core/src/extra_data.rs.
Exe verified: playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 ✓ (re-verified by this lane).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-sl12/ (w38.txt, base.txt, added.txt, sl12_tests.txt, own capstone listings).

## Identity / diff verification (own, on PC via ssh-pc.sh + locally)
- PC `git rev-parse HEAD` = eea9c8ece49f2f9cf33a3bfbca880c88b6435d36 ✓; `git rev-parse eea9c8e:...extra_data.rs` = 361efa518f92aff429c50a691e60022e14778bad; fetched file (0 CRLF, 8015 lines) LF-normalised git blob SHA-1 recomputed locally = 361efa518f92aff429c50a691e60022e14778bad ✓ identical.
- Base blob `23d1ba9:...extra_data.rs` = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 ✓ (analysis-proven value).
- Diff 23d1ba9→eea9c8e (PC git diff --numstat): **1 file, 1261 insertions, 0 deletions** ✓. Locally re-proven: every one of the 6754 base lines is a subsequence of the new file — pure insertion; NO landed int6 body/arm/test/struct modified. In particular `set_radius`/`set_radiation`, `get_by_type`, `get_by_type_mut`, `remove_by_type`, `remove_found_entry`, `add` are byte-identical to base (they appear 2/… times in both files, none in the added lines).
- Canon traces taken from RA-SL1 (24/24) and RA-SL2 (22/22) records, themselves re-derived from the exe; spot bodies re-disassembled by this lane (below).

## Mandatory pins
### S5 pin, line 503 (type 117) — **PASSES** (no 502/503 swap)
Own capstone disassembly from the exe:
- Line 503 body 0x0040e6d0: `push 0x75; call 0x40a4c0; test eax,eax; je absent(→0); mov eax, dword [eax+0xC]` — reads the +0xC dword. Line 502 body 0x0040e6b0 is identical except `mov eax, dword [eax+0x10]`.
- Type 117 arg ctor 0x0041ea90/0x0041eab0 family: 0x41eab0 does `mov edx,[esp+4]` (the argument), `mov dword [eax+0xC], edx`, `mov dword [eax+0x10], 0`, `mov byte [eax+0x14], 0` — the class's argument-carrying payload dword is at **+0xC**, and +0x10 is the zeroed second dword. (The separate one-arg setter at 0x41eae0 stores at +0x10 — a different body, not the ctor identity.)
- int6's modelled field is that same dword: every pre-existing (base, unmodified) construction of ExtraDataValue75 builds it from payload dword 0 — save reconstruction `117 => ExtraDataValue75::new(d0 as i32)`, planted-entry `117 => …::new(dword as i32)`, serialisation `ExtraDataValue75(v) => v.value as u32` (base lines 5628/5681/6058/6083 area), and the RA-REHOME-STRICT-verified `new_for_type_117_with_payload(arg) = ExtraDataValue75::new(arg as i32)` for ctor 0x41eab0.
- Therefore the new arm `payload_dword_at @0xC → v.value as u32` reads exactly line 503's dword. **Line 503 PASS; line 502's STAY disposition does NOT re-open** (Q-ADJ-2 swap not triggered).
### S5 pin (i), line 412 (type 84 @0x14) — **PASSES**
Own disassembly: getter 0x0040cc20 `push 0x54; call 0x40a4c0; … fld dword [eax+0x14]`, absent `fld dword [0xdb38b8]` (shared −1.0 pointee, RA-SL1 exe-read 00 00 80 bf). Type 84 ctor 0x0041f1a0 (found by this lane via the type-byte store): `fldz; … mov [eax+0xC],0; mov [eax+0x10],0; fstp dword [eax+0x14]` — the class's only float store is at +0x14, so int6's single `value: f32` is the +0x14 field and the new `payload_float_at @0x14` arm is correct.
### Line 509 (type 139) S4 re-confirmation — **BOTH PASS**
Own disassembly of ctor 0x41fc20: stores 0 @+0xC, globals [0x108ec68]/[0x108ec6c]/[0x108ec70] → +0x10/+0x14/+0x18, 0 @+0x1C/+0x20/+0x24. Own section arithmetic: .data VA 0xb46000, raw size 0x126800, virtual size 0x23579c; the three globals sit at section offset 0x148c68–0x148c74, **beyond raw size → zero-filled BSS**, load-time value 0. So every defined ctor store is 0 in the defined initial state. (ii) Mention/projection census over the new file: ExtraObject8B appears only in type_id (0x8B), is_not_equal (constant false), and its typed getter — **no payload projection arm at any offset reads a 0x8B payload**, so the unit variant's created entry reads 0/None through every int6 projection, exactly as canon's created entry does in that state. Line 509 PASS.

## Seam / element judgements (all re-read in the audited file)
- **Float defaults as distinct call-site arguments** ✓: one helper `float_field_or(type, offset, default)`; wrappers pass existing `SHARED_FLOAT_DEFAULT` (= −1.0, base :20, unmodified) for types 37/40/86/84, literal 1.0 for 48/122, literal 0.0 for 67/92/93. Never merged, never three helpers.
- **New variants** ✓: ExtraDataValue3A/43/7E — struct+::new, enum arm, type_id arm (0x3A/0x43/0x7E), is_not_equal `a != b`, payload_dword_at @0xC, typed getter pair each; 0x43 additionally float arm @0xC via `f32::from_bits(v.value)`; 0x7E additionally dword_ref arm @0xC.
- **payload_byte_at** arms exactly: ExtraByteValue26@0xC, ExtraByteValue31@0xC, ExtraDataValue50@**0xD**→field_0d, ExtraEnableParentRef@**0x10**→flags. NO ExtraPackage arm. **payload_dword_ref** arms exactly: ExtraPackageStartLocation@0xC→&location, ExtraDataValue7E@0xC→&value. **set_payload_byte_at** arms exactly: 26@0xC, ExtraByteData@0xC, ExtraIntValue2F@0x10→flag, EnableParentRef@0x10→flags. **set_payload_float_at** arms exactly: ExtraRadius/ExtraRadiation @0xC.
- **New arms in existing projections** (arm-set diff computed programmatically vs base): payload_dword_at gains exactly {2F@0xC→value as u32, MultiBoundData@0xC→data, 75@0xC→value as u32, +3 new variants}; payload_float_at gains exactly {56@0xC, 54@0x14, 43@0xC from_bits}; set_payload_dword_at gains exactly {Script@0xC→script, Script@0x10→script_data, Package@0x10→field_10 as i32, Package@0x14→field_14 as i32, Poison@0xC→poison}. Package set arms are the exact inverses of the base GA-audited read arms (0x10→field_10, 0x14→field_14) ✓.
- **R49** ✓: `byte_bit_or_zero(55, 0x10, shift)` = (byte >> shift) & 1, absent→0; wrappers use shifts **1** (line 387) and **2** (line 388) — identical to canon `shr al,n; and al,1`.
- **R50** ✓: private `remove_by_type_if_present` = gated `get_by_type(...).is_some()` FIRST, then `remove_by_type` — distinct from `remove_found_entry` (different helper, different canon callee 0x40a3f0 vs 0x40ecb0); wrappers for types 58 and 29 only.
- **R51** ✓: `set_or_create_float_with_zero_remove` tests `value == 0.0` **FIRST, before any lookup**, zero path calls **UNGATED** `remove_by_type`; non-zero path stores via new float-set arm or creates via add (tail — 92/93 ∉ head set). Wrappers `set_or_remove_float_for_type_92/93` do NOT delegate to int6's `set_radius`/`set_radiation`, and those bodies are unmodified (pure-insertion diff) ✓.
- **R2** ✓: `replace_pointer` = `remove_found_entry(type)` FIRST, **then** `value == 0` test, then construct+add. Constructors: 111→ExtraPatrolRefData::new(v) (field data), 118→ExtraDataValue76::new(v) (value), 119→ExtraPortalRefData::new(v) (portal_ref), 114→ExtraDataValue72::new(v) (data) — each a single-dword ::new storing the arg (verified against base struct definitions).
- **R45/R46/R17 helpers** ✓: set_or_create_byte (38→ExtraByteValue26::new, 78→ExtraByteData::new); set_or_create_dword with NO zero-remove and NO position parameter (63→ExtraPoison::new(v); 13→ExtraScript::new(v, 0) = ctor payload [v, 0]); get_or_create (14→ExtraIntValue0E::new(1) = {value:1, field_10:0}; 139→ExtraObject8B unit). Link position comes from int6 `add` itself (base, unmodified): head set {0x0C,0x0D,0x0E,0x15,0x2B} = {12,13,14,21,43} — types 13/14 head, every other create in this batch tail, matching RA-SL2's raw-table decode of canon 0x40a320.
- **field_or_minus_one** ✓: present→payload_dword_at as i32 (arms exist for both 35 (base) and 47 (new)), absent→−1 (canon `or eax,-1`).
- **Class A* no-reader re-confirmation (task item 5)** ✓: programmatic arm census vs base shows types 47, 57, 117 had NO payload_dword_at arm and types 86, 84 had NO payload_float_at arm on the closed int6 surface before this change, and payload_byte_at did not exist — so no previously flipped row read these types through a projection; the new arms are the first readers and are exactly the rows under audit (REHOME-STRICT mention-census precedent). Type 139: no payload arm exists even now (above).
- **Head-insert via add** ✓ for all creates (no at_head parameter anywhere in added code).

## STAY rows (7) — NOT claimed ✓
Grep over all 1261 added lines: NO `field_for_type_117_at_dword_1`, NO `set_byte_for_type_25…`, NO `replace_pointer_for_type_123`, NO `get_or_create_for_type_95`, NO ExtraPackage byte arm (payload_byte_at/set_payload_byte_at). Wrapper inventory of added code = exactly the 39 claimed rows' wrappers + 3 typed getter pairs. The impl's exclusion pin test `excluded_sl12_types_are_not_claimed` asserts: BYTE_SETTER_TABLE contains no type 25, REPLACE_POINTER_TABLE contains no 123, planted ExtraPackage `payload_byte_at(0x18/0x19/0x1A) == None` and `set_payload_byte_at(0x18,…) == false`, planted ExtraRoomData `payload_dword_at(0xC) == None`. (Function-absence itself is not assertable in Rust; it is proven here by the added-line grep + wrapper inventory.) Lines 366, 367, 368, 369, 495, 502, 577 remain on their w27 bases — nothing in this commit touches them.

## Per-row verdicts (39)

### SL-1 (20) — canon from RA-SL1, port element from audited file
| line | VA | type | canon trace | port element | verdict |
|---|---|---|---|---|---|
| 286 | 0x0040ac00 | 35 | dword @+0xC, absent −1 | field_or_minus_one_for_type_35_at_dword_0 (35, 0xC) | **PASS** |
| 287 | 0x0040ac20 | 37 | f32 @+0xC, absent shared −1.0 | float_for_type_37 (37, 0xC, SHARED_FLOAT_DEFAULT) | **PASS** |
| 288 | 0x0040ac40 | 38 | byte @+0xC, absent 0 | byte_for_type_38_at_byte_0 (38, 0xC, 0) via new byte arm | **PASS** |
| 292 | 0x0040aca0 | 40 | f32 @+0xC, shared −1.0 | float_for_type_40 (40, 0xC, SHARED) | **PASS** |
| 296 | 0x0040ad20 | 48 | f32 @+0xC, absent 1.0 (fld1) | float_for_type_48 (48, 0xC, 1.0) | **PASS** |
| 306 | 0x0040af10 | 49 | byte @+0xC, absent 0xFF | byte_or_full_for_type_49_at_byte_0 (49, 0xC, 0xFF) | **PASS** |
| 307 | 0x0040af30 | 24 | payload addr @+0xC, absent null | field_ref_shared_for_type_24_at_dword_0 → &location / None | **PASS** |
| 347 | 0x0040bb30 | 122 | f32 @+0xC, 1.0 | float_for_type_122 (122, 0xC, 1.0) | **PASS** |
| 348 | 0x0040bb50 | 86 | f32 @+0xC, shared −1.0 | float_for_type_86 (86, 0xC, SHARED) via new float arm 56@0xC | **PASS** |
| 354 | 0x0040bc20 | 80 | byte @+0xD, absent 0xFF | byte_or_full_for_type_80_at_byte_1 (80, 0xD, 0xFF) via field_0d arm | **PASS** |
| 378 | 0x0040c2a0 | 47 | dword @+0xC, absent −1 | field_or_minus_one_for_type_47 (47, 0xC) via new dword arm | **PASS** |
| 387 | 0x0040c550 | 55 | bit 1 of byte @+0x10, absent 0 | flag_bit_1_for_type_55 (55, 0x10, shift 1) | **PASS** |
| 388 | 0x0040c570 | 55 | bit 2 of byte @+0x10, absent 0 | flag_bit_2_for_type_55 (55, 0x10, shift 2) | **PASS** |
| 391 | 0x0040c5d0 | 57 | dword @+0xC, absent 0 | field_for_type_57_at_dword_0 via existing field_dword_or_zero + new arm → data | **PASS** |
| 412 | 0x0040cc20 | 84 | f32 @+0x14, shared −1.0 | float_for_type_84_at_dword_2 (84, **0x14**, SHARED); S5(i) pin PASS | **PASS** |
| 446 | 0x0040d5b0 | 67 | f32 @+0xC, absent 0.0 (fldz) | float_for_type_67 (67, 0xC, 0.0) via new variant 0x43 + from_bits arm | **PASS** |
| 459 | 0x0040dc00 | 92 | f32 @+0xC, 0.0 | float_for_type_92 (92, 0xC, 0.0) | **PASS** |
| 461 | 0x0040dca0 | 93 | f32 @+0xC, 0.0 | float_for_type_93 (93, 0xC, 0.0) | **PASS** |
| 503 | 0x0040e6d0 | 117 | dword @+0xC, absent 0 | field_for_type_117_at_dword_0 (117, 0xC) via new arm; **S5 pin PASS** | **PASS** |
| 506 | 0x0040e710 | 126 | payload addr @+0xC, absent null | field_ref_shared_for_type_126_at_dword_0 via new variant 0x7E + ref arm | **PASS** |

### SL-2 (19) — canon from RA-SL2, port element from audited file
| line | VA | type | canon trace | port element | verdict |
|---|---|---|---|---|---|
| 310 | 0x0040b050 | 14 | get-or-create, ctor [byte1@+0xC, 0@+0x10], HEAD | get_or_create_for_type_14 → ExtraIntValue0E::new(1)={1,0}, head via add | **PASS** |
| 313 | 0x0040b200 | 38 | present byte @+0xC; absent ctor+add tail | set_or_create_byte_for_type_38 | **PASS** |
| 315 | 0x0040b3d0 | 63 | present dword @+0xC; absent ctor+tail; 0 does NOT remove | set_or_create_value_for_type_63 (no zero test in helper) | **PASS** |
| 317 | 0x0040b480 | 13 | present dword @+0xC; absent ctor [arg,0]+HEAD | set_or_create_value_for_type_13 → ExtraScript::new(v,0), head via add | **PASS** |
| 318 | 0x0040b510 | 13 | present-only dword store @+0x10 | set_field_for_type_13_at_dword_1 via new Script@0x10 arm | **PASS** |
| 361 | 0x0040bd90 | 25 | present-only dword store @+0x14 | set_field_for_type_25_at_dword_2 via new Package@0x14 arm | **PASS** |
| 362 | 0x0040bdb0 | 25 | present-only dword store @+0x10 | set_field_for_type_25_at_dword_1 via new Package@0x10 arm | **PASS** |
| 377 | 0x0040c280 | 47 | present-only byte store @+0x10 | set_byte_for_type_47_at_byte_4 via new 2F@0x10 arm → flag | **PASS** |
| 389 | 0x0040c590 | 55 | present-only byte store @+0x10 | set_byte_for_type_55_at_byte_4 via new EnableParentRef@0x10 arm → flags | **PASS** |
| 394 | 0x0040c6d0 | 58 | gated lookup → 0x40a3f0 | remove_entry_by_type_if_present_for_type_58 (gated helper; new variant 0x3A constructible) | **PASS** |
| 436 | 0x0040d220 | 78 | present byte @+0xC; absent ctor+tail | set_or_create_byte_for_type_78 | **PASS** |
| 458 | 0x0040db80 | 92 | value-first zero test → ungated remove; else store/create tail | set_or_remove_float_for_type_92 (own wrapper, no delegation) | **PASS** |
| 460 | 0x0040dc20 | 93 | identical | set_or_remove_float_for_type_93 | **PASS** |
| 466 | 0x0040dd90 | 29 | gated lookup → 0x40a3f0 | remove_entry_by_type_if_present_for_type_29 | **PASS** |
| 509 | 0x0040e760 | 139 | get-or-create, ctor all-zero defined stores, tail | get_or_create_for_type_139 → ExtraObject8B unit; **S4 re-confirmed** | **PASS** |
| 573 | 0x00411ca0 | 111 | lookup→entry-remove→arg test→create+tail | replace_pointer_for_type_111 (remove before arg test) | **PASS** |
| 574 | 0x00411d10 | 118 | same | replace_pointer_for_type_118 | **PASS** |
| 576 | 0x00411e00 | 119 | same | replace_pointer_for_type_119 | **PASS** |
| 586 | 0x004121e0 | 114 | same | replace_pointer_for_type_114 | **PASS** |

**Total: 39 PASS / 0 FAIL.**

## Test assessment (20 new sl12_rehome_tests; impl-reported run 104/0 = baseline 84 + 20 — run itself not re-executed by this VM read-only lane)
Discriminating: every_float_getter_returns_planted_field_value (distinct planted values per row), every_float_getter_returns_its_default_kind_when_absent (all three default kinds, empty + unrelated-type lists), byte_getters_with_full_default_read_and_default (49@0xC vs 80@0xD, absent 0xFF), minus_one_getters (planted −2 ≠ default, +42, absent −1), dword_getter_for_type_117_reads_dword_zero, shared_ref_getters (pointee values + write-through via &mut path cross-check + None), flag_bit_getters (bit-1/bit-2 cross-checks, high-bit leakage 0b1111_1001, absent), dword_setters_store_only_when_present (only addressed dword moves among 0xC/0x10/0x14; absent no-create) **with its byte half** byte_setters_store_one_byte_only_when_present (sibling preservation for 47 value / 55 reference; absent no-op — implemented as a plain fn invoked from the dword test, so it executes but is not itself a #[test]), excluded_sl12_types_are_not_claimed (above), remove_by_type_if_present_removes_only_when_found (found / absent / **flag-gated-hidden survives** / **absent-with-bit-set keeps the bit** — genuinely separates the gated helper from bare remove_by_type), set_or_create_byte (tail order, in-place store), set_or_create_dword (63 tail vs 13 HEAD via add itself, 13 payload [v,0], present store, **value 0 does NOT remove**), float_set_or_create (zero removes, −0.0 removes, absent+zero creates nothing, NaN stores with NaN bits, tail create, in-place store), replace_pointer (4 types × present+nonzero / present+0 / absent+nonzero / absent+0, tail position), get_or_create (14 head + payload [1,0], second call same entry/no duplicate, existing not overwritten), new_variant_types_round_trip (0x3A/0x43/0x7E construct→add→read→remove), pointer_payloads_have_no_shared_ref_projection (Lock/Teleport/LastFinishedSequence/RoomData → None).
Weak (named, none vacuous): (1) `float_getter_table_covers_every_row` and `setter_tables_cover_every_row` — bookkeeping only (table lengths + (type,offset) distinctness); they carry no trace discrimination alone, mitigated because the behavioural tests iterate the same tables with independent wrapper literals (same relative weakness RA-SL1/RA-SL2 noted on w27). (2) `byte_getters_read_the_addressed_byte` — reduced to type 38 only (the type 25 byte rows are STAY by design; 49/80 positions are covered by the full-default test). (3) The type 139 half of `get_or_create_returns_existing_or_creates` asserts type identity only — inherent to the S4 unit-variant disposition, not a defect.

## Naming grep
Over all 1261 added lines (code, tests, comments): **clean** — no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses (no 0x0040…, no 0x00db38b8, no ctor VAs). Hex literals present are type bytes, offsets, and test data only.

## Verdict
**REHOME-SL12 re-audit: 39/39 PASS, 0 FAIL.** S5 pin for line 503 PASSES from my own binary disassembly (value ≡ +0xC dword; line 502 does not re-open). S5(i) for line 412 PASSES. Line 509 S4 re-confirmations both PASS. The 7 STAY rows are not claimed. Impl record's claims (+1261/−0, one file, purely additive, 3 variants / 4 projections / arm sets, no delegation for R51, exclusion pins) are all consistent with what this lane independently verified; the 104/0 test run itself is the impl lane's PC record, not re-executed here. No code changes, no flips.

## Stage log
- Early status written (scope + method).
- PC fetch: HEAD/blob/diff verified (eea9c8e, blob 361efa51…, +1261/−0, base-subsequence proof).
- Own capstone: L502/L503 bodies, type 117 ctors, L412 body + type 84 ctor, type 139 ctor + .data section arithmetic for the zero-fill proof.
- Arm-set census vs base (programmatic), helper/wrapper inventory, ctor semantics vs base structs, STAY grep, naming grep, 20 tests read and judged.
- DELIVERABLE COMPLETE: 39 PASS / 0 FAIL.
