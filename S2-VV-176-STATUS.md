# S2-VV-176 STATUS (fix for 00425190 residual: assign_node same-id no-op)

- Started 2026-12-08 13:14 JST. Fix only, 1 row (00425190 assign_node same-value handling); no ledger flips, no PC access, vv-169 tree untouched.
- RA-183 claims treated as claims; re-verified below by myself against canon text + binary.

## Self-verification (done before editing)
- Binary md5: cca1519163124089e768cfe336c416a5 — verified by md5sum, matches task value.
- Setter 0x8e9650 disassembled by me (objdump on work/p3/Fallout3.exe):
  - 0x8e9659: edi = old value *(this); 0x8e965b: cmp new(ebx), old(edi); 0x8e965d: je 0x8e968a.
  - 0x8e968a is the epilogue (pop edi / mov eax,esi / pop esi / pop ebx / ret 4): on old==new the function performs NO decrement, NO store, NO increment, and no other state change — a complete no-op (only the return of `this` in eax, which is not state).
  - Non-equal path confirmed unchanged scope: dec via import [0xd9b064] at 0x8e9667 + DeleteThis vcall at 0x8e9678 when dec==0, store at 0x8e967c, inc via import [0xd9b068] at 0x8e9684.
- Canon text agrees: setter body in f3blk_00420000_o2.cpp:16172 wraps the whole dec/store/inc in `if (obj != p)`.
- Current impl defect confirmed by reading vv-169/crate/src/row_d.rs: `assign_node` has an `else { state.node = Some(new_node); }` branch, so on old_id==new_id it replaces the held NodeModel (attached/child/name all reset to the newly constructed one) while counts stay unchanged — exactly the RA-183 counterexample shape. RefCounts::assign in refptr.rs already does nothing on equality, so the fix mirrors it.
- Scope of the no-op: the setter touches only the pointer slot and the two objects' refcounts; on equality it touches neither, and there is no attached/child/name state inside the setter itself — in the model those live inside the held NodeModel, so "keep the existing NodeModel completely untouched" is the exact model-level equivalent.

## Fix plan
- Copy vv-169/crate -> vv-176/crate (successor copy; vv-169 unedited).
- In row_d.rs `assign_node`: drop the same-value replacement branch so old_id==new_id leaves state.node, counts and deleted completely unchanged. Nothing else changed (matcher, Notify guard, non-equal dec/store/inc untouched).
- Add discriminating test: RA-183 counterexample — held node id 1 with attached=[(0,1)], child=Some(3), name set, counts{1:3}; re-adopt the same first entry (non-matching name "Bip1"); assert attached, child, name and count all unchanged, plus the Notify path through the preserved child still fires. Prove discrimination by running the same tests on an old-form scratch (vv-169 form of assign_node) and confirming failure there.
- Tests: flock-serialized, CARGO_BUILD_JOBS=2, dedicated CARGO_TARGET_DIR, target deleted afterwards; counts read from the actual log.

## Fix applied
- vv-176/crate/src/row_d.rs `assign_node`: removed the same-value `else { state.node = Some(new_node); }` branch (plus a doc comment stating the no-op). On old_id==new_id the function now does nothing at all — held NodeModel (attached/child/name), counts and deleted all unchanged — mirroring RefCounts::assign and the binary-verified setter trace above. Full-tree diff vs vv-169/crate confirms the change is limited to this branch, its doc comment, and the 2 new tests; the other 8 rows, the pattern matcher, the Notify guard and the non-equal dec/store/inc path are byte-identical to vv-169.

## Test results (measured, logs read directly; vv-176/test-fixed.log, vv-176/test-oldform.log)
- Fixed crate: `cargo test` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, dedicated CARGO_TARGET_DIR, toolchain 1.99.1): 23 passed / 0 failed (21 inherited + 2 new; lib unit 0, doc 0).
- Discrimination proof: old-form scratch (assign_node mechanically reverted to the vv-169 form; its row_d.rs differed from vv-169's only by the added doc comment) ran the same 23 tests: 21 passed / 2 FAILED — exactly the 2 new tests fail, with the RA-183 counterexample values (attached [] instead of [(0,1)]; notify [] instead of [(55, "held")]), and all 21 inherited tests still pass, so the new tests isolate this residual only.
- New tests: `load_readopting_held_entry_keeps_node_unchanged` (held id 1, attached=[(0,1)], child=Some(3), name="held", counts{1:3}; re-adopt same first entry "Bip1" -> attached/child/name/count all unchanged, deleted empty, no new node created) and `load_readopting_held_entry_keeps_notify_path` (same setup with global flag + controller seam -> Notify still fires through the preserved child with the held name).
- Old-form scratch and both target dirs deleted after recording. No decompiler-derived identifiers in the crate (grep for FUN_/DAT_/Cls_ over vv-176/crate/: no hits). vv-169 tree unedited; no ledger flips; PC untouched.

## COMPLETE 2026-12-08 — ready for independent RA re-audit (judge != implementer).
