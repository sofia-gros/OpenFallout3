# S2-RA-REHOME-BESPOKE-4-FP — STATUS (independent re-point re-audit)

Lane: S2-RA-REHOME-BESPOKE-4-FP, VM-side independent element re-audit, read-only (no commits, no PC builds).
Scope: commit 34485c033aa88ecb636613ff712cb75e63253050 on branch port/s2-w50 (PC A:\Project\openfo3-s2-w50), single file crates/fo3_gamebryo_core/src/flag_predicates.rs, +838/-0 vs base int6 @ 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5. 17 rows: L741, L742, L816, L820, L831, L754, L841, L49, L90, L94, L96, L246, L247, L249, L253, L254, L516 — all class A verbatim carries from w27 @ cbe269d475aa19905892b3a8413d149a7209702e per analysis.
Prior proof: S2-RA-GEN-S001-BESPOKE-4-STATUS.md proved these elements against the binary on the w27 basis (24 PASS / L205 FAIL there). This lane: RE-POINT proof only — element-identity of the int6-lineage bodies @ 34485c0 vs the proven w27 bodies @ cbe269d.
Exe MD5 verified this lane: cca1519163124089e768cfe336c416a5 (matches brief; no binary re-derivation was needed — see identity proof: there are NO non-mechanical differences to analyse).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rhb4fp/ (new2/base2/w272 .rs + .lf.rs, added_segments.txt). NOTE: first fetch via PowerShell `>` re-encoded to UTF-16 and corrupted line counts — discarded; re-fetched via `cmd /c git show > file` + scp (inline quoted options), sizes/hashes then exact.

## Identity proof (hash cross-proof, all three files)
Fetched per-file via PC `git show` (cmd redirection, raw bytes), CRLF count 0 in all (repo content is LF; raw = normalized):
| file | bytes | lines | SHA-256 (raw=norm) | git blob SHA-1 (locally computed) | PC `git rev-parse <commit>:<path>` |
|---|---|---|---|---|---|
| new @ 34485c0 | 129,569 | 3,638 | d43bf9ca726286aacd54fad2582106daa36271f5bdcec05082b83c28af6e9141 | a43e7ecb75e856e1a21952accab971e131c956ce | a43e7ecb75e856e1a21952accab971e131c956ce ✓ |
| base @ 2b5a302 | 98,720 | 2,800 | b2f2f85bb75824cc13efdaa391b921a607492dee6b8c9ba89a37b2b647cbf2e2 | 85ac1d484dd61dc10c57e8806da26db14f3da650 | 85ac1d484dd61dc10c57e8806da26db14f3da650 ✓ |
| w27 @ cbe269d | 131,047 | 3,667 | 907281023efad2f59fc3febbfd155c59d1aed236f215bfc292b61ddcd2e66ba6 | 10365fc0525750892b5cfb8087f4bfbf4e96f6f8 | 10365fc0525750892b5cfb8087f4bfbf4e96f6f8 ✓ |
- w27 SHA-256 90728102… exactly reproduces the analysis lane's recorded w27_flag.norm hash — the w27 basis file is the same file RA-B4/analysis audited.
- Commit identity re-verified on PC: HEAD 34485c0, parent 2b5a302, `git show --stat` = 1 file, 838 insertions, 0 deletions ✓ (matches finisher record; baseline 278/0 and post-edit 288/0 are the finisher's PC runs — this RA lane is VM-only per brief, build/test covered by CK lane).

## Structural diff (base → new)
SequenceMatcher opcodes: equal 0–1967, INSERT 576 lines (new 1968–2543), equal, INSERT 262 lines (new 3376–3637), equal. Total inserted = 838, zero deletions/replacements/modifications of any existing line. Line counts 2,800 → 3,638 ✓.

## Segment identity (the re-point proof proper)
- Impl block (new 1968–2543, 576 lines) vs w27 impl segment (w27 lines 1968–2553, 586 lines): unified diff = ONLY (a) removal of the 10-line L205 `floats_approximately_equal` fn + its doc comment (11 lines with blank separator — the RA-B4 FAIL body, excluded by design), and (b) one extra trailing blank line at the block end (mechanical placement). Every other line byte-identical, in the same order.
- Test block (new 3376–3637, 262 lines) vs w27 test segment (w27 lines 3387–3665, 279 lines): unified diff = ONLY removal of the L205 test `floats_approximately_equal_follows_x87_compare` (18 lines incl. separator) + one trailing blank line. Every other line byte-identical.
- Owners present in impl block (18 structs, exactly the expected set): BitWordAtC, StateValueAtC, KeyedSlotNode, KeyedSlotChain, TypedItemArray, TypedItem, FormTypeTable, CandidateForm, FormHolder, LinkedFormItem, LinkedFormChain, SwappableQuad, SwappableEightWords, SwappableNineWords, QuadDwordLink, PairDwordLink, PairChainHead, PairChainHolder; shared private `walk_for_key` present (3 mentions: def + 2 callers, as on w27). No extra owner/fn carried.

## Per-row verdicts — all PASS (element-identical to the RA-B4-proven w27 bodies)
- L741 BitWordAtC::bit — PASS. Body byte-identical to w27 (segment diff clean); RA-B4 binary proof carries.
- L742 BitWordAtC::set_bit — PASS. Same owner block, byte-identical; shared test carried (below).
- L816 KeyedSlotChain::find_keyed_node — PASS. Byte-identical incl. shared `walk_for_key` and the disclosed mid-chain-empty UB comment choice (preserved verbatim).
- L820 KeyedSlotChain::find_keyed_node_scanned — PASS. Byte-identical, same shared walk.
- L831 KeyedSlotChain::set_flag_for_key — PASS. Byte-identical (stop-at-empty defined behaviour preserved).
- L754 StateValueAtC::value — PASS. Byte-identical incl. table 0.25/0.5/0.75/1.0 and the ≥5 fall-through disclosure (analysis §7.5 preserved verbatim).
- L841 TypedItemArray::set_marker_for_type — PASS. Byte-identical (movzx semantics preserved).
- L49 LinkedFormItem::candidate_if_type_flag_set — PASS. Present at new line 2274 (signature with `<'a>`), byte-identical within segment; FormHolder/CandidateForm/FormTypeTable owners carried.
- L90 LinkedFormChain::any_item_matching_candidate — PASS. Byte-identical (ptr::eq + bit-22-clear).
- L94 LinkedFormChain::any_holder_flags_match_mask_with_bit_22_clear — PASS. Byte-identical.
- L96 LinkedFormChain::any_holder_bit_22_set — PASS. Byte-identical.
- L246 SwappableQuad::swap_all_bytes — PASS. Byte-identical ([u32;4]).
- L247 SwappableNineWords::swap_all_bytes — PASS. Byte-identical ([u32;9] — the RA-B4 binary-confirmed 9-word mapping preserved).
- L249 SwappableEightWords::swap_all_bytes — PASS. Byte-identical ([u32;8]).
- L253 QuadDwordLink::differs_from — PASS. Byte-identical.
- L254 PairDwordLink::differs_from — PASS. Byte-identical.
- L516 PairChainHolder::differs_from — PASS. Byte-identical (marker byte first, then Vec incl. length; PairChainHead carried).

## Tests carried — PASS
Exactly 10 new #[test] fns (file total 70 → 80), names AND bodies byte-identical to w27: bit_word_at_c_tests_and_sets_bits_below_30 (L741/L742), keyed_slot_chain_search_and_flag_write (L816/L820/L831), state_value_at_c_uses_the_binary_table (L754), typed_item_array_sets_marker_only_on_matching_type (L841), linked_form_item_candidate_is_gated_by_table_flag_and_type_byte (L49), linked_form_chain_candidate_match_uses_identity_and_bit_22 (L90), linked_form_chain_predicates_follow_holder_flags (L94/L96), swappable_word_groups_swap_every_word (L246/L247/L249), dword_link_difference_covers_presence_and_values (L253/L254), pair_chain_difference_covers_marker_values_and_length (L516). Matches analysis §3 / finisher record (278+10=288).

## Near-miss pairs — DISTINCT, PASS (analysis §5.4)
Counts (new file; base counts in parens): KeyedSlotChain 6 (0) vs KeyedEntryChain 3 (3, untouched BESPOKE-3 owner); SwappableQuad/NineWords/EightWords 3 each (0) vs SwappableTriple 3 (3), SwappableHeaderWords 3 (3), FourWordDigest 3 (3) — swap_all_bytes total 3→6, one per owner as on w27; QuadDwordLink 7 / PairDwordLink 7 (0) vs LinkedDwordHolder 13 (13) and DwordAtC 7 (7) — differs_from total 5→8, per-owner; FormTypeTable 6 (0) vs RecordTypeTable 9 (9); StateValueAtC 7 (0) vs StateCode 8 (8, pre-existing int6 owner untouched — the equal-regions diff proves no existing line changed). No merges, no collisions.

## L205 exclusion — PASS
`floats_approximately_equal` count: new file 0, base 0, w27 12 (fn + test + calls). Neither the f64 FAIL body nor its test was carried; the only other "float" identifiers in the new file are pre-existing base content in equal regions. L205 remains unflipped/under its RA-B4 FAIL pending its own FIX re-audit, exactly as analysis §4/§8 require.

## Naming grep — PASS
Over both added blocks: FUN_ 0, DAT_ 0, Cls_ 0, GlobalObject 0, no canon VA strings (41dc60/41f1e0/41df00/41fe70/402150/4034a0/409db0/40ea70/408df0 all 0). Long hex literals present are test data values only (0x01020304, 0x04030201, 0xA0B0C0D0, 0xD0C0B0A0, 0x80000001, 0xFFFFFFFF, 0x01000080) and field offsets (0xC/0x58/0x60/0x98 etc.) per module convention — no addresses.

## Verdict: 17/17 PASS — re-point proof complete
The 17 flag_predicates rows' bodies and tests at 34485c0 are element-identical to the w27 @ cbe269d bodies RA-GEN-S001-BESPOKE-4 proved against the binary; the sole differences from the w27 segment are the by-design L205 exclusion and one trailing blank line per block. No non-mechanical difference exists, so no new binary analysis was required. These 17 rows are clear to re-point onto commit 34485c033aa88ecb636613ff712cb75e63253050 (branch port/s2-w50, base int6 2b5a302) in the batch lane's re-point statement, subject to the batch tripwire (integrated snapshot 293/0 incl. the XD slice, covered by CK/batch lanes — not this VM lane).

## Stage log
- [x] Stage 0: early status written; analysis §3/§5.4, impl+finisher status, original RA-B4 status read. Exe MD5 verified.
- [x] Stage 1: PC commit identity verified (HEAD/parent/stat); per-file git show fetches (cmd method) for new/base/w27; SHA-256 + git blob SHA-1 cross-proof all exact (table above).
- [x] Stage 2: structural diff (pure insertions, 838); segment diffs vs w27 (only L205 removal + blank lines); per-row, tests, near-miss, L205-absence, naming checks all done.
- [x] Stage 3: final verdicts recorded (17/17 PASS).
- Flags: none. No tool result was flagged. Read-only throughout; no commits, no PC builds.
