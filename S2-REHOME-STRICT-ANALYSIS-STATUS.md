# S2-REHOME-STRICT-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-STRICT-ANALYSIS (VM read-only analysis; no code, no flips, no ledger edits)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-strict-analysis/

## VERDICT: RE-HOME 26 of 27 rows; 1 STAYS-W27 (line 248, type 90)
- 21 rows re-home on existing int6 variants with a direct additive ctor (class A).
- 4 rows re-home on existing variants whose remaining canon stores are constant-zero
  stores into slots int6 does not model (class A*, the GBGC S4 pattern): lines 794/795
  (type 117), 814 (type 84), 815 (type 83). RA must re-confirm the no-reader position.
- 1 row needs ONE new variant (class B): line 231, type 67 (0x43) — int6 has no variant
  for type 0x43 at all. New variant is an f32 single-field variant (canon payload is a
  float field), plus one `payload_float_at` arm.
- 1 row STAYS-W27: line 248, type 90 (0x5A) — canon stores a caller-supplied u16
  argument at +0x10; int6's ExtraNavMeshPortal holds only the +0xC portal dword and
  has no slot for that word. Unlike the A* rows the unmodelled store is NOT a zero
  constant — re-homing would silently drop argument data. Adding the field is a model
  change (G-D line-405 precedent: field addition changes is_not_equal and is unaudited
  in a re-home), not an additive ctor. See adjudication Q-A.
- No other model change: 26 additive `ExtraData::` constructors with w27's exact names
  and signatures, beside the 41 GBGC ctors. No existing int6 body is modified.

## Scope
27 ledger-S001 STRICT-CTOR rows flipped on w27 @ d4b9d74: lines 231, 248, 684, 689,
700, 703, 706, 708, 710, 712, 714, 720, 724, 726, 729, 730, 733, 743, 752, 775, 777,
794, 795, 797, 814, 815, 818 (VAs in the table below).

## Method
1. Precedents GA/GBGC/GDE-GFG/GH analyses: key variants by TYPE BYTE, never by name;
   a ctor re-homes only if int6's variant stores the payload in the same vehicle;
   zero stores into unmodelled slots re-home as A* (GBGC S4, type 85); an
   argument-carrying store with no slot does not (GBGC type 43, G-D type 83 field rule).
2. Canon store lists from S2-RA-GEN-S001-STRICT-CTOR-STATUS.md (27/27 PASS, binary-derived)
   cross-checked against S2-GEN-S001-STRICT-CTOR-STATUS.md and the w27 ctor bodies.
3. Both models fetched via ssh-pc.sh `git show`; identity proven by git blob SHA-1
   recomputed locally (raw bytes, files are LF):
   - int6 extra_data.rs @ 23d1ba9abe8be21a817aeba10851441fa323796c — blob
     3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 (PC `git rev-parse 23d1ba9:...` returned
     exactly this). Local copy: scratch/int6-23d1ba9-extra_data.rs (6,754 lines).
     23d1ba9 is INT-18: already contains GA + GBGC + GDE-GFG + GH re-homes.
   - w27 extra_data.rs @ d4b9d74 — blob e5b069c9684c08f5786e946396271b18bab46ba0
     (PC `git rev-parse d4b9d74:...` returned exactly this). Local copy:
     scratch/w27-d4b9d74-extra_data.rs (3,235 lines).
   Variant/type_id/struct/::new/projection census computed programmatically over the
   int6 file; every struct `::new` signature read directly.
4. Spot-verification against the real exe (VM copy, MD5 re-verified
   cca1519163124089e768cfe336c416a5 ✓; Capstone disassembly this lane, scratch/spot.py)
   for the four load-bearing bodies: 0x00409e60 (type 90: `mov word ptr [eax+0x10], dx`
   from [esp+8] — the +0x10 word store is real and argument-carrying), 0x0041f1a0
   (type 84: [+0xC]=0, [+0x10]=0, fldz/fstp [+0x14]), 0x00409530 (type 67: fldz/fstp
   [+0xC], T=0x43), 0x0041eab0 (type 117: [+0xC]=arg, [+0x10]=0, byte [+0x14]=0).
   All four match the RA record exactly.

## Per-row disposition table (27)

Canon notation: payload dwords relative to +0xC (D0=+0xC, D1=+0x10, D2=+0x14, D3=+0x18,
D4=+0x1C). int6 line refs are to the audited 23d1ba9 file. Every int6 construction
below is `ExtraData::<w27 name>(...)` returning the variant; vtable/type-byte/next are
the variant itself / `type_id()` / unlinked-by-construction (GBGC Q2 modelling).

| line | VA | type | canon stores (RA-proven) | class | re-home construction on int6 |
|---|---|---|---|---|---|
| 231 | 0x00409530 | 67 (0x43) | D0 = 0.0f (fldz/fstp) | **B** | NEW variant `ExtraFloatValue43 { value: f32 }` (see §New variant); `new_for_type_67() = ExtraFloatValue43::new(0.0)` |
| 248 | 0x00409e60 | 90 (0x5A) | D0 = arg0 (u32); D1 low word = arg1 (u16) | **STAY-W27** | int6 `ExtraNavMeshPortal { portal: u32 }` (:1066) holds D0 only; the argument word at +0x10 has NO slot. No `new_for_type_90` is created; row stays on w27 basis d4b9d74 |
| 684 | 0x0041cf10 | 46 (0x2E) | D0=0, D1=0 | A | `new_for_type_46() = ExtraPair2E::new(0, 0)` ({first:i32, second:i32} :799; ::new :804) |
| 689 | 0x0041d030 | 14 (0x0E) | byte D0=1; D1=0 | A | `new_for_type_14() = ExtraIntValue0E::new(1)` — its ::new (:579) is `Self { value, field_10: 0 }`, so D1=0 is structural |
| 700 | 0x0041d280 | 36 (0x24) | word D0 = arg (u16) | A | `new_for_type_36(value: u16) = ExtraCount::new(value as i16)` ({count:i16} :739; the `as u16 as i16` idiom already exists at :6565; int6's own projection zero-extends, `count as u16 as u32` :5670 — seam S7) |
| 703 | 0x0041d330 | 37 (0x25) | D0 = arg (f32) | A | `new_for_type_37(value: f32) = ExtraHealthPercentage::new(value)` ({health:f32} :749) — NAME TRAP: canon kind is ExtraHealth; keyed by byte 0x25 (seam S2) |
| 706 | 0x0041d410 | 38 (0x26) | byte D0 = arg (u8) | A | `new_for_type_38(value: u8) = ExtraByteValue26::new(value)` (:759) |
| 708 | 0x0041d480 | 39 (0x27) | D0 = arg (f32) | A | `new_for_type_39(value: f32) = ExtraFloatValue27::new(value)` (:769) |
| 710 | 0x0041d500 | 40 (0x28) | D0 = arg (f32) | A | `new_for_type_40(value: f32) = ExtraCharge::new(value)` ({charge:f32} :1420) |
| 712 | 0x0041d580 | 13 (0x0D) | D0 = arg (u32); D1=0 | A | `new_for_type_13(payload: u32) = ExtraScript::new(payload, 0)` ({script:FormRef, script_data:u32} :561; ::new :566) |
| 714 | 0x0041d5f0 | 48 (0x30) | D0 = arg (f32) | A | `new_for_type_48(value: f32) = ExtraHealth::new(value)` ({health:f32} :821) — NAME TRAP: int6's ExtraHealth is type 0x30 (canon ExtraScale); keyed by byte (seam S2) |
| 720 | 0x0041d6f0 | 74 (0x4A) | byte D0 = arg (u8) | A | `new_for_type_74(value: u8) = ExtraByteValue4A::new(value)` (:938) |
| 724 | 0x0041d800 | 49 (0x31) | byte D0 = arg (u8) | A | `new_for_type_49(value: u8) = ExtraByteValue31::new(value)` (:1442) |
| 726 | 0x0041d870 | 24 (0x18) | D0 = cell!=0 ? cell : world; D1..D3 = pos[0..2]; D4 = angle (f32) | A | `new_package_start_location(cell: u32, world_space: u32, position: [f32;3], angle: f32) = ExtraPackageStartLocation::new(if cell != 0 { cell } else { world_space }, position, angle)` ({location:FormRef, position:[f32;3], z_angle:f32} :616; ::new :622). int6's own `set_package_start_location` create path (:3733) performs this exact select — in-model corroboration |
| 729 | 0x0041d9b0 | 25 (0x19) | D0=0; D1=0xFFFFFFFF; D2=0; bytes D3=0,0,0 | A | `new_package_entry_default() = ExtraPackage::new(0, 0, -1, 0, false, false, false)` ({package_data:u32, package_data_serialized_len:u16 (aux), field_10:i32, field_14:i32, flag_18/19/1a:bool} :628; ::new :638; int6's own doc :626 already states these ctor defaults; serialized_len=0 per :5402 — seam S6) |
| 730 | 0x0041d9e0 | 25 (0x19) | D0=arg0; D1=arg1; D2=arg2; bytes +0x18/+0x19/+0x1A = arg3/4/5 (bool) | A | `new_package_entry(package: u32, first: u32, second: u32, flag_a: bool, flag_b: bool, flag_c: bool) = ExtraPackage::new(package, 0, first as i32, second as i32, flag_a, flag_b, flag_c)` (i32 fields take the dwords bit-reinterpreted, the GBGC ctor convention) |
| 733 | 0x0041dad0 | 47 (0x2F) | D0 = arg (u32); byte D1 = 1 | A | `new_for_type_47(payload: u32) = ExtraIntValue2F::new(payload as i32, 1)` ({value:i32, flag:u8} :810; ::new :815) |
| 752 | 0x0041dea0 | 30 (0x1E) | D0 = 4 | A | `new_for_type_30() = ExtraDataValue1E::new(4)` ({data:i32} :684) |
| 743 | 0x0041dcb0 | 19 (0x13) | D0=0.0f; D1=0.0f; D2 = bits 0x3F7851EC | A | `new_for_type_19() = ExtraDataValue13::new([0.0, 0.0, f32::from_bits(0x3F78_51EC)])` ({position:[f32;3]} :1384; ::new :1388) |
| 775 | 0x0041e340 | 72 (0x48) | D0 = arg (f32) | A | `new_for_type_72(value: f32) = ExtraFloatValue48::new(value)` (:928) |
| 777 | 0x0041e400 | 78 (0x4E) | byte D0 = arg (u8) | A | `new_for_type_78(value: u8) = ExtraByteData::new(value)` (:971) |
| 794 | 0x0041ea90 | 117 (0x75) | D0=0; D1=0; byte D2=0 | A* | `new_for_type_117() = ExtraDataValue75::new(0)` ({value:i32} :1223). D1/byte-D2 are zero stores into slots int6 does not model (no payload_dword_at arm for 0x75 at any offset — census) — GBGC S4 class; seam S3 |
| 795 | 0x0041eab0 | 117 (0x75) | D0 = arg (u32); D1=0; byte D2=0 | A* | `new_for_type_117_with_payload(payload: u32) = ExtraDataValue75::new(payload as i32)` — same A* caveat as line 794 |
| 797 | 0x0041eb10 | 136 (0x88) | D0 = source!=null ? [source+0xC] : 0 (binary stores 0 explicitly on null — RA) | A | `new_for_type_136(source_payload: Option<u32>) = ExtraDataValue88::new(source_payload.unwrap_or(0))` ({value:u32} :1302; ::new :1306). Signature identical to w27: the caller supplies the already-read source dword |
| 814 | 0x0041f1a0 | 84 (0x54) | D0=0; D1=0; D2 = 0.0f (fldz/fstp, exe-verified this lane) | A* | `new_for_type_84() = ExtraFloatValue54::new(0.0)` ({value:f32} :1030). int6's single f32 field is the class's only float (its float getter is in the SHARED_FLOAT_DEFAULT family, :16); canon's only float store is D2=0.0 and D0/D1 are zero dwords with no slot and no reader (no projection arm for 0x54 — census). Every canon store is zero, so the construction is value-exact under either field-offset reading — seam S3 |
| 815 | 0x0041f1c0 | 83 (0x53) | D0=0; D1=0; byte D2=0 | A* | `new_for_type_83() = ExtraData::ExtraObject53(ExtraObject53)` (unit struct :1025; is_not_equal arm is constant false :2285). ALL canon stores are zero — nothing needs storage. Distinct from G-D's exclusion of type 83's &mut field-address row (a lent &mut u32 needs a slot; a zero-store ctor does not) — seam S3 |
| 818 | 0x0041f380 | 87 (0x57) | D0=0; D1=0 | A | `new_for_type_87() = ExtraPair57::new(0, 0)` ({data:u32, extra:u32} :1055; ::new :1060) |

Name-collision check: none of the 26 ctor names exists on int6 (its `new_for_type_*`
set is exactly the 41 GBGC ctors — census; no `new_package_*` exists). STAY-W27
rows: **line 248 only.**

## New variant (1) — type 0x43, line 231

Following int6's float-variant pattern (ExtraFloatValue27/48/54/56), NOT the u32
single-dword pattern: the canon payload is an f32 field — the ctor stores it via
fldz/fstp (exe-verified), and ledger-S001 line 447's sibling setter for type 0x43
writes `extra->value = value` as a float through this very ctor. Spec:
- Struct: `pub struct ExtraFloatValue43 { pub value: f32 }` with the file's standard
  derives (Clone, Debug, Default, PartialEq) and `impl ExtraFloatValue43 { pub fn
  new(value: f32) -> Self }`; doc comment marking it per-type class for type byte 0x43.
- Enum arm `ExtraFloatValue43(ExtraFloatValue43)`; `type_id()` arm `=> 0x43`;
  `is_not_equal` arm `(a, b) => a != b` (the float-variant form, cf. ExtraFloatValue54
  :2286); `payload_float_at` arm at 0xC => `Some(v.value)` (GH projection; do NOT add
  a `payload_dword_at` arm — GH's standing decision for float kinds); typed getters
  `get_extra_float_value43` / `_mut` per the file's generated pattern.
- No other surface: no list wrapper, no save/load reconstruction arm is added by this
  re-home (those belong to their own rows).

## Constructors-to-add list (for the impl lane — complete, no design decisions left)

On `impl ExtraData`, beside the GBGC ctor block (int6 :2562–2726), keeping w27's
names/signatures verbatim (`BsExtraData` → `ExtraData`):
1. `new_for_type_67() -> Self` — §New variant, `new(0.0)`.
2. `new_for_type_46() -> Self` — ExtraPair2E::new(0, 0).
3. `new_for_type_14() -> Self` — ExtraIntValue0E::new(1).
4. `new_for_type_36(value: u16) -> Self` — ExtraCount::new(value as i16).
5. `new_for_type_37(value: f32) -> Self` — ExtraHealthPercentage::new(value). [byte-keyed]
6. `new_for_type_38(value: u8) -> Self` — ExtraByteValue26::new(value).
7. `new_for_type_39(value: f32) -> Self` — ExtraFloatValue27::new(value).
8. `new_for_type_40(value: f32) -> Self` — ExtraCharge::new(value).
9. `new_for_type_13(payload: u32) -> Self` — ExtraScript::new(payload, 0).
10. `new_for_type_48(value: f32) -> Self` — ExtraHealth::new(value). [byte-keyed]
11. `new_for_type_74(value: u8) -> Self` — ExtraByteValue4A::new(value).
12. `new_for_type_49(value: u8) -> Self` — ExtraByteValue31::new(value).
13. `new_package_start_location(cell: u32, world_space: u32, position: [f32; 3], angle: f32) -> Self` — select + ExtraPackageStartLocation::new(location, position, angle).
14. `new_package_entry_default() -> Self` — ExtraPackage::new(0, 0, -1, 0, false, false, false).
15. `new_package_entry(package: u32, first: u32, second: u32, flag_a: bool, flag_b: bool, flag_c: bool) -> Self` — ExtraPackage::new(package, 0, first as i32, second as i32, flag_a, flag_b, flag_c).
16. `new_for_type_47(payload: u32) -> Self` — ExtraIntValue2F::new(payload as i32, 1).
17. `new_for_type_30() -> Self` — ExtraDataValue1E::new(4).
18. `new_for_type_19() -> Self` — ExtraDataValue13::new([0.0, 0.0, f32::from_bits(0x3F78_51EC)]).
19. `new_for_type_72(value: f32) -> Self` — ExtraFloatValue48::new(value).
20. `new_for_type_78(value: u8) -> Self` — ExtraByteData::new(value).
21. `new_for_type_117() -> Self` — ExtraDataValue75::new(0).
22. `new_for_type_117_with_payload(payload: u32) -> Self` — ExtraDataValue75::new(payload as i32).
23. `new_for_type_136(source_payload: Option<u32>) -> Self` — ExtraDataValue88::new(source_payload.unwrap_or(0)). (Doc comment should state the binary stores 0 explicitly on a null source — RA-STRICT seam; do not copy w27's "store is not performed" wording.)
24. `new_for_type_84() -> Self` — ExtraFloatValue54::new(0.0).
25. `new_for_type_83() -> Self` — ExtraData::ExtraObject53(ExtraObject53).
26. `new_for_type_87() -> Self` — ExtraPair57::new(0, 0).
Plus the type-0x43 variant block (§New variant). Do NOT create `new_for_type_90`.
Do NOT modify any existing body, variant, or projection arm (the one additive
exception is the new variant's own `payload_float_at` arm).

## Test plan

New module `strict_ctor_rehome_tests` in int6's extra_data.rs (in-file child module,
GA/GBGC precedent; planting via public `add` where list behaviour is exercised).
Port w27 @ d4b9d74's 7 STRICT tests, adapted to typed construction/assertion paths:
1. `strict_float_arg_ctors_store_argument_bits` — types 37/39/40/48/72: construct with
   a distinctive f32 (incl. −0.0), assert the typed field's bits; assert via
   `payload_float_at(0xC)` where an arm exists (all five have arms) and typed field.
2. `strict_byte_arg_ctors_store_only_the_byte` — types 38/74/49/78 with 0xAB: typed
   field == 0xAB.
3. `strict_word_and_mixed_arg_ctors_route_arguments` — type 36 with 0xBEEF: typed
   `count as u16 == 0xBEEF` (and 0x8000 round-trip pins the u16→i16→u16 path);
   type 13 with 0xCAFEF00D: payload_dword_at(0xC)==Some, (0x10)==Some(0) (Script arm
   exists); type 47: value bits + flag == 1. (w27's type-90 half is DROPPED — the row
   is not claimed; see test 9.)
4. `strict_noarg_ctors_store_their_immediates` — types 67/46/14/30/19/117/84/83/87:
   type_id + every modelled field (46 via payload_dword_at 0xC/0x10; 14 via 0xC/0x10
   arms; 19 via typed position incl. third element bits == 0x3F7851EC; 30 typed data
   == 4; 67 payload_float_at(0xC) == Some(0.0); 117/84/83 typed field / type identity).
5. `strict_package_ctors_store_their_elements` — default: package_data 0, field_10
   −1, field_14 0, flags all false (payload_dword_at arms 0xC/0x10/0x14 exist);
   6-arg: two independent flag patterns as in w27 (0x00010001 / 0x00000100 byte
   positions via typed flags).
6. `strict_package_start_location_selects_and_stores` — both select branches, all
   three position elements, angle by bits (typed fields).
7. `strict_value_or_zero_ctors_follow_their_source` — type 117-with-payload (typed
   value) and type 136 Some/None.
New pins the re-home itself needs:
8. `new_variant_type_43_round_trips_through_list` — construct → add → get_by_type(0x43)
   present with value 0.0 → remove_by_type → absent + flag cleared.
9. `nav_mesh_portal_ctor_row_is_not_claimed` — the ctor tables in tests 3/4 contain
   no type 90 (structural, mirroring GBGC's `teleport_ctor_row_is_not_claimed`), and
   `ExtraData::ExtraNavMeshPortal(ExtraNavMeshPortal::new(0)).payload_dword_at(0x10)
   == None` documents the missing slot.
10. `constructed_entries_are_found_by_lookup` — all 26: add the constructed entry,
    `get_by_type` returns it with the ctor's payload (types 13/14 are prepend-set —
    exercises canon insertion order on ctor-built entries).
Expected totals: scoped run = baseline at 23d1ba9 (impl lane records it before
editing) + 10 new tests, 0 failed.

### Fresh RA scope (required before flips re-point)
Re-derive the 27 rows' store lists from the exe (RA-STRICT's table is the expected
values, not inherited proof); element-audit: the 26 constructions against each
variant's +0xC… fields (mandatory: the two byte-keyed name traps 37/48; ExtraIntValue0E::new's
structural field_10=0 for line 689; the type-25 serialized_len aux argument; the
type-24 select against int6's own set_package_start_location); the new 0x43 variant's
type byte and float arm; the A* no-reader re-confirmation for types 117/84/83 (no
projection arm and no typed-field reader of the unmodelled slots); and the type-90
exclusion (canon +0x10 word store vs ExtraNavMeshPortal's single field).

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 26 rows listed in S2-REHOME-STRICT-ANALYSIS-STATUS.md (ledger-S001 lines 231,
684, 689, 700, 703, 706, 708, 710, 712, 714, 720, 724, 726, 729, 730, 733, 743, 752,
775, 777, 794, 795, 797, 814, 815, 818) now stand on commit <REHOME-STRICT commit>
(branch <impl branch>, based on int6 23d1ba9abe8be21a817aeba10851441fa323796c), with
evidence chain S2-REHOME-STRICT-ANALYSIS-STATUS.md + <impl status> + <RA status>
(independent re-audit) + <CK status> + <batch status> (PC snapshot build/test PASS),
superseding commit d4b9d74bc7a62b799da742ecbf34515bf8fdfc62 on port/s2-w27 as the
evidence basis for those 26 rows. Ledger-S001 line 248 (0x00409e60, type 90
ExtraNavMeshPortal ctor) is NOT re-pointed — its flip remains on the w27 basis
(d4b9d74), argument-slot exclusion, RA-justified in this analysis. No ledger edits
were made by the analysis lane."

## Seams
- **S1 Presence width 18 vs 21 (latent debt, carried).** Widest type in slice: 136
  (flag byte 17 — the LAST byte int6 stores). Ctor rows touch flags only through a
  later `add`, whose <0x12 guard matches canon. NON-BLOCKING.
- **S2 Variant-name ≠ canon-kind-name for types 37 and 48 (GH S3 class).** Canon:
  37 = ExtraHealth, 48 = ExtraScale. int6: 0x25 → ExtraHealthPercentage, 0x30 →
  ExtraHealth. All observables (type byte, f32 payload at +0xC, ::new(f32)) identical;
  only identifiers differ. Impl lane must NOT rename; ctors and test tables key on
  TYPE BYTE. The trap is symmetric: arming `new_for_type_37` with ExtraHealth (the
  0x30 variant) would be wrong. NON-BLOCKING; RA re-verifies by byte.
- **S3 Zero stores into unmodelled slots (lines 794/795, 814, 815).** GBGC S4 class:
  canon stores constant 0 (dword/byte/float-zero) at offsets int6's variant does not
  model (117: +0x10/+0x14; 84: +0xC/+0x10; 83: all payload offsets, unit variant).
  Within int6's closed surface no path reads those slots for these types (census: no
  payload_dword_at / payload_float_at arm for 0x75/0x54/0x53; typed getters return the
  entry itself). The constructed entry's type identity and every modelled field are
  exact. Line 815 is NOT the G-D type-83 exclusion: that row lends a &mut u32 (needs
  storage); this row only stores zeros (needs none). RA re-confirms the no-reader
  claim. NON-BLOCKING for these 4 rows.
- **S4 Type-25 serialized_len auxiliary (lines 729/730).** `package_data_serialized_len`
  is int6's own save-size auxiliary (GA ExtraPackage pattern), not a canon entry
  field; canon's ctors store only +0xC/+0x10/+0x14 and the flag bytes. Passing 0
  matches int6's own reconstruction (:5402). NON-BLOCKING.
- **S5 Partial-width stores modelled as full values (lines 689, 700, 733).** Canon
  byte/word stores leave upper bytes unwritten; the port materialises the full field
  (value=1, count via u16→i16 with zero-extending projection :5670, flag=1). The
  extra_data.rs file-level convention, already RA-passed for this slice on w27 and
  for the same fields in earlier slices. NON-BLOCKING.
- **S6 Type-136 comment accuracy (carried from RA-STRICT).** w27's doc says the store
  "is not performed" on a null source; the binary stores 0 explicitly. Modelled value
  identical. The impl lane writes the accurate comment (constructor spec item 23).
  NON-BLOCKING.

## Questions needing coordinator adjudication
- **Q-A (type 90, line 248 — the STAY-W27 row).** This analysis dispositions it STAY
  per the standing precedents (an argument-carrying store with no slot; field
  addition = model change, G-D line 405). If the coordinator instead wants type 90
  re-homed, that requires a separate model-extension decision: add `count: u16` to
  ExtraNavMeshPortal and audit everything the field touches (is_not_equal arm :2290,
  the save/load single-dword reconstructions at :5623/:6047, save-size rows). That is
  NOT part of this re-home's impl plan and no constructor for type 90 should be
  created under this analysis.
- **Q-B (type 67 variant naming).** Spec'd as `ExtraFloatValue43` (float-variant
  pattern + payload_float_at arm) rather than the GBGC u32 pattern
  `ExtraDataValue43`, because the canon payload is an f32 field (fldz/fstp ctor;
  float setter family in ledger line 447). The stored bits for THIS row are 0 under
  either choice; the float form keeps the type's float family coherent for its other
  rows. Coordinator confirms the naming choice before the impl lane starts (it is
  the only non-mechanical decision in the plan).

## Implementation plan (for the impl lane — no further design decisions needed, modulo Q-B)
Base: int6 @ 23d1ba9abe8be21a817aeba10851441fa323796c. New worktree as a LOCAL clone
of A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN
(coordinator assigns), git identity set immediately. ONE file changes:
crates/fo3_gamebryo_core/src/extra_data.rs.
1. Add the type-0x43 variant block per §New variant.
2. Add the 26 constructors per §Constructors-to-add. Do NOT create new_for_type_90.
   Do NOT modify any existing body.
3. Add the `strict_ctor_rehome_tests` module with the 10 tests above.
4. Scoped PC build/test only: `cargo test -p fo3_gamebryo_core extra_data` (private
   CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless). Record baseline at 23d1ba9
   first; final = baseline + 10, 0 failed.
5. Local commit only, no push, no ledger edits. Then: fresh RA (scope above) → CK →
   batch lane re-points per the statement above (26 rows; line 248 stays on d4b9d74).

## Progress
- [x] Early status written; scratch dir created.
- [x] Source records read (STRICT impl + RA; GA/GBGC/GDE-GFG/GH analyses).
- [x] int6 + w27 code fetched; blob SHA-1 identity proven for both files.
- [x] Census: variants/type_id/::new/projections for all 25 distinct types (24 present, 0x43 absent).
- [x] Exe spot-verification of the 4 load-bearing bodies (90/84/67/117) — all match RA.
- [x] Per-row table complete (27/27: 26 RE-HOME — 21 A, 4 A*, 1 B — 1 STAY-W27).
- [x] Constructors-to-add list (26) + new-variant spec + test plan (10) + re-point statement + seams (6) + adjudication questions (2).
