# S2-RA-REHOME-SL4 — Independent element re-audit (REHOME-SL4, 15 rows)

Lane: S2-RA-REHOME-SL4 | VM-side, read-only | 2026-12-05 JST
Target commit: **884193f60d1818e30f46f3c43f220830fe2e00bb** on A:\Project\openfo3-s2-w39, stacked on REHOME-SL3 cap 6a98882 (verified by PC `git log`: 884193f → 6a98882 → b791dd7).
Binary: Fallout3.exe MD5 **cca1519163124089e768cfe336c416a5** ✓ (VM copy, re-hashed this lane).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-sl4/ (disasm.py/pe.py/dis2.py/dis3.py, disasm_out.txt, dis2_out.txt, full.rs, parent.rs, diff.txt, added.rs).
Method: my own capstone disassembly of all 15 row bodies + BASECMP from the exe (this lane, scratch dis3.py output summarised in §1); implementation fetched from the PC by `git show` into A:\tmp staging → scp (inline quoted options, explicit paths) → SHA-256 verified equal on both sides: full file @884193f = 064b554e63f5d94f840b7744f5b614e0fdde3be83055d1fcfca99f222e7d1ff6 (PC certutil == local), parent @6a98882 = 0878cffe9c6ea467a9f65cf083164db9752543fb8e45cdbe5ebee1b4d5fca8fe (PC == local). Local `diff parent full` = **634 added lines / 0 removed lines**, matching PC `git show --stat` (1 file, +634/−0, crates/fo3_gamebryo_core/src/extra_data.rs only). Purely additive, single file ✓.

## Headline verdict

**15 of 15 re-homed rows PASS.** No FAIL. Shape flags F1/F2/F3 all respected structurally. The 3 mandatory S-pins all verified by my own reading (§3). W1/W2 preserved, not re-opened (§4). Naming clean (§5). 22 tests present and discriminating, with 3 named NON-BLOCKING test weaknesses (§6). No modelled/unproven element in any row verdict — every element was read either from the exe by this lane or from the audited file by this lane.

## 1. Binary re-derivation (this lane, from the exe)

Common: every row calls the RTTI cast 0xc0050a with the base descriptor 0xf46e68 and the ORIGINAL argument; null cast → `mov al,1; ret 4` (differs). BASECMP 0x0040a130 (disassembled in full this lane): arg null → 1; else `mov cl,[ecx+4]; cmp cl,[eax+4]; setne al` — type-byte inequality only. In every G-H row the BASECMP argument pushed is `ebx` = the ORIGINAL argument (verified in the full listing, e.g. L217 at 0x40921e: `push ebx; mov ecx,edi; call 0x40a130`). Port: landed `cast_to_kind` (exact type-byte equality → None⇒true), `base_differs(other)` with the original argument — re-read in the parent file this lane ✓.

Per-group payload forms (my disassembly, key instructions):
- R1 ×5 (217/219/221/223/227): cast → BASECMP → `mov eax,[esi+0xc]; cmp eax,[edi+0xc]; setne` — full-dword compare at +0xC in all five (identical skeleton).
- R10 ×4 (690/707/723/725): cast → BASECMP → `cmp al, byte ptr [esi+0xc]; setne` — BYTE compare at +0xC only in all four.
- R27 ×3 (762/764/766): cast call is the ONLY call in each body (no 0x40a130 call — machine-checked per row, BC=N) → `cmp ecx/ecx,[eax+0xc]; setne` — direct full-dword, NO base step.
- R26 ×3 (674/727/790): cast → BASECMP → `mov eax,0x18 / 0x14 / 0x10` respectively, `lea [esi+0xc]/[edi+0xc]`, dword loop (`cmp eax,4; jae`) + byte tail (`movzx` byte walks) → `setne`. Observable result: differs ⟺ any byte in [payload+0, payload+N) differs; bytes at/after N never read. N = 24/20/16 read directly from the binary ✓. This is memcmp semantics — bit-exact, no float interpretation.

Kind bytes: inherited from RA-SL4's independent derivation (17/17, descriptor→COL→vtable→ctor) and cross-checked here against the wrapper arguments in the audited code and the variants' `type_id()` arms in the full file (ExtraTimedValue => 0x68 = 104 at full.rs:2100, etc.). No discrepancy.

## 2. Per-row verdict table

Helper routing machine-checked in the +634 added lines (added.rs): each wrapper names exactly one helper; the two new helpers were read line by line.

| line | VA | grp | type | binary shape (§1) | port route (audited) | verdict |
|---|---|---|---|---|---|---|
| 217 | 0x004091f0 | R1 | 7 | cast→BC(orig)→full-dword [±0xc] setne | `differs_from_cell_music_type` → landed `differs_from_kind_dword(…,7)`; `payload_dword_at` arm ExtraCellMusicType @0xC exists in parent | **PASS** |
| 219 | 0x00409260 | R1 | 129 | same | `differs_from_cell_acoustic_space` → dword(…,129); arm ExtraDataValue81 @0xC exists | **PASS** |
| 221 | 0x004092d0 | R1 | 8 | same | `differs_from_cell_climate` → dword(…,8); arm ExtraCellClimate @0xC (`climate`) exists | **PASS** |
| 223 | 0x00409340 | R1 | 89 | same | `differs_from_cell_image_space` → dword(…,89); arm ExtraCellImageSpace @0xC exists | **PASS** |
| 227 | 0x00409440 | R1 | 3 | same | `differs_from_cell_water_type` → dword(…,3); arm ExtraDataValue03 @0xC exists | **PASS** |
| 690 | 0x0041d050 | R10 | 14 | cast→BC(orig)→byte [±0xc] setne | `differs_from_action` → NEW `differs_from_kind_byte(…,14)`; NEW arm ExtraIntValue0E @0xC → `v.value as u8` (S-pin 1 ✓) | **PASS** |
| 707 | 0x0041d430 | R10 | 38 | byte form | `differs_from_uses` → byte(…,38); arm ExtraByteValue26 @0xC pre-exists (parent) | **PASS** |
| 723 | 0x0041d7b0 | R10 | 74 | byte form | `differs_from_hot_key` → byte(…,74); NEW arm ExtraByteValue4A @0xC → `v.value` (S-pin 2 ✓) | **PASS** |
| 725 | 0x0041d820 | R10 | 49 | byte form | `differs_from_seed` → byte(…,49); arm ExtraByteValue31 @0xC pre-exists (parent) | **PASS** |
| 762 | 0x0041e140 | R27 | 68 | cast only, NO BC; full-dword setne | `differs_from_x_target` → landed `differs_from_kind_dword_direct(…,68)`; arm ExtraDataValue44 @0xC exists | **PASS** |
| 764 | 0x0041e1a0 | R27 | 103 | same, no BC | `differs_from_emittance_source` → direct(…,103); arm ExtraDataValue67 @0xC exists | **PASS** |
| 766 | 0x0041e200 | R27 | 99 | same, no BC | `differs_from_multi_bound_ref` → direct(…,99); arm ExtraDataValue63 @0xC (`value as u32`, i32 bit-exact) exists | **PASS** |
| 674 | 0x0041cbb0 | R26 | 15 | cast→BC(orig)→memcmp N=0x18 @+0xc | `differs_from_starting_position` → NEW `differs_from_kind_bytes(…,15,24)` over NEW `payload_byte_range` arm (rotation bits LE then position bits LE; S-pin 3 ✓; width 6×f32=24 ✓) | **PASS** |
| 727 | 0x0041d8c0 | R26 | 24 | memcmp N=0x14 | `differs_from_package_start_location` → bytes(…,24,20); arm = location LE, position bits LE, z_angle bits LE (S-pin 3 ✓; width 4+12+4=20 ✓) | **PASS** |
| 790 | 0x0041e8d0 | R26 | 104 | memcmp N=0x10 | `differs_from_radio_data` → bytes(…,104,16); arm = `timed.words[0..4]` LE in index order (S-pin 3 ✓; width 4×u32=16 ✓). Wrapper name keeps canon's class name (ExtraRadioData) — CORRECT, not a decompiler identifier | **PASS** |

New helper bodies (read line by line in added.rs):
- `differs_from_kind_byte`: cast → None⇒true; `base_differs(other)` (original) ⇒true; else `payload_byte_at(0xC) != cast.payload_byte_at(0xC)` — byte 0 ONLY, through the byte projection. F1 respected: no byte wrapper routes through `differs_from_kind_dword` (grep over added lines: the only dword-helper calls are the 5 R1 wrappers).
- `differs_from_kind_bytes`: cast → None⇒true; base(original) ⇒true; else `payload_byte_range(0xC, byte_count) != cast.payload_byte_range(0xC, byte_count)` — Vec<u8> equality over the LE bit bytes = bit-exact byte compare over exactly N bytes. F2 respected: no `payload_float_at`, no `differs_from_kind_float`, no derived `PartialEq`/`is_not_equal` anywhere in the added non-test code (grep-verified). Reachability: when the payload step is reached the base step has passed, so both entries are the kind variant and both projections are Some at (0xC, N≤CAP) — the None==None case is unreachable, same idiom as the landed helpers.
- `payload_byte_range`: exactly 3 arms, each guarded `byte_offset == 0xC && byte_count <= CAP` (24/20/16), serialising in field order as LE bit bytes (`f32::to_bits().to_le_bytes()`, FormRef = u32 `to_le_bytes()` — FormRef is `pub type FormRef = u32`, full.rs:14), truncated to byte_count; every other variant/offset/count → None. No `payload_byte_at` arms for types 15/24/104 (grep + pin test 22).

## 3. Mandatory S-pins — executed by this lane (not taken on the analysis's word)

- **S-pin 1 (type 14 byte identity) — VERIFIED.** In the full file, `ExtraIntValue0E { value: u32, field_10: u32 }` with field_10's own doc: "Second field of the action entry, at offset 0x10" — so `value` is the first payload field, at +0xC. The new arm returns `value as u8`: on the little-endian binary, the byte at +0xC IS the low byte of the +0xC dword, and Rust's `as u8` truncation of a u32 yields exactly that low byte. The binary's R10 form is a byte load at +0xC (`cmp al,[esi+0xc]`, §1). Identity holds.
- **S-pin 2 (type 74 byte identity) — VERIFIED.** `ExtraByteValue4A { value: u8 }` is the variant's single field (type byte 0x4A per its class doc); the arm returns `v.value` at guard 0xC — the +0xC byte itself, no truncation involved.
- **S-pin 3 (range field ORDER) — VERIFIED, all three variants.**
  - ExtraStartingPosition: the variant's own doc (full file, above the struct) states "ctor copies the reference's rotation (at +0x0C) and position (at +0x18)"; struct fields are declared rotation then position; the arm iterates `rotation.iter().chain(position.iter())` — rotation first ✓.
  - ExtraPackageStartLocation: the variant's own doc states "comparator memcmps the 0x14 bytes from +0x0C (all three fields)"; fields declared location, position, z_angle; the arm emits location LE → position bits LE → z_angle bits LE ✓.
  - ExtraTimedValue: the PRE-EXISTING (parent-file) `payload_dword_mut` arm at byte_offset 0xC returns `&mut v.timed.words[0]` (parent.rs:2305) — word 0 is pinned as the first payload dword independently of this re-home; TimedValueData's own doc likewise names words[0] the payload's first word. The new arm emits words[0..4] in index order ✓.

## 4. W1 / W2 — preservation checked, not just cited

- **W1 (R1 tests would also pass under a hypothetical float compare for the chosen values; NON-BLOCKING in RA-SL4 because the verdicts rest on disassembly) — PRESERVED, reasoning re-checked.** My own disassembly this lane (§1) shows full-dword `cmp`+`setne` at [±0xc] in all five R1 rows — the verdict basis is again binary evidence, not the ported test values. The re-home reuses the landed `differs_from_kind_dword` unchanged (re-read in parent: cast → base(original) → `payload_dword_at(0xC)` inequality) and introduces no float path: grep over all 634 added lines finds no `payload_float_at` / `differs_from_kind_float`. Does NOT re-open.
- **W2 (no test constructs a payload shorter than the compared range; NON-BLOCKING in RA-SL4 because short-payload behaviour is a property of the pre-existing model — canon reads raw memory, so there is no canon short-payload verdict to match) — PRESERVED in typed form, widths re-measured by this lane from the struct definitions in the full file.** ExtraStartingPosition = [f32;3]+[f32;3] = 24 bytes = N ✓. ExtraPackageStartLocation = FormRef(u32) + [f32;3] + f32 = 20 bytes = N ✓. ExtraTimedValue = TimedValueData { words: [u32;4] } = 16 bytes = N ✓. The byte variants likewise hold exactly the compared field (ExtraByteValue4A/26/31 single u8; ExtraIntValue0E's compared byte is the low byte of its +0xC dword field). A shorter payload is inexpressible in the model rather than merely untested; the judgement's reasoning transfers verbatim. Does NOT re-open.
- No-existing-reader re-confirmation for the newly-armed types 14/74 in `payload_byte_at` (required by the analysis's RA scope): in the parent file the only generic readers are `byte_field_or` (called only with types 38/49/80) and `byte_bit_or_zero` (called only with type 55) — re-read this lane; no existing caller queries types 14 or 74, so arming them changes no previously-flipped row's result ✓.

## 5. Naming grep

Over all 634 added lines: `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, and canon-address patterns (`0x004…`, `0x00…` VAs) — **zero hits**. (Offsets such as 0xC/0x10 appear as structural constants, as throughout the landed file; they are field offsets, not canon addresses.) Type 104's wrapper keeping the name `differs_from_radio_data` is CORRECT — canon's RTTI class name is ExtraRadioData (RA-SL4 §3), while the int6 variant is ExtraTimedValue; the analysis's S1 name-trap note holds.

## 6. Test audit — 22 sl4_rehome_tests (file delta 117 → 139 #[test] in extra_data.rs, counted this lane; crate total 169 = impl lane's PC run)

All 22 present in added.rs: 5 cell-dword + 5 byte + 5 bytes + 5 direct + 2 new pins. Discrimination, per group (read line by line):
- Cell-dword (R1): equal→false; LSB-diff and sign-bit-only diff→true (a byte-only implementation fails the sign-bit case); absent + wrong-kind (ExtraCount, type 36)→true; receiver-type-differs→true (a direct/G-L implementation fails — G-H shape discriminated).
- Byte (R10): unequal first byte→true; absent/wrong-kind→true; receiver-type-differs→true; `every_byte_compare_ignores_all_but_the_first_byte` plants, for type 14, differing upper dword bytes AND a differing field_10 with byte 0 equal → false. Jointly the group discriminates F1 for all four rows: for type 14 the dword route is caught by the ignores test (ExtraIntValue0E HAS a `payload_dword_at` arm @0xC|0x10 in the parent, so a dword-routed compare would read the planted upper bytes and differ); for types 38/74/49 there are NO `payload_dword_at` arms for the byte variants (grep-verified in parent and full), so a dword-routed compare would return None==None → never differ → caught by the unequal-first-byte test.
- Bytes (R26): first-byte (low bit of dword 0), last-byte (high bit of last dword = byte N−1), and middle-dword flips→true (N discriminated from below; a shorter range fails the last-byte case); absent/wrong-kind→true; receiver-type-differs→true. `every_bytes_compare_matches_on_equal_range` is the reduced form disclosed by the analysis/impl (each variant's storage is exactly N, so no range-exterior bytes exist to plant) — its substance is carried by the first/last-byte test and the two pins.
- Direct (R27): equal→false; unequal→true; cast failure (None + wrong kind)→true; `every_direct_compare_sl4_ignores_receiver_type` plants a type-32 receiver (ExtraDataValue20) carrying an equal payload dword → false, differing → true — THE F3 discriminator: a base-step (G-H) implementation fails the equal case.
- Pin 21 `range_compare_is_bit_exact_not_float` (F2 discriminator): per R26 row, +0.0 vs −0.0 bit patterns → differs == true (a float compare returns false and FAILS); identical NaN pattern 0x7FC0_0000 → differs == false (a float compare returns true and FAILS). The float field index is correctly chosen per row (dword 1 for type 24, whose dword 0 is the FormRef; dword 0 for types 15/104). The NaN/±0.0 cases are genuinely planted via `f32::from_bits` in `range_entry`. ✓ discriminates as claimed.
- Pin 22 `byte_range_projection_covers_exactly_the_three_range_variants`: Some of length 24/20/16 with the first and last planted dwords checked at their byte positions in entry order; truncation to a shorter count checked; None for a non-range variant (ExtraCount), for byte_count 25 > CAP 24, and for offset 0x10; `payload_byte_at(0xC)` asserted None for all three range types (pins the range rows were NOT armed through the byte projection). ✓

Named test weaknesses (all NON-BLOCKING, with reasons):
- TW1 (non-blocking): in `every_byte_compare_ignores_all_but_the_first_byte`, the "rest" planting is expressible only for type 14; for types 38/74/49 the single-byte variants hold nothing else, so that one test is vacuous for those three rows taken alone. Reason it does not block: as shown above, the group jointly discriminates F1 for those rows through the unequal-first-byte test plus the absence of dword arms for their variants, and the row verdicts rest on §1's disassembly, not on this test.
- TW2 (non-blocking): in pin 21, the ±0.0/NaN cases are float-meaningful only for types 15/24; for type 104 the payload words are plain u32s, so the same bit patterns discriminate nothing about float comparison there (any bit compare passes). Reason it does not block: type 104's canon compare is the same memcmp expansion (§1), the port routes it through the identical byte-range vehicle as 15/24, and the float-substitution risk (F2) is a property of that shared vehicle, which 15/24 discriminate.
- TW3 (non-blocking): pin 22 checks the first and last dwords' byte positions and the lengths, but not every middle field's position — a permutation of two middle fields within a variant (e.g. rotation[1]↔rotation[2]) would pass pin 22 and the compare tests (whose middle-dword flip catches a dropped field, not a permutation). Reason it does not block: the projection arms' field order was element-read by this lane against S-pin 3 (§3) — the verdict rests on that reading, not on pin 22 alone.

## 7. Disclosures

- No modelled/unproven items in the 15 row verdicts: cast routing, BASECMP presence/absence and original-argument routing, payload form (dword/byte/memcmp-N), N values, null paths, polarity, helper bodies, arm field identity/order, and variant widths were each read from the exe or the audited file by this lane. Nothing is a spot-check only: all 15 row bodies were disassembled in full this lane.
- The impl lane's PC test result (169 passed / 0 failed) is its recorded run, cited here for the count only; this read-only lane did not re-run the build. The in-file test delta (+22) was independently counted from the fetched files.
- Lines 686/688 (R56) are outside this lane's 15 rows and untouched by the commit (the diff contains no teleport/map-marker compare — grep-verified in added.rs).

## Stage log
- [x] Stage 0: early status written; inputs read (REHOME-SL4 analysis = specification; REHOME-SL4 impl status; w27 impl @93d81b4 + RA-SL4 PASS 15/15, W1/W2); exe MD5 verified.
- [x] Stage 1: implementation fetched from commit 884193f via PC git show → scp; SHA-256 verified equal both sides (full + parent); diff proven +634/−0, single file extra_data.rs.
- [x] Stage 2: binary re-derivation — all 15 row bodies + BASECMP disassembled by this lane; shapes, BC presence, N values, byte/dword forms confirmed (§1).
- [x] Stage 3: helper/wrapper routing audit (F1/F2/F3), S-pins 1–3 executed (§3), W1/W2 preservation re-checked (§4), no-existing-reader re-confirmation for types 14/74, naming grep (§5).
- [x] Stage 4: test audit (22 tests, 2 new pins, 3 named non-blocking weaknesses TW1–TW3) (§6); per-row verdict table complete — **PASS 15/15**. DELIVERABLE COMPLETE. No code changes, no ledger edits, no flips.
