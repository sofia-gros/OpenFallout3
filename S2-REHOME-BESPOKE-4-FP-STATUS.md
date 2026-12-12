# S2-REHOME-BESPOKE-4-FP — STATUS

Lane: S2-REHOME-BESPOKE-4-FP-IMPL (PC implementation lane, OpenFallout3 STEP 2). FINISHER: S2-REHOME-BESPOKE-4-FP-FIN (this lane continues the file from Stage 1 onward).
Task: re-home the 17 flag_predicates BESPOKE-4 rows onto the int6 lineage.
Worktree: A:\Project\openfo3-s2-w50 (LOCAL clone of A:\Project\openfo3-int6), branch port/s2-w50.
Required base: int6 HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (INT-25 head) — verified before branching; STOP if different.
Source basis: w27 implementations @ cbe269d (A:\Project\openfo3-s2-w27), verbatim carries per S2-REHOME-BESPOKE-4-ANALYSIS-STATUS.md §3.
Target file ONLY: crates/fo3_gamebryo_core/src/flag_predicates.rs. No ledger edits. Local commit only, no push.
Private target dir: A:\tmp\s2t-w50. cargo = C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=3.
Owner pre-authorization: git/builds/tests on this project's own worktrees pre-authorized (2026-11-26 standing + 2026-12-04 23:33 order). Flagged project output: noted here, work continues.

## Scope — 17 rows, ALL class A verbatim new-owner carries (analysis §3)
| ledger line | target (owner :: method) | tests |
|---|---|---|
| L741 | BitWordAtC::bit (+ new owner) | shared with L742 |
| L742 | BitWordAtC::set_bit | +1 test for the pair: bit_word_at_c_tests_and_sets_bits_below_30 |
| L816 | KeyedSlotChain::find_keyed_node (+ KeyedSlotChain/KeyedSlotNode) | shared trio test |
| L820 | KeyedSlotChain::find_keyed_node_scanned | shared |
| L831 | KeyedSlotChain::set_flag_for_key | +1: keyed_slot_chain_search_and_flag_write |
| L754 | StateValueAtC::value (+ new owner) | +1: state_value_at_c_uses_the_binary_table |
| L841 | TypedItemArray::set_marker_for_type (+ TypedItemArray/TypedItem) | +1: typed_item_array_sets_marker_only_on_matching_type |
| L49 | LinkedFormItem::candidate_if_type_flag_set (+ LinkedFormItem/FormHolder/CandidateForm/FormTypeTable) | +1: linked_form_item_candidate_is_gated_by_table_flag_and_type_byte |
| L90 | LinkedFormChain::any_item_matching_candidate (+ LinkedFormChain) | +1: linked_form_chain_candidate_match_uses_identity_and_bit_22 |
| L94 | LinkedFormChain::any_holder_flags_match_mask_with_bit_22_clear | shared pair test |
| L96 | LinkedFormChain::any_holder_bit_22_set | +1: linked_form_chain_predicates_follow_holder_flags |
| L246 | SwappableQuad::swap_all_bytes (+ new owner) | shared trio test |
| L247 | SwappableNineWords::swap_all_bytes (+ new owner) | shared |
| L249 | SwappableEightWords::swap_all_bytes (+ new owner) | +1: swappable_word_groups_swap_every_word |
| L253 | QuadDwordLink::differs_from (+ new owner) | shared pair test |
| L254 | PairDwordLink::differs_from (+ new owner) | +1: dword_link_difference_covers_presence_and_values |
| L516 | PairChainHolder::differs_from (+ PairChainHolder/PairChainHead) | +1: pair_chain_difference_covers_marker_values_and_length |

NOT in slice: L205 (PENDING-FIX in analysis; its FIX landed on the w27 basis @ a5219ef per the brief, but the analysis §8 slice plan assigns only the 17 rows above to this FP slice — no deviation taken; L205 stays for its own re-audit/re-home).

## Expected counts
- Baseline (int6 @ 2b5a302, pre-edit): fo3_gamebryo_core = 278 passed / 0 failed.
- Post-edit: 288 passed / 0 failed (278 + 10). Any other count = stop-and-diagnose.

## Near-miss pairs to keep DISTINCT (analysis §5.4)
KeyedSlotChain (B4) vs KeyedEntryChain (BESPOKE-3, INT-25); SwappableQuad/EightWords/NineWords (B4) vs SwappableTriple/SwappableHeaderWords/FourWordDigest (int6); QuadDwordLink/PairDwordLink vs LinkedDwordHolder/DwordAtC; FormTypeTable (B4) vs RecordTypeTable (int6); StateValueAtC (B4) vs StateCode (int6).

## Naming rule
Descriptive names only — no decompiler identifiers, no canon addresses in code/comments/tests.

## Stage log
- [x] Stage 0: analysis + GEN-B4 + RA-B4 records read in full; this status file written FIRST.
- [!] Stage 1 PARTIAL — FLAGGED: the `git clone --local` command's tool result was flagged by an execution-risk check (system notice). The clone itself completed BEFORE the flag: its output reported "Cloning into 'A:\Project\openfo3-s2-w50'... done." and `git rev-parse HEAD` printed **2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5** — exactly the required INT-25 base; `git status --porcelain` printed nothing (clean). Disk telemetry before the clone: A: 81.8 GB free, C: 32.4 GB free (both ≥ 30 GB floor). Per the system notice, this lane did NOT proceed to run further git/cargo commands inside the cloned worktree on its own authority, and stopped here. Per the owner's standing rule (2026-11-26, AGENTS.md execution-risk rule) and this lane's brief, the correct continuation is for the parent/manager to re-dispatch a finisher lane with the owner pre-authorization stated explicitly in its brief; the remaining steps are Stages 1 (branch + identity) through 5 below, unchanged. The worktree A:\Project\openfo3-s2-w50 exists on the PC at the verified base HEAD; the finisher lane should reuse it (verify HEAD again before branching) rather than re-cloning.
- [x] Stage 1 (finisher S2-REHOME-BESPOKE-4-FP-FIN): w50 HEAD re-verified = 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5, tree clean (no re-clone). Branch port/s2-w50 created; git identity set (sofia-gros <sofiagros4@gmail.com>). Telemetry: A: 81.8 GB free, C: 32.4 GB free (both >= 30 GB floor). Process check: cargo/rustc running on the PC are building fo3_viewer in A:\Project\openfo3-int6 (milestone exe rebuild) — NOT against w50; no w50 cargo/rustc. Proceeding.
- [x] Stage 2: baseline cargo test -p fo3_gamebryo_core = **278 passed / 0 failed** exactly (CARGO_EXIT=0; log A:\Project\openfo3-re\staging\s2w50-baseline.log). Collision re-verify vs actual base file (2,800 lines, CRLF): zero hits for every bespoke-4 owner/test identifier.
- [x] Stage 3: 17 rows implemented in flag_predicates.rs as verbatim carries from w27 @ cbe269d (impl block = w27 lines 1968–2553 minus the L205 float fn; tests = w27 lines 3387–3665 minus the L205 float test). Assembled locally: pure insertions only (0 deletions, 838 added lines; 2,800 → 3,638 lines), exactly the 10 expected new tests, no floats_approximately_equal, no decompiler identifiers / canon addresses.
- [x] Stage 4: post-edit cargo test -p fo3_gamebryo_core = **288 passed / 0 failed** exactly (278 + 10; CARGO_EXIT=0; log A:\Project\openfo3-re\staging\s2w50-postedit.log). Telemetry before run: A: 81.4 GB, C: 32.4 GB free; no cargo/rustc against w50.
- [x] Stage 5: single commit on port/s2-w50 — **34485c033aa88ecb636613ff712cb75e63253050** ("Re-home BESPOKE-4 flag_predicates rows (17) onto int6 lineage"), 1 file changed (crates/fo3_gamebryo_core/src/flag_predicates.rs), 838 insertions, 0 deletions; process check immediately before commit: no cargo/rustc against w50; tree clean after commit. Local commit only, no push. No ledger edits.
  - 17 rows committed: L741 BitWordAtC::bit; L742 BitWordAtC::set_bit; L816 KeyedSlotChain::find_keyed_node; L820 KeyedSlotChain::find_keyed_node_scanned; L831 KeyedSlotChain::set_flag_for_key; L754 StateValueAtC::value; L841 TypedItemArray::set_marker_for_type; L49 LinkedFormItem::candidate_if_type_flag_set; L90 LinkedFormChain::any_item_matching_candidate; L94 LinkedFormChain::any_holder_flags_match_mask_with_bit_22_clear; L96 LinkedFormChain::any_holder_bit_22_set; L246 SwappableQuad::swap_all_bytes; L247 SwappableNineWords::swap_all_bytes; L249 SwappableEightWords::swap_all_bytes; L253 QuadDwordLink::differs_from; L254 PairDwordLink::differs_from; L516 PairChainHolder::differs_from. (+10 tests as tabled in the scope section.)
- Flags: none in the finisher lane. (Predecessor's Stage-1 execution-risk flag on this project's own git output is recorded in its stage log above; per the owner's standing pre-authorization the finisher noted it and continued.)
