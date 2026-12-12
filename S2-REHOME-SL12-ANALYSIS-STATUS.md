# S2-REHOME-SL12-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-SL12-ANALYSIS (READ-ONLY analysis, VM-side; no code changes, no ledger edits, no flips, no builds)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl12-analysis/

## VERDICT: RE-HOME 39 of 46 rows; 7 STAY-W27
- SL-1: 20/24 re-home. STAY: lines 366, 368, 369 (type 25 flag bytes — int6 stores them as `bool`, canon stores/returns raw bytes) and line 502 (type 117 dword at +0x10 — no storage on int6's single-field variant).
- SL-2: 19/22 re-home. STAY: line 367 (type 25 flag byte setter — same bool cause), line 577 (type 123 replace-pointer — RoomData pointer inlined, the GA-579 class), line 495 (type 95 get-or-create — unit variant cannot carry the ctor's defined −1 payload stores, the G-D-405 class).
- One conditional: line 503 (type 117 @+0xC) re-homes on a new projection arm whose offset identity (ExtraDataValue75.value ≡ the +0xC dword) is a MANDATORY fresh-RA pin; if the pin fails, lines 502/503 swap dispositions (see Q-ADJ-2).
- New variants required (3): types 0x3A, 0x43, 0x7E — all via the REHOME-GA/GBGC single-dword pattern.
- New seams required (5): `payload_byte_at`, `set_payload_byte_at`, `payload_dword_ref` (the shared-ref projection the brief asked about — int6 does NOT have one), `set_payload_float_at`, plus private helpers `float_field_or`, `byte_field_or`, `field_or_minus_one`, `byte_bit_or_zero`, `remove_by_type_if_present`, `set_or_create_byte`, `set_or_create_dword`, `set_or_create_float_with_zero_remove`, `replace_pointer`, `get_or_create` — all composed from existing int6 primitives. New projection arms on existing variants: `payload_dword_at` ×3, `payload_float_at` ×3, `set_payload_dword_at` ×4, `payload_byte_at` ×4, `set_payload_byte_at` ×4, `payload_dword_ref` ×2, `set_payload_float_at` ×2.
- No existing int6 body is modified. int6's `add` absorbs w27's head/tail link-position parameter entirely (canon dispatch is inside `add`: head set {0x0C,0x0D,0x0E,0x15,0x2B}).

## Sources read (exact) + identity proofs
Records: S2-REHOME-GA-ANALYSIS-STATUS.md; S2-REHOME-GBGC-ANALYSIS-STATUS.md; S2-REHOME-GDE-GFG-ANALYSIS-STATUS.md; S2-REHOME-GH-ANALYSIS-STATUS.md (method + standing seam rulings); S2-GEN-S001-SL1-STATUS.md (@ f2f96d5, 24/24 impl); S2-RA-GEN-S001-SL1-STATUS.md (24/24 PASS, all elements re-derived from the exe, pointee 0x00db38b8 = −1.0f read from exe data); S2-GEN-S001-SL2-STATUS.md (@ 911ef31, 22/22 impl); S2-RA-GEN-S001-SL2-STATUS.md (22/22 PASS, add dispatch decoded from raw tables, R51 x87 parity proof, three disclosed items judged non-blocking); ledger-S001.tsv lines 502/503 traces read directly.
Code (identity proven by git blob SHA-1, recomputed locally over LF-normalised bytes and cross-checked on PC):
- int6 extra_data.rs @ 23d1ba9abe8be21a817aeba10851441fa323796c (== int6 HEAD at fetch time) — blob 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 (PC `git rev-parse 23d1ba9:...extra_data.rs` returned exactly this). Local copy: scratch/int6-23d1ba9-extra_data.rs (6,754 lines, 0 CRLF). File carries 56 tests in 4 re-home test modules (ga_accessor / gb_gc / gd_ge_gf_gg / gh).
- w27 extra_data.rs @ 911ef31 — blob e6e6b5b41af7f99a963e92830c0731b1234b7f1b (== RA-SL2-proven blob). Local copy: scratch/w27-911ef31-extra_data.rs (4,229 lines). Also `git rev-parse f2f96d5:...` = d6bbdb643a962d947de132fdd9670a9f2b942571 == RA-SL1-proven blob.
Censuses computed programmatically over the int6 file (scratch/census.py): 119 type_id arms / 119 distinct types; `payload_dword_at`, `payload_float_at`, `payload_dword_mut`, `set_payload_dword_at` arms enumerated arm by arm; `new_for_type_<T>` present for exactly 41 types (the GBGC set — none of the SL-2 ctor types 13/14/38/63/78/92/93/95/139 is among them, so SL-2 constructions delegate to the variant structs' own `::new`, per the GDE-GFG type-55 inline precedent, except where §Seams says otherwise).

### The int6 primitives this re-home stands on (all re-read in the audited file @ 23d1ba9)
- `get_by_type` / `has_type` — GA-proven 0x40a4c0 contract (gate 1 + presence gate, dead cache, first-match in Vec order ≡ chain order under `add`).
- `get_by_type_mut` (:276) — GDE-GFG-audited mutable form of the same contract.
- `add` — RA-GA/RA-GBGC-proven whole 0x40a320: prepend {0x0C,0x0D,0x0E,0x15,0x2B}, else push; presence set under the <0x12 guard. **This is what dissolves w27's `at_head` parameters**: SL-2's head cases are type 13 (R46) and type 14 (R17), both in the prepend set, so int6 `add` reproduces their link position with no flag.
- `remove_by_type` — GBGC-proven 0x40a3f0 (ungated scan, unconditional post-removal bit clear).
- `remove_found_entry` (private, GDE-GFG G-G seam) — verified in the file: gated `get_by_type` → first-match `position()` → `drop(remove_entry(pos))`; RA-GFG-proven 0x40ecb0 composition. This is R2's remove element.
- `field_dword_or_zero` — GA helper, present in identical form; the R20 vehicle.
- `payload_dword_at` (:2074), `payload_float_at` (:2173, GH seam — 7 arms, all at 0xC), `payload_dword_mut` (:2194, 6 arms), `set_payload_dword_at` (:2212, 10 arms at 0xC, returns bool).
- `SHARED_FLOAT_DEFAULT: f32 = -1.0` — ALREADY EXISTS at file scope (:20), documented for type bytes 0x25/0x54/0x56, exe-resolved. The R6 shared-pointee default is therefore already on int6 with the RA-SL1-proven value; the re-home reuses the constant verbatim.
- Presence width 18 vs 21: latent debt only for future save/load rows (REHOME-GA Q4). Widest types in this batch: 139 (flag byte 17 — the last byte int6 stores), 126 (byte 15), 123 (byte 15). No row reaches byte 18+. NON-BLOCKING (seam S6).

---

## Q1 — SL-1 (24 getter rows)

Common shape (RA-SL1-proven on all 24): `push <type>; call 0x40a4c0` + group tail. The lookup half is int6's `get_by_type` verbatim. What differs per group is the projection + absent default; the defaults are CALL-SITE ARGUMENTS to shared helpers, exactly as on w27 — a wrong-kind default is a trace difference, so the three float default kinds (−1.0 shared pointee / 1.0 fld1 / 0.0 fldz) stay distinct arguments of one helper, never three helpers and never a merged constant.

### New SL-1 seams (precise specs in §Seams)
- `float_field_or(type, offset, default)` over `get_by_type` + `payload_float_at` — needs 3 new `payload_float_at` arms (types 86, 84, 67).
- `payload_byte_at(offset)` on `ExtraData` (NEW — int6 has no byte projection) + `byte_field_or(type, offset, default)` — 4 arms.
- `field_or_minus_one(type, offset)` over `payload_dword_at` (`as i32`, absent → −1) — 1 new arm (type 47).
- R20 reuses the EXISTING `field_dword_or_zero` — 1 new arm (type 57); type 117 splits (below).
- `payload_dword_ref(offset)` on `ExtraData` (NEW shared-ref projection — see Q3) + `field_ref_shared_or_none` — R44.
- `byte_bit_or_zero(type, offset, shift)` over `payload_byte_at` — R49.

### SL-1 per-row table (24)
Class: A = wrapper on existing projection arm; B = wrapper + new arm on existing variant; C = new variant first; X = STAY-W27.
| line | VA | type | read | default | class | int6 basis |
|---|---|---|---|---|---|---|
| 287 | 0x0040ac20 | 37 (0x25) | f32 @+0xC | shared −1.0 | A | ExtraHealthPercentage { health: f32 } — `payload_float_at` arm EXISTS (GH); default = existing `SHARED_FLOAT_DEFAULT` |
| 292 | 0x0040aca0 | 40 (0x28) | f32 @+0xC | shared −1.0 | A | ExtraCharge { charge: f32 } — float arm EXISTS |
| 348 | 0x0040bb50 | 86 (0x56) | f32 @+0xC | shared −1.0 | B | ExtraFloatValue56 { value: f32 } — NEW float arm @0xC → `v.value` |
| 412 | 0x0040cc20 | 84 (0x54) | f32 @+0x14 | shared −1.0 | B | ExtraFloatValue54 { value: f32 } — NEW float arm @**0x14** → `v.value`. The variant's doc ("getter falls back to the shared canon global float") is this very row's trace, so `value` is the +0x14 field by construction provenance; RA pin S5 mandatory |
| 296 | 0x0040ad20 | 48 (0x30) | f32 @+0xC | 1.0 (fld1) | A | ExtraHealth { health: f32 } — float arm EXISTS. NAME TRAP (GH S3): type 48's variant is named `ExtraHealth`; key by type byte |
| 347 | 0x0040bb30 | 122 (0x7A) | f32 @+0xC | 1.0 (fld1) | A | ExtraHealthPerc { health_perc: f32 } — float arm EXISTS |
| 446 | 0x0040d5b0 | 67 (0x43) | f32 @+0xC | 0.0 (fldz) | C | NO int6 variant → NEW ExtraDataValue43 { value: u32 } + float arm @0xC → `f32::from_bits(v.value)` |
| 459 | 0x0040dc00 | 92 (0x5C) | f32 @+0xC | 0.0 (fldz) | A | ExtraRadius { radius: f32 } — float arm EXISTS |
| 461 | 0x0040dca0 | 93 (0x5D) | f32 @+0xC | 0.0 (fldz) | A | ExtraRadiation { radiation: f32 } — float arm EXISTS |
| 288 | 0x0040ac40 | 38 (0x26) | u8 @+0xC | 0 | B | ExtraByteValue26 { value: u8 } — NEW `payload_byte_at` arm @0xC → `v.value` |
| 366 | 0x0040be30 | 25 (0x19) | u8 @+0x18 | 0 | **X** | ExtraPackage.flag_18 is `bool` — see §STAY-1 |
| 368 | 0x0040be70 | 25 (0x19) | u8 @+0x19 | 0 | **X** | ExtraPackage.flag_19 is `bool` — §STAY-1 |
| 369 | 0x0040be90 | 25 (0x19) | u8 @+0x1A | 0 | **X** | ExtraPackage.flag_1a is `bool` — §STAY-1 |
| 286 | 0x0040ac00 | 35 (0x23) | i32 @+0xC | −1 | A | ExtraIntValue23 { value: i32 } — `payload_dword_at` arm EXISTS (GH) |
| 378 | 0x0040c2a0 | 47 (0x2F) | i32 @+0xC | −1 | B | ExtraIntValue2F { value: i32, flag: u8 } — NEW dword arm @0xC → `v.value as u32` |
| 391 | 0x0040c5d0 | 57 (0x39) | u32 @+0xC | 0 | B | ExtraMultiBoundData { data: u32 } — NEW dword arm @0xC → `v.data` (GBGC test 10 pattern-matched this field precisely because no arm existed; the arm supersedes that workaround for THIS row only — do not touch the GBGC test). Name seam GBGC-S3 applies (0x39 struct name ≠ RTTI name) — key by type byte |
| 502 | 0x0040e6b0 | 117 (0x75) | u32 @+0x10 | 0 | **X** | ExtraDataValue75 { value: i32 } stores ONE dword; no +0x10 storage exists — §STAY-2 |
| 503 | 0x0040e6d0 | 117 (0x75) | u32 @+0xC | 0 | B* | ExtraDataValue75 — NEW dword arm @0xC → `v.value as u32`, CONDITIONAL on RA pin S5 (value ≡ +0xC dword). *If the pin shows value ≡ +0x10 instead, this row and line 502 swap dispositions* |
| 306 | 0x0040af10 | 49 (0x31) | u8 @+0xC | 0xFF | B | ExtraByteValue31 { value: u8 } — NEW byte arm @0xC → `v.value`; wrapper `byte_or_full_*` (default kind visible per row, as on w27) |
| 354 | 0x0040bc20 | 80 (0x50) | u8 @+0xD | 0xFF | B | ExtraDataValue50 { field_0d: u8 } — NEW byte arm @**0xD** → `v.field_0d` (the field is named for this offset; the struct's own doc is this row's trace: "getter reads the byte at +0x0D and defaults to 0xFF") |
| 307 | 0x0040af30 | 24 (0x18) | payload addr @+0xC | null | B | ExtraPackageStartLocation { location: FormRef, … } — NEW `payload_dword_ref` arm @0xC → `&v.location` (Q3) |
| 506 | 0x0040e710 | 126 (0x7E) | payload addr @+0xC | null | C | NO int6 variant → NEW ExtraDataValue7E { value: u32 } + ref arm @0xC → `&v.value` |
| 387 | 0x0040c550 | 55 (0x37) | bit 1 of u8 @+0x10 | 0 | B | ExtraEnableParentRef { reference: FormRef, flags: u8 } — NEW byte arm @0x10 → `v.flags` (struct doc: "a flags byte at +0x10"); wrapper `flag_bit_1_for_type_55` = (byte >> 1) & 1 |
| 388 | 0x0040c570 | 55 (0x37) | bit 2 of u8 @+0x10 | 0 | B | same arm; `flag_bit_2_for_type_55` = (byte >> 2) & 1 |

### Q3 (brief's R44 question) — the shared-ref projection
int6 has NO shared-ref payload projection: `payload_dword_at` returns `u32` by value, `payload_dword_mut` (GDE-GFG) lends `&mut u32`. Canon R44 returns the payload ADDRESS from a non-mut (`&self`-equivalent) body — RA-SL1: "binary never writes through it, so the shared form is the correct trace". A new seam is required:
```rust
pub fn payload_dword_ref(&self, byte_offset: usize) -> Option<&u32>
```
Arms at 0xC ONLY, for exactly the two R44 variants (ExtraPackageStartLocation → `&v.location`; new ExtraDataValue7E → `&v.value`); every other variant → None (in particular NOT the four pointer-inlined variants — extend GA's exclusion pin test to this projection). List helper + wrappers keep w27's names:
`field_ref_shared_or_none(&self, type, offset) -> Option<&u32> { self.get_by_type(type).and_then(|e| e.payload_dword_ref(offset)) }`, `field_ref_shared_for_type_24_at_dword_0` / `field_ref_shared_for_type_126_at_dword_0`. Trace: present → reference to the entry's +0xC dword (≡ canon `entry+0xC`); absent → None (≡ canon null return, eax unchanged = 0). The &mut form (`field_ref_or_none`, G-D) is a DIFFERENT canon body family and is not a substitute.

### R49 bit extraction
Composes entirely from the new byte projection: `byte_bit_or_zero(type, offset, shift) = get_by_type → payload_byte_at(offset) → (b >> shift) & 1`, absent → 0. RA-SL1 proved the binary computation is `shr al,n; and al,1` — identical, high bits discarded the same way. No bit-specific seam on `ExtraData` is needed; the only new storage-facing element is the ExtraEnableParentRef @0x10 byte arm (its `flags` field is a genuine u8, unlike type 25's bools — no width loss).

---

## Q2 — SL-2 (22 setter / set-or-create rows)

Common elements (RA-SL2-proven): lookup 0x40a4c0; remove-by-type 0x40a3f0; entry-remove 0x40ecb0; add 0x40a320 with head set {12,13,14,21,43} decoded from the raw dispatch tables. On int6 every callee already exists and is re-home-proven (GBGC / GDE-GFG). w27's `add_entry`/`add_entry_at_tail` + `at_head` parameters have NO int6 counterpart because int6's `add` IS the whole canon body — every SL-2 create goes through `add`, and the two head cases (types 13, 14) take the prepend branch automatically. This is a strict improvement over w27, same as GA/GBGC found for insertion order.

### SL-2 per-row table (22)
Class: A = wrapper/helper on existing primitives (+ arm where noted); B = new variant first; X = STAY-W27.
| line | VA | grp | type | trace (canon) | class | int6 basis |
|---|---|---|---|---|---|---|
| 318 | 0x0040b510 | R18 | 13 | present → dword store @+0x10 | A | `set_field_dword(13, 0x10, v)` = get_by_type_mut + NEW `set_payload_dword_at` arm ExtraScript @0x10 → `v.script_data = value` (read arm exists) |
| 361 | 0x0040bd90 | R18 | 25 | present → dword store @+0x14 | A | NEW set arm ExtraPackage @0x14 → `v.field_14 = value as i32` (read arm exists: 0x14 → field_14, GA-audited) |
| 362 | 0x0040bdb0 | R18 | 25 | present → dword store @+0x10 | A | NEW set arm ExtraPackage @0x10 → `v.field_10 = value as i32` (read arm exists, GA-audited) |
| 367 | 0x0040be50 | R19 | 25 | present → byte store @+0x18 | **X** | ExtraPackage.flag_18 is `bool` — §STAY-1 |
| 377 | 0x0040c280 | R19 | 47 | present → byte store @+0x10 | A | `set_field_byte(47, 0x10, v)` = get_by_type_mut + NEW `set_payload_byte_at` arm ExtraIntValue2F @0x10 → `v.flag = value` (the field IS the +0x10 byte) |
| 389 | 0x0040c590 | R19 | 55 | present → byte store @+0x10 | A | NEW byte-set arm ExtraEnableParentRef @0x10 → `v.flags = value` |
| 394 | 0x0040c6d0 | R50 | 58 | gated lookup → 0x40a3f0 | B | NO int6 variant → NEW ExtraDataValue3A { value: u32 }; helper `remove_by_type_if_present` (below) |
| 466 | 0x0040dd90 | R50 | 29 | gated lookup → 0x40a3f0 | A | ExtraFollower ✓ exists; same helper. Wrapper name (w27): `remove_entry_by_type_if_present_for_type_29` / `_58` |
| 313 | 0x0040b200 | R45 | 38 | present → byte @+0xC; absent → ctor 41d410(byte) + add(tail) | A | `set_or_create_byte(38, v, construct)`: NEW byte-set arm ExtraByteValue26 @0xC → `v.value`; construct = `ExtraData::ExtraByteValue26(ExtraByteValue26::new(v))`; add → push (38 ∉ head set) ✓ |
| 436 | 0x0040d220 | R45 | 78 | present → byte @+0xC; absent → ctor 41e400(byte) + add(tail) | A | NEW byte-set arm ExtraByteData @0xC → `v.value`; construct = ExtraByteData::new(v); add → push ✓ |
| 315 | 0x0040b3d0 | R46 | 63 | present → dword @+0xC; absent → ctor 41df60(dword) + add(tail). **Value 0 does NOT remove** (≠ G-E family) | A | `set_or_create_dword(63, v, construct)`: NEW set arm ExtraPoison @0xC → `v.poison = value`; construct = ExtraPoison::new(v) (ctor stores the arg at +0xC, RA-SL2-verified); add → push ✓ |
| 317 | 0x0040b480 | R46 | 13 | present → dword @+0xC; absent → ctor 41d580 [arg, 0] + add(**head**) | A | NEW set arm ExtraScript @0xC → `v.script = value`; construct = ExtraScript::new(v, 0) (the ctor's two stores exactly); add → insert(0) automatically (13 ∈ prepend set) ✓ |
| 458 | 0x0040db80 | R51 | 92 | value==0.0 → remove (value tested FIRST, ungated); present → float @+0xC; absent → inline create + add(tail) | A | `set_or_create_float_with_zero_remove(92, v)`: `v == 0.0` → `remove_by_type(92)`; else get_by_type_mut + NEW `set_payload_float_at` arm ExtraRadius @0xC; else add(ExtraRadius::new(v)). Wrappers keep w27 names `set_or_remove_float_for_type_92/93`. Do NOT delegate to int6's pre-existing `set_radius`/`set_radiation` (W2-line surface standing on its own evidence; the re-home keeps its own wrappers, the GH non-delegation precedent) and do NOT modify those bodies |
| 460 | 0x0040dc20 | R51 | 93 | identical | A | same helper; NEW float-set arm ExtraRadiation @0xC; construct ExtraRadiation::new(v) |
| 573 | 0x00411ca0 | R2 | 111 | lookup → entry-remove → arg==0 done / create(payload=arg) + add(tail) | A | `replace_pointer(111, v, construct)`: existing `remove_found_entry(111)` (its internal gate ≡ canon's lookup-then-remove; RA-SL2 judged the identical w27 composition a match); construct = ExtraPatrolRefData::new(v) (+0xC field `data`; read arm exists) |
| 574 | 0x00411d10 | R2 | 118 | same | A | construct = ExtraDataValue76::new(v) (field `value`); no read arm exists — none needed (tests pattern-match; do NOT add arms no row needs, GBGC precedent) |
| 576 | 0x00411e00 | R2 | 119 | same | A | construct = ExtraPortalRefData::new(v) (field `portal_ref`; read arm exists) |
| 577 | 0x00411e70 | R2 | 123 | same | **X** | ExtraRoomData { data: RoomData } inlines the pointed-to object; the created entry's +0xC dword (= the arg, a RoomData*) has no slot — §STAY-3 |
| 586 | 0x004121e0 | R2 | 114 | same | A | construct = ExtraDataValue72::new(v) (field `data`); no read arm — pattern-match in tests |
| 310 | 0x0040b050 | R17 | 14 | present → return it; absent → ctor 41d030 + add(**head**) + return new | A | `get_or_create(14, construct)` → `Option<&mut ExtraData>` (mirrors w27's return shape): construct = `ExtraData::ExtraIntValue0E(ExtraIntValue0E::new(1))` — ::new(1) yields { value: 1, field_10: 0 } = the ctor's stores (byte 1 @+0xC with undefined upper bytes modelled 0, RA-SL2; zero dword @+0x10); add → insert(0) automatically (14 ∈ prepend set) ✓. No `new_for_type_14` exists on int6 and none is created — inline construction per the GDE-GFG type-55 precedent |
| 495 | 0x0040e500 | R17 | 95 | present → return it; absent → ctor 421810 + add(tail) + return new | **X** | ExtraObject5F is a UNIT struct; the ctor's defined payload stores (−1 @+0x10, −1 @+0x18, …) have no storage — §STAY-4 |
| 509 | 0x0040e760 | R17 | 139 | present → return it; absent → ctor 41fc20 + add(tail) + return new | A* | ExtraObject8B (unit) — RE-HOME with caveat S4: every defined ctor store is 0 in the defined initial state (RA-SL2 item 2: the copied global triple at 0x108ec68–0x108ec74 is zero-filled BSS per the section table; the remaining stores are literal 0), so the unit variant's created entry reads 0 through every int6 projection, exactly as canon's created entry does in that state. *RA must re-confirm: (i) no int6 path reads a 0x8B payload dword as nonzero, (ii) the zero-fill proof. If either fails, this row drops to STAY |

### R50 composition (brief item) — gated remove
Canon: wrapper gates on the flag-gated lookup FIRST; only on found does it call the ungated remove-by-type 0x40a3f0. int6's `remove_by_type` alone is the WRONG vehicle (it clears the flag even when absent / flag-gated-hidden — that is 0x40a3f0's own contract, not the wrapper's). New private helper, composed, no primitive modified:
```rust
fn remove_by_type_if_present(&mut self, data_type: u8) {
    if self.get_by_type(data_type).is_some() {
        self.remove_by_type(data_type);
    }
}
```
Element check: absent ⇒ nothing (flag untouched, hidden entry survives) ✓; found ⇒ remove_by_type's proven 0x40a3f0 trace (first match unlinked+dropped, bit cleared after) ✓. This is NOT the G-G `remove_found_entry` (that one calls 0x40ecb0 — found-path-only clear with the type read from the entry; R50's callee is 0x40a3f0 reached through the gate — different canon body, different helper; do not merge them).

### R51 composition (brief item) — value-tested-first + ungated remove
RA-SL2's x87 parity proof: the zero test runs BEFORE any lookup; remove is taken exactly when `value == 0.0` (incl. −0.0; NaN takes the store/create path). The helper preserves that order literally:
```rust
fn set_or_create_float_with_zero_remove(&mut self, data_type: u8, value: f32, construct: fn(f32) -> ExtraData) {
    if value == 0.0 { self.remove_by_type(data_type); return; }
    if let Some(entry) = self.get_by_type_mut(data_type) {
        entry.set_payload_float_at(0xC, value); return;
    }
    self.add(construct(value));
}
```
The zero path calls `remove_by_type` UNGATED (no preceding lookup — canon calls 0x40a3f0 directly; its unconditional bit clear is part of the trace). Rust `value == 0.0` ≡ the fnstsw/parity computation (RA-SL2 proof). The create path is canon's inline stores (type byte, next=0, float @+0xC) ≡ variant construction + `add` (92/93 ∉ head set → tail ✓).

### R2 composition (brief item) — replace-pointer is entry-replacement, not a payload store
Canon order is load-bearing: (1) lookup; (2) if present, ENTRY-remove 0x40ecb0 (the old entry is destroyed and unlinked — not overwritten in place); (3) arg==0 test AFTER the remove; (4) create a NEW entry with payload dword = arg; (5) add (tail for all five types). On int6:
```rust
fn replace_pointer(&mut self, data_type: u8, value: u32, construct: fn(u32) -> ExtraData) {
    self.remove_found_entry(data_type);
    if value == 0 { return; }
    self.add(construct(value));
}
```
`remove_found_entry` already contains the lookup gate (canon's step 1–2: absent ⇒ no-op, flag untouched; found ⇒ first match removed, bit cleared from the entry's own type). A payload-store vehicle (get_by_type_mut + set_payload_dword_at) would be WRONG here: it would keep the old entry's remaining payload and identity, skip the destroy, and mishandle the arg==0 case. For types 111/114/118/119 the created entry is a single-dword variant whose `::new(arg)` stores exactly the arg at +0xC — construction matches the canon inline stores store-for-store. Type 123 fails at exactly this step (§STAY-3).

### R17 composition (brief item) — get-or-create
```rust
fn get_or_create(&mut self, data_type: u8, construct: fn() -> ExtraData) -> Option<&mut ExtraData> {
    if self.get_by_type(data_type).is_none() {
        self.add(construct());
    }
    self.get_by_type_mut(data_type)
}
```
Lookup (gated) → ctor + `add` (link position from the type's head-set membership — 14 head, 139 tail; no at_head parameter) → mutable lookup returns the SAME first match the gate found (duplicates: canon returns the lookup's first match; the composition returns the first match both ways ✓).

---

## STAY-W27 rows — concrete reasons (7)

- **§STAY-1 — type 25 flag bytes: lines 366, 368, 369 (R7 getters) + line 367 (R19 setter).** Canon stores a raw BYTE at +0x18/+0x19/+0x1A (ctor: 0; R19 setter: the caller's low byte, any value 0–255) and the R7 getters return that byte verbatim (`mov al, byte [eax+disp]`, RA-SL1). int6's ExtraPackage models the three bytes as `flag_18: bool, flag_19: bool, flag_1a: bool`. A bool round-trip (`store: v != 0`, `read: flag as u8`) is observably wrong for any stored byte ≥ 2, which the canon setter can store and the canon getter can return. This is the G-D vehicle-exclusion class (the trace element has no counterpart of the right width in int6's representation), NOT the GBGC-S4 class (there the unmodelled store was the constant 0). Do NOT add `payload_byte_at`/`set_payload_byte_at` arms for ExtraPackage in this batch — an arm would silently narrow the trace. Unblock path (coordinator decision, Q-ADJ-1): change the three fields bool → u8, which touches ExtraPackage's ctor `::new` signature, its `is_not_equal` arm and every construction site — a model change to a variant standing behind flipped GA rows 363/364/365, outside a re-home's additive-only mandate.
- **§STAY-2 — type 117 dword @+0x10: line 502.** Canon type 117's payload carries (at least) two readable dwords: +0xC (line 503) and +0x10 (line 502), both RA-SL1-disassembled. int6's ExtraDataValue75 { value: i32 } stores exactly one. The +0x10 dword has no storage; returning the projection default 0 for a present entry would be observably wrong. Unblock: add a second field to ExtraDataValue75 (model change; Q-ADJ-2). Line 503 re-homes on the single stored dword, conditional on the S5 pin.
- **§STAY-3 — type 123 replace-pointer: line 577.** Identical cause to the standing GA exclusion of line 579 (same type, same slot): canon's created entry holds the argument — a RoomData* — as the dword at +0xC; int6's ExtraRoomData { data: RoomData } inlines the pointed-to object and has no dword slot for the pointer itself. The other four R2 types re-home because their variants ARE single-dword structs whose field is the +0xC dword. No `replace_pointer_for_type_123` wrapper is created; the row stays on w27 basis 911ef31.
- **§STAY-4 — type 95 get-or-create: line 495.** Canon ctor 421810 (alloc 0x30) makes DEFINED payload stores: 0 @+0xC, **−1 @+0x10**, 0 @+0x14, **−1 @+0x18**, byte 0 @+0x1C, (vtable @+0x20 — substrate, RA-SL2 item 1, not a payload value), 0 @+0x24/+0x28/+0x2C (all re-derived by RA-SL2). int6's ExtraObject5F is a unit struct — the −1 stores (defined constants in every execution, unlike line 509's zero-valued globals) have nowhere to land, so a created entry's state observably differs from canon's. The G-D line-405 (ExtraObject53 unit) precedent: excluded, because adding storage changes the variant's is_not_equal (currently constant false) and construction surfaces, unaudited for this type. Unblock: give ExtraObject5F payload storage (model change; Q-ADJ-3). The row stays on w27 basis 911ef31, whose new_for_type_95 models the payload dwords.

All 7 STAY rows keep their existing flips on the w27 bases (SL-1 rows on f2f96d5; SL-2 rows on 911ef31) — this analysis changes nothing about them.

---

## §Seams — complete specification for the implementation lane

Base: int6 @ 23d1ba9abe8be21a817aeba10851441fa323796c. ONE file changes: crates/fo3_gamebryo_core/src/extra_data.rs. All additions are additive; NO existing body, arm, struct, or test is modified (the two named exceptions: none — even the type-57 arm addition leaves the GBGC test untouched, per its own precedent note).

### New variants (3) — REHOME-GA/GBGC single-dword pattern, verbatim
For each of 0x3A, 0x43, 0x7E: struct `ExtraDataValue<HEX> { value: u32 }` with `::new(value)`, enum arm, `type_id()` arm, `is_not_equal` arm `a != b`, `payload_dword_at` arm at 0xC (`Some(v.value)`), typed getter pair per the file's generated pattern, doc comment marking the variant partial (single payload dword at +0xC; full class payload is a separate, still-unimplemented row elsewhere). Plus per-variant extras: 0x43 gets the `payload_float_at` arm below; 0x7E gets the `payload_dword_ref` arm below; 0x3A needs no extra arm (its only row is the R50 remove, payload-irrelevant — constructibility is the point).

### New projections on `ExtraData`
```rust
pub fn payload_byte_at(&self, byte_offset: usize) -> Option<u8>
```
Arms (all other variants → None):
- ExtraByteValue26 if 0xC → `v.value`
- ExtraByteValue31 if 0xC → `v.value`
- ExtraDataValue50 if 0xD → `v.field_0d`
- ExtraEnableParentRef if 0x10 → `v.flags`
- (NO ExtraPackage arm — §STAY-1.)
```rust
pub fn payload_dword_ref(&self, byte_offset: usize) -> Option<&u32>
```
Arms at 0xC only: ExtraPackageStartLocation → `&v.location`; ExtraDataValue7E → `&v.value`; everything else None.
```rust
pub fn set_payload_byte_at(&mut self, byte_offset: usize, value: u8) -> bool
```
Arms (return true on store; false otherwise — same contract shape as `set_payload_dword_at`): ExtraByteValue26 @0xC → `v.value = value`; ExtraByteData @0xC → `v.value = value`; ExtraIntValue2F @0x10 → `v.flag = value`; ExtraEnableParentRef @0x10 → `v.flags = value`. (NO ExtraPackage arm — §STAY-1.)
```rust
pub fn set_payload_float_at(&mut self, byte_offset: usize, value: f32) -> bool
```
Arms at 0xC only: ExtraRadius → `v.radius = value`; ExtraRadiation → `v.radiation = value`; everything else false.

### New arms in existing projections
- `payload_dword_at`: ExtraIntValue2F @0xC → `Some(v.value as u32)`; ExtraMultiBoundData @0xC → `Some(v.data)`; ExtraDataValue75 @0xC → `Some(v.value as u32)` (S5 pin); + the 3 new variants' 0xC arms.
- `payload_float_at`: ExtraFloatValue56 @0xC → `Some(v.value)`; ExtraFloatValue54 @**0x14** → `Some(v.value)` (S5 pin); ExtraDataValue43 @0xC → `Some(f32::from_bits(v.value))`.
- `set_payload_dword_at`: ExtraScript @0xC → `v.script = value`, @0x10 → `v.script_data = value`; ExtraPackage @0x10 → `v.field_10 = value as i32`, @0x14 → `v.field_14 = value as i32`; ExtraPoison @0xC → `v.poison = value`.

### New helpers + wrappers on `ExtraDataList` (w27 names kept verbatim; `BsExtraData` → `ExtraData`)
Private helpers: `float_field_or(type, offset, default)`, `byte_field_or(type, offset, default)`, `field_or_minus_one(type, offset)`, `byte_bit_or_zero(type, offset, shift)`, `field_ref_shared_or_none(type, offset)`, `set_field_dword(type, offset, value)` (get_by_type_mut + set_payload_dword_at; absent → nothing), `set_field_byte(type, offset, value)` (same via set_payload_byte_at), `remove_by_type_if_present(type)`, `set_or_create_byte(type, value, construct: fn(u8) -> ExtraData)`, `set_or_create_dword(type, value, construct: fn(u32) -> ExtraData)` (NO zero-remove — R46 ≠ G-E), `set_or_create_float_with_zero_remove(type, value, construct: fn(f32) -> ExtraData)`, `replace_pointer(type, value, construct: fn(u32) -> ExtraData)`, `get_or_create(type, construct: fn() -> ExtraData) -> Option<&mut ExtraData>`. Helper bodies per §Q1/Q2 compositions; all creates go through `self.add(...)` (NO at_head parameter, NO tail helper).
Wrappers (24 SL-1 + 19 SL-2 = 43): SL-1 — `float_for_type_{37,40,86,84,48,122,67,92,93}_at_dword_{0,0,0,2,0,0,0,0,0}` (defaults: SHARED_FLOAT_DEFAULT ×4 for 37/40/86/84, 1.0 for 48/122, 0.0 for 67/92/93 — call-site arguments), `byte_for_type_38_at_byte_0`, `byte_or_full_for_type_49_at_byte_0`, `byte_or_full_for_type_80_at_byte_1`, `field_or_minus_one_for_type_{35,47}_at_dword_0`, `field_for_type_57_at_dword_0`, `field_for_type_117_at_dword_0` (line 503 only — NO `field_for_type_117_at_dword_1` is created), `field_ref_shared_for_type_{24,126}_at_dword_0`, `flag_bit_{1,2}_for_type_55`. SL-2 — `set_field_for_type_13_at_dword_1`, `set_field_for_type_25_at_dword_{1,2}`, `set_byte_for_type_47_at_byte_4`, `set_byte_for_type_55_at_byte_4` (NO `set_byte_for_type_25_at_byte_12`), `remove_entry_by_type_if_present_for_type_{58,29}`, `set_or_create_byte_for_type_{38,78}`, `set_or_create_value_for_type_{63,13}`, `set_or_remove_float_for_type_{92,93}`, `replace_pointer_for_type_{111,118,119,114}` (NO `_123`), `get_or_create_for_type_{14,139}` (NO `_95`).
Constructors passed by the wrappers: 38 → ExtraByteValue26::new(v) wrapped; 78 → ExtraByteData::new(v); 63 → ExtraPoison::new(v); 13 → ExtraScript::new(v, 0); 92 → ExtraRadius::new(v); 93 → ExtraRadiation::new(v); 111 → ExtraPatrolRefData::new(v); 118 → ExtraDataValue76::new(v); 119 → ExtraPortalRefData::new(v); 114 → ExtraDataValue72::new(v); 14 → ExtraIntValue0E::new(1) wrapped; 139 → ExtraObject8B unit literal.

### Test plan (new module `sl12_rehome_tests`, in-file child module; flag-surgery via direct `entries`/`presence` access per GA/GBGC sanction; all other planting through `add`)
Ported from SL-1's 9 tests (w27 @ f2f96d5), adapted to typed construction:
1. `float_getter_table_covers_every_row` — 9 rows, (type, offset) distinct; SHARED_FLOAT_DEFAULT bits == 0xBF80_0000.
2. `every_float_getter_returns_planted_field_value` — distinct values per type/offset (type 84 planted via ExtraFloatValue54::new at its 0x14 arm).
3. `every_float_getter_returns_its_default_kind_when_absent` — all three default kinds, empty list + unrelated-type list.
4. `byte_getters_read_the_addressed_byte` — REDUCED table: types 38 only (type 25 rows are STAY — assert their wrappers do NOT exist by table exclusion, cf. test 12); byte positions for 49/80 covered in test 5.
5. `byte_getters_with_full_default_read_and_default` — 49 @byte 0, 80 @byte 1 (field_0d), absent → 0xFF.
6. `minus_one_getters_return_signed_value_or_minus_one` — types 35/47 (−2 planted ≠ default; +42; absent −1).
7. `dword_getter_for_type_117_reads_dword_zero` (adapted from the 117-both-offsets test) — type 117 @dword 0 + type 57; absent → 0. The dword-1 half is NOT ported (line 502 STAY).
8. `shared_ref_getters_return_payload_reference_or_none` — types 24/126: Some with the planted pointee value, write-through via a separate &mut path cross-checked, None when absent.
9. `flag_bit_getters_extract_the_addressed_bit` — ported verbatim in substance (bit-1-only / bit-2-only / high-bit leakage / absent).
Ported from SL-2's 10 tests (w27 @ 911ef31), adapted:
10. `setter_tables_cover_every_row` — REDUCED tables: R18 {(13,0x10),(25,0x14),(25,0x10)}, R19 {(47,0x10),(55,0x10)} (type-25 byte row excluded), R2 {111,118,119,114} (123 excluded — merged with the old replace_pointer table test).
11. `dword_setters_store_only_when_present` / `byte_setters_store_one_byte_only_when_present` — ported over the reduced tables (byte test asserts sibling preservation via the containing field: type 47's `value` untouched when `flag` is set, and vice versa).
12. `excluded_sl12_types_are_not_claimed` (NEW pin) — EXCLUDED = {byte rows of type 25, line 502, replace 123, get-or-create 95}: assert the tables above contain none of (25, byte), (117, dword 1), 123, 95; assert `payload_byte_at` returns None for a planted ExtraPackage at 0x18/0x19/0x1A and `payload_dword_at(0xC) == None` for ExtraRoomData (extends GA's exclusion pin to the new byte projection).
13. `remove_by_type_if_present_removes_only_when_found` — ported incl. the flag-gated case (entry planted, flag cleared directly → NOT removed, flag stays clear) and the absent-with-flag-set case (flag STAYS SET — discriminates from bare remove_by_type).
14. `set_or_create_byte_stores_or_creates_at_tail` — ported (38/78; order asserted through `add`).
15. `set_or_create_dword_stores_or_creates_with_type_link_position` — ported: 63 tail vs 13 HEAD (now produced by `add` itself — the test pins that int6's add gives canon's position with no at_head parameter), 13's 2-dword ctor payload [v, 0], value 0 does NOT remove.
16. `float_set_or_create_removes_on_zero_and_creates_otherwise` — ported verbatim in substance (zero removes, −0.0 removes, absent+zero creates nothing, NaN stores with NaN bits, tail creation, in-place store).
17. `replace_pointer_removes_old_and_creates_new_at_tail` — ported over {111,118,119,114}: present+nonzero / present+0 / absent+nonzero / absent+0.
18. `get_or_create_returns_existing_or_creates` (adapted) — type 14: head position + payload (value == 1, field_10 == 0), second call returns the same entry (mutation persists, no duplicate); type 139: tail + type identity (unit — no payload assertions, per S4). The type-95 half is NOT ported (STAY).
19. `new_variant_types_round_trip_through_list` (NEW) — types 0x3A, 0x43, 0x7E: construct → add → get_by_type present with planted dword → (0x43: float wrapper reads from_bits value; 0x7E: shared-ref wrapper reads pointee; 0x3A: R50 wrapper removes it) → absent + flag cleared.
20. `pointer_payloads_have_no_shared_ref_projection` (NEW pin) — `payload_dword_ref(0xC) == None` for ExtraLock / ExtraTeleport / ExtraLastFinishedSequence / ExtraRoomData (default-constructed), extending GA's exclusion pin to the new projection.
Expected totals: fo3_gamebryo_core scoped run = baseline at 23d1ba9 (impl lane records the crate total before editing; the extra_data.rs file itself carries 56 tests at 23d1ba9) + 20 new tests, 0 failed.

### Fresh RA scope (required before flips re-point)
Re-derive the 46 rows' (type, offset/shape, default-kind) parameters from the exe (RA-SL1/RA-SL2 tables are expected values, not inherited proof); element-audit: the 3 new variants' type bytes; every new projection arm against its variant's canon +offset field (mandatory: ExtraPackage set arms @0x10/0x14 against the GA-audited read arms; ExtraDataValue50 @0xD; ExtraEnableParentRef @0x10 byte identity shared by the byte arm, the byte-set arm and the R49 bit wrappers); the two S5 pins (below); the R50 helper against the gated-wrapper trace and the R51 helper's branch order against the x87 sequence; the R2 helper's remove-before-arg-test order; the S4 re-confirmations for line 509; the no-existing-reader re-confirmation for the newly-armed types (57, 47, 75, 86, 84 — no flipped row reads them through a projection today).

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 39 rows listed in S2-REHOME-SL12-ANALYSIS-STATUS.md (ledger-S001 SL-1 lines 286, 287, 288, 292, 296, 306, 307, 347, 348, 354, 378, 387, 388, 391, 412, 446, 459, 461, 503, 506 and SL-2 lines 310, 313, 315, 317, 318, 361, 362, 377, 389, 394, 436, 458, 460, 466, 509, 573, 574, 576, 586) now stand on commit <REHOME-SL12 commit> (branch <impl branch>, based on int6 23d1ba9abe8be21a817aeba10851441fa323796c), with evidence chain S2-REHOME-SL12-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent re-audit) + <CK status> + <batch status> (PC snapshot build/test PASS), superseding commits f2f96d5d3b8737c023177a9e2136ad3a24f4d009 (SL-1) and 911ef3156f8d3f83cc241c4a5784f66b3a61e22b (SL-2) on port/s2-w27 as the evidence basis for those rows. Ledger-S001 lines 366, 368, 369 and 367 (type 25 flag bytes, bool storage), 502 (type 117 +0x10 dword, no storage), 577 (type 123 replace-pointer, inlined RoomData pointer) and 495 (type 95 get-or-create, unit variant vs defined −1 ctor stores) are NOT re-pointed — their flips remain on the w27 bases (f2f96d5 for 366/368/369/502; 911ef31 for 367/577/495), exclusions justified in this analysis (§STAY-1…§STAY-4). No ledger edits were made by the analysis lane."
(Count check: SL-1 re-homed = 20 lines, SL-2 re-homed = 19 lines, total 39. Line 495 is NOT among them.)

---

## Seams (all NON-BLOCKING for the 39 re-homed rows unless stated)
- **S1 Type-25 flag bytes are the batch's one width-class exclusion** (§STAY-1; 4 rows). Recorded for the coordinator as Q-ADJ-1 — a bool→u8 model change unblocks all 4 with no other seam work (the byte arms then slot into `payload_byte_at`/`set_payload_byte_at` at 0x18/0x19/0x1A), but it is a change to a flipped variant's shape, not an additive seam.
- **S2 R51 vs int6's pre-existing `set_radius`/`set_radiation`.** int6 already carries W2-line methods whose bodies are observably the R51 trace. The re-home does NOT delegate to them and does NOT modify them (they stand on their own evidence; the GH `is_not_equal` non-delegation precedent). Two surfaces expressing one canon body family is canon's own situation (the W2 accessors and the SL-2 bodies are distinct ledger rows). NON-BLOCKING.
- **S3 Name traps — key everything by TYPE BYTE.** Type 48's variant is `ExtraHealth` (canon kind ExtraScale) and type 37's is `ExtraHealthPercentage` (canon ExtraHealth) — GH S3, live here for the R42/R6 float arms (both arms already exist; the impl lane must not "fix" them by name). Type 57's variant is `ExtraMultiBoundData` (GBGC S3 class). NON-BLOCKING; RA re-verifies arms by type byte.
- **S4 Line 509 (type 139) rests on RA-SL2's disclosed item 2.** The global triple's load-time value 0 was proven from the exe's section table (zero-filled region beyond raw data); any later mutation would have to come from functions outside the row's element set. The same judgement that made the item non-blocking on w27 applies on int6, with the unit variant standing in for w27's explicit zero dwords. NON-BLOCKING with the RA re-confirmations named in the row table; if the coordinator prefers symmetry with line 495, the conservative alternative is to drop 509 to STAY as well (Q-ADJ-3) — the analysis's judgement is RE-HOME, because unlike line 495 no DEFINED store is lost.
- **S5 Two offset-identity pins (mandatory RA checks, GDE-GFG S5 pattern).** (i) ExtraFloatValue54.value ≡ the dword at entry+0x14 (line 412's arm is keyed 0x14 on the strength of the variant doc's provenance — it names this row's shared-default trace). (ii) ExtraDataValue75.value ≡ the dword at entry+0xC (line 503's arm). Each pin is a one-token fix inside the same disposition if wrong — EXCEPT (ii), where a failed pin swaps lines 502/503 (502 re-homes with the arm keyed 0x10; 503 becomes the STAY). The RA must also confirm the other type-117 dword is never written by any canon body if it is to remain unmodelled after the swap — no, precisely: whichever of 502/503 stays, it stays for absent storage (§STAY-2), full stop.
- **S6 Presence width 18 vs 21 (latent debt, carried).** Widest type here is 139 (flag byte 17, the last stored byte); every flag access goes through `has_type`/`mark_type` with canon's <0x12 guard. NON-BLOCKING; debt stays recorded against future save/load rows only.
- **S7 Destroy = drop (carried).** R50's and R2's destroys are Rust drops of typed variants — the GB seam (a) position. R50 types in scope: 58 (new single-dword variant), 29 (Vec payload — drop IS the in-model destructor). NON-BLOCKING.
- **S8 Alloc-failure / crash paths (carried from RA-SL2 item 3).** R45/R46/R51/R17 alloc-failure tails pass null to the add body (null dereference — no defined result, outside the match universe per the owner ruling of 2026-12-05); R2's failure path stores through null. The port's allocator is infallible; the branches are unreachable. NON-BLOCKING for all 14 affected re-homed rows (313, 436, 315, 317, 458, 460, 573, 574, 576, 586, 310, 509 + 394/466 unaffected but same family).
- **S9 Cache/epoch/lock (carried).** All helpers read through the scan or invalidate; int6's cache is never populated (GA proof). `get_by_type_mut` omits the dead cache probe — unobservable by the same proof. NON-BLOCKING.

## Questions for coordinator adjudication (named as such)
- **Q-ADJ-1 (type 25 flag width):** accept the 4 STAY rows (366/368/369/367), or order a bool→u8 model change on ExtraPackage (flag_18/19/1a) as a separate audited change, after which all 4 re-home with two extra byte arms? Analysis recommendation: accept STAY for this batch; schedule the width fix with the ExtraPackage class rows' own audit, since GA rows 363/364/365 also stand on this variant.
- **Q-ADJ-2 (type 117 second dword):** accept the 502/503 split (one stored dword, one STAY, swap pending the S5 pin), or order a second field on ExtraDataValue75 as a model change so both rows re-home? Analysis recommendation: accept the split for this batch.
- **Q-ADJ-3 (lines 495 vs 509 asymmetry):** both rows are get-or-create onto unit variants; they are split because 95's ctor has defined NONZERO stores and 139's has only defined ZERO stores. Confirm the split, or rule both STAY for symmetry. Analysis recommendation: keep the split (the distinction is binary-proven, RA-SL2 items 1–2).
- **Q-ADJ-4 (type 95 storage):** if Q-ADJ-3 keeps 495 as STAY, note its unblock (payload storage on ExtraObject5F) changes a variant behind flipped GBGC row 496 — same treatment class as Q-ADJ-1/2: separate audited model change, not this batch.

## Implementation plan (for the impl lane — no further design decisions needed)
Base: int6 @ 23d1ba9abe8be21a817aeba10851441fa323796c (verify HEAD/blob on arrival; if int6 has advanced, the base must still contain blob 3bfde4f2… for extra_data.rs or the census must be re-run). New worktree as a LOCAL clone of A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator assigns), git identity set immediately. ONE file changes: crates/fo3_gamebryo_core/src/extra_data.rs.
1. Add the 3 single-dword variants (0x3A, 0x43, 0x7E) per §Seams.
2. Add the 3 new projections (`payload_byte_at`, `payload_dword_ref`, `set_payload_byte_at`, `set_payload_float_at` — four) with exactly the arms listed.
3. Add the new arms in `payload_dword_at` (×3 + 3 variant arms), `payload_float_at` (×3), `set_payload_dword_at` (×4).
4. Add the 13 private helpers + 43 wrappers per §Seams. Do NOT create: any ExtraPackage byte arm, `field_for_type_117_at_dword_1`, `set_byte_for_type_25_at_byte_12`, `replace_pointer_for_type_123`, `get_or_create_for_type_95`, any `new_for_type_<T>` for the SL-2 ctor types. Do NOT modify `get_by_type`, `get_by_type_mut`, `remove_by_type`, `remove_found_entry`, `remove_entry`, `add`, `set_radius`, `set_radiation`, or any existing body/arm/test.
5. Add the `sl12_rehome_tests` module with the 20 tests of §Seams (tables: FLOAT 9, BYTE 3 (38/49/80), MINUS_ONE 2, DWORD 2 (57/117@0), SHARED_REF 2, R18 3, R19 2, R50 2, R45 2, R46 2, R51 2, R2 4, R17 2, NEW_VARIANTS 3, EXCLUDED pin set).
6. Scoped PC build/test only: `cargo test -p fo3_gamebryo_core extra_data` (private CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless). Record the baseline crate total at 23d1ba9 first; final = baseline + 20, 0 failed.
7. Local commit only, no push, no ledger edits. Then: fresh RA (scope in §Seams) → CK → batch lane re-points per the statement above (39 rows; 7 rows stay on their w27 bases).

## Progress
- [x] Early status written; scratch dir created.
- [x] Precedent analyses read (GA / GBGC / GDE-GFG / GH) — method, standing seams, exclusion classes.
- [x] SL-1/SL-2 GEN + RA records read; 46-row inventory built from RA element tables.
- [x] int6 @23d1ba9 + w27 @911ef31 fetched; blob SHA-1 identity proven for both (w27 blob == RA-proven; f2f96d5 blob cross-checked == RA-SL1-proven).
- [x] Variant/arm/helper census computed over the int6 file; all target structs read (ExtraPackage flags = bool; ExtraObject5F/8B unit; ExtraDataValue75 single-field; ExtraFloatValue54 doc provenance).
- [x] Per-row disposition complete: 39 RE-HOME / 7 STAY-W27, each with seam or reason.
- [x] Seam specs (3 variants, 4 new projections, 10 new arms, 13 helpers, 43 wrappers), test plan (20), RA scope, re-point statement, 9 seams, 4 adjudication questions — deliverable complete.
