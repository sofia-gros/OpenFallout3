# S2-R4-B-IMPL — STATUS: COMPLETE
Lane: S2-R4-B-IMPL (PC implementation). Scope: exactly 6 rows R4-B derived shapes:
1. bhkTransformShape dtor (0x008fd900, G051:98)
2. bhkSphereShape dtor (0x0090e9b0, G051:116)
3. bhkCylinderShape dtor (0x00950100, G051:134)
4. bhkConvexVerticesShape dtor (0x00950910, G051:135)
5. bhkConvexTransformShape dtor (0x00951610, G051:136)
6. bhkShapeCollection dtor (0x0096ab10, G051:137)
Worktree: A:\Project\openfo3-s2-w84, branch port/s2-w84, base e52a6b9 (R4-A tip). Local commits only, NO PUSH.
Exe: MD5 cca1519163124089e768cfe336c416a5 (to re-verify).
Placement: APPEND to crates/fo3_nif/src/bhk_runtime_dtors.rs (R4-A module, byte-identical preservation of existing parts).
Baseline: fo3_nif 130 passed / 0 failed at e52a6b9.

## Progress
- [x] Status file created (early-status rule)
- [x] Worktree created / base verified (A:\Project\openfo3-s2-w84, local clone from openfo3-s2-w83, origin re-pointed, identity set, branch port/s2-w84 from e52a6b9, clean)
- [x] Binary re-derivation (own objdump, all 6 bodies + shared teardown + RTTI + wrapper sizes)
- [x] Slot-width table (below, BEFORE coding)
- [x] Expected test count stated BEFORE running (149)
- [x] Implementation written (pure append, +616/-0, SHA-verified transfer)
- [x] Tests run on PC (private CARGO_TARGET_DIR A:\tmp\cargo-s2-w84-target, deleted after)
- [x] Commit (local only, NO PUSH): 81fcfab on port/s2-w84

## Slot-width table
(recorded below, before coding)

## Deviations prep/ledger vs binary
NONE. All six bodies confirm the prep record and corrected ledger traces exactly; no row uses the 0x8ff270 variant (all call 0x8f7ef0 directly). Full verdict in the binary-verification section below.

## Tests
PC run (private CARGO_TARGET_DIR, cargo test -p fo3_nif): **149 passed / 0 failed** (lib) + doc-tests 0 — exactly baseline 130 + 19 new as predicted. All 19 new tests name-verified ok in the log (s2_r4b_bhk_dtor_tests). No warnings reference the new module. Cleanup: private target dir + PC log deleted (verified). PC free space after cleanup: A: 96.1 GB / C: 32.2 GB (both above the 30 GB floor).
Commit: 81fcfab (full: see git log on PC) on port/s2-w84 over e52a6b9; 1 file, +616. Tree clean after commit.

## Binary verification verdict (own disassembly, step2-scratch-r4b-impl/disasm/body_{8fd900,90e9b0,950100,950910,951610,96ab10,8f7ef0}.txt; RTTI via rtti_wrap.py re-run, step2-scratch-r4b-impl/rtti_check.txt; wrapper sizes via wrap_size.py re-run, wrap_check.txt)
All six bodies + shared teardown CONFIRM the prep record and corrected ledger traces exactly. NO deviations. NO row uses the 0x8ff270 variant; all six call 0x8f7ef0 directly (uniform shape).
- bhkTransformShape 0x8fd900: SEH; [this]=0xdfcfd4 (TD .?AVbhkTransformShape@@); call 0x8f7ef0; sub dword [0x10f3210],1 (plain); call 0x8f73e0 (bhkShape base); ret. Wrapper 0x59fa60 size 0x14.
- bhkSphereShape 0x90e9b0: [this]=0xdce474 (TD bhkSphereShape); call 0x8f7ef0; sub [0x10f32ac],1; call 0x90c430 (bhkConvexShape base); ret. Wrapper 0x4e95f0 size 0x14.
- bhkCylinderShape 0x950100: [this]=0xe7b6ec (TD bhkCylinderShape); call 0x8f7ef0; sub [0x116923c],1; call 0x90c430; ret. Wrapper 0x9501d0 size 0x14.
- bhkConvexVerticesShape 0x950910: [this]=0xe7b7d4 (TD bhkConvexVerticesShape); call 0x8f7ef0; sub [0x1169248],1; call 0x90c430; ret. Wrapper 0x970d20 size 0x14.
- bhkConvexTransformShape 0x951610: [this]=0xe7b8b4 (TD bhkConvexTransformShape); call 0x8f7ef0; sub [0x1169254],1; call 0x90c430; ret. Wrapper 0x9516e0 size 0x14.
- bhkShapeCollection 0x96ab10: [this]=0xe3348c (TD bhkShapeCollection); call 0x8f7ef0; sub [0x11692b0],1; call 0x8f73e0 (bhkShape base); ret. Wrapper 0x8e9000 size 0x14.
- Base identities via vtable->COL->TD: 0x8f73e0 table 0xdcdbac = bhkShape; 0x90c430 table 0xdcdfec = bhkConvexShape (both R4-A rows, re-verified here).
- UB entry states (outside match target, named not guarded): null this (canon stores through [this] unconditionally); a vtable word not pointing at a real table (canon calls through [vtable+0x8c]/[+0xa4]).

## Slot-width table (BEFORE coding; shared state is the R4-A BhkShapeRuntimeState, reused unchanged)
| offset | canon width | port field | port width | neighbour / notes |
|---|---|---|---|---|
| +0x00 | u32 table word | vtable | usize | reset to own class word before any other effect; neighbour +0x04 |
| +0x04..+0x08 | u32 unmodelled | reserved_0x04: [u8; 4] | bytes | never read/written by any of the 7 bodies (6 new + shared) |
| +0x08 | ptr (dword) | member_ptr_0x08 | *mut u8 | gate word of shared teardown: only null-tested, never dereferenced, never written; neighbours +0x04 / +0x0c |
| +0x0c..+0x14 | 8 bytes unmodelled | reserved_0x0c: [u8; 8] | bytes | never read/written; extent 0x14 for all six classes |
Virtual slots (from object's CURRENT table word, re-read before each call in canon; modelled as R4-A slot pair): table+0x8c fn ptr, arg 0, gated on member!=null; table+0xa4 fn ptr, arg 1, unconditional.
| class | own table word | counter global (canon dword) | port counter | base call |
|---|---|---|---|---|
| bhkTransformShape | 0xdfcfd4 | 0x10f3210 | &mut u32 cell, plain wrapping decrement via counter hook | 0x8f73e0 bhkShape (R4-A row; hook) |
| bhkSphereShape | 0xdce474 | 0x10f32ac | same | 0x90c430 bhkConvexShape (R4-A row; hook) |
| bhkCylinderShape | 0xe7b6ec | 0x116923c | same | 0x90c430 bhkConvexShape (hook) |
| bhkConvexVerticesShape | 0xe7b7d4 | 0x1169248 | same | 0x90c430 bhkConvexShape (hook) |
| bhkConvexTransformShape | 0xe7b8b4 | 0x1169254 | same | 0x90c430 bhkConvexShape (hook) |
| bhkShapeCollection | 0xe3348c | 0x11692b0 | same | 0x8f73e0 bhkShape (hook) |
Counters are PLAIN dword decrements (sub dword,1; NOT interlocked) — modelled at u32 width with wrapping_sub(1) via the existing decrement_bhk_instance_counter hook, in position after shared teardown, before base call.

## Expected test count (stated BEFORE running)
Baseline: fo3_nif 130 passed / 0 failed at e52a6b9.
New tests planned: 19 — per class (x6): full-order (reset visible via recorded table word; gated arg0 -> final arg1 -> counter -> base; counter 5->4; members untouched), gate-off variant (member null), empty-state variant (counter 0 wraps to 0xFFFF_FFFF) = 18, plus 1 extent/table-word const test (all six extents 0x14, six distinct table words).
Expected final = 130 + 19 = **149 passed / 0 failed**.
- Note: first PC test launch failed on my own cmd quoting (trailing space in CARGO_TARGET_DIR value from `set X=... &&`); corrected with quoted set and re-run. Not a code/test failure.
