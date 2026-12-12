# S2-R4-C-IMPL — STATUS: COMPLETE
Lane: S2-R4-C-IMPL (PC implementation). Scope: exactly 2 rows R4-C phantoms:
1. bhkSimpleShapePhantom dtor (0x0090e490, G051:113)
2. bhkCachingShapePhantom dtor (0x00945800, G051:132)
Worktree: A:\Project\openfo3-s2-w85, branch port/s2-w85, base 81fcfab (R4-B tip). Local commits only, NO PUSH.
Exe: MD5 cca1519163124089e768cfe336c416a5 (re-verified by this lane).
Placement: APPEND to crates/fo3_nif/src/bhk_runtime_dtors.rs (R4-A/R4-B code byte-identical).
Baseline: fo3_nif 149 passed / 0 failed at 81fcfab.

## Progress
- [x] Status file created (early-status rule)
- [x] Worktree created / base verified (A:\Project\openfo3-s2-w85, local clone from openfo3-s2-w84, origin re-pointed, identity set, branch port/s2-w85 from 81fcfab, clean; git log confirms 81fcfab tip)
- [x] Binary re-derivation (own objdump + own RTTI/wrapper runs, below)
- [x] Slot-width table (below, BEFORE coding)
- [x] Expected test count stated BEFORE running (156)
- [x] Implementation written (pure append, +332/-0, SHA-verified transfer 2138d55d...)
- [x] Tests run on PC (private CARGO_TARGET_DIR A:\tmp\cargo-s2-w85-target, deleted after)
- [x] Commit (local only, NO PUSH): d4a0025 on port/s2-w85

## Binary verification verdict (own work, step2-scratch-r4c-impl/disasm_{90e490,945800,8f7ef0,90da10}.txt; rtti_check.txt via rtti_wrap.py re-run; wrapper disassembly own objdump)
Both bodies CONFIRM the prep record and corrected ledger traces exactly. NO deviations.
- bhkSimpleShapePhantom 0x90e490: SEH prologue; [this]=0xdce334 (vtable->COL->TD .?AVbhkSimpleShapePhantom@@, own run); call 0x8f7ef0; sub dword [0x10f32a0],1 (plain); call 0x90da10; SEH epilogue; ret. Deleting wrapper 0x4e6560: call body; test flag,1; push 0x18 -> free via 0x89ec10. Extent 0x18.
- bhkCachingShapePhantom 0x945800: SEH; [this]=0xe3314c (TD .?AVbhkCachingShapePhantom@@); call 0x8f7ef0; sub dword [0x1169150],1 (plain); call 0x90da10; ret. Wrapper 0x8e8b10: same flag-gated free, size 0x18.
- Shared teardown 0x8f7ef0 (own disasm): IF([this+0x08]!=0) CALL [current table+0x8c](0); then unconditionally re-read table, CALL [table+0xa4](1). Neither phantom body uses the 0x8ff270 variant.
- Base 0x90da10 (own disasm + RTTI): resets [this]=0xdce194 -> TD .?AVbhkShapePhantom@@ = bhkShapePhantom dtor, confirming the prep's base-identity resolution. (Its own body: call 0x8f7ef0, sub [0x10f3270],1, call 0x90c250 — outside this slice, hook only.)
- UB entry states (outside match target, named not guarded): null this (canon stores through [this] unconditionally); a table word not pointing at a real table (canon calls through [table+0x8c]/[+0xa4]).

## Deviations prep/ledger vs binary
NONE.

## Slot-width table (BEFORE coding; shared state is the R4-A BhkShapeRuntimeState, reused unchanged)
| offset | canon width | port field | port width | neighbour / notes |
|---|---|---|---|---|
| +0x00 | u32 table word | vtable | usize | reset to own class word before any other effect; neighbour +0x04 |
| +0x04..+0x08 | u32 unmodelled | reserved_0x04: [u8; 4] | bytes | never read/written by either body or the shared teardown |
| +0x08 | ptr (dword) | member_ptr_0x08 | *mut u8 | gate word of shared teardown: only null-tested, never dereferenced, never written; neighbours +0x04 / +0x0c |
| +0x0c..+0x14 | 8 bytes unmodelled | reserved_0x0c: [u8; 8] | bytes | never read/written |
| +0x14..+0x18 | 4 bytes unmodelled (phantom extent tail) | (not modelled; no field) | — | canon extent is 0x18 for both phantoms; neither body nor the shared teardown touches anything at or beyond +0x0c, so the tail carries no modelled state; the 0x18 extent is recorded as the per-class extent const (deleting-wrapper free size) |
Virtual slots (from object's CURRENT table word, re-read before each call in canon; modelled as R4-A slot pair): table+0x8c fn ptr, arg 0, gated on member!=null; table+0xa4 fn ptr, arg 1, unconditional.
| class | own table word | counter global (canon dword) | port counter | base call |
|---|---|---|---|---|
| bhkSimpleShapePhantom | 0xdce334 | 0x10f32a0 | &mut u32 cell, plain wrapping decrement via counter hook | 0x90da10 bhkShapePhantom (outside the set; hook) |
| bhkCachingShapePhantom | 0xe3314c | 0x1169150 | same | 0x90da10 bhkShapePhantom (hook) |
Counters are PLAIN dword decrements (sub dword,1; NOT interlocked) — modelled at u32 width with wrapping_sub(1) via the existing decrement_bhk_instance_counter hook, in position after shared teardown, before base call.

## Expected test count (stated BEFORE running)
Baseline: fo3_nif 149 passed / 0 failed at 81fcfab.
New tests planned: 7 — per class (x2): full-order (reset visible via recorded table word; gated arg0 -> final arg1 -> counter -> base; counter 5->4; members untouched), gate-off variant (member null), empty-state variant (counter 0 wraps to 0xFFFF_FFFF) = 6, plus 1 extent/table-word const test (both extents 0x18, two distinct table words).
Expected final = 149 + 7 = **156 passed / 0 failed**.

## Tests
PC run (private CARGO_TARGET_DIR, cargo test -p fo3_nif): **156 passed / 0 failed** (lib) + doc-tests 0 — exactly baseline 149 + 7 new as predicted. All 7 new tests name-verified ok in the log (s2_r4c_bhk_dtor_tests). Warnings in the log are pre-existing (fo3_esm, fo3_gamebryo_core, fo3_nif manifest); none reference the new module. Cleanup: private target dir + PC log deleted (verified). PC free space after cleanup: A: 96.1 GB / C: 32.2 GB (both above the 30 GB floor).
Commit: d4a0025 on port/s2-w85 over 81fcfab; 1 file, +332. Tree clean after commit.
