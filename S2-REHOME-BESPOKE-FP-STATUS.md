# S2-REHOME-BESPOKE-FP-IMPL — STATUS

Lane: S2-REHOME-BESPOKE-FP-IMPL (PC implementation)
Started: 2026-12-05 19:01 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-bespoke-fp/
Worktree: A:\Project\openfo3-s2-w47, branch port/s2-w47, base int6 b88070eb91759a9927490ba3914f0c487952ea3a, private target A:\tmp\s2t-w47
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 verified this lane.

## Scope
- Re-home 35 flag_predicates BESPOKE rows (all class A per S2-REHOME-BESPOKE-ANALYSIS-STATUS.md §3) from w27 (1cf82d9 BESPOKE-1 16 rows + 003a1bc BESPOKE-2 19 rows) onto int6 lineage flag_predicates.rs (SL-7/SL-8 content already present, 846 lines @ b88070e).
- Append-only w.r.t. existing SL-7/SL-8 content (parent file ordered subsequence of result — verify and record).
- Carry w27 tests: expected +33 tests -> 246/0 (baseline 213/0 to be measured in fresh clone).
- No ledger edits, no pushes. Local commit only.
- Disclosures up front: all flag owners are layout-only models (binary-verified fields, no class identity claimed) — analysis §6.6 preserved identically; BESPOKE-2 binary-over-trace rulings carry unchanged (§6.7: tail-stub for L6/L154, entry-dword-2 bit1 for L43, inline bswaps for L199, _ftol truncation for L44 incl NaN/out-of-range -> -2147483648.0); TextHolder name twin in fo3_esm ruled out (different crate, no import); SwappableTriple vs TimedRecordFields and SwappableHeaderWords vs InitialRecordFields are DISTINCT VAs — carry both verbatim, do NOT merge; L44 floor_to_float does NOT unblock R12 trio (analysis §5).

## Row table (35)
B1 (16): L18 FlagByteAtA::bit_0, L290 FlagByteAtD::bit_7, L438 FlagByteAtD::bit_6, L303 FlagByteAtB::bit_7, L305 FlagByteAtF::bit_6, L54 FarFieldPresence::is_present, L798 DwordAtC::differs_from, L161 ByteSwappedDwordAt9C::swap_bytes, L252 FourWordDigest::swap_all_bytes, L128 FlagDwordAt58::bits_25_and_26, L673 WordFlagsAtC::bit, L143 TimedRecordFields::reset_with_leading_two, L193 TimedRecordFields::reset_with_single_pending, L206 UnitScaleTriple::new_unit_scale, L27 TextHolder::text_or_empty, L678 PendingFlag::set_enabled
B2 (19): L50 LinkedRecordDword::read_linked_dword, L124 TableIndexedRecord::table_first_dword, L36 RecordTypeTable::claim_entry_second_dword, L43 LinkedTypeValue::value_if_type_enabled, L6 InitialRecordFields::reset_to_initial, L154 ResettableState::reset_state, L41 free value_or_shared_fallback, L257 GlobalFlagWord::bit_2, L517 PairListHead::pair_is_empty, L243 PairFieldTarget::copy_pair_and_set_flags, L755 StateCode::code, L57 PayloadReference::payload_or_zero, L199 SwappableTriple::swap_all_bytes, L14 SwappableHeaderWords::swap_all_bytes, L210 TripleFieldSet::copy_from, L101 free item_at_index, L671 WordArrayAt4C::word_for_param, L211 IdleCheckFields::is_idle, L44 free floor_to_float (+ truncating_float_to_int)

## Stage log
- [x] Stage 0: early status written; analysis + GEN-1/2 + RA-1/2 read; exe MD5 verified (cca1519163124089e768cfe336c416a5).
- FLAG NOTE: the Stage-1 clone exec result (this project's own git clone/log/status output) was flagged by an execution-risk check. Per the brief's owner pre-authorization and the standing rule of 2026-11-26 for the project's own output, this is noted here and the lane CONTINUES.
- [x] Stage 1a: PC telemetry FreeRAM 15.87 GB, A: 87.05 GB, C: 32.76 GB (both >=30 GB). int6 HEAD == b88070eb91759a9927490ba3914f0c487952ea3a, clean. w47 created via git clone --local from int6, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, identity sofia-gros <sofiagros4@gmail.com>, branch port/s2-w47, HEAD == b88070e, clean. Base flag_predicates.rs blob == 5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08 (exactly the w27 BESPOKE-1 diff base — the w27 flag diffs are pure insertions onto this identical base).
- [x] Stage 1b: baseline measured in w47: cargo test -p fo3_gamebryo_core = **213 passed / 0 failed** at b88070e (log A:\tmp\w47-baseline.log on PC).
- [x] Stage 2: collision verify in actual int6 file: 0 hits for all 35 bespoke identifiers (+ FloatValueHolder/SharedFloatFallback/IndexedItemList). Applied w27 diffs generated on PC (0b315eb->1cf82d9 flag: +459/-0; 1cf82d9->003a1bc flag: +805/-0) via git apply in w47. Result: 1 file, +1264/-0, 2110 lines (846+1264). Result blob == 09785e5859dfc944f077f276bb9885efc9b7a2f6 == w27 @003a1bc flag_predicates.rs blob exactly. Pure insertions => int6 parent file is an ordered subsequence of the result (append-only rule satisfied). Naming grep on added lines: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses.
- [x] Stage 3: scoped cargo test in w47 (CARGO_TARGET_DIR=A:\tmp\s2t-w47, CARGO_BUILD_JOBS=3, cargo = C:\Users\metal\.cargo\bin\cargo.exe): **246 passed / 0 failed** = baseline 213 + 33 exactly as the analysis predicted (log A:\tmp\w47-impl.log on PC). Pre-commit process check: no cargo/rustc running against w47 (one unrelated cargo `test -p fo3_esm` from another lane was running on the PC; no w47 process).
- [x] Stage 4: COMMITTED (local only, no push): **fc4b831e9d18838f01e5c1a90488929834726b3f** on branch port/s2-w47 (worktree A:\Project\openfo3-s2-w47, base b88070eb91759a9927490ba3914f0c487952ea3a). 1 file changed, 1264 insertions(+), 0 deletions(-) — crates/fo3_gamebryo_core/src/flag_predicates.rs only. Rows: the 35 listed in the row table above (BESPOKE-1 flag 16: L18, L290, L438, L303, L305, L54, L798, L161, L252, L128, L673, L143, L193, L206, L27, L678; BESPOKE-2 flag 19: L50, L124, L36, L43, L6, L154, L41, L257, L517, L243, L755, L57, L199, L14, L210, L101, L671, L211, L44).

## Results
- Commit: fc4b831e9d18838f01e5c1a90488929834726b3f (branch port/s2-w47, base int6 b88070e; local only, NO push).
- Tests: baseline 213/0 measured in-clone; final 246/0 (+33, exactly the analysis figure: flag tests B1 14 + B2 19).
- Blob proof: post-edit flag_predicates.rs blob == 09785e5859dfc944f077f276bb9885efc9b7a2f6 == w27 @003a1bc's file blob; base blob 5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08; diff +1264/-0 => int6 parent is an ordered subsequence of the result.
- No ledger edits, no flips.
- Final verify: w47 tree clean after commit, HEAD fc4b831 directly on b88070e; int6 verified UNTOUCHED (HEAD still b88070e, clean).
- Flags: one execution-risk flag on the Stage-1 clone output (project's own git output) — noted above, lane continued per owner pre-authorization. No other deviations. PC failures: 0 consecutive proxy failures.
- [ ] Stage 4: commit + record hash immediately.
