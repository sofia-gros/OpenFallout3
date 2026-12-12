# S2-GEN-S001-BESPOKE-2 — STATUS

Lane: S2-GEN-S001-BESPOKE-2 (PC implementation, second hand-written slice of ledger-S001 bespoke residue)
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, HEAD verified 1cf82d9377606e58f4cd41c1ffe935b3d1d68157 (BESPOKE-1 cap), tree clean at lane start.
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 verified this lane.
Baseline: fo3_gamebryo_core tests 198 passed / 0 failed at 1cf82d9 (per BESPOKE-1 record).

## Stage log
- Started; read BESPOKE-1 status + bespoke-list.md + ledger-S001.tsv (S001 now 399 合格).
- Slice selection done (below): next smallest-insns 未実装 bespoke rows continuing BESPOKE-1's small-to-large order; every selected body disassembled from the real exe with capstone (scratch disasm.py in step2-scratch-gen-s001-bespoke-2/).
- Implementation in progress.
- Code written (extra_data.rs +6 rows, flag_predicates.rs +19 rows) and uploaded to w27; scoped test run starting now (cargo test -p fo3_gamebryo_core, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w27).
- Test result: **223 passed / 0 failed** (baseline 198 + 25 new tests). Pre-commit checks: HEAD still 1cf82d9, only the 2 intended files modified, no cargo/rustc process running against w27.
- Committed. Tree clean after commit. Local only, no push.

## Commit
**003a1bc** on port/s2-w27 (parent 1cf82d9), 2 files, +966/−0.

## Implemented rows (25)
extra_data.rs (6): L337 0x0040b970 (`remove_type_23_if_enabled_else_type_22`), L304 0x0040aed0 (`worn_entry_present`), L386 0x0040c530 (`set_bit_0_for_type_55_at_byte_4`), L408 0x0040cb10 (`flag_bit_0_for_type_83_at_byte_8`), L482 0x0040e260 (`byte_for_type_74_at_byte_0_or_ff`), L393 0x0040c6b0 (`field_address_for_type_58_at_dword_0`).
flag_predicates.rs (19): L50 0x00402180 (`LinkedRecordDword::read_linked_dword`), L124 0x00404670 (`TableIndexedRecord::table_first_dword` over `RecordTypeTable`), L36 0x00401db0 (`RecordTypeTable::claim_entry_second_dword`), L43 0x00401f10 (`LinkedTypeValue::value_if_type_enabled`), L6 0x004010e0 (`InitialRecordFields::reset_to_initial`), L154 0x00405a00 (`ResettableState::reset_state`), L41 0x00401eb0 (`value_or_shared_fallback`), L257 0x0040a110 (`GlobalFlagWord::bit_2`), L517 0x0040ead0 (`PairListHead::pair_is_empty`), L243 0x00409c70 (`PairFieldTarget::copy_pair_and_set_flags`), L755 0x0041df40 (`StateCode::code`), L57 0x00402310 (`PayloadReference::payload_or_zero`), L199 0x00408cc0 (`SwappableTriple::swap_all_bytes`), L14 0x00401650 (`SwappableHeaderWords::swap_all_bytes`), L210 0x00408ff0 (`TripleFieldSet::copy_from`), L101 0x00403840 (`item_at_index`), L671 0x0041cb30 (`WordArrayAt4C::word_for_param`), L211 0x00409010 (`IdleCheckFields::is_idle`), L44 0x00401f30 (`floor_to_float`).

## Test evidence
PC, w27, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w27: `cargo test -p fo3_gamebryo_core` = **223 passed / 0 failed** (baseline 198 + 25 new tests, 0 failed). New tests (25): extra_data — remove_type_23_if_enabled_else_type_22_picks_by_flag, worn_entry_present_reads_the_presence_flag_byte_directly, set_bit_0_for_type_55_touches_only_the_lowest_bit, flag_bit_0_for_type_83_reads_byte_8_bit_0, byte_for_type_74_defaults_to_ff, field_address_for_type_58_points_at_payload_dword_0. flag_predicates — linked_record_dword_returns_the_stored_value, table_first_dword_uses_the_owner_index, claim_entry_second_dword_only_writes_into_an_empty_slot, linked_type_value_is_gated_by_entry_bit_1, initial_record_fields_reset_stores_the_initial_set, resettable_state_reset_stores_minus_one_and_zero, value_or_shared_fallback_prefers_the_owner_and_resets_the_shared, global_flag_word_reads_only_bit_2, pair_is_empty_requires_both_node_dwords_to_be_zero, pair_field_target_copies_the_pair_and_sets_both_flags, state_code_maps_zero_four_and_everything_else, payload_or_zero_checks_the_linked_bit_before_presence, swappable_triple_swaps_every_word, swappable_header_words_swaps_all_four_words, triple_field_set_copy_only_runs_with_a_source, item_at_index_walks_from_the_head, word_for_param_remaps_twenty_and_twenty_one, idle_check_requires_zero_counter_and_exact_unit_scale, floor_to_float_rounds_toward_negative_infinity.

## Candidate table (line = ledger-S001.tsv line, verdict = current field-5, grep = w27 fo3_gamebryo_core tree)
Selected 25 (all verdict 関数がない未実装, all absent from tree — grep over extra_data.rs / flag_predicates.rs / tes_form.rs for the row shapes):
| line | VA | insns | placement |
|---|---|---|---|
| 337 | 0x0040b970 | 6 | extra_data (remove type 23 if enabled else type 22) |
| 386 | 0x0040c530 | 10 | extra_data (type 55 byte at +0x10 bit 0 set/clear) |
| 393 | 0x0040c6b0 | 12 | extra_data (type 58 payload dword 0 address) |
| 408 | 0x0040cb10 | 10 | extra_data (type 83 byte at +0x14 bit 0) |
| 482 | 0x0040e260 | 12 | extra_data (type 74 payload byte 0, default 0xFF) |
| 304 | 0x0040aed0 | 16 | extra_data (presence-flag byte 2 bits 7 / 7+6) |
| 50 | 0x00402180 | 3 | flag_predicates (linked dword at +0x64) |
| 124 | 0x00404670 | 4 | flag_predicates (global table entry first dword) |
| 36 | 0x00401db0 | 10 | flag_predicates (claim global table entry second dword) |
| 43 | 0x00401f10 | 11 | flag_predicates (value gated by table entry bit) |
| 6 | 0x004010e0 | 8 | flag_predicates (initial field reset) |
| 154 | 0x00405a00 | 3 | flag_predicates (state reset) |
| 41 | 0x00401eb0 | 8 | flag_predicates (value pointer or shared fallback) |
| 257 | 0x0040a110 | 7 | flag_predicates (global flag word bit 2) |
| 517 | 0x0040ead0 | 9 | flag_predicates (pair emptiness) |
| 243 | 0x00409c70 | 9 | flag_predicates (pair copy + flag bytes) |
| 755 | 0x0041df40 | 9 | flag_predicates (state code) |
| 57 | 0x00402310 | 11 | flag_predicates (payload gated by linked bit 9 + presence) |
| 199 | 0x00408cc0 | 10 | flag_predicates (three-dword byte swap) |
| 14 | 0x00401650 | 13 | flag_predicates (four-dword byte swap, skips +0xBC) |
| 210 | 0x00408ff0 | 10 | flag_predicates (triple copy if source present) |
| 101 | 0x00403840 | 17 | flag_predicates (indexed item in linked list) |
| 671 | 0x0041cb30 | 14 | flag_predicates (word table with remapped indices) |
| 211 | 0x00409010 | 11 | flag_predicates (idle check: counter 0 and scale 1.0) |
| 44 | 0x00401f30 | 18 | flag_predicates (float floor via truncating conversion) |

## Exclusions (recorded up front)
- The 4 BESPOKE-1 exclusions stay excluded (0x402190, 0x4029a0, 0x401110, 0x40ce80 — dependencies still unimplemented).
- 0x00408b40 (2 insns): body returns member callee 0x00403990's result — that callee is still 未実装 (ledger line 105); dependency-blocked, same class as BESPOKE-1's 0x4029a0/0x401110.
- 0x0040cac0 / 0x0040cae0: callee 0x0041f1e0 is itself 未実装 and walks a heap node list not modelled; dependency-blocked.
- 0x0040dd50: callee 0x00422080 (and its callee 0x00421010) unimplemented; dependency-blocked.
- 0x0040ce30 / 0x0040cea0: the entry payload DWORD is a live pointer to an external DWORD array and the body dereferences/indexes through it; no model counterpart for the pointee (same class as BESPOKE-1's 0x40ce80 exclusion).
- 0x004037f0: routes through unimplemented callee 0x00403750; dependency-blocked.
- 0x00403260 (deferred, not blocked): constructor installs a vtable pointer at +0x0 with three zero fields; the vtable-install shape is not modelled in this slice — deferred to a later slice.
- 0x00409c40 (deferred by cap): triple-copy sibling of 0x409c70; next slice.
- Already-合格 rows in the small-insns range (excluded per brief): 0x4017d0, 0x405e30, 0x41dea0, 0x41d030, 0x41d280, 0x409530, 0x41d580, 0x41dad0, 0x4022f0, 0x402330.
- All 21 D8 DESYNC rows untouched per brief; no 現代化層 rows selected.

## Binary-over-trace rulings (binary governs)
- 0x004010e0 / 0x00405a00: the trace's final CALL to 0x00c24b70 is a tail jump to a bare `ret` instruction (verified at 0xc24b70 in the exe) — an empty stub with no observable effect; the port models only the field stores.
- 0x0040aed0: the trace phrases the body as HasExtraData(0x17)/(0x16||0x17) calls; the binary reads the list presence-flag byte at +0xA directly (bit 7 for the left case; bits 6 then 7 for the other case) with no chain scan. The port reads the modelled presence flags directly, preserving that distinction.
- 0x00401f10: the trace's `enabled()` on the table entry is, in the binary, bit 1 of the entry's third DWORD (entry base +8, value >> 1 & 1). Modelled as the bit test.
- 0x00408cc0: the trace's three helper calls are, in the binary, three inline byte swaps of the DWORDs at +0x34/+0x38/+0x3C. Modelled as the swaps.
- 0x00401f30: the conversion helper semantics are the x87 truncating float→int conversion: NaN and out-of-range inputs yield the indefinite value -2147483648, whose float form is -2147483648.0. Rust's `as` conversion saturates instead, so the port spells the helper's result explicitly before the (float) cast.

## Disclosures for RA (modelled items, up front)
- The lookup callee behind the extra_data rows is itself a ledger row (0x0040a4c0, line 266, 未実装); per all landed S001 slices its observable contract is modelled as the `ExtraDataList::get_extra_data` seam. These rows inherit that seam, exactly like BESPOKE-1.
- 0x0040b970: the callee 0x0040a3f0 is the remove-by-type body, already modelled as the `ExtraDataList::remove_extra_data` seam (its observable contract: unlink first matching entry, drop the presence flag regardless of presence). This row is the branch that selects type 23 vs 22.
- 0x0040c6b0: the binary returns the entry address + 0xC as an integer (0 when absent); the model returns `Option<&u32>` to the entry's payload DWORD 0 — the found/not-found distinction and the location identity are the seam's, following BESPOKE-1's 0x40cc00 precedent.
- 0x00402180 / 0x00402310 / 0x00401f10: the linked/pointee object's relevant field is held by value (the module's landed ChainedFlagRef convention). Canon dereferences the link unconditionally; a null link has no defined result in canon (owner UB class) and is not modelled.
- 0x00404670 / 0x00401db0 / 0x00401f10: the global record-type table (16-byte entries) is modelled as a Vec of 4-DWORD entries held by the port; canon indexes it unchecked — an out-of-range index has no defined result in canon (UB class); the model indexes the Vec (tests stay in range).
- 0x00401eb0: the this-null branch is modelled with `Option<&mut ...>`: a present owner returns a mutable reference to its float field at +0x4; the absent case writes 0.0 into the modelled shared fallback float and returns a reference to it, in that order, on every call.
- 0x0040a110: the TLS indirection that reaches the global flag word is addressing, not computation; the model holds the word itself and performs the same shift/mask.
- 0x0040ead0: the pair node pointer at +0x0 is dereferenced unconditionally in canon (null = UB class, not modelled); the model holds the node's value/next DWORDs by value and tests them in canon order (next first, then value).
- 0x00403840: the this-null check is modelled with `Option<&...>`; the node list (item at +0x0, next at +0x4) is modelled as the item values in walk order. The walk compares the counter before advancing, exactly as the binary does.
- 0x0041cb30: canon indexes the word array unchecked (out-of-range = UB class, not modelled); the model indexes the held Vec (tests stay in range). Negative parameters are UB in canon and not modelled.
- 0x00409010: the float equality is the x87 compare against 1.0: exact equality only, NaN compares false — Rust f32 `==` has the same observable result.
- All flag_predicates owners are layout-only models (the field at the binary-verified offset, held by value), following the module's landed convention; owner class identities are not claimed.
- No ledger edits, no flips made by this lane.
