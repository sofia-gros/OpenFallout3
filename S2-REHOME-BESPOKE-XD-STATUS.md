# S2-REHOME-BESPOKE-XD — STATUS

Lane: S2-REHOME-BESPOKE-XD (PC implementation, re-home 13 extra_data BESPOKE rows from w27 onto int6)
Worktree: A:\Project\openfo3-s2-w46, branch port/s2-w46, base int6 b88070eb91759a9927490ba3914f0c487952ea3a (to verify)
Target dir: A:\tmp\s2t-w46 (private)
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5

## Scope (per S2-REHOME-BESPOKE-ANALYSIS-STATUS.md §2/§7)
13 rows: 12 code rows + L304 zero-code dedupe (test only). STAY rows L353, L408 NOT in scope.
Disclosures up front: no new modelled item beyond analysis — wrappers/arms on int6's existing ExtraData/ExtraDataList model; 3 additive arms only (see below); L258 is a one-line visibility publication; L304 adds NO code (re-point on existing ExtraDataList::is_worn @ extra_data.rs:348).

## Row table
| line | class | placement |
|---|---|---|
| 258 | A | Publish ExtraData::base_differs @2696 (fn -> pub fn) |
| 507 | A | Wrapper has_entry_for_type_128 = get_by_type(128).is_some() |
| 335 | A | Wrapper clear_field_for_type_13_at_dword_1 = set_field_for_type_13_at_dword_1(0) |
| 291 | A | Wrapper word_for_type_36_at_word_0 (payload_dword_at 0xC as u16 as i16; None->1) |
| 344 | A | Wrapper byte_for_type_14_at_byte_0_or_one (payload_byte_at 0xC; None->1) |
| 385 | A | Wrapper flag_bit_0_for_type_55 = byte_bit_or_zero(55,0x10,0) |
| 372 | B | Wrapper clear_field_for_type_26_at_dword_0_if_matches + NEW arm set_payload_dword_at: ExtraValue @0xC |
| 411 | B | Wrapper set_float_for_type_84_at_dword_2_returning_entry + NEW arm set_payload_float_at: ExtraFloatValue54 @0x14 |
| 337 | A | Wrapper remove_type_23_if_enabled_else_type_22 -> UNGATED remove_by_type (NOT remove_by_type_if_present) |
| 304 | D | ZERO CODE — existing is_worn; +1 adapted test only |
| 386 | A | Wrapper set_bit_0_for_type_55_at_byte_4 (payload_byte_at 0x10 RMW via set_byte_for_type_55_at_byte_4) |
| 482 | A | Wrapper byte_for_type_74_at_byte_0_or_ff (payload_byte_at 0xC; None->0xFF) |
| 393 | B | Wrapper field_address_for_type_58_at_dword_0 = field_ref_shared_or_none(58,0xC) + NEW arm payload_dword_ref: ExtraDataValue3A @0xC |

Expected delta: baseline 213 (to measure) +13 tests -> 226/0.

## Baseline (measured by this lane)
PC, w46 fresh local clone, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w46: `cargo test -p fo3_gamebryo_core` = **213 passed / 0 failed** at b88070e (matches analysis figure).

## Deviation from the analysis's arm note (recorded up front)
- L291 (type 36): the analysis §1/§2 labels type 36 as "ExtraPackage (payload_dword_at arm)". On int6 the type byte 0x24 (36) is `ExtraCount` (type_id map: ExtraPackage = 0x19/25; ExtraCount = 0x24/36), and `payload_dword_at` has NO ExtraCount arm (the class's payload is a single i16 word, held as `ExtraCount.count`; the planted-entry test helper treats count separately for exactly this reason). Following the analysis literally would make the wrapper return the default 1 for every present entry — observably wrong. The wrapper therefore reads the word through int6's existing typed getter `get_extra_count()` (None -> 1), which is trace-identical to the binary (signed word at +0xC). No variant change, no new arm. The binary + int6 type map arbitrate over the analysis shorthand.
- L372's new set arm spells `v.value = value as i32` (ExtraValue.value is i32; the set_payload_dword_at family's standing convention for signed fields, bit-reinterpretation inverse of the `as u32` read).

## Stage log
- Started 2026-12-05 19:01 JST; read analysis + BESPOKE-1/2 GEN + RA records. §6 notes noted: L337 ungated pin, L258 publication replay, L304 dedupe.
- Worktree setup done: local clone A:\Project\openfo3-s2-w46 from openfo3-int6, HEAD verified b88070eb91759a9927490ba3914f0c487952ea3a, clean, origin re-pointed, git identity set, branch port/s2-w46 created.
- Baseline measured: 213/0.
- Implementation written and uploaded: extra_data.rs only, git diff +320/-1 (the -1 is the L258 `fn`->`pub fn` line). 12 code rows + 3 additive arms + L258 publication; L304 zero code + test. 13 new tests in a new `rehome_bespoke_xd_tests` mod.
- Scoped test run: **226 passed / 0 failed** (baseline 213 + 13 new tests, exactly the expected delta). The only removed line in the whole diff is the L258 `fn base_differs` line (replaced by `pub fn`).
- Pre-commit process check: one cargo.exe on the PC (PID 29772) running `test -p fo3_esm` — a different crate/worktree, NOT against w46; no cargo/rustc against w46. Commit proceeded.

## Commit
**27d8d6f04108bef0e47255bbbdf7ed5276b253ec** on port/s2-w46 (parent b88070eb91759a9927490ba3914f0c487952ea3a), 1 file (crates/fo3_gamebryo_core/src/extra_data.rs), +320/-1, tree clean after commit. Local only, no push.

Rows in this commit (13): L258 (publish ExtraData::base_differs), L507 (has_entry_for_type_128), L335 (clear_field_for_type_13_at_dword_1), L291 (word_for_type_36_at_word_0 — via get_extra_count, see deviation note), L344 (byte_for_type_14_at_byte_0_or_one), L385 (flag_bit_0_for_type_55), L372 (clear_field_for_type_26_at_dword_0_if_matches + new set_payload_dword_at arm ExtraValue @0xC), L411 (set_float_for_type_84_at_dword_2_returning_entry + new set_payload_float_at arm ExtraFloatValue54 @0x14), L337 (remove_type_23_if_enabled_else_type_22 — ungated remove_by_type, with the flag-clear/presence-clear discriminating cases in its test), L304 (ZERO CODE — is_worn dedupe, test only), L386 (set_bit_0_for_type_55_at_byte_4), L482 (byte_for_type_74_at_byte_0_or_ff), L393 (field_address_for_type_58_at_dword_0 + new payload_dword_ref arm ExtraDataValue3A @0xC).
New tests (13): base_differs_reports_type_byte_difference, has_entry_for_type_128_follows_lookup, clear_field_for_type_13_at_dword_1_only_touches_that_dword, word_for_type_36_defaults_to_one_and_reads_signed_word, byte_for_type_14_defaults_to_one, flag_bit_0_for_type_55_reads_lowest_bit_of_byte_4, clear_field_for_type_26_requires_a_match, set_float_for_type_84_writes_dword_2_and_returns_entry, remove_type_23_if_enabled_else_type_22_picks_by_flag, is_worn_reads_the_presence_bitmap, set_bit_0_for_type_55_touches_only_the_lowest_bit, byte_for_type_74_defaults_to_ff, field_address_for_type_58_points_at_payload_dword_0.

## Disclosures for RA
- Lookup seam re-pointed per analysis §6.1: all lookup-dependent rows use int6's get_by_type/get_by_type_mut (presence-bit gate first, then never-populated cache, then scan); tests plant entries through add() (presence bit set) except where a test deliberately clears/sets the bit via mark_type to pin bitmap behaviour (L337 ungated cases, L304 bitmap cases).
- L291 deviation (above): analysis arm note mislabels type 36's variant; wrapper reads ExtraCount.count via get_extra_count(). The w27 test's upper-word case (0xABCD_0005 -> 5) has no int6 counterpart because the class holds the word itself, not a dword; the low-word/signedness pins are carried.
- L411 return form and L393 Option<&u32> form: int6-native seam forms per analysis §6.4.
- No ledger edits, no flips made by this lane. No tool result was flagged.
