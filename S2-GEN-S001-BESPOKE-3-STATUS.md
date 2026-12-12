# S2-GEN-S001-BESPOKE-3 — STATUS

Lane: S2-GEN-S001-BESPOKE-3 (PC implementation, third hand-written slice of ledger-S001 bespoke residue)
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, HEAD verified 003a1bc41a9cc073ae8c2d9eb5579a64b73342d4 (BESPOKE-2 cap), tree clean at lane start.
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 verified this lane.
Baseline: fo3_gamebryo_core tests 223 passed / 0 failed at 003a1bc (per brief/BESPOKE-2 record).

## Stage log
- Started; read BESPOKE-1 + BESPOKE-2 status, bespoke-list.md, ledger-S001.tsv (424 合格 per brief).
- Slice selection done (below): next smallest-insns 未実装 bespoke rows continuing BESPOKE-1/2 small-to-large order; every selected body disassembled from the real exe with capstone (scratch disasm.py / disasm2.py in step2-scratch-gen-s001-bespoke-3/).
- Implementation in progress.

## Candidate table (line = ledger-S001.tsv line, verdict = current field-5, grep = w27 fo3_gamebryo_core tree)
Selected 25 (all verdict 関数がない未実装, all absent from tree):
| line | VA | insns | placement |
|---|---|---|---|
| 345 | 0x0040baf0 | 12 | extra_data (type 14 payload byte 0 tested against mask) |
| 578 | 0x00411ee0 | 11 | extra_data (type 123 linked object field at +8 address) |
| 580 | 0x00411f20 | 15 | extra_data (type 123 linked object state predicate) |
| 591 | 0x00412450 | 22 | extra_data (type 29 linked key list search) |
| 570 | 0x00411b50 | 20 | extra_data (type 27 linked item list search) |
| 480 | 0x0040e170 | 18 | extra_data (remove types 66/61/65, plus 18 if source sign bit) |
| 22 | 0x00401830 | 24 | flag_predicates (bit 9 of dword at +8, on existing DwordFlagSet) |
| 244 | 0x00409c90 | 13 | flag_predicates (copy nine dwords, set two dirty bytes) |
| 789 | 0x0041e8a0 | 12 | flag_predicates (copy timed value if source present) |
| 100 | 0x00403810 | 15 | flag_predicates (index of value in node chain, byte counter) |
| 611 | 0x004138c0 | 15 | flag_predicates (chain has no nonzero node value) |
| 32 | 0x00401b00 | 20 | flag_predicates (zeroed record constructor) |
| 69 | 0x00402a10 | 17 | flag_predicates (copy of text at +0x3c) |
| 240 | 0x00409af0 | 13 | flag_predicates (sine/cosine pair) |
| 213 | 0x004090f0 | 19 | flag_predicates (clamp to [0,1] and store at +8) |
| 255 | 0x0040a060 | 19 | flag_predicates (linked dword presence/value difference) |
| 680 | 0x0041cda0 | 23 | flag_predicates (threshold bucket 0/25/50/75/100) |
| 209 | 0x00408fc0 | 19 | flag_predicates (TripleFieldSet difference, incl. unordered float) |
| 134 | 0x00405070 | 20 | flag_predicates (byte at +4 or shared zeroed fallback) |
| 832 | 0x0041f9a0 | 20 | flag_predicates (key with flag byte > -1 in keyed chain) |
| 833 | 0x0041f9e0 | 20 | flag_predicates (key with flag byte == -1 in keyed chain) |
| 145 | 0x00405510 | 22 | flag_predicates (copy cast source fields, set A) |
| 144 | 0x004054c0 | 30 | flag_predicates (difference vs cast source, set A) |
| 159 | 0x00405ca0 | 18 | flag_predicates (copy cast source fields, set B) |
| 158 | 0x00405c50 | 24 | flag_predicates (difference vs cast source, set B) |

## Exclusions (recorded up front)
- All brief-named exclusions stay excluded: 0x402190, 0x4029a0, 0x401110, 0x40ce80, 0x408b40, 0x40cac0, 0x40cae0, 0x40dd50, 0x4037f0, 0x40ce30, 0x40cea0, 0x403260, 0x409c40; R12 trio (lines 13/146/160) still blocked on 0x4036d0 + 0x402710.
- Skipped in range after disassembly (dependency on an unimplemented callee): 0x40e7e0 (→0x5a22f0), 0x401ae0 (→0x6c8220), 0x405220 (→0x49fac0), 0x40d000 (→0x41ffa0 DESYNC), 0x401fd0 (→0x5ade00), 0x402ba0 (→0x899cf0), 0x40e730 (→0x41fb90), 0x409f60 (→0x5aaf90), 0x4133f0 (→0xbea7b0), 0x402a10's callee is the string copy constructor, modelled as a String clone (see disclosures).
- Skipped: vtable-install constructors / destructor shells in range (0x40eda0, 0x41eb50, 0x401e90, 0x41ce40, 0x41d9b0, 0x41f1a0) — same class as deferred 0x403260; 0x402b80 (TLS global store, awkward seam) deferred by cap; 0x41e300 (heap-manager handle call on field).
- All 21 D8 DESYNC rows untouched; no 現代化層 rows selected; already-合格 rows excluded.

## Binary-over-trace rulings (binary governs)
- 0x0040baf0: the trace phrases the body via a flags getter; the binary looks up entry type 14 (0xE) and tests the argument mask against the entry payload byte at +0xC (movzx). Modelled as the byte test.
- 0x004138c0: the trace phrases a count return; the binary counts nonzero node values and returns (count == 0) as a byte. Modelled as the boolean.
- 0x004090f0: clamp constants read from the exe data: 1.0 and 0.0 (f64 at the two referenced addresses). The x87 compares keep NaN (unordered falls to keep-value on both compares); Rust `>` / `<` comparisons have the same observable result.
- 0x0041cda0: threshold constants read from the exe data (i32 at the five referenced addresses, stride 12): 0, 25, 50, 75, 100. Final step: value > 100 → 5, else 4.
- 0x00408fc0: the float compare is fucompp; unordered (NaN) counts as different, +0.0/-0.0 count as equal — `!(a == b)` in Rust has the same observable result.
- 0x00409af0: fsincos — first popped value is the cosine, second the sine; stores go sine-pointer first in the tail sequence but both outputs are written. Model computes sine/cosine of the exact input value in f64 and rounds each to f32 (x87 computes in extended precision and rounds on store).

## Disclosures for RA (modelled items, up front)
- The lookup callee behind the extra_data rows is itself a ledger row (0x0040a4c0, line 266, 未実装); per all landed S001 slices its observable contract is modelled as the `ExtraDataList::get_extra_data` seam. These rows inherit that seam.
- 0x0040e170: the remove callee 0x0040a3f0 is the remove-by-type body, already modelled as the `ExtraDataList::remove_extra_data` seam (BESPOKE-2 precedent). Removal order is 66, 61, 65, then 18 only if the source dword at +0x2C has its sign bit set; the source is modelled as that dword's value.
- Type 123 rows (0x411ee0 / 0x411f20): the entry payload DWORD 0 is a live pointer to a linked object. The model encodes the linked object inside the payload: DWORD 0 is a presence marker (0 = absent), DWORD 1 = linked dword at +8, DWORD 2 = linked dword at +0xC, DWORD 3 low byte = linked byte at +0x10. 0x411ee0 returns a shared reference to the encoded +8 dword (location identity is the seam's, per the field-address precedent). In canon, a present entry whose linked pointer is null in 0x411f20 dereferences it unconditionally (null = owner UB class, not modelled); the model's absent-marker case returns true, matching canon's entry-absent path only when the marker is 0 AND ... see code docs: marker 0 models the pointer-null case as the entry's data being absent, returning true — disclosed divergence risk: canon with entry present + null pointer is UB, so no defined result is contradicted.
- Type 29 row (0x412450): payload DWORD 0 is a pointer whose pointee is the first list node (key at +0, next at +4). Model: DWORD 0 = presence marker, following DWORDs = node keys in walk order.
- Type 27 row (0x411b50): payload DWORD 0 is a pointer to a node chain; each node's first dword is an item pointer and the item's first dword is compared. Model: DWORD 0 = presence marker, following DWORDs = item first-dwords in walk order; a null item in canon ends the walk with false, which the model represents as the end of the encoded list.
- Cast rows (0x405510/0x4054c0/0x405ca0/0x405c50): the runtime type conversion helper is modelled as `Option<&Source>`: None = conversion failure. Canon converts the supplied pointer; a failed conversion yields no copy (copy rows) or difference=true (compare rows).
- 0x405070: the this-null branch is modelled with Option (BESPOKE-2's 0x401eb0 precedent): absent owner writes 0 into the modelled shared fallback byte and returns a reference to it, on every call.
- 0x403810: the this-null and head-null cases both return 0; the counter is a byte (wrapping increment). A match at index 0 also returns 0 — that ambiguity is canon's.
- 0x402a10: the returned string object is modelled as a Rust String cloned from the owner's text field at +0x3C; the string object's internal layout is not modelled.
- 0x402b80-style TLS/global addressing is not used in this slice.
- All flag_predicates owners are layout-only models (the field at the binary-verified offset, held by value), following the module's landed convention; owner class identities are not claimed.
- No ledger edits, no flips made by this lane.
- Code written (extra_data.rs +6 rows, flag_predicates.rs +19 rows) and uploaded to w27; scoped test run starting now (cargo test -p fo3_gamebryo_core, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w27).
- Test result: **245 passed / 0 failed** (baseline 223 + 22 new tests). Pre-commit checks: HEAD still 003a1bc, only the 2 intended files modified; a cargo process was present on the PC but its command line was `test -p fo3_esm` (another lane, not against w27) — no cargo/rustc running against w27.
- Committed. Tree clean after commit. Local only, no push.

## Commit
**da5c94a** on port/s2-w27 (parent 003a1bc), 2 files, +922/−0.

## Implemented rows (25)
extra_data.rs (6): L345 0x0040baf0 (`mask_matches_type_14_payload_byte`), L578 0x00411ee0 (`linked_object_field_at_8_for_type_123`), L580 0x00411f20 (`linked_object_state_is_clear_for_type_123`), L591 0x00412450 (`key_present_in_type_29_linked_list`), L570 0x00411b50 (`item_value_present_in_type_27_linked_list`), L480 0x0040e170 (`remove_effect_types_for_flag_source`).
flag_predicates.rs (19): L22 0x00401830 (`DwordFlagSet::flag_bit_9`), L244 0x00409c90 (`RotationFieldSet::copy_rotation_and_mark_dirty`), L789 0x0041e8a0 (`TimedValueFields::copy_from_if_present`), L100 0x00403810 (`index_of_value_in_chain` over `SearchNodeChain`), L611 0x004138c0 (`EmbeddedNodeChain::has_no_nonzero_values`), L32 0x00401b00 (`ZeroedRecordFields::new_zeroed`), L69 0x00402a10 (`TextRecordAt3C::text_copy`), L240 0x00409af0 (`sine_and_cosine`), L213 0x004090f0 (`ClampedValueAt8::store_clamped`), L255 0x0040a060 (`LinkedDwordHolder::differs_from`), L680 0x0041cda0 (`threshold_bucket`), L209 0x00408fc0 (`TripleFieldSet::differs_from`), L134 0x00405070 (`byte_or_shared_fallback` over `ByteHolderAt4`/`SharedByteFallback`), L832 0x0041f9a0 (`KeyedEntryChain::has_key_with_flag_above_minus_one`), L833 0x0041f9e0 (`KeyedEntryChain::has_key_with_flag_minus_one`), L145 0x00405510 (`CastTargetFieldsA::copy_from_cast_source`), L144 0x004054c0 (`CastTargetFieldsA::differs_from_cast_source`), L159 0x00405ca0 (`CastTargetFieldsB::copy_from_cast_source`), L158 0x00405c50 (`CastTargetFieldsB::differs_from_cast_source`).

## Test evidence
PC, w27, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w27: `cargo test -p fo3_gamebryo_core` = **245 passed / 0 failed** (baseline 223 + 22 new tests, 0 failed). New tests (22): extra_data — mask_matches_type_14_payload_byte_tests_the_stored_byte, linked_object_field_at_8_for_type_123_follows_presence, linked_object_state_is_clear_for_type_123_checks_fields_in_order, key_present_in_type_29_linked_list_walks_the_keys, item_value_present_in_type_27_linked_list_walks_the_items, remove_effect_types_for_flag_source_removes_in_order_and_gates_type_18. flag_predicates — dword_flag_set_reads_bit_9, rotation_field_set_copy_stores_all_nine_and_sets_both_dirty_bytes, timed_value_fields_copy_only_runs_with_a_source, index_of_value_in_chain_walks_from_the_head, embedded_node_chain_reports_whether_all_values_are_zero, zeroed_record_fields_start_at_zero, text_record_copy_returns_the_stored_text, sine_and_cosine_at_zero_are_exact, clamped_value_store_clamps_and_keeps_nan, linked_dword_holder_difference_covers_presence_and_value, threshold_bucket_uses_the_binary_thresholds, triple_field_set_difference_treats_nan_as_different, byte_or_shared_fallback_prefers_the_owner_and_resets_the_shared, keyed_entry_chain_flag_checks_continue_past_key_only_matches, cast_target_fields_a_copy_and_difference_follow_the_source_layout, cast_target_fields_b_copy_and_difference_follow_the_source_layout.
