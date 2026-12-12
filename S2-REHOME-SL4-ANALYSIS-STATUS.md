# S2-REHOME-SL4-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-SL4-ANALYSIS (VM-side, READ-ONLY analysis; no code changes, no ledger edits, no flips, no builds)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl4-analysis/

## VERDICT: RE-HOME 15 of 15 rows; 0 STAY
- R1 G-H dword ×5 (types 7/129/8/89/3) — class A: the helper `differs_from_kind_dword` AND all five `payload_dword_at` @0xC arms already exist on int6 @ b791dd7. Wrappers only; zero new seams.
- R27 G-L direct ×3 (types 68/103/99) — class A: `differs_from_kind_dword_direct` already landed on int6 with the REHOME-GIGM cap, and all three `payload_dword_at` @0xC arms exist. Wrappers only.
- R10 G-H byte ×4 (types 14/38/74/49) — class A*: ONE new private helper `differs_from_kind_byte` (w27 body verbatim in shape, over int6's landed `payload_byte_at`) + TWO new `payload_byte_at` arms (types 14, 74). Arms for types 38/49 already exist (landed with the REHOME-SL12 cap).
- R26 G-H byte-range ×3 (types 15/24/104, N = 24/20/16) — class A*: ONE new private helper `differs_from_kind_bytes` + ONE new projection `payload_byte_range` with exactly 3 arms. Each variant's stored payload is EXACTLY N bytes wide (24 = 6 f32 fields; 20 = FormRef + 3 f32 + f32; 16 = [u32; 4]), so the canon range is the whole modelled payload — no range-exterior state exists on either model.
- No new variant (no class B), no STAY: every SL-4 type already has a variant on int6 whose storage covers exactly the bytes its compare reads. The two SL-4 exclusions (R56 lines 686/688) are not in this lane's 15 rows and are untouched by this analysis.
- RA-SL4 weaknesses W1/W2: BOTH PRESERVED (per-group statements in the table + §RA weaknesses). Neither re-opens.

## Sources read (exact) + identity proofs
Records: S2-GEN-S001-SL4-STATUS.md (impl @ 93d81b4, 15 rows, 2 new helpers, +20 tests, 128/0 on w27); S2-RA-GEN-S001-SL4-STATUS.md (PASS 15/15, both R56 exclusions confirmed, W1/W2 non-blocking); precedents S2-REHOME-SL3-ANALYSIS-STATUS.md, S2-REHOME-GIGM-ANALYSIS-STATUS.md, S2-REHOME-SL12-ANALYSIS-STATUS.md (format + classification discipline); S2-INT-20-STATUS.md (int6 @ b791dd7 composition + smoke 139/0); S2-REHOME-SL3-IMPL-STATUS.md (the concurrent w39 lane's scope — §Interaction).
Code (identity proven by SHA-256 of the fetched file, computed on PC by certutil AND locally after scp — equal on both sides):
- int6 extra_data.rs @ b791dd75a703ed2d7c824ec37639e5a94908c534 — git blob 21c1dced3b6e9d120f9ded9f0ecb313ab0fba451 (PC `git rev-parse`); SHA-256 c538412078e656c7208f6d534f010fce18323b0246cfd57f93a88ce2a2b53d60. Local copy: scratch/int6-b791dd7-extra_data.rs (9,210 lines, 109 in-file tests).
- w27 extra_data.rs @ 93d81b4520641c250ee3bb93d22d1270db415df1 — git blob 7eb334700942fcad186baf39d3461077f6316d53; SHA-256 4e561408f241824fe0293018eb4c7a3e7cb1a94dd2e8982800048882d4999d44 == the impl lane's recorded pre-build hash ✓ (and == the RA lane's diff basis). Local copy: scratch/w27-93d81b4-extra_data.rs (5,363 lines). All four w27 helper bodies + 15 wrappers + 20 tests re-read from this file. (w27's HEAD has since advanced to SL-5; the analysis fetches by commit 93d81b4, not by HEAD.)
Censuses computed programmatically over the int6 file (brace-matched projection bodies; type_id arms; struct shapes).

### The b791dd7 int6 surface this re-home stands on (all re-read in the audited file)
- `cast_to_kind` (:2600) / `base_differs` (:2611) — GH-landed, identical in shape to w27's; `base_differs` takes the ORIGINAL argument, as canon's BASECMP routing requires.
- `differs_from_kind_dword` (:2627) — landed (GH re-home): cast → base(original) → `payload_dword_at(0xC)` full-dword compare. This is R1's helper, reused unchanged.
- `differs_from_kind_dword_direct` (:2663) — landed (GIGM cap, INT-20 merge 1): cast → payload dword only, NO base step. This is R27's helper, reused unchanged.
- `differs_from_kind_float` (:2647) — landed; NOT used by any SL-4 row (see §Shape discipline, flag F2).
- `payload_dword_at` (:2172) — @0xC arms EXIST for all eight dword-compared SL-4 types: ExtraCellMusicType (7, `value as u32`), ExtraDataValue81 (129), ExtraCellClimate (8, `climate`), ExtraCellImageSpace (89, `image_space`), ExtraDataValue03 (3), ExtraDataValue44 (68), ExtraDataValue67 (103), ExtraDataValue63 (99, `value as u32`).
- `payload_byte_at` (:2379) — landed with the SL12 cap (INT-20 merge 3). Arms: ExtraByteValue26 @0xC (type 38 ✓), ExtraByteValue31 @0xC (type 49 ✓), ExtraDataValue50 @0xD, ExtraEnableParentRef @0x10. NO arms for types 14/74 → 2 new arms (§Seams). Its only callers are the SL12 generic helpers `byte_field_or` / `byte_bit_or_zero`, always reached through per-type wrappers keyed to types 38/49/80/55 — no existing caller queries types 14/74, so arming them changes no flipped row's result (fresh RA re-confirms, §RA scope).
- Variants for all 15 types exist (census by type_id arm, keyed by TYPE BYTE): 7 ExtraCellMusicType { value: i32 }, 129 ExtraDataValue81 { value: u32 }, 8 ExtraCellClimate { climate: FormRef }, 89 ExtraCellImageSpace { image_space: FormRef }, 3 ExtraDataValue03 { value: u32 }, 14 ExtraIntValue0E { value: u32, field_10: u32 }, 38 ExtraByteValue26 { value: u8 }, 74 ExtraByteValue4A { value: u8 }, 49 ExtraByteValue31 { value: u8 }, 68 ExtraDataValue44 { value: u32 }, 103 ExtraDataValue67 { value: u32 }, 99 ExtraDataValue63 { value: i32 }, 15 ExtraStartingPosition { rotation: [f32; 3], position: [f32; 3] }, 24 ExtraPackageStartLocation { location: FormRef, position: [f32; 3], z_angle: f32 }, 104 ExtraTimedValue { timed: TimedValueData { words: [u32; 4] } }.
- Wrapper-name census: NONE of the 15 w27 wrapper names (`differs_from_cell_music_type` … `differs_from_radio_data`) exists on int6 — no collisions. Helper names `differs_from_kind_byte` / `differs_from_kind_bytes` and the projection name `payload_byte_range` are likewise absent — free to add.

---

## Per-row classification table (15)
Class: A = RE-HOME, wrappers only over landed helpers/arms. A* = RE-HOME additive with the new helper/projection/arms of §Seams (no new variant, no existing body modified). W-column: RA-SL4 weakness attached to the row's group and the re-home's effect.

| line | VA | grp | type (dec/hex) | class | int6 basis / seam | W |
|---|---|---|---|---|---|---|
| 217 | 0x004091f0 | R1 | 7 / 0x07 | A | `differs_from_kind_dword` landed; `payload_dword_at` arm ExtraCellMusicType @0xC EXISTS | W1 — preserved |
| 219 | 0x00409260 | R1 | 129 / 0x81 | A | same; arm ExtraDataValue81 @0xC EXISTS | W1 — preserved |
| 221 | 0x004092d0 | R1 | 8 / 0x08 | A | same; arm ExtraCellClimate @0xC EXISTS | W1 — preserved |
| 223 | 0x00409340 | R1 | 89 / 0x59 | A | same; arm ExtraCellImageSpace @0xC EXISTS | W1 — preserved |
| 227 | 0x00409440 | R1 | 3 / 0x03 | A | same; arm ExtraDataValue03 @0xC EXISTS | W1 — preserved |
| 690 | 0x0041d050 | R10 | 14 / 0x0E | A* | NEW helper `differs_from_kind_byte` + NEW `payload_byte_at` arm ExtraIntValue0E @0xC → `v.value as u8` (byte 0 = low byte of the +0xC dword; §Seams S-pin 1) | W2 — preserved |
| 707 | 0x0041d430 | R10 | 38 / 0x26 | A* | NEW helper; arm ExtraByteValue26 @0xC EXISTS (SL12 cap) | W2 — preserved |
| 723 | 0x0041d7b0 | R10 | 74 / 0x4A | A* | NEW helper + NEW arm ExtraByteValue4A @0xC → `v.value` (§Seams S-pin 2) | W2 — preserved |
| 725 | 0x0041d820 | R10 | 49 / 0x31 | A* | NEW helper; arm ExtraByteValue31 @0xC EXISTS (SL12 cap) | W2 — preserved |
| 762 | 0x0041e140 | R27 | 68 / 0x44 | A | `differs_from_kind_dword_direct` landed (GIGM cap); arm ExtraDataValue44 @0xC EXISTS | — |
| 764 | 0x0041e1a0 | R27 | 103 / 0x67 | A | same; arm ExtraDataValue67 @0xC EXISTS | — |
| 766 | 0x0041e200 | R27 | 99 / 0x63 | A | same; arm ExtraDataValue63 @0xC EXISTS (`value as u32`, i32 bit-exact) | — |
| 674 | 0x0041cbb0 | R26 | 15 / 0x0F | A* | NEW helper `differs_from_kind_bytes(…, 24)` + NEW `payload_byte_range` arm ExtraStartingPosition (rotation bits then position bits, LE — struct doc pins rotation @+0xC, position @+0x18) | W2 — preserved |
| 727 | 0x0041d8c0 | R26 | 24 / 0x18 | A* | NEW helper (…, 20) + NEW arm ExtraPackageStartLocation (location, position bits, z_angle bits — the variant's own doc: "comparator memcmps the 0x14 bytes from +0x0C (all three fields)") | W2 — preserved |
| 790 | 0x0041e8d0 | R26 | 104 / 0x68 | A* | NEW helper (…, 16) + NEW arm ExtraTimedValue (`timed.words[0..4]` LE in index order — `payload_dword_mut` @0xC → `&mut words[0]` pins word 0 as the first payload dword) | W2 — preserved |

Count check: RE-HOME = 5 (A) + 3 (A) + 4 (A*) + 3 (A*) = 15; STAY = 0; total 15 ✓.

## §Shape discipline — settled law, and the three live temptation flags
The re-home preserves each row's exact shape: G-H rows (R1/R10/R26) run the 3-step sequence (cast → base compare on the ORIGINAL argument → payload step); G-L rows (R27) run cast → payload ONLY. The helpers enforce this structurally — each wrapper names exactly one helper, and no helper delegates to another shape. Three substitutions are TEMPTING on int6 and FORBIDDEN:
- **F1 (R10): routing the byte rows through the landed `differs_from_kind_dword`.** Canon compares payload BYTE 0 only (`mov al,[this+0xc]; cmp al,[cast+0xc]; setne`, RA-SL4 §2); a dword compare diverges whenever bytes 1–3 differ with byte 0 equal. The new `differs_from_kind_byte` exists precisely to block this collapse; the ported byte test group discriminates it (payloads differing in every byte except byte 0 → false).
- **F2 (R26): float comparison or variant equality for the range rows.** Canon is a memcmp expansion (RA-SL4 §4): bit-exact over N bytes. int6 offers two wrong vehicles — `payload_float_at` / `differs_from_kind_float` (float equality: identical NaN bit patterns compare UNEQUAL, +0.0/−0.0 compare EQUAL — both opposite to memcmp) and the variants' derived `PartialEq` behind `is_not_equal` (same float divergences, and additionally no cast/base steps at all). The range compare must go through `payload_byte_range`'s LE bit bytes ONLY. New pin test 21 (§Test plan) discriminates both substitutions.
- **F3 (R27): routing the direct rows through `differs_from_kind_dword`.** The two helpers differ by exactly the base step; under the G-H shape a receiver whose own type byte differs from the kind returns DIFFERS where canon G-L can return EQUAL (payloads equal). The GIGM re-home settled this; the ported `every_direct_compare_sl4_ignores_receiver_type` test discriminates it.
- Carried (GH Q3 class): no SL-4 wrapper delegates to `is_not_equal` — it has no cast step and no base step, so it cannot express any of the three shapes.

## §RA weaknesses — preservation statements (for the re-home RA)
- **W1 (R1 cell-dword tests would also pass under a hypothetical float compare for the chosen values; NON-BLOCKING because the verdicts rest on RA-SL4's disassembly — full-dword `cmp`+`setne` at [±0xc] in all five rows — not on the tests) — PRESERVED IDENTICALLY.** The re-home reuses int6's landed `differs_from_kind_dword` (itself GH-RA-proven as a full-dword compare) and ports the same test values; the judgement's basis is model-independent binary evidence. The re-home introduces no float path anywhere near these rows (F2's ban is stated for R26 and applies a fortiori here). Does NOT re-open.
- **W2 (no test constructs a payload shorter than the compared range; NON-BLOCKING because short-payload behaviour is a property of the pre-existing model — canon reads raw memory, so there is no canon short-payload verdict to match) — PRESERVED, in typed form.** On int6 the boundary is stronger, not weaker: the byte rows' variants hold exactly the compared byte/dword fields, and each R26 variant's storage is exactly its N (24/20/16 — census above), so a "shorter payload" is inexpressible rather than merely untested. The judgement's reasoning transfers verbatim; the re-home RA confirms the three width equalities from the struct definitions. Does NOT re-open.
No other RA-SL4 disclosed items exist (the two R56 exclusions concern rows outside this slice; nothing in the re-home touches types 43/44).

---

## §Seams — complete specification for the implementation lane
Base: int6 @ b791dd7 (or the REHOME-SL3 cap stacked on it — §Interaction / §Slice plan). ONE file changes: crates/fo3_gamebryo_core/src/extra_data.rs. All additions additive; NO existing body, arm, struct, or test is modified (the two `payload_byte_at` arm insertions and the one new projection are pure additions to match/fn sets).

### New private helpers on `ExtraData` (w27 bodies verbatim in shape; `BsExtraData` → `ExtraData`, w27 `payload_byte(PAYLOAD_OFFSET + i)` → the int6 projections below)
```rust
fn differs_from_kind_byte(&self, other: Option<&ExtraData>, kind_type: u8) -> bool {
    let cast = match Self::cast_to_kind(other, kind_type) {
        Some(e) => e,
        None => return true,
    };
    if self.base_differs(other) {
        return true;
    }
    self.payload_byte_at(0xC) != cast.payload_byte_at(0xC)
}
fn differs_from_kind_bytes(&self, other: Option<&ExtraData>, kind_type: u8, byte_count: usize) -> bool {
    let cast = match Self::cast_to_kind(other, kind_type) {
        Some(e) => e,
        None => return true,
    };
    if self.base_differs(other) {
        return true;
    }
    self.payload_byte_range(0xC, byte_count) != cast.payload_byte_range(0xC, byte_count)
}
```
Reachability invariant (same as the landed helpers' Option-compare idiom, GH Q1 / GIGM N3): when the payload step is reached, the base step has passed, so `self.type_id() == other.type_id() == kind_type` — both entries ARE the kind variant, both projections are `Some` for the row's offset/count, and the `None == None` case is unreachable. The helpers deliberately keep the Option comparison rather than unwrapping, exactly as `differs_from_kind_dword` / `_direct` do.

### New projection on `ExtraData` (for R26 only)
```rust
pub fn payload_byte_range(&self, byte_offset: usize, byte_count: usize) -> Option<Vec<u8>>
```
Arms — all guarded `byte_offset == 0xC && byte_count <= CAP`, returning the variant's payload bytes in entry order, truncated to `byte_count`; every other variant/offset/count → None:
| variant (type) | CAP | byte sequence |
|---|---|---|
| ExtraStartingPosition (15) | 24 | `rotation[0..3]` then `position[0..3]`, each `f32::to_bits().to_le_bytes()` |
| ExtraPackageStartLocation (24) | 20 | `location.to_le_bytes()`, then `position[0..3]` bits LE, then `z_angle` bits LE |
| ExtraTimedValue (104) | 16 | `timed.words[0..4]`, each `to_le_bytes()`, in index order |
Do NOT arm `payload_byte_range` for any other variant, and do NOT add `payload_dword_at` / `payload_float_at` arms for these three variants as a substitute vehicle (F2; the alternative composition is recorded only as Q-ADJ-2's fallback).

### New arms in `payload_byte_at` (2, both @0xC)
| variant (type) | arm body |
|---|---|
| ExtraIntValue0E (14) | `Some(v.value as u8)` |
| ExtraByteValue4A (74) | `Some(v.value)` |
NO other new `payload_byte_at` arms (38/49 exist; 15/24/104 go through `payload_byte_range`, NOT byte arms — arming 60 per-byte offsets is not the design).
**S-pins (mandatory RA checks):** (1) ExtraIntValue0E.value ≡ the +0xC dword, so its low byte is canon's compared byte — provenance: the variant's own doc places `field_10` at +0x10 (so `value` is the +0xC field), corroborated by the SL12 R17 row standing on `ExtraIntValue0E::new(1)` as the canon ctor's +0xC store. (2) ExtraByteValue4A.value ≡ the +0xC byte (the type's single-byte class field). (3) `payload_byte_range` field ORDER per variant: StartingPosition rotation-then-position (struct doc: rotation @+0xC, position @+0x18); PackageStartLocation location→position→z_angle (struct doc's memcmp note); TimedValue words in index order (the `payload_dword_mut` @0xC → `words[0]` arm pins word 0; the save/load word surfaces corroborate the order).

### Wrappers (15, w27 names verbatim, on `ExtraData`)
- R1 via `differs_from_kind_dword`: `differs_from_cell_music_type` (7), `differs_from_cell_acoustic_space` (129), `differs_from_cell_climate` (8), `differs_from_cell_image_space` (89), `differs_from_cell_water_type` (3).
- R10 via `differs_from_kind_byte`: `differs_from_action` (14), `differs_from_uses` (38), `differs_from_hot_key` (74), `differs_from_seed` (49).
- R27 via `differs_from_kind_dword_direct`: `differs_from_x_target` (68), `differs_from_emittance_source` (103), `differs_from_multi_bound_ref` (99).
- R26 via `differs_from_kind_bytes`: `differs_from_starting_position` (15, 24), `differs_from_package_start_location` (24, 20), `differs_from_radio_data` (104, 16).
Do NOT create: any `differs_from_*` for types 43/44 (R56 — excluded upstream, helpers dereference pointed structs; nothing in this re-home changes that), any set/store arm, any `new_for_type_*`. Do NOT modify `cast_to_kind`, `base_differs`, `differs_from_kind_dword`, `differs_from_kind_float`, `differs_from_kind_dword_direct`, `payload_dword_at`, `payload_float_at`, `is_not_equal`, or any existing body/arm/test.

### Test plan (new module `sl4_rehome_tests`, in-file child module; planting through variant construction + `add`; flag-surgery only where a ported test's substance requires it, per GA/GBGC sanction)
Ported from w27 @ 93d81b4's SL-4 tests (20), adapted to typed construction (expected values unchanged; the receiver-type cases plant an existing non-kind variant — e.g. ExtraCount, type 36 — per the GIGM adaptation, since int6 has no synthetic wrong-kind entry):
1. `cell_dword_compare_table_covers_every_row` + `every_cell_dword_compare_matches_on_equal_payload` + `every_cell_dword_compare_differs_on_unequal_payload` (incl. the sign-bit-only case) + `every_cell_dword_compare_differs_when_other_absent_or_wrong_kind` + `every_cell_dword_compare_differs_when_receiver_type_differs` — R1 ×5 tests.
2. `byte_compare_table_covers_every_row` + `every_byte_compare_ignores_all_but_the_first_byte` (THE F1 discriminator) + `every_byte_compare_differs_on_unequal_first_byte` + `every_byte_compare_differs_when_other_absent_or_wrong_kind` + `every_byte_compare_differs_when_receiver_type_differs` — R10 ×5 tests.
3. `bytes_compare_table_covers_every_row` + `every_bytes_compare_matches_on_equal_range` (incl. range-exterior divergence — on int6 the variants have no exterior bytes, so this case reduces to: full-payload equality → false; the exterior-discrimination substance is carried by pin 21 and the first/last-byte test) + `every_bytes_compare_differs_on_first_and_last_byte_of_range` (byte 0 and byte N−1 per row — for float-field rows, flip the low bit of the first field's bits and the high bit of the last field's bits) + `every_bytes_compare_differs_when_other_absent_or_wrong_kind` + `every_bytes_compare_differs_when_receiver_type_differs` — R26 ×5 tests.
4. `direct_compare_sl4_table_covers_every_row` + `every_direct_compare_sl4_matches_on_equal_payload` + `every_direct_compare_sl4_differs_on_unequal_payload` + `every_direct_compare_sl4_differs_when_cast_fails` + `every_direct_compare_sl4_ignores_receiver_type` (THE F3 discriminator) — R27 ×5 tests.
New pins the re-home itself needs (2):
21. `range_compare_is_bit_exact_not_float` (NEW, THE F2 discriminator) — for each R26 row: two entries differing ONLY in a float field's zero sign (+0.0 vs −0.0 bits) → differs == true (a float-compare implementation returns false and FAILS); two entries carrying the IDENTICAL NaN bit pattern in a float field (for type 104: a word of 0x7FC0_0000) → differs == false (a float-compare implementation returns true and FAILS).
22. `byte_range_projection_covers_exactly_the_three_range_variants` (NEW) — `payload_byte_range(0xC, N)` returns Some of length N (24/20/16) with the planted bit patterns in entry order for the three variants; returns None for a non-range variant (e.g. ExtraCount), for byte_count > CAP, and for a wrong offset; and `payload_byte_at(0xC)` stays None for types 15/24/104 (pins that the range rows were NOT armed through the byte projection).
Expected totals: fo3_gamebryo_core scoped run = baseline at the impl base (139 @ b791dd7, INT-20-measured; 147 if stacked on the REHOME-SL3 cap) + 22 new tests, 0 failed.

### Fresh RA scope (required before flips re-point)
Re-derive the 15 rows' traces from the exe (RA-SL4's table is expected values, not inherited proof — incl. the R10 byte form, the R26 N values 24/20/16 and memcmp semantics, and the R27 no-base-step ruling); element-audit: the 2 new `payload_byte_at` arms and the 3 `payload_byte_range` arms against the S-pins (field identity + field order + LE bit order); the 2 new helpers for exact shape (byte helper reads byte 0 ONLY through the projection; bytes helper compares the full range and nothing outside it); structural confirmation that F1/F2/F3 substitutions are absent (byte wrappers call the byte helper, range wrappers call the bytes helper over the range projection, direct wrappers call the direct helper, dword wrappers call the dword helper — and no wrapper touches `payload_float_at`, `differs_from_kind_float`, or `is_not_equal`); the no-existing-reader re-confirmation for the newly-armed types 14/74 in `payload_byte_at`; and confirmation that W1/W2 stand unchanged (§RA weaknesses).

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 15 rows listed in S2-REHOME-SL4-ANALYSIS-STATUS.md (ledger-S001 lines 217, 219, 221, 223, 227, 674, 690, 707, 723, 725, 727, 762, 764, 766, 790) now stand on commit <REHOME-SL4 commit> (branch <impl branch>, based on int6 post-INT-20 HEAD <measured at dispatch>), with evidence chain S2-REHOME-SL4-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent re-audit) + <CK status> + <batch status> (PC snapshot build/test PASS), superseding commit 93d81b4520641c250ee3bb93d22d1270db415df1 on port/s2-w27 as the evidence basis for those rows. No ledger edits were made by the analysis lane."
(Count check: re-pointed lines = 217, 219, 221, 223, 227, 674, 690, 707, 723, 725, 727, 762, 764, 766, 790 = 15 ✓. Lines 686/688 (R56) are not in scope and keep whatever basis they had — unimplemented, per RA-SL4's confirmed exclusions.)

---

## §Interaction with the concurrent REHOME-SL3-IMPL lane (w39, in flight at analysis time)
REHOME-SL3-IMPL (status read this lane) is adding, on branch port/s2-w39 off the SAME base b791dd7: 12 `set_payload_dword_at` arms (types 7/129/8/89/33/34/12/120/121/97/66/61), 6 private `set_or_remove_*` helpers, 16 list wrappers, and the `sl3_rehome_tests` module (+8 tests).
- **Name collisions: NONE.** SL-4 adds `differs_from_kind_byte`, `differs_from_kind_bytes`, `payload_byte_range`, 2 `payload_byte_at` arms, 15 `ExtraData` wrappers, module `sl4_rehome_tests` — disjoint from every SL3-IMPL name, fn, and arm set (SL3 touches `set_payload_dword_at`; SL-4 never does).
- **Shared variants, disjoint surfaces:** types 7/129/8/89 appear in both slices (SL3's R8 mutators, SL-4's R1 compares) but in different functions (`set_payload_dword_at` arms vs `differs_from_*` wrappers) — no textual or semantic interference; neither slice's RA scope overlaps the other's elements.
- **Merge-shape note:** if both lanes branch off b791dd7 independently, the eventual integration repeats INT-20's known pattern — additive blocks at shared anchors plus two test modules appended at EOF can interleave add/add; INT-20 resolved exactly this mechanically (verbatim module reconstruction + multiset audit). Stacking SL-4 on the SL3 cap (§Slice plan) avoids the interleave entirely and is the recommended order.

## Seams (all NON-BLOCKING unless stated)
- **S1 Name traps — key everything by TYPE BYTE.** Type 104's variant is `ExtraTimedValue` (canon kind ExtraRadioData — the wrapper keeps w27's/canon's name `differs_from_radio_data`; do NOT "correct" it to a timed-value name). Type 14's variant is `ExtraIntValue0E` (canon ExtraAction); type 74's is `ExtraByteValue4A`; type 99's is `ExtraDataValue63` (hex 0x63 = 99); type 68's `ExtraDataValue44`, type 103's `ExtraDataValue67`, type 129's `ExtraDataValue81`, type 3's `ExtraDataValue03` — all hex-suffixed, all correct as-is. Standing trap carried: int6's names for types 37/48 are swapped vs canon RTTI (not in this slice; noted because the census keys on bytes throughout). Also noted, NOT this slice's concern: `TimedValueData::field_at_0c` returns `words[3]` despite its name — an existing int6 surface the range projection does not use (it reads `words` in index order, S-pin 3). NON-BLOCKING; RA re-verifies arms by type byte.
- **S2 Cast = exact type-byte equality (carried, GH S1).** All 15 cast kinds are leaf classes (RA-SL4 ctor-store derivation); int6's closed enum makes a derived-class argument inexpressible; census proves one variant per type byte for all 15 types. NON-BLOCKING.
- **S3 Presence width 18 vs 21 (latent debt, carried).** Widest type in slice: 129 (flag byte 16 — inside the stored 18). The compares never touch presence directly (they are entry methods; list lookup is the caller's concern, exactly as on w27). NON-BLOCKING; debt stays recorded against future save/load rows only.
- **S4 Alloc/SEH (carried).** The compare bodies allocate nothing and their canon frames guard no destructor-bearing local (RA-SL4 element set); nothing to model on either basis. NON-BLOCKING.

## Questions for coordinator adjudication (named as such)
- **Q-ADJ-1 (stacking order — sequencing only).** Analysis recommendation: dispatch REHOME-SL4-IMPL stacked on the REHOME-SL3 cap if that cap has landed (or is committed on w39) when the impl lane starts — base then measures 147 and the EOF test-module interleave at integration disappears. If SL3 has not landed, branching off b791dd7 (baseline 139) is equally sound; the slices are name- and surface-disjoint (§Interaction) and the merge cost is the known INT-20 mechanical pattern. No analysis content changes either way.
- **Q-ADJ-2 (R26 vehicle — one-line confirmation).** The spec (§Seams) introduces ONE new projection, `payload_byte_range`, confined to the 3 range variants, so no existing projection's arm set changes for types 15/24/104. The recorded alternative — 15 new `payload_dword_at` arms (ExtraStartingPosition ×6 via `to_bits`, ExtraPackageStartLocation ×5, ExtraTimedValue ×4 over `timed.words`) with the bytes helper composed as a dword loop over `payload_dword_at(0xC + 4i)` — is observably identical for N ∈ {24, 20, 16} (all divisible by 4; RA-SL4 §4: differs ⟺ any in-range byte differs ⟺ any in-range dword differs), but it widens `payload_dword_at` for three types and thereby enlarges the fresh RA's no-existing-reader re-confirmation. Analysis recommendation: keep the spec'd `payload_byte_range`; the alternative is named only so the coordinator can overrule in one line.

## Slice plan (for the re-home implementation lane — no further design decisions needed, modulo Q-ADJ-1/Q-ADJ-2)
- **Worktree base:** post-INT-20 int6 HEAD b791dd75a703ed2d7c824ec37639e5a94908c534 — or, per Q-ADJ-1, the REHOME-SL3 cap commit stacked on it if landed first; the impl lane MEASURES the actual HEAD/blob at dispatch (expected extra_data.rs blob 21c1dced… at b791dd7; if stacked, verify the merged file contains `sl3_rehome_tests` and that none of §Seams' "absent name" census facts changed). New worktree as a LOCAL clone of A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator assigns), git identity set immediately.
- **Measured-at-dispatch crate baseline:** fo3_gamebryo_core = **139 passed / 0 failed** at b791dd7 (INT-20 PC smoke, recorded in S2-INT-20-STATUS.md); if stacked on the SL3 cap, expected 147 (139 + 8) — the impl lane re-measures at its actual base before editing and records the number.
- **Changes:** ONE file, crates/fo3_gamebryo_core/src/extra_data.rs: 2 new private helpers + 1 new projection (3 arms) + 2 new `payload_byte_at` arms + 15 wrappers (§Seams) + the `sl4_rehome_tests` module (22 tests). Pure insertions; no existing body/arm/struct/test modified.
- **Expected test delta:** +22 (crate total = measured baseline → expected 161 off b791dd7, or 169 stacked on the SL3 cap; 0 failed).
- **New-test naming:** module `sl4_rehome_tests`; ported tests keep the w27 SL-4 names (`cell_dword_*`, `byte_*`, `bytes_*`, `direct_compare_sl4_*`) + the two new pins (`range_compare_is_bit_exact_not_float`, `byte_range_projection_covers_exactly_the_three_range_variants`).
- **Build/test:** scoped PC only — `cargo check -p fo3_gamebryo_core` + `cargo test -p fo3_gamebryo_core` (private CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless). Record the baseline crate total at the base before editing.
- **Commit:** local only, no push, no ledger edits, no flips. Then: fresh RA (scope in §Seams) → CK → batch lane re-points per the statement above (15 rows).

## Stage log
- [x] Stage 0: early status written; inputs read (SL-4 impl + RA records; SL3/GIGM/SL12 precedents; INT-20 + REHOME-SL3-IMPL statuses for base composition and the in-flight interaction).
- [x] Stage 1: int6 @ b791dd7 + w27 @ 93d81b4 fetched via PC git show → A:\tmp staging → scp (inline quoted options, explicit file paths); SHA-256 verified equal on both sides (w27 hash == impl lane's recorded pre-build hash); git blob IDs cross-checked on PC.
- [x] Stage 2: census over the b791dd7 file — all 4 helper forms checked (dword ✓ landed, direct ✓ landed, byte ✗ new, bytes ✗ new), all projection arms enumerated brace-matched, all 15 variants/shapes read, wrapper-name collision census (none), SL3-IMPL interaction analysed (no collisions; shared variants in disjoint fns).
- [x] Stage 3: per-row classification complete: 15 RE-HOME (8 class A, 7 class A*) / 0 STAY; shape-discipline flags F1–F3 stated; W1/W2 preservation stated per group.
- [x] Stage 4: seam specs (2 helpers, 1 projection ×3 arms, 2 byte arms, 15 wrappers, 3 S-pins), test plan (20 ported + 2 new pins = +22), RA scope, re-point statement, 4 seams, 2 adjudication questions, slice plan — deliverable complete.
