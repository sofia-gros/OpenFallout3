# S2-GEN-S001-BESPOKE-1 — STATUS

Lane: S2-GEN-S001-BESPOKE-1 (PC implementation, first hand-written slice of ledger-S001 bespoke residue)
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, HEAD verified 0b315eb, tree clean at lane start.
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 verified this lane.

## Stage log
- 18:27 started; read bespoke-list.md + PREP-REPORT.md. Task-named S2-PAIRS-ANALYSIS-STATUS.md is on disk as S2-GEN-S001-PAIRS-ANALYSIS-STATUS.md.
- Ledger census recounted from ledger-S001.tsv: 843 = 374 合格 / 386 未実装 / 4 中身が違う / 79 現代化層.
- Slice selection done (below): smallest-insns bespoke rows first, D8 DESYNC rows excluded, every candidate disassembled from the real exe with capstone (scratch disasm.py).
- Implementation in progress.

## Candidate table (line = ledger-S001.tsv line, verdict = current field-5, grep = w27 fo3_gamebryo_core tree)
Selected 25 (all verdict 関数がない未実装, all absent from tree except where noted):
| line | VA | insns | tree grep |
|---|---|---|---|
| 258 | 0x0040a130 | 9 | base compare exists only as private helper `base_differs` (extra_data.rs:987) used inside compare family; no public standalone row — implement by publishing it |
| 507 | 0x0040e720 | 5 | absent (no has-entry for type 128) |
| 335 | 0x0040b940 | 6 | absent |
| 291 | 0x0040ac80 | 8 | absent |
| 344 | 0x0040bad0 | 8 | absent |
| 353 | 0x0040bc00 | 8 | absent |
| 385 | 0x0040c510 | 9 | absent (flag_bit_1/2 for type 55 exist; bit 0 does not) |
| 372 | 0x0040bf80 | 9 | absent |
| 411 | 0x0040cc00 | 7 | absent |
| 18 | 0x004017f0 | 3 | absent |
| 290 | 0x0040ac70 | 3 | absent |
| 54 | 0x00402260 | 4 | absent |
| 438 | 0x0040d2c0 | 4 | absent |
| 798 | 0x0041eb40 | 5 | absent |
| 161 | 0x00405d00 | 4 | absent (no byteswap anywhere in crate) |
| 252 | 0x00409fa0 | 8 | absent |
| 303 | 0x0040aec0 | 6 | absent |
| 305 | 0x0040af00 | 7 | absent |
| 128 | 0x004049d0 | 8 | absent |
| 673 | 0x0041cb90 | 8 | absent |
| 143 | 0x004054a0 | 6 | absent |
| 193 | 0x00408b20 | 6 | absent |
| 206 | 0x00408e30 | 6 | absent |
| 27 | 0x004018e0 | 5 | absent |
| 678 | 0x0041cd30 | 7 | absent |

Binary-verified bodies (capstone, real exe): 0x40a130 compares the type BYTE at +4 (trace's unk04 is a byte); 0x4018e0 fallback pointer is the empty string (bytes at target = 00, verified); 0x4049d0 = bit26 + bit25*2; 0x41cb90 shift count is cl (mod 32) against a 16-bit word; 0x4054a0/0x408b20 share one field layout (+0x34,+0x38,+0x3c,+0x40) with different stored values.

## Exclusions (from the ~45 smallest listed)
- 0x00402190 (line 40-ish, 9 insns): trace routes through callee 0x00405090 whose return the result compares against; 0x00405090 is not a ledger row and is unimplemented — dependency-blocked, excluded.
- 0x004029a0 / 0x00401110: bodies call unimplemented member callee 0x00403990 (ledger line 105, 未実装) — dependency-blocked.
- 0x0040ce80: entry payload is a live pointer to an external object and the body stores through it (+0x10 of the pointee); no model counterpart for the pointee — excluded.
- Deferred by the 25-row cap (not blocked, next slice): 0x00403260, 0x00409c70, 0x0040ead0, 0x0041df40, 0x00401eb0, 0x00405a00, 0x004010e0 and all larger rows; all 21 D8 DESYNC rows untouched per brief.

## Implemented rows (25)
extra_data.rs (9): L258 0x0040a130 (published `BsExtraData::base_differs`), L507 0x0040e720 (`has_entry_for_type_128`), L335 0x0040b940 (`clear_field_for_type_13_at_dword_1`), L291 0x0040ac80 (`word_for_type_36_at_word_0`, default 1), L344 0x0040bad0 (`byte_for_type_14_at_byte_0_or_one`, default 1), L353 0x0040bc00 (`byte_for_type_80_at_byte_0_or_zero`), L385 0x0040c510 (`flag_bit_0_for_type_55`), L372 0x0040bf80 (`clear_field_for_type_26_at_dword_0_if_matches`), L411 0x0040cc00 (`set_float_for_type_84_at_dword_2_returning_entry`).
flag_predicates.rs (16): L18 0x004017f0, L290 0x0040ac70, L438 0x0040d2c0 (one owner `FlagByteAtD`, two methods), L303 0x0040aec0, L305 0x0040af00, L54 0x00402260, L798 0x0041eb40, L161 0x00405d00, L252 0x00409fa0, L128 0x004049d0, L673 0x0041cb90, L143 0x004054a0 + L193 0x00408b20 (one owner `TimedRecordFields`, two resets), L206 0x00408e30, L27 0x004018e0, L678 0x0041cd30.

## Test evidence
PC, w27, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w27: `cargo test -p fo3_gamebryo_core` = **198 passed / 0 failed** (baseline 175 + 23 new tests, 0 failed). Telemetry before: RAM free 15.7 GB, A: 89 GB, C: 32.9 GB (both ≥30 GB); mid-run RAM free 15.1 GB. Pre-commit process check: no cargo/rustc running against w27.
New tests (23): extra_data — base_differs_reports_type_byte_difference, has_entry_for_type_128_follows_lookup, clear_field_for_type_13_at_dword_1_only_touches_that_dword, word_for_type_36_defaults_to_one_and_reads_signed_word, byte_for_type_14_defaults_to_one, byte_for_type_80_defaults_to_zero, flag_bit_0_for_type_55_reads_lowest_bit_of_byte_4, clear_field_for_type_26_requires_a_match, set_float_for_type_84_writes_dword_2_and_returns_entry. flag_predicates — flag_byte_at_a_reads_only_bit_0, flag_byte_at_d_reads_bits_7_and_6, flag_byte_at_b_reads_bit_7, flag_byte_at_f_reads_bit_6, far_field_presence_is_nonzero_test, dword_at_c_differs_compares_the_dword, byte_swapped_dword_swaps_in_place, four_word_digest_swaps_every_word, flag_dword_at_58_combines_bits_25_and_26, word_flags_at_c_tests_bits_with_wrapped_index, timed_record_fields_resets_store_the_two_value_sets, unit_scale_triple_starts_at_zero_zero_one, text_holder_falls_back_to_empty_string, pending_flag_set_and_clear.

## Commit
**1cf82d9** on port/s2-w27 (parent 0b315eb), 2 files, +650/−1, tree clean after commit. Local only, no push.

## Disclosures for RA
- The lookup callee behind the extra_data rows is itself a ledger row (0x0040a4c0, line 266, 未実装); per all landed S001 slices its observable contract is modelled as the `ExtraDataList::get_extra_data` seam. These rows inherit that seam, exactly like the PAIRS/generation slices before them.
- 0x0040a130: the port's private `base_differs` helper already computed exactly this body (it is the base-compare element of the whole compare family); the row is implemented by making that helper public. No new computation was added.
- 0x004018e0: the stored text is modelled as `Option<String>` and the fallback as the empty string; the binary fallback pointer was verified to point at a NUL byte (empty string) in the exe. Ownership/lifetime of the original C string is not modelled.
- 0x0041cb90: shift-count semantics (count mod 32, 32-bit mask tested against the zero-extended 16-bit word) are modelled exactly, including indices ≥16 always returning false.
- 0x0040cc00: the binary returns the entry pointer itself after the store; the model returns `Option<&mut BsExtraData>` from the modelled lookup — the observable store and the found/not-found distinction are exact, the pointer identity is the seam's.
- All flag_predicates owners are layout-only models (the field at the binary-verified offset, held by value), following the module's landed convention; owner class identities are not claimed.
- No ledger edits, no flips made by this lane.
