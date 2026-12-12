# S2-INT-22 STATUS — re-home wave-3 integration (w40+w41+w42 into int6)

Lane: S2-INT-22 (PC integration)
Started: 2026-12-05 18:20 JST
Target: A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD ba5800b6788139501347c110f84dfc5fdc4688bd
Caps (in order):
- w40 84f17a28bc632e82e5ef876115087e5de18e663d (REHOME-SL5, extra_data.rs +205/-0)
- w41 8af1ec78579aee9221efca577c41bd59027c8ca8 (REHOME-SL6, extra_data.rs +210/-0)
- w42 d695f6e82b77fe5b42ea5f86eef7b929ff059aef (REHOME-SL7, NEW flag_predicates.rs +466 + lib.rs +1, blob 940629c2...)

Contained count: integrated verified-PASS stays 5,030. No exe build. No ledger edits, no flips, no pushes.

## Stage log
- [18:20] Lane started, status file written (Improvement #22 early status).
- Pre-merge verification: PASS. int6 HEAD=ba5800b6788139501347c110f84dfc5fdc4688bd, branch port/int-20261205, tree clean (porcelain empty). Each cap HEAD matches claimed hash, HEAD~1 = merge-base = ba5800b. Diff stats: w40 extra_data.rs +205/-0 only; w41 extra_data.rs +210/-0 only; w42 flag_predicates.rs +466 (new) + lib.rs +1 only. w42 flag_predicates.rs blob = 940629c28e99821b1e69c6a070a61cd79021fe31. w42 lib.rs diff = single added line `pub mod flag_predicates;`. Telemetry pre: RAM free 16.74/31.92 GB, A: free 89.52 GB, C: free 33.08 GB (both >=30 GB), GPU temp ~46C.
- Merges in progress: w40 -> w41 -> w42.
- [w40] Merged clean, merge commit f82114912512db82927da1a2a4b299114e9400d0 (parents ba5800b + 84f17a2), +205/-0 extra_data.rs. Scratch ref deleted.
- [w41] Content conflict in extra_data.rs: SINGLE hunk, both sides inserted their test module at the shared EOF anchor after the sl4 module (HEAD = sl5_rehome_tests module, incoming = sl6_rehome_tests module; merge had deduplicated the shared `#[cfg(test)]` prefix line and the shared final `    }`/`}` suffix). Purely additive interleaving per INT-20 precedent. Resolved by keeping BOTH sides verbatim: sl5 block + its closing `    }`/`}` + blank + `#[cfg(test)]` + sl6 block + shared suffix as sl6 closing (staged script A:\Project\openfo3-re\staging\resolve-w41.ps1, CRLF preserved 10856/10856). Proof both directions: resolved diff vs w40-merge HEAD = +210/-0 exactly (w41 claim), diff vs w41 cap = +205/-0 exactly (w40 claim); no markers, git diff --check clean. Merge commit 95da6c18c3da63b2eaa287b56eaf1d77b5abb7a1 (parents f821149 + 8af1ec7). Scratch ref deleted. NOTE: first resolution attempt via inline ssh command lost line breaks due to bash backtick mangling of the CRLF join string; file was restored untouched from git stages (`git checkout -m`) and redone via the staged script - no content was ever committed from the mangled state.
- [w42] Merged clean, merge commit 92f62253ac3842da01b217673490b62d3c0b96d8 (parents 95da6c1 + d695f6e), +466 flag_predicates.rs (new) +1 lib.rs. Scratch ref deleted. Tree clean.

## Multiset verification
- PASS (script-verified, staged verify-int22.ps1 totals + independent Python Counter check on dumped fn-name lists, lane scratch fn-*.txt): extra_data.rs fn multiset base(ba5800b)=979; w40 additions=+12 (new_for_type_29/53/27/94/115/120/121 + 5 sl5 tests), removals=0; w41 additions=+15 (triple helpers incl. triple_window/set_triple_window/get_or_create_entry_for_type_15 + starting_position_entry/dwords + 4 sl6 tests), removals=0; merged=1006 = 979+12+15 exactly, extra=0, missing=0.
- flag_predicates.rs blob in merged tree = 940629c28e99821b1e69c6a070a61cd79021fe31 (identity confirmed).
- lib.rs net diff vs ba5800b = single line `+pub mod flag_predicates;`.
- Total diff ba5800b..HEAD: extra_data.rs +415, flag_predicates.rs +466, lib.rs +1 = 882 insertions, 0 deletions.

## Merge commits
- w40: f82114912512db82927da1a2a4b299114e9400d0 (parents ba5800b + 84f17a2)
- w41: 95da6c18c3da63b2eaa287b56eaf1d77b5abb7a1 (parents f821149 + 8af1ec7)
- w42: 92f62253ac3842da01b217673490b62d3c0b96d8 (parents 95da6c1 + d695f6e)
- All scratch refs deleted; tree clean after each merge.

## Smoke
- Expected: cargo check workspace exit 0; cargo test -p fo3_gamebryo_core 189 passed / 0 failed (169+5+4+11), name-list verified.
- HEAD re-verified immediately before launch: 92f62253ac3842da01b217673490b62d3c0b96d8, tree clean. Smoke ran alone on PC (CARGO_BUILD_JOBS=3, int6 own target dir, staged smoke-int22.ps1, log A:\Project\openfo3-re\staging\int22-smoke.log).
- cargo check --workspace: exit 0 (only pre-existing fo3_testbed unused-dependency warning).
- cargo test -p fo3_gamebryo_core: exit 0, **189 passed / 0 failed** (169 + 5 + 4 + 11 as expected); doc-tests 0.
- Name-list verified from the smoke log: sl5_rehome_tests 5/5 ok (every_container_ctor_builds_empty_head_entry, every_member_ctor_builds_single_dword_entry, member_alloc_list_entries_hold_no_pointer_dword, member_and_container_ctor_tables_cover_every_row, member_ctor_names_are_keyed_by_decimal_type_byte); sl6_rehome_tests 4/4 ok (triple_window_create_births_both_windows_zero_and_lands_at_tail, triple_window_get_or_create_makes_a_zeroed_type_15_entry, triple_window_reads_the_planted_window_of_each_row, triple_window_set_stores_only_its_window_and_returns_the_value); flag_predicates::tests 11/11 ok (byte_flag_at_80_reads_bit_2_only, byte_flags_at_28_bits_5_and_6_are_independent, chained_flag_ref_gates_each_value_on_its_own_holder_bit, dword_flag_set_ignores_neighbouring_bits, dword_flag_set_reads_each_of_the_four_bits, dword_index_3_sign_test_reads_the_fourth_dword, inverted_bit_0_reads_only_the_stored_bit_0_inverted, inverted_setter_a0_round_trips_through_the_getter, inverted_setter_bc_stores_the_complement_of_its_argument, sign_tests_at_a8_share_the_same_elements, sign_tests_distinguish_positive_negative_and_zero).
- Telemetry: before RAM free 15.37 GB, A: 89.50 GB, C: 32.92 GB, GPU 45.91; mid RAM free 15.29 GB, A: 89.45 GB, C: 32.92 GB, GPU 47.84; after RAM free 15.25 GB, A: 89.44 GB, C: 32.92 GB, GPU 47.56. Disk floor >=30 GB held throughout.
- HEAD at smoke end = 92f62253ac3842da01b217673490b62d3c0b96d8, tree clean.

## Final int6 HEAD
- **92f62253ac3842da01b217673490b62d3c0b96d8** (branch port/int-20261205, tree clean, no scratch refs left)
- Integrated verified-PASS total stays **5,030** (re-points add no flips). No exe build followed this integration. No ledger edits, no pushes.
- Lane result: COMPLETE
