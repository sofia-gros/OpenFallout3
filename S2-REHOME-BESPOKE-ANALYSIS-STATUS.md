# S2-REHOME-BESPOKE-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-BESPOKE-ANALYSIS (VM-side, analysis only — no code or ledger edits)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-bespoke-analysis/ (b1_extra.diff, b2_extra.diff, b1_flag.diff, b2_flag.diff — PC git diffs of the w27 bespoke commits)

## VERDICT: RE-HOME 48 of 50 rows; STAY 2

- **extra_data: RE-HOME 13 / STAY 2.** BESPOKE-1: 8 of 9 (L353 STAY). BESPOKE-2: 5 of 6 (L408 STAY; L304 is a zero-code DEDUPE — int6 already carries the identical body as `ExtraDataList::is_worn`).
- **flag_predicates: RE-HOME 35 of 35** (16 + 19), all class A additive new-owner/new-method form into int6's existing `flag_predicates.rs` (SL-7 verbatim + SL-8 extension, 846 lines @ b88070e). Zero identifier collisions, zero duplicate surface (census §3).
- Both STAYs are the SL-12 no-storage class (a defined payload position has no storage on int6's variant), NOT trace disagreements: the w27 flips stand, on w27 bases 1cf82d9 (L353) / 003a1bc (L408).

## §1 int6 model inventory @ b88070e (evidence)

- HEAD verified on PC: `b88070eb91759a9927490ba3914f0c487952ea3a`, tree carries flag_predicates.rs + tes_form.rs as briefed.
- extra_data.rs: enum `ExtraData` (w27's `BsExtraData`), list `ExtraDataList` with `get_by_type` @262 (presence bit first, then never-populated cache, then head-to-tail scan), `get_by_type_mut` @276, `remove_by_type` @251 (ungated; clears presence bit afterwards), `has_type` @220 (reads the presence bitmap directly: index `type>>3`, bit `type%8`).
- Projection helpers on `ExtraData`: `payload_dword_at` @2172, `payload_float_at` (~@2280, incl. `ExtraFloatValue54 @0x14`), `payload_dword_mut` (~@2320s, few arms), `set_payload_dword_at` @2321, `payload_byte_at` @2391 (arms: ExtraByteValue26/31 @0xC, ExtraIntValue0E @0xC, ExtraByteValue4A @0xC, ExtraDataValue50 @0xD only, ExtraEnableParentRef @0x10), `payload_dword_ref` @~2478 (arms: ExtraPackageStartLocation @0xC, ExtraDataValue7E @0xC only), `set_payload_byte_at` @2493 (incl. ExtraEnableParentRef @0x10), `set_payload_float_at` @~2510 (arms: ExtraRadius/ExtraRadiation @0xC only).
- List-level shared helpers (the re-homed slices' conventions): `byte_bit_or_zero(data_type, byte_offset, shift)` @6469 — identical signature/semantics to w27's; `field_ref_shared_or_none` @6448; `set_field_dword` / `set_field_byte`; `remove_by_type_if_present` (gated — distinct from `remove_by_type`); existing wrappers `flag_bit_1_for_type_55` @6478 / `flag_bit_2_for_type_55` @6483 (both `byte_bit_or_zero(55, 0x10, ·)`), `set_field_for_type_13_at_dword_1` @~6500, `set_byte_for_type_55_at_byte_4` @6531, `float_field_or(84, 0x14, …)` @6357, `byte_field_or(80, 0xD, 0xFF)` @6409 (a different row — byte at 0xD, not 0xC).
- **`base_differs` visibility (brief's question): int6's is PRIVATE** — `fn base_differs` @2696 on `ExtraData`, body element-identical to w27's (None→true; else `type_id() !=`). BESPOKE-1's publication move replays exactly: one line, `fn`→`pub fn`, at extra_data.rs:2696.
- Type/variant map for the bespoke types (decimal ledger type → int6 variant): 13 ExtraScript (set arm @0x10 exists), 14 ExtraIntValue0E (byte arm @0xC), 26 ExtraValue (dword read arm @0xC; NO set arm), 36 ExtraPackage (dword @0xC = package_data), 55 ExtraEnableParentRef (byte @0x10 read+set arms), 58 ExtraDataValue3A (dword read arm @0xC; NO dword_ref arm), 74 ExtraByteValue4A (byte arm @0xC), 80 ExtraDataValue50 (**only field_0d @0xD held**), 83 ExtraObject53 (**unit struct**), 84 ExtraFloatValue54 (float storage @0x14; NO set_float arm @0x14), 128 unit marker (ctor `new_for_type_128` @3158), 22/23 ExtraWorn/ExtraWornLeft.

## §2 Per-row table — extra_data (15)

Class: A = wrapper on existing int6 helpers/arms; B = wrapper + one new additive arm on an existing variant (storage already held); D = dedupe (already on int6, zero new code); X = STAY.

| line | VA | slice | class | int6 placement |
|---|---|---|---|---|
| 258 | 0x40a130 | B1 | A | Publish `ExtraData::base_differs` @2696 (`fn`→`pub fn`); body already identical. Test adapted to int6 entry ctors. |
| 507 | 0x40e720 | B1 | A | New wrapper `ExtraDataList::has_entry_for_type_128` = `get_by_type(128).is_some()` (variant + ctor @3158 exist). |
| 335 | 0x40b940 | B1 | A | Wrapper `clear_field_for_type_13_at_dword_1` = existing `set_field_for_type_13_at_dword_1(0)` @~6500 (ExtraScript set arm @0x10 exists in `set_payload_dword_at`). |
| 291 | 0x40ac80 | B1 | A | Wrapper `word_for_type_36_at_word_0`: `get_by_type(36)` → `payload_dword_at(0xC)` (ExtraPackage arm) as u16 as i16; None→1. |
| 344 | 0x40bad0 | B1 | A | Wrapper `byte_for_type_14_at_byte_0_or_one`: ExtraIntValue0E `payload_byte_at(0xC)` as u32; None→1. |
| 353 | 0x40bc00 | B1 | **X STAY** | §STAY-1 |
| 385 | 0x40c510 | B1 | A | Wrapper `flag_bit_0_for_type_55` = `byte_bit_or_zero(55, 0x10, 0)` @6469 — sits beside existing bit_1/bit_2 wrappers @6478/6483. |
| 372 | 0x40bf80 | B1 | B | Wrapper `clear_field_for_type_26_at_dword_0_if_matches` (read via `field_for_type_26_at_dword_0` @6073, clear via set) + ONE new arm in `set_payload_dword_at`: `ExtraValue @0xC => v.value = value` (storage held; read arm exists). |
| 411 | 0x40cc00 | B1 | B | Wrapper `set_float_for_type_84_at_dword_2_returning_entry` -> `Option<&mut ExtraData>` via `get_by_type_mut(84)` + ONE new arm in `set_payload_float_at`: `ExtraFloatValue54 @0x14 => v.value = value` (storage held; read side `payload_float_at @0x14` + `float_field_or(84, 0x14)` @6357). |
| 337 | 0x40b970 | B2 | A | Wrapper `remove_type_23_if_enabled_else_type_22`: branch → `remove_by_type(0x17)` / `remove_by_type(0x16)` @251. **Must call the ungated `remove_by_type`, NOT `remove_by_type_if_present`** (canon 0x40a3f0 seam clears the presence flag regardless of presence; int6 `remove_by_type` doc matches). |
| 304 | 0x40aed0 | B2 | **D** | **Already on int6**: `ExtraDataList::is_worn(worn_left)` @348 — `has_type(0x17)` / `has_type(0x16) \|\| has_type(0x17)`, and `has_type` @220 reads the presence bitmap directly (byte 2 = index 2, types 22/23 = bits 6/7), evaluation order bit6-then-bit7 in the non-left case identical to canon. Zero new code; re-point only, +1 adapted test (is_worn has no dedicated test on int6 today). |
| 386 | 0x40c530 | B2 | A | Wrapper `set_bit_0_for_type_55_at_byte_4`: read `payload_byte_at(0x10)` (ExtraEnableParentRef arm), RMW bit 0, store via existing `set_byte_for_type_55_at_byte_4` @6531 / `set_payload_byte_at @0x10` arm. |
| 408 | 0x40cb10 | B2 | **X STAY** | §STAY-2 |
| 482 | 0x40e260 | B2 | A | Wrapper `byte_for_type_74_at_byte_0_or_ff`: ExtraByteValue4A `payload_byte_at(0xC)`; None→0xFF. |
| 393 | 0x40c6b0 | B2 | B | Wrapper `field_address_for_type_58_at_dword_0` = existing helper `field_ref_shared_or_none(58, 0xC)` @6448 + ONE new arm in `payload_dword_ref`: `ExtraDataValue3A @0xC => &v.value` (storage held; `payload_dword_at` arm exists). Same form as int6's type-24/126 wrappers @6455/6460. |

## §3 Per-row table — flag_predicates (35), all class A

Target for every row: new owner struct / free fn in int6 `crates/fo3_gamebryo_core/src/flag_predicates.rs`, carried in w27 form (owner + method names from the GEN records, verified in the diffs in scratch). Collision census @ b88070e (git grep over all crates for every bespoke identifier): **zero hits** for all names below in fo3_gamebryo_core; the only tree-wide hit is `TextHolder` in **fo3_esm** (animation_state.rs:304 — different crate, no import; module-local name, ruled out as in SL-7's census). Existing int6 owners (DwordFlagSet, InvertedFlagByteBc/A0, ByteFlagAt80, ByteFlagsAt28, CounterAtAc/A8, ChainItem/NodeChain, ChainedFlagRef) share no name, method-on-same-type, or trait surface with any bespoke addition. Method names that repeat across bespoke structs (`swap_all_bytes` ×3, `fields()`, `new`) live in separate impl blocks — no conflict, exactly as the w27 file already compiles.

| line | VA | slice | int6 target (struct :: method) |
|---|---|---|---|
| 18 | 0x4017f0 | B1 | FlagByteAtA::bit_0 |
| 290 | 0x40ac70 | B1 | FlagByteAtD::bit_7 |
| 438 | 0x40d2c0 | B1 | FlagByteAtD::bit_6 (same owner as L290 — binary-confirmed shared +0xD) |
| 303 | 0x40aec0 | B1 | FlagByteAtB::bit_7 |
| 305 | 0x40af00 | B1 | FlagByteAtF::bit_6 |
| 54 | 0x402260 | B1 | FarFieldPresence::is_present |
| 798 | 0x41eb40 | B1 | DwordAtC::differs_from |
| 161 | 0x405d00 | B1 | ByteSwappedDwordAt9C::swap_bytes |
| 252 | 0x409fa0 | B1 | FourWordDigest::swap_all_bytes |
| 128 | 0x4049d0 | B1 | FlagDwordAt58::bits_25_and_26 |
| 673 | 0x41cb90 | B1 | WordFlagsAtC::bit |
| 143 | 0x4054a0 | B1 | TimedRecordFields::reset_with_leading_two |
| 193 | 0x408b20 | B1 | TimedRecordFields::reset_with_single_pending (same owner as L143 — binary-confirmed shared layout) |
| 206 | 0x408e30 | B1 | UnitScaleTriple::new_unit_scale |
| 27 | 0x4018e0 | B1 | TextHolder::text_or_empty (fo3_esm name twin — see above, non-blocking) |
| 678 | 0x41cd30 | B1 | PendingFlag::set_enabled |
| 50 | 0x402180 | B2 | LinkedRecordDword::read_linked_dword |
| 124 | 0x404670 | B2 | TableIndexedRecord::table_first_dword (over new RecordTypeTable) |
| 36 | 0x401db0 | B2 | RecordTypeTable::claim_entry_second_dword |
| 43 | 0x401f10 | B2 | LinkedTypeValue::value_if_type_enabled (over RecordTypeTable) |
| 6 | 0x4010e0 | B2 | InitialRecordFields::reset_to_initial |
| 154 | 0x405a00 | B2 | ResettableState::reset_state |
| 41 | 0x401eb0 | B2 | free fn value_or_shared_fallback (+ FloatValueHolder / SharedFloatFallback) |
| 257 | 0x40a110 | B2 | GlobalFlagWord::bit_2 |
| 517 | 0x40ead0 | B2 | PairListHead::pair_is_empty |
| 243 | 0x409c70 | B2 | PairFieldTarget::copy_pair_and_set_flags |
| 755 | 0x41df40 | B2 | StateCode::code |
| 57 | 0x402310 | B2 | PayloadReference::payload_or_zero |
| 199 | 0x408cc0 | B2 | SwappableTriple::swap_all_bytes |
| 14 | 0x401650 | B2 | SwappableHeaderWords::swap_all_bytes |
| 210 | 0x408ff0 | B2 | TripleFieldSet::copy_from |
| 101 | 0x403840 | B2 | free fn item_at_index (+ IndexedItemList) |
| 671 | 0x41cb30 | B2 | WordArrayAt4C::word_for_param |
| 211 | 0x409010 | B2 | IdleCheckFields::is_idle |
| 44 | 0x401f30 | B2 | free fn floor_to_float (+ private helper truncating_float_to_int) — see §5 R12 note |

**Dedupe check (brief's question):** no BESPOKE flag function already exists on int6 under the SL-7/SL-8 re-homes — every bespoke identifier greps zero on the int6 lineage. Two near-misses distinguished, neither a duplicate row: (i) SwappableTriple (L199, dwords +0x34/+0x38/+0x3C) and TimedRecordFields (L143/L193, same offsets + flag byte +0x40) are distinct canon VAs/owners and were distinct structs on w27 — carry both verbatim, do not merge; (ii) SwappableHeaderWords (L14, +0xB8/+0xC0/+0xC4/+0xC8, skipping +0xBC) overlaps InitialRecordFields' layout (L6) — again distinct VAs, carry both.

## §4 STAY rows — precise reasons

- **§STAY-1 — L353 0x40bc00 (type 80, payload byte 0 at +0xC, default 0).** int6's type-0x50 variant `ExtraDataValue50` holds exactly one field, `field_0d` (the byte at +0xD, behind the flipped `byte_field_or(80, 0xD, 0xFF)` row @6409). The byte at +0xC has **no storage**: `payload_byte_at` has no DataValue50 @0xC arm and `payload_dword_at` has no DataValue50 arm at all, so any wrapper would return the default 0 for a present entry whose +0xC byte is nonzero — observably wrong. This is the SL-12 §STAY-2 / G-D vehicle-exclusion class. Unblock (coordinator decision, NOT this re-home): add a +0xC field to ExtraDataValue50 — a model change touching its ctor, its `is_not_equal` arm (currently compares the whole struct) and the planted-entry test tables behind already-flipped rows. Row stays on w27 basis 1cf82d9.
- **§STAY-2 — L408 0x40cb10 (type 83, payload byte 8 at +0x14 bit 0).** Type 83 (0x53) on int6 is `ExtraObject53`, a **unit struct** ("keyed-map object; its map operations live in another unit") with no payload storage whatsoever; no int6 helper anywhere references type 83. `byte_bit_or_zero(83, 0x14, 0)` would read `payload_byte_at` → None → 0 for every present entry — observably wrong. Same class as SL-12 §STAY-4 (unit variant vs a defined payload read; the G-D line-405 precedent). Unblock: give ExtraObject53 payload storage (model change; its `is_not_equal` arm is currently constant false, so the change is audited surface). Row stays on w27 basis 003a1bc.

## §5 R12 note — BESPOKE-2 L44 0x401f30 (precise)

L44 re-homes as free fns `floor_to_float` / `truncating_float_to_int` in flag_predicates.rs. Per RA-BESPOKE-2: 0x401f30 is the R12 chain's third callee in identity only — in the binary, 0x402710 does **not call** 0x401f30; it **inlines** the identical floor sequence (call 0xC00690, fcomp vs 0xDB38B0, conditional fsub of 0xDB38A8). Consequences, stated exactly: (1) this re-home removes 0x401f30 from the chain's blocker list as a standalone row (it was already flipped on its own BESPOKE-2 basis); (2) it does **NOT** unblock the R12 trio (ledger lines 13 / 146 / 160) — **0x4036d0 (chain-sum) and 0x402710 (per-node) remain unimplemented on both trees**, and 0x402710's inlined post-process is an element of 0x402710's own body, not discharged by 0x401f30 existing; (3) the trio remains unimplemented and unflipped, unchanged by this re-home.

## §6 Disclosure re-judgements for the future RA (D-SL5-1 style)

1. **Lookup seam (callee 0x40a4c0, ledger L266, still 未実装) — PRESERVED, form re-pointed.** On int6 the seam is `get_by_type`/`get_by_type_mut` @262/276: presence-bit gate first, then the never-populated cache, then scan. The RA must re-judge the 12 lookup-dependent extra rows against THIS body (in particular the presence-gate behaviour the w27 tests plant by clearing flag bits), not inherit RA-BESPOKE-1/2's judgement of w27's `get_extra_data`.
2. **L304 worn — disclosure INVERTS (improves).** On w27, reading the presence byte directly was a bespoke modelled method standing against the trace's HasExtraData phrasing (RA-B2 ruling 2). On int6 the direct presence-bitmap read is the model's own standing convention (`has_type` @220, `is_worn` @348) — the row needs no bespoke justification at all. NON-BLOCKING; RA re-verifies only the index math (byte 2, bits 6/7) and the bit6-before-bit7 order.
3. **L258 publication — PRESERVED, receiver renamed.** w27 published `BsExtraData::base_differs`; int6 publishes `ExtraData::base_differs` @2696. Same one-line visibility change, same body (`type_id()` inequality); existing private users (the differs_from_kind_* family @2712+) are unaffected, as RA-BESPOKE-1 verified for w27.
4. **L393 / L411 return forms — PRESERVED, now int6-native conventions.** L393's `Option<&u32>` is produced by int6's own landed helper `field_ref_shared_or_none` (already the basis of flipped type-24/126 rows), and L411's `Option<&mut ExtraData>` matches the seam form RA-BESPOKE-1 judged. Stronger footing than on w27; still seam disclosures, re-noted by the RA.
5. **L337 remove seam — NEW pin for the RA.** int6 has both the ungated `remove_by_type` and the gated `remove_by_type_if_present`; the wrapper must use the ungated one (canon 0x40a3f0 clears the presence flag regardless of presence). A gated implementation would pass the simple tests and fail the flag-set-but-absent plant — the RA must check the w27 test's discriminating cases are carried (they are, in the adapted test set).
6. **Flag layout-only owners — PRESERVED IDENTICALLY** (all 35 rows): minimal structs holding the binary-verified fields, no class identity claimed, exactly the SL-7 D-SL7-3 convention already standing on int6. The one new wrinkle: BESPOKE-1's `TextHolder` shares a name with fo3_esm's unrelated `TextHolder` — different crate, no import path; RA re-notes it as a ruled-out collision, non-blocking.
7. **BESPOKE-2's binary-over-trace rulings carry unchanged** (tail-stub 0xC24B70 for L6/L154; entry-dword-2 bit 1 for L43; inline bswaps for L199; _ftol truncation semantics for L44) — they are properties of the exe, tree-independent; the RA re-derives them from the bytes as usual, in particular L44's NaN/out-of-range → −2147483648.0 behaviour, which a saturating Rust `as` would fail.

## §7 Slice plan / recommendation

- **Split into TWO impl slices** (recommended over one combined slice): **REHOME-BESPOKE-XD** (extra_data, 13 rows: 12 new wrappers + L258 publication + 3 new arms, +13 tests) and **REHOME-BESPOKE-FP** (flag_predicates, 35 rows, verbatim owner carry, +33 tests). Rationale: disjoint files, disjoint RA surfaces (XD needs arm-level audit of the 3 new arms + the L337 gate pin; FP is a verbatim-carry port audit in the SL-7/SL-8 shape), they can run in parallel worktrees and integrate independently; neither blocks the other. L304 rides the XD slice as a test-only addition (+1 of its 13 tests, zero code).
- **Worktree base (both slices):** a fresh **LOCAL clone** of int6 @ **b88070eb91759a9927490ba3914f0c487952ea3a** (`git clone --local` from A:\Project\openfo3-int6, origin re-pointed, git identity set immediately — never a network clone), new branch port/s2-wNN (coordinator assigns). Verify before editing: HEAD == b88070e, flag_predicates.rs present, no bespoke identifiers present.
- **Expected test delta:** baseline fo3_gamebryo_core @ b88070e = **213** (brief-given; consistent with 189 post-INT-22 + 10 SL-8 + 14 SL-9). XD: +13 → 226. FP: +33 → 246 if run alone. **All RE-HOME rows landed: 213 + 46 = 259 passed / 0 failed** (extra tests: B1 8 of 9 — L353's excluded; B2 5 of 6 — L408's excluded; flag tests: B1 14 + B2 19 = 33). The 2 STAY rows contribute no tests.
- **Snapshot tripwire for the re-point batch:** the batch's PC snapshot run on the integrated int6 tree must show `cargo test -p fo3_gamebryo_core` = **259 passed / 0 failed** exactly (any other total = the re-point does not proceed), the impl commits' diffs confined to extra_data.rs (XD) and flag_predicates.rs (FP) with no existing body/arm/struct/test modified except the single `fn`→`pub fn` line @2696, and ledger-S001's 合格 total unchanged (basis re-point only: 48 rows move w27→int6; L353 stays on 1cf82d9, L408 stays on 003a1bc).

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 48 rows listed in S2-REHOME-BESPOKE-ANALYSIS-STATUS.md (ledger-S001 lines 6, 14, 18, 27, 36, 41, 43, 44, 50, 54, 57, 101, 124, 128, 143, 154, 161, 193, 199, 206, 210, 211, 243, 252, 257, 258, 291, 290, 303, 304, 305, 335, 337, 344, 372, 385, 386, 393, 411, 438, 482, 507, 517, 671, 673, 678, 755, 798) now stand on commits <REHOME-BESPOKE-XD commit> and <REHOME-BESPOKE-FP commit> (branches <impl branches>, based on int6 b88070eb91759a9927490ba3914f0c487952ea3a), with evidence chain S2-REHOME-BESPOKE-ANALYSIS-STATUS.md + <impl statuses> + <RA status> (independent re-audit) + <CK status> + <batch status> (PC snapshot build/test PASS, fo3_gamebryo_core 259/0), superseding commits 1cf82d9 (BESPOKE-1) and 003a1bc (BESPOKE-2) on port/s2-w27 as the evidence basis for those rows. Ledger-S001 lines 353 (type 80 byte at +0xC — no storage on ExtraDataValue50) and 408 (type 83 byte at +0x14 — ExtraObject53 is a unit variant) are NOT re-pointed; their flips remain on the w27 bases (1cf82d9 for line 353; 003a1bc for line 408), exclusions justified in this analysis (§STAY-1/§STAY-2). No ledger edits were made by the analysis lane."
(Count check: re-pointed lines listed = 48 ✓ — 13 extra_data incl. dedupe L304, 35 flag_predicates.)

## Stage log
- [x] Stage 0: early status written; BESPOKE-1/2 GEN+RA records and SL-7/SL-8/SL-12 re-home analyses read.
- [x] Stage 1: int6 census @ b88070e via PC git (HEAD verified; extra_data helper/arm inventory §1; flag_predicates owner inventory; all-crate identifier grep for every bespoke name — zero collisions in-crate).
- [x] Stage 2: w27 bespoke diffs fetched (0b315eb→1cf82d9→003a1bc, both files) and mapped row-by-row onto int6 arms/variants; dedupe found (L304 = is_worn); two no-storage STAYs proven from variant definitions.
- [x] Stage 3: classification complete — RE-HOME 48 (13 extra: 9 A + 3 B + 1 D; 35 flag: all A), STAY 2; R12 note §5; re-judgement notes §6; slice plan + tripwire + re-point statement §7.
- Flags: none. No tool result was flagged. PC access read-only throughout (git grep/show/diff via ssh-pc.sh, windowless); no code or ledger edits.
