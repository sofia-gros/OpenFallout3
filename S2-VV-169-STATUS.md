# S2-VV-169 STATUS (f3blk_00420000_o2.cpp 9-row fix lane)

- Started 2026-12-08 13:03 JST. Fix only; no ledger flips, no PC access, existing draft trees untouched.
- Canon: f3_decomp/src/f3staging/f3blk_00420000_o2.cpp (46,800 lines).
- Binary: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 — verified by md5sum, matches task value.
- RA-176 verdicts treated as claims; every row re-verified below against canon text + binary before fixing.

## Self-verification of RA-176 claims (all 9 CONFIRMED, plus 1 additional diff found in D)

### A. Smart-pointer assignment refcount (canon operator= pattern: if old!=new { if old: DecRef (DeleteThis at 0); store; if new: IncRef })
- 004250d0 (canon lines 18329-18370): NamedRef ctor, m_ref = ref. Binary 0x4250fd zeroes m_ref first, then full assignment inlined at 0x425133-0x42516a: dec path via import [0xd9b064] at 0x425149 (dead, old==0), store 0x42515e, inc via [0xd9b068] at 0x425167 on ref+4. CONFIRMED.
- 004258e0 (canon lines 1905-1975): SmartPtr operator= defined in segment; ctor unk30 = object. Binary: member zeroed at 0x425922, dec import at 0x425945, store 0x42595a, inc import at 0x425963. CONFIRMED.
- 00426480 (canon lines 26161-26225): Ptr operator= in segment; first = a, second = b. Binary: dec calls 0x426506 / 0x42653d, inc 0x426524 / 0x42655b, DeleteThis virtual calls. CONFIRMED.
- 004266b0 (canon lines 14156-14236): RefPointer operator= in segment; slots[i] = get(i) inside `check(i) && state != 6`. Binary loop: dec import 0x4266ed, DeleteThis 0x4266fe, store 0x426702, inc import 0x42670b. CONFIRMED.
- 00426d80 (canon lines 6748-6760): unk30 = object (SmartPtr of 004258e0). Binary: member zeroed 0x426dc2, unk34=3 stored before assignment (init-list order), dec import 0x426de8, store 0x426dfd, inc import 0x426e06. CONFIRMED.
- 00427050 (canon lines 6975-7015): m_a = a, m_b = b (NiPointer). Binary: two dec/inc pairs at 0x4270b7/0x4270d5 and 0x4270ee/0x4270ff. CONFIRMED. Note: canon segment's RefB::DecRefCount has NO DeleteThis (plain decrement) while RefA's does — implemented per-type.

### B. 00421d90 (canon lines 24274-24340)
- Canon: prev branch calls prev->FUN_00421610(item), which itself frees the unlinked node via heap free (head case frees `first`, mid case frees `cur`); then Owner frees item. Binary: 0x421d90 calls 0x421610 then free 0x86ba60 (0x421dd6); 0x421610 internally calls free 0x86ba60 at 0x421668 / 0x421697. Draft passes `&mut |_| {}` as free_node. CONFIRMED (canon 2 frees vs draft 1 on non-head hit).

### C. 00421010 (canon lines 5568-5601)
- Canon: `for (i=0; i<size; i++) { if (v > thr) { move; size--; i--; } }` — unsigned i. Binary: `sub $0x1,%edi` at 0x42107b, `add $0x1,%edi` at 0x42107e, unsigned `jb` compare at 0x421084. At i=0 removal, i wraps to UINT_MAX then ++ returns to 0, re-examining index 0. Draft keeps i=0 then i+=1, skipping re-examination. CONFIRMED. (For i>0 draft and canon agree; n clamp `if n>=1 n=1` matches binary 0x421058-0x42105d.)

### D. 00425190 (canon lines 41631-41925)
- Pattern: binary at 0x425247-0x425254 loads first->name (+8), null-tests it, pushes pattern pointer 0xdb7a04 and calls matcher 0xbc84f0. String at file offset 0x9b6404 decoded by me: "Bip[0-9][0-9]". Matcher body read in f3blk_00bc0000_o2.cpp (0x00bc84f0 wrapper at line 32072; core matcher 0x00bc81e0 at line 5562: wildcard ?, *, [...] classes with ^ invert, - ranges, backslash escape; char fold 0x00bc81c0 at line 24404: toupper unless global flag bit0). Draft uses plain equality. CONFIRMED, counterexample "Bip01".
- Notify guard: canon `if (*node->NameAddr())` pointer-null test; binary 0x425406-0x42540f compares *(node+8) against 0. Draft `!node_name.is_empty()`. CONFIRMED.
- ADDITIONAL DIFF FOUND (not in RA-176): the node member assignment itself is a smart-pointer assignment — canon calls the setter at 0x8e9650 for both branches (binary-verified: dec import 0x8e9667 + DeleteThis, store 0x8e967c, inc import 0x8e9684) and operator= in the scan branch (binary dec 0x42534d / inc 0x42536c region). The member persists across calls, so replacing a previously held node decrements (and may delete) it and increments the new one; the draft's plain `state.node = Some(...)` drops both effects. Fixed together with D: node assignment now goes through the same assign trace, with per-object counts held in the state model.
- Fresh-node name value: base ctor at 0x824e90 stores name (+8) from global pointer [0xe207a8] (line 0x824ea3), i.e. a non-null shared default name — modelled as Some("") for a newly created node. Adopted node keeps the entry's name pointer as-is (None = null, Some("") = non-null empty).

## Build plan
- New crate: ~/workspace/openfallout3/vv-169/crate/ (package vv169_fixes). Modules: refptr (assign trace), rows_a (6 smart-pointer rows), row_b, row_c, row_d (incl. literal translation of the canon wildcard matcher).
- Discriminating tests count side effects (inc/dec/delete events and counts, free call count/order, re-examination at index 0, pattern acceptance set, notify on non-null empty name, node-assign counts). After green, an old-form scratch copy (plain stores / no-op free / i+=1 skip / equality + empty-guard) must FAIL the same tests; results recorded here.

## Fixes applied (per row)
- A/004250d0 `NamedRefEntry::new` (rows_a.rs): after alloc(strlen+1 seam) the reference is stored via the full smart-pointer assignment trace (member starts at 0, so a non-null ref is incremented once). Canon f3blk_00420000_o2.cpp:18329-18370; binary inc at 0x425167.
- A/004258e0 `ArgCtor::new`: field_30 assigned via the trace (increment on non-null object); field_34=false, field_0c=5 kept. Canon:1905-1975; binary inc at 0x425963.
- A/00426480 `fetch_pair`: first/second assigned via the trace in order (dec old + DeleteThis at zero, store, inc new), between the get_pair seam and the type==7 process seam. Canon:26161-26225; binary dec 0x426506/0x42653d, inc 0x426524/0x42655b.
- A/004266b0 `fill_slots`: slots changed to object ids ([u32; 20]); each slot assigned via the trace only inside `check(i) && state != 6`. Canon:14156-14236; binary dec 0x4266ed, store 0x426702, inc 0x42670b.
- A/00426d80 `derived_init`: smart member assigned via the trace. Canon:6748-6760; binary inc at 0x426e06.
- A/00427050 `PairRefCtor::new`: both members assigned via the trace; member a deletes on zero, member b uses the plain decrement (canon segment's second ref type has no DeleteThis). Canon:6975-7015; binary dec/inc pairs 0x4270b7/0x4270d5, 0x4270ee/0x4270ff.
- B/00421d90 `remove_by_key` (row_b.rs): takes a real `free_node` seam again and passes it to the unlink helper, restoring the node free inside the helper (order: node free, then item free). Canon:24274-24340; binary free calls inside the helper at 0x421668/0x421697, item free at 0x421dd6.
- C/00421010 `compact_float_array` (row_c.rs): index is u32 with wrapping_sub on removal and wrapping_add as the loop increment, exactly the canon/binary trace (binary sub at 0x42107b, add at 0x42107e), so index 0 is re-examined after a removal there. Canon:5568-5601.
- D/00425190 `load_model_into_node` (row_d.rs): (1) name test is the canon wildcard matcher (literal translation of the matcher in f3blk_00bc0000_o2.cpp:5562, fold per :24404 — toupper unless the case-sensitive flag input is set) against the pattern "Bip[0-9][0-9]" (binary call at 0x425254, string decoded at file offset 0x9b6404); (2) Notify guard is a name-pointer null test (name modelled as Option: None = null; a non-null empty name notifies; binary compare at 0x42540c); (3) additional diff: the node member assignment runs the smart-pointer trace with per-object counts in the state (setter binary-verified at 0x8e9650: dec 0x8e9667, store 0x8e967c, inc 0x8e9684). Fresh-node name = Some("") from the base ctor's shared default name pointer (binary 0x824ea3). Note: the matcher's path-normalization pre-pass depends on a global flag word (split/copy modes); the seam takes already-normalized strings, which is the identity mode — recorded here as the one abstraction kept from the draft.

## Test results (measured, logs read directly)
- Fixed crate: `cargo test` (flock-serialized, CARGO_BUILD_JOBS=2, dedicated target dir, toolchain 1.99.1): 21 passed, 0 failed (tests/discriminating.rs, 21 tests; lib unit tests 0; doc tests 0).
- Discrimination proof: an old-form scratch copy (all 9 fixes mechanically reverted to the draft forms: plain stores, no-op free closure, i==0 keep + i+=1, string equality + empty-string notify guard, plain node store) ran the same 21 tests: 9 passed, 12 FAILED — failing tests cover every row: named_ref_new_increments_ref, arg_ctor_increments_object, derived_init_increments_object, pair_ref_new_increments_both, fetch_pair_replaces_with_dec_and_inc, fill_slots_assigns_with_dec_and_inc (A), remove_by_key_non_head_frees_node_then_item (B), compact_reexamines_index_zero_after_wrap (C), load_pattern_match_creates_new_node_and_attaches, load_non_matching_name_adopts_first_entry, load_replacing_held_node_decrements_and_deletes_it, load_notify_fires_for_non_null_empty_name (D). The 9 passing tests are the control cases (null/same-value/head-path/below-threshold/matcher unit tests) where old and new forms agree.
- Old-form scratch and both target dirs deleted after recording. No decompiler-derived identifiers in the crate (grep for FUN_/DAT_/Cls_ over crate/: no hits). Existing draft trees untouched; no ledger flips; PC untouched.

## COMPLETE 2026-12-08 — ready for independent RA re-audit.
