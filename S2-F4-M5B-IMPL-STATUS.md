# S2-F4-M5B-IMPL — NiNode + NiTriStripsData destructors (D1, D5)

Lane: S2-F4-M5B-IMPL, PC implementation. Started 2026-12-06 02:47 JST.
Worktree: A:\Project\openfo3-s2-w82, branch port/s2-w82, base b6192dc (M5 tip).
Scope: ledger-G353 line 28 (NiNode dtor 0x0082e4f0, design D1) + ledger-G069 line 217 (NiTriStripsData dtor 0x00840610, design D5).
Target: APPEND to crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (existing 2 destroys byte-identical).
Baseline: fo3_gamebryo_core 479 passed / 0 failed at b6192dc.
Expected final: 479 + new tests (TBD after test plan count — see below).

Note: one exec result (worktree git clone) was flagged by an execution-risk check; per standing owner pre-authorization this is data, work continues.
## Progress
- [x] Worktree created: A:\Project\openfo3-s2-w82, local clone from w81, origin re-pointed, identity set, branch port/s2-w82 @ b6192dc
- [x] Binary re-derivation D1 + D5 + helpers — CONFIRMED prep exactly (see below)
- [x] Slot-width table recorded (below, BEFORE coding)
- [x] Implementation: pure APPEND to ni_runtime_dtors.rs (+782 lines, 0 deletions; existing two destroys byte-identical — prefix SHA-256 verified before transfer, file SHA 021e54c6… after the one test-only fix)
- [x] Tests on PC, private CARGO_TARGET_DIR A:\tmp\cargo-s2-w82-target: **489 passed / 0 failed** (baseline 479 + 10 new, exactly as predicted; all 10 new tests name-verified in the log). One first-run compile error (E0277: holder struct with raw pointer not Send in a Mutex static) fixed in the TEST code only (leaked holder boxes), implementation untouched, re-run green. No warnings from the new module.
- [x] Commit (local only, NO PUSH): **7f61fc3** "Port node and triangle strips data destructors (family 4 slice M5b)" on port/s2-w82 over b6192dc; 1 file, +782. Tree clean after commit.
- [x] Cleanup: private target dir + PC test log deleted. PC free space after cleanup: **A: 97.4 GB / C: 32.2 GB** (both above the 30 GB floor).

## Final state
DONE. Both rows implemented by appending to crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs. No other file changed.

## Binary verification (own objdump, exe MD5 cca1519163124089e768cfe336c416a5)
- D1 body 0x82e4f0 re-derived: CONFIRMS prep D1 exactly. Reset [this]=0xe213cc; loop while index < re-read u16 size @+0xa6: child = own-vtable slot +0xec call (this, index, &out=0); if child != 0 { InterlockedDecrement(child+4) via import [0xd9b064]; if ==0 call child->vtable[+0x04] }; then buffer @+0xa0 read, [this+0x9c]=0xdbfcac stored, call 0x538690(buffer) unconditional; tail jmp 0x826b80. Accessor 0x82e590 verified: bounds-checks index against size @+0xa6, reads buffer[index], increfs via InterlockedIncrement [0xd9b068] — incref is inside the callee, hook shape = (index) -> child.
- D5 body 0x840610 re-derived: CONFIRMS prep D5 exactly. Reset [this]=0xe231b4; call 0x830d00 (own dump: `mov eax,[0x108f280]; ret` — ignores this, returns the global); if null -> NiFree([+0x48]) then NiFree([+0x4c]) via 0x89e890, both unconditional; else TWO passes, each re-calling 0x830d00, plain `add [holder+0x0c],-1`, on zero: call 0x854ea0 (own dump: NiFree([holder+0x04])) then scalar free (holder, 0x10) via 0x89ec10; pass 2 has NO null test on the re-fetched holder. Base tail jmp 0x8557c0 on BOTH paths.
- Wrappers verified: 0x82eae0 frees 0xac, 0x840770 frees 0x50 (caller's shape, outside the bodies).

## Slot-width table (BEFORE coding; port width follows family precedent: table words as usize, pointer slots as host pointers, canon offsets in field names)
### D1 — NiNode (canon size 0xac, body 0x82e4f0)
| offset | canon width | port field | port width | neighbour / notes |
|---|---|---|---|---|
| +0x00 | u32 table word | NiNodeState.vtable | usize | reset to own table 0xe213cc (caller-supplied TableWords) |
| +0x04..+0x9c | base region | base_region_0x04: [u8; 0x98] | bytes | NiAVObject region; teardown inside base hook 0x826b80 only |
| +0x9c | u32 table word | child_array_vtable_0x9c | usize | embedded child-array table word; reset to 0xdbfcac AFTER the loop |
| +0xa0 | ptr (dword) | child_array_buffer_0xa0 | *mut u8 | passed to the array-delete entry 0x538690 UNCONDITIONALLY; never written |
| +0xa4 | u16 | child_array_capacity_0xa4 | u16 | inferred from array header shape; dtor-untouched |
| +0xa6 | u16 | child_array_size_0xa6 | u16 | loop bound, RE-READ per iteration (u16 width modelled exactly) |
| +0xa8 | u16 | child_array_grow_0xa8 | u16 | inferred; dtor-untouched |
| +0xaa | u16 pad | reserved_0xaa: [u8; 2] | bytes | pads to 0xac |
Hooks: get_child_at (own slot +0xec, body 0x82e590), decref_child (InterlockedDecrement + slot-+0x04 deleting call, family RefCountReleaseFn precedent), array_delete entry (0x538690), base_destroy (0x826b80).
### D5 — NiTriStripsData (canon size 0x50, body 0x840610)
| offset | canon width | port field | port width | neighbour / notes |
|---|---|---|---|---|
| +0x00 | u32 table word | NiTriStripsDataState.vtable | usize | reset to own table 0xe231b4 |
| +0x04..+0x40 | base region | base_region_0x04: [u8; 0x3c] | bytes | NiGeometryData region; teardown inside base hook 0x8557c0 only |
| +0x40 | u16 | total_points_0x40 | u16 | dtor-untouched |
| +0x42 | u16 pad | reserved_0x42: [u8; 2] | bytes | — |
| +0x44 | u16 | strip_count_0x44 | u16 | dtor-untouched |
| +0x46 | u16 pad | reserved_0x46: [u8; 2] | bytes | — |
| +0x48 | ptr (dword) | strip_lengths_0x48 | *mut u8 | NiFree'd on the no-holder path only; never written |
| +0x4c | ptr (dword) | strip_points_0x4c | *mut u8 | NiFree'd on the no-holder path only, after +0x48; never written |
Holder (global behind getter 0x830d00, size 0x10): +0x00 reserved [u8;4]; +0x04 ptr array (NiFree'd on final release via 0x854ea0); +0x08 reserved [u8;4]; +0x0c i32 refcount — PLAIN (non-atomic) decrement, modelled at i32 width inside the shared_holder_decref hook's canon shape (family precedent: pattern lives in the hook, cf. RefCountReleaseFn).
Hooks: shared_holder (0x830d00), shared_holder_decref x2 calls (one pass each), ni_free entry (0x89e890), base_destroy (0x8557c0).

## Deviations prep-vs-binary
NONE. Both designs D1 and D5 confirmed instruction-for-instruction by my own disassembly, including the accessor call shape and the holder getter.
UB note (D5): a holder count of 1 on entry makes canon's second pass decrement freed memory (and a null re-fetch would be dereferenced untested) — undefined behaviour, OUTSIDE the match target per the owner's ruling. The port models the defined trace: both passes with their zero tests in canon order, no invented guard.

## Test counts
Baseline: 479. New tests: D1 x5 (full order size 3; size 0 with null buffer; null child in middle; decref zero vs non-zero via double; no zero stores) + D5 x5 (holder count 3 two-pass; holder count 2 release on pass 2; holder absent free order; holder absent both-null still calls; no zero stores on holder path) = 10.
Expected final (stated BEFORE running): 479 + 10 = **489 passed / 0 failed**.
