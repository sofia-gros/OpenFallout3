# S2-VV-178-STATUS

- Lane: VV-178 (fix lane, f3blk_00420000_o2.cpp, RA-182 MISMATCH 10 rows)
- Binary md5 self-verified: cca1519163124089e768cfe336c416a5 (matches brief)
- Work copy: ~/workspace/openfallout3/vv-178/crate/ (successor copy of vv-165/crate; vv-165 untouched — verified by diff: only the 8 target files + Cargo.toml/lock package rename differ)
- Deliverable: ~/workspace/openfallout3/vv-178/crate/ ; logs: vv-178/test-final.log, vv-178/mutant.log
- Completed: 2026-12-08 (JST). HOLD: none. No bug-fixed special handling declared for any row.

## Self-verification of RA-182 claims (canon text + binary read by me, RA text treated as claims)
- 00421cf0: canon L35845 — alloc, then the 28-byte copy call BEFORE `if(copy)`; AddHead inside the if. CONFIRMED.
- 00422420: canon L42724-26 — `copy = new Entry; CopyBytes(copy, value, sizeof(Entry)=8); head.Add(copy);` copy unconditional, null test inside Add. CONFIRMED. 004224d0: same shape, sibling segment L42734-42790, token 0x00f479d4. CONFIRMED.
- 00425620: canon L36430-32 — length=strlen+1, name=alloc(length), bounded copy call unconditional right after. CONFIRMED.
- 00422ba0: canon L19089-93 — node build, SetValue, then `h = new Holder; h->Set(node); return h;` inside if(src). CONFIRMED.
- 00422d70: canon L32967-70 — `out = new Outer; h = new Holder; h->Set(node); out->attach(h)` order. CONFIRMED.
- 00427bc0: canon L26049 global store = the name getter's return value itself; L26053 error call = (format, choice, name). CONFIRMED. Binary: format string "MODEL ERROR: Could not %s file '%s'." byte-exact at VA 0x00db7da4 (file offset 0x9b67a4, found by my own scan of Fallout3.exe).
- 0042be50: canon error call (segment L17407-17559) carries the same format string + choice + name getter call. CONFIRMED.
- 0042d4e0: canon L39506 virtual GetName declared; L39521 owner->GetName() evaluated as the path-build call argument. CONFIRMED.
- 0042d8b0: canon L37193 virtual GetName; L37221 source->GetName() in the concat call; L37224 the cache getter evaluated TWICE in the && chain. CONFIRMED.

## Per-row fixes (call structure reproduced at the seam; no special handling)
1. 00421cf0 (f00421cf0.rs): byte-copy seam added and invoked UNCONDITIONALLY after the record allocation with the possibly-null destination token; only AddHead remains under the copy!=0 guard, as in canon. The inline arena write was replaced by the seam (the seam is the copy operation).
2. 00422420 (f00422420.rs): byte-copy seam invoked unconditionally after the entry allocation; Add stays unconditional (its internal null test is the shared list helper's, as before).
3. 004224d0 (f00422420.rs, shared core): same fix; token 0x00f479d4 unchanged.
4. 00425620 (f00425620.rs): allocation seam now returns the destination token; the bounded-copy seam is invoked unconditionally with (dest, length, source) in canon order, before the registry insert.
   Note on rows 1-4: the canon's null-destination copy is reproduced as a seam INVOCATION with destination token 0 — the call element, its order and its argument list are exactly canon's; the seam implementation owns what a write to that destination means (in the real runtime it is the faulting write, per the RA-149 precedent shape the brief directed). No row was declared bug-fixed-special and none is held.
5. 00422ba0 (f00422ba0.rs): new_holder + holder_set(holder, node) seams added; canon order getters -> SetValue (in node build) -> new Holder -> Set(node); the function now returns the holder together with the node. Absent source: no holder, as canon (h stays null).
6. 00422d70 (f00422ba0.rs): holder_set(h, node) seam added between new_holder and attach, canon order new Outer -> new Holder -> Set(node) -> attach(out, h); the node now reaches a seam.
7. 00427bc0 (f00427bc0.rs): (a) the global slot field now stores the name getter's actual return value at the store point (was the constant marker 1); reset to empty at body end as canon's null store. (b) error_log seam signature is now (format, choice, name) and is called with the literal format "MODEL ERROR: Could not %s file '%s'.".
8. 0042be50 (f0042be50.rs): error_log seam likewise gains the format string as first argument.
9. 0042d8b0 (f0042d8b0.rs): (a) the source-name input is replaced by the source object id + a name-getter seam evaluated in-body at the concat point. (b) the cache getter is evaluated twice in the condition exactly as canon: first for the null test (short-circuit preserved), second for the lookup receiver.
10. 0042d4e0 (f0042d4e0.rs): the owner-name input is replaced by the owner object id + a name-getter seam evaluated in-body at the path-build point (after the prefix build, as the concat argument).

Untouched: all 70 PASS rows (diff confirms only the 8 files above changed); the RA-182 PASS elements inside the 10 rows (cast tokens, caps, call counts elsewhere) were preserved.

## Tests (real execution, log read and counted by me)
- Corrected crate: `cargo test` under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, dedicated CARGO_TARGET_DIR (deleted after), rustc 1.99.1: **97 passed / 0 failed** (vv-178/test-final.log). VV-165 had 84; +13 new tests.
- Discrimination (mutant): scratch copy with each fix reverted to the VV-165 shape (copy guarded by alloc success; Holder/Set dropped; format argument blanked; global store reverted to a non-getter value; cache getter collapsed to one evaluation; name getters replaced by snapshots): **12 of the 13 new tests FAIL** on the mutant, the other 85 tests still pass (vv-178/mutant.log). The one new test that passes on both shapes by design is `cache_getter_null_short_circuits_second_evaluation` (it pins the short-circuit behavior common to both; the double-evaluation discrimination is carried by its sibling test with distinct return values 5/9). Mutant crate and both target dirs deleted after the runs.
- New discrimination tests: byte_copy_called_even_when_alloc_fails (00421cf0), ..._2420 / ..._24d0, copy_called_even_when_alloc_fails (00425620), holder_constructed_and_set_with_node_after_value, outer_order_is_outer_holder_set_attach_with_node, error_call_carries_format_string_and_args (x2), global_slot_stores_the_getters_own_return_value (observed by unwinding out of the open seam before the end-of-body reset), cache_getter_evaluated_twice_and_second_result_is_receiver, name_getter_called_on_owner_and_result_built_into_path, plus bounded_260_and_fallback_data_reaches_load now asserting the name getter is called on the source object.

## Rules observed
- No ledger flip, no PC access, no key material touched, /tmp not used for lane scratch (canon extracts under vv-178/scratch/canon/), target dirs deleted, no decompiler-derived identifiers in ported code or comments.
