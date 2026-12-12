# S2-GEN-S001-BESPOKE-4 — STATUS

Lane: S2-GEN-S001-BESPOKE-4 (PC implementation, fourth hand-written slice of ledger-S001 bespoke residue)
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, HEAD verified cd751222272107a6ba0991eb54b8e52f7a3a563f (BESPOKE-3-FIX cap), tree clean at lane start.
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 verified this lane.
Baseline: fo3_gamebryo_core tests 245 passed / 0 failed at cd75122 (per brief).
Ledger census: S001 now 449 合格 / 311 未実装 / 79 現代化層 / 4 中身が違う (recounted from ledger-S001.tsv).

## Stage log
- Started; read BESPOKE-1/2/3 status, bespoke-list.md, ledger-S001.tsv.
- Slice selection done (below): next smallest-insns 未実装 bespoke rows continuing BESPOKE-1/2/3 small-to-large order; every selected body disassembled from the real exe with capstone INCLUDING conditional-jump tails and merged tail blocks (scratch disasm.py in step2-scratch-gen-s001-bespoke-4/). Ledger traces cross-checked for all 25.
- Implementation in progress.
- Code written (extra_data.rs +7 rows, flag_predicates.rs +18 rows) and uploaded to w27; scoped test run starting now (cargo test -p fo3_gamebryo_core, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w27).
- Test result: **263 passed / 0 failed** (baseline 245 + 18 new tests). Pre-commit checks: HEAD still cd75122, only the 2 intended files modified; running cargo/rustc processes on the PC belong to another lane (target A:\tmp\s2t-int6, fo3_esm / workspace check) — none against w27.
- Committed. Tree clean after commit. Local only, no push.

## Commit
**cbe269d** on port/s2-w27 (parent cd75122), 2 files, +1217/−0.

## Implemented rows (25)
extra_data.rs (7): L543 0x00410b60 (`set_byte_for_type_14`), L544 0x00410bb0 (`add_bits_to_byte_for_type_14`), L545 0x00410c10 (`clear_bits_from_byte_for_type_14`), L546 0x00410c70 (`set_dword_at_1_for_type_14`), L561 0x00411790 (`linked_outputs_for_type_10`), L571 0x00411b90 (`first_node_index_with_linked_byte_40_for_type_58`), L434 0x0040d110 (`state_outputs_for_type_30`).
flag_predicates.rs (18): L741 0x0041dc60 + L742 0x0041dc80 (`BitWordAtC::bit` / `set_bit`), L816 0x0041f1e0 (`KeyedSlotChain::find_keyed_node`), L820 0x0041f440 (`find_keyed_node_scanned`), L831 0x0041f970 (`set_flag_for_key`), L754 0x0041df00 (`StateValueAtC::value`), L841 0x0041fe70 (`TypedItemArray::set_marker_for_type`), L49 0x00402150 (`LinkedFormItem::candidate_if_type_flag_set`), L96 0x00403690 (`LinkedFormChain::any_holder_bit_22_set`), L94 0x004035f0 (`any_holder_flags_match_mask_with_bit_22_clear`), L90 0x004034a0 (`any_item_matching_candidate`), L246 0x00409db0 (`SwappableQuad::swap_all_bytes`), L249 0x00409ea0 (`SwappableEightWords::swap_all_bytes`), L247 0x00409df0 (`SwappableNineWords::swap_all_bytes`), L205 0x00408df0 (`floats_approximately_equal`), L253 0x00409fc0 (`QuadDwordLink::differs_from`), L254 0x0040a010 (`PairDwordLink::differs_from`), L516 0x0040ea70 (`PairChainHolder::differs_from`).

## Test evidence
PC, w27, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w27: `cargo test -p fo3_gamebryo_core` = **263 passed / 0 failed** (baseline 245 + 18 new tests, 0 failed). New tests (18): extra_data — linked_outputs_for_type_10_zeroes_outs_then_fills_from_entry, first_node_index_with_linked_byte_40_for_type_58_walks_in_order, state_outputs_for_type_30_default_then_follow_entry_state, set_byte_for_type_14_stores_creates_and_removes, add_bits_to_byte_for_type_14_ors_with_default_one, clear_bits_from_byte_for_type_14_ands_with_default_one, set_dword_at_1_for_type_14_stores_creates_and_removes. flag_predicates — bit_word_at_c_tests_and_sets_bits_below_30, state_value_at_c_uses_the_binary_table, keyed_slot_chain_search_and_flag_write, typed_item_array_sets_marker_only_on_matching_type, linked_form_item_candidate_is_gated_by_table_flag_and_type_byte, linked_form_chain_predicates_follow_holder_flags, linked_form_chain_candidate_match_uses_identity_and_bit_22, swappable_word_groups_swap_every_word, floats_approximately_equal_follows_x87_compare, dword_link_difference_covers_presence_and_values, pair_chain_difference_covers_marker_values_and_length. Every conditional row's tests pin both branches including absent/not-found paths (type 14 remove-vs-store-vs-create, bit index 29 vs 30+, keyed chain empty-slot stop, form table bit-6 gate on/off, pair chain length mismatch both directions, float NaN/negative-epsilon cases).

## Candidate table (line = ledger-S001.tsv line, verdict = current field-5 — all 関数がない未実装; grep = w27 fo3_gamebryo_core tree)
Selected 25 (all absent from tree as standalone rows; seams noted):
| line | VA | insns | placement |
|---|---|---|---|
| 543 | 0x00410b60 | 29 | extra_data (set type 14 payload byte 0) |
| 544 | 0x00410bb0 | 37 | extra_data (OR bits into type 14 payload byte 0) |
| 545 | 0x00410c10 | 39 | extra_data (clear bits from type 14 payload byte 0) |
| 546 | 0x00410c70 | 29 | extra_data (set type 14 payload dword 1) |
| 561 | 0x00411790 | 17 | extra_data (type 10 outputs: dword0 return, dword1 + &dword2 outs) |
| 571 | 0x00411b90 | 28 | extra_data (type 58 linked node search, linked byte == 0x28) |
| 434 | 0x0040d110 | 23 | extra_data (type 30 state float + state code outs) |
| 49 | 0x00402150 | 15 | flag_predicates (holder type-flag gated candidate) |
| 90 | 0x004034a0 | 42 | flag_predicates (chain: candidate identity match + holder bit 22 clear) |
| 94 | 0x004035f0 | 32 | flag_predicates (chain: holder flags & mask != 0 with bit 22 clear) |
| 96 | 0x00403690 | 25 | flag_predicates (chain: any holder bit 22 set) |
| 205 | 0x00408df0 | 27 | flag_predicates (float approximate equality) |
| 246 | 0x00409db0 | 25 | flag_predicates (byte swap 4 dwords) |
| 247 | 0x00409df0 | 48 | flag_predicates (byte swap 9 dwords) |
| 249 | 0x00409ea0 | 25 | flag_predicates (byte swap 8 dwords) |
| 253 | 0x00409fc0 | 31 | flag_predicates (linked 4-dword block difference) |
| 254 | 0x0040a010 | 31 | flag_predicates (linked 2-dword block difference) |
| 516 | 0x0040ea70 | 35 | flag_predicates (pair chain difference: marker byte + value walk) |
| 741 | 0x0041dc60 | 13 | flag_predicates (bit test, word at +0xC, index < 30) |
| 742 | 0x0041dc80 | 13 | flag_predicates (bit set/clear, word at +0xC, index < 30) |
| 754 | 0x0041df00 | 23 | flag_predicates (state value float from state dword) |
| 816 | 0x0041f1e0 | 22 | flag_predicates (keyed slot chain node search) |
| 820 | 0x0041f440 | 25 | flag_predicates (keyed slot chain node search, advance-first walk) |
| 831 | 0x0041f970 | 18 | flag_predicates (keyed slot chain: set flag byte by key) |
| 841 | 0x0041fe70 | 24 | flag_predicates (typed item array: set marker byte by type byte) |

## Exclusions (recorded up front)
- All brief-named exclusions stay excluded: 0x402190, 0x4029a0, 0x401110, 0x40ce80, 0x408b40, 0x40cac0, 0x40cae0, 0x40dd50, 0x4037f0, 0x40ce30, 0x40cea0, 0x403260, 0x409c40; R12 trio still blocked on 0x4036d0 + 0x402710.
- Skipped in range after disassembly (unimplemented/external callee): 0x405220 (→0x49fac0), 0x4175c0 (→0x421610), 0x4175f0 (→0x421610 + global call), 0x405170 (vtable calls + tail 0x6c8220), 0x4050a0 (vtable calls), 0x405a20 / 0x401130 (subobject constructor calls), 0x405a70 (subobject method calls), 0x403280 (→0x454890/0x401ff0), 0x403950 (→excluded 0x402190), 0x403640 (→0x405090, the B1-noted non-ledger callee), 0x403450 (→0x4023b0, verdict 中身が違う — not a clean seam), 0x4133f0 (→0xbea7b0), 0x41cd50 (→0x543420), 0x415b40 (→0x6c8270), 0x411820 (external calls), 0x40a2d0 / 0x41b260 (global heap-manager calls; 0x41b260 also →0x41a610 DESYNC), 0x404c50 (→0x6c8220 + allocator).
- Skipped (CRT string-compare helper 0xc0050a with global tables): 0x41dd20, 0x41e260, 0x41d2f0, 0x41d2a0, 0x408bc0, 0x4015d0, 0x41ea30, 0x41e0b0.
- Skipped (get-or-create via allocator + unimplemented add callee 0x40a320): 0x40cef0, 0x40bb70, 0x40e420, 0x40e370, 0x40e480, 0x4112d0, 0x40af40, 0x410cc0, 0x40e5b0, 0x40ca20, 0x411d80 (also →0x411d10), 0x412540, 0x40ab20.
- Skipped (vtable-install constructors): 0x4059c0, 0x41fc20 (also copies global dwords).
- Skipped: 0x408ca0 — head is a bit-gated dword return, but the false branch is a MERGED TAIL at 0x408caa (the next bytes after the head's ret) that calls a vtable method and helper 0x585790; not a simple predicate, dependency-blocked.
- Skipped: 0x4029b0 (constructor; string-assign callee 0x4019c0 not verified as a seam in this slice — deferred), 0x40e070 (vtable call at +0x100), 0x413070 (vtable call + 0x4de880), 0x4021b0 (string assign 0x5ae2d0), 0x40a250 (vtable delete calls), 0x408e50 (→0x4487d0/0x447d60), 0x41ccc0 (→0x4ec070/0x6f4cd0) and therefore 0x41ece0 (depends on 0x41ccc0).
- All 21 D8 DESYNC rows untouched; no 現代化層 rows selected; already-合格 rows excluded.

## Binary-over-trace rulings (binary governs)
- 0x00402150: the trace's GetEffectSetting()/GetArchetype() route is, in the binary, the holder at item+0x14: table dword = global table [holder_index * 16] first dword, tested as (dword >> 6) & 1; candidate = holder+0x60 pointer, accepted only when its byte at +4 == 0x11. Modelled as exactly that.
- 0x0041df00: state-value table read from the exe data: state 0→0.25, 1→0.5, 2→0.75, 3→1.0 (float at table pointer +4); state 4 returns the 1.0 default without the table; a null table pointer writes 0.0 into a shared global cell and returns 0.0 (no table entry in 0..3 is null). States ≥5 read pointers past the table into unrelated data — no defined design result (UB class), not modelled; the model returns 1.0 there only as the fall-through of the modelled range, disclosed below.
- 0x00408df0: the trace simplifies to |a-b| < epsilon with epsilon < 0 → false; the binary's x87 sequence also yields false for any NaN input (unordered compares fall to the false exits). The model computes the difference in f64 (exact for f32 inputs, matching x87 extended precision) so all NaN / negative-epsilon / overflow cases match.
- 0x0041f1e0: the empty-last-slot check (next == 0 and value == 0) only breaks the walk; the return value stays 0 (the je target is the pop/ret at 0x41f20d, past the mov eax,ecx at 0x41f20b). A match returns the node pointer. Modelled as Option<index>.
- 0x0040ea70: the trace delegates to a Different() sub-object compare; the binary compares the byte at linked+0x10 first, then walks both pair chains (value dword at each node, next pointer at +4) requiring equal values and equal length. Modelled as that walk.

## Disclosures for RA (modelled items, up front)
- The lookup callee behind the extra_data rows is itself a ledger row (0x0040a4c0, line 266, 未実装); per all landed S001 slices its observable contract is modelled as the `ExtraDataList::get_extra_data` seam. These rows inherit that seam.
- Type 14 rows (0x410b60/0x410bb0/0x410c10/0x410c70): the removal branch calls the entry-removal body (0x40ecb0, itself 未実装) with the found entry; modelled via the existing `remove_found_entry` seam, whose documented contract is exactly that call pattern. The create branch calls the get-or-create body 0x40b050 (合格), modelled by the existing `get_or_create_for_type_14` seam. In 0x410bb0/0x410c10 canon looks the entry up twice (read byte, then re-lookup for the store/remove decision); the model performs the same two lookups in the same order.
- 0x40d110: the two callees are the state-value row 0x41df00 (implemented in this slice as `StateValueAtC`) and the state-code row 0x41df40 (BESPOKE-2's `StateCode::code`, 合格). Both read the entry payload dword 0. Outs are written in canon order: float 1.0, code 0, then (entry present only) float, then code.
- 0x411790: *second receives the ADDRESS of payload dword 2; the model returns `Option<&u32>` to that dword (location identity is the seam's, per the field-address precedent). Outs are zeroed before the lookup result is known, in canon order (first, then second), and the return value is payload dword 0 (0 when absent).
- Type 58 row (0x411b90): payload dword 0 is a pointer whose pointee is the first node; each node holds a linked pointer at +0x1C whose pointee's byte at +4 is compared against 0x28. Model encoding (B3 precedent): dword 0 = presence marker, following dwords hold each node's linked byte in walk order; the return is the first matching node's index (canon returns the node pointer itself). A node whose linked pointer is null is dereferenced unconditionally in canon (UB class); the model encodes only present linked bytes.
- Form chain rows (0x402150/0x4034a0/0x4035f0/0x403690): the item's holder (at item+0x14) is modelled by value: its flag dword (+0x58), type index (+0x98) and candidate pointer (+0x60, as Option). The global form-type table is modelled as the list of its entries' first dwords; canon indexes it unchecked (out-of-range = UB class, not modelled; the model indexes the Vec, tests stay in range). 0x4034a0 compares the candidate POINTER against its argument; the model compares with `std::ptr::eq` against a caller-supplied candidate reference. Head-node fast path (single node with no item and no successor returns false) is observably identical to the walk for all three chain predicates and is not special-cased.
- Keyed slot chain rows (0x41f1e0/0x41f440/0x41f970): slots are modelled as a Vec of optional nodes (key dword + flag byte) in walk order; a mid-chain empty slot is dereferenced unconditionally in canon during the search rows (UB class) — the model treats it as no-match and continues. 0x41f440's advance-before-compare order and 0x41f1e0's check-then-advance order have identical observable results; both methods share one walk.
- 0x41fe70: the item array (pointer at +0x24, count at +0x28) is modelled as a Vec of optional items; the type comparison is the item's first byte zero-extended against the full argument dword, exactly as the binary's movzx/cmp.
- 0x40ea70: the linked head's byte at +0x10 belongs to the first pair node (at head+8, byte at +8 within it); the model holds it as the head's marker byte alongside the value list. Presence/length/value comparisons follow the binary walk order.
- 0x409fc0 / 0x40a010: the link at +0xC is modelled as Option of the pointee dword block (4 / 2 dwords); both-absent → false, one absent → true, else elementwise difference in order.
- All flag_predicates owners are layout-only models (the field at the binary-verified offset, held by value), following the module's landed convention; owner class identities are not claimed.
- No ledger edits, no flips made by this lane.
