# S2-F4-N3A-IMPL STATUS
Lane: S2-F4-N3A-IMPL (VM editing + PC worktree/build, windowless)
Started: 2026-12-06 04:47 JST
Base: 83c95e9ee2dae5d97f978eba6fa0032d4151d62b, branch port/s2-w94, worktree A:\Project\openfo3-s2-w94 (LOCAL clone of w92)

## STOPPED — execution-risk flag on own git output (2026-12-06)
The clone command's tool result (this project's own git clone output) was flagged by an execution-risk check and this lane stopped per the governing authorization: note here + report to coordinator for a finisher re-dispatch. Do not park silently — this file is the note.
Last observed state from the flagged result itself: local clone completed, HEAD printed as 83c95e9ee2dae5d97f978eba6fa0032d4151d62b, branch port/s2-w94, origin https://github.com/sofia-gros/OpenFallout3.git. NOT independently re-verified after the flag (no further git/build/test was run by this lane).

## Scope note (discrepancy flagged)
Parent brief lists bhkCharacterPointCollector (G028,36,0096a860) in N3-A, but SPEC §2 defines N3-A as A-1..A-8 (PoseArray, ExtendedMeshShapeData, ExtraData, PhysicsContext, ProcessContext, ConstraintInstance, SimpleConstraintContactMgr, ConstraintChainInstance) and places CharacterPointCollector in N3-B as B-1. Planned scope was the UNION = 9 rows so both the brief's explicit names and the SPEC N3-A table are covered. Test estimate therefore ~+36 (31+5), not +31.

## Ledger gate: PASSED 2026-12-06
All 9 rows re-verified: field 5 == 関数がない未実装 at exact physical line:
G027:70 00944de0, G027:72 009454b0, G027:224 0094f0b0, G027:305 00954940, G027:306 00954a30,
G028:36 0096a860, G028:120 0097a090, G258:16 009878e0, G273:4 00a50c50

## Disassembly re-verification: DONE for all 9 bodies (prep dumps in step2-scratch-f4-n3-prep/disasm/, read by this lane)
- bhkPoseArray 00944de0: matches SPEC A-1 exactly (names vec-iter elem4/count@-4/dtor 0x422950, mem-free mgr 0x86ba60; entry loop unsigned count@+0x10, per-entry buffer@+4 gated heap scalar free 0x8f6f90, mem-free item, array mem-free inside branch; tail-position CALL 0x825830).
- bhkExtraData 009454b0: matches A-3 (member teardown call 0x945270 on this+0x0c, member table store 0xe7a348, NiFree([this+0x10]) unconditional, tail CALL 0x845a20).
- bhkExtendedMeshShapeData 0094f0b0: matches A-2 (vec-iter elem 0x14, dtor 0x94edd0, mem-free arr-4, tail CALL 0x825830).
- hkpPhysicsContext 00954940: matches A-4 (7 table stores, reverse loop call 0x954710(this, entities[i]), hkArray frees data+0x78/cap+0x80 then data+0x6c/cap+0x74, elem4 tag 0x17 mask 0x3fffffff, 5 base-table stores, CALL 0x954a30 on this+0x08, final store 0xdcc494).
- hkProcessContext 00954a30: matches A-5 (vtable 0xe7bf2c; free data+0x2c/cap+0x34 first, then data+0x08/cap+0x10; no base call).
- bhkCharacterPointCollector 0096a860: matches B-1 — SIX hkArray free sites (tag 0x17), resets (data=0,size=0,cap=(old&0xc0000000)|0x80000000) only after the first three frees (a +0x224 elem4, b +0x23c elem0x40, c +0x230 elem4), then second frees of b, c, a in that order (dead after resets, sign bit set), tail-position CALL 0x568830. Element loop ungated 0x9316f0 over count@+0x228 signed.
- hkpConstraintInstance 0097a090: matches A-6 (store +0x00=0xe7ce98; gated 0x9316f0 on +0x14 and +0x18; node walk gated node!=0 && word[node]>=0x17, free bytes=word[node+0x10] tag 0x2c via 0x8f6d90, tail node not freed; word-ref release on +0x0c with outer null gate, gate+0x04/dec+0x06/slot+0x00 arg1; final store 0xdcc494).
- hkpSimpleConstraintContactMgr 009878e0: matches A-7 with one precision: mgr=[+0x3c] is loaded BEFORE the vtable store and dereferenced with NO null gate (word[mgr+0x04]!=0 gates call 0x9264b0([+0x0c], this+0x44, 1)); zero stores +0x58,+0x5c,+0x50 in that order (these are the embedded instance's +0x14/+0x18/+0x0c fields); CALL 0x97a090(this+0x44); CALL 0x987c10(this+0x14); final store 0xdcc494.
- hkpConstraintChainInstance 00a50c50: matches A-8 (vtable 0xe84bf8; signed loop ungated 0x9316f0; word-ref release on +0x38 with NO outer null gate; hkArray free data+0x2c/cap+0x34 elem4 tag0x17; TAIL JMP 0x97a090 this unchanged).

## Design notes for the finisher (house style of bhk_runtime_dtors.rs at base)
- Reuse the existing private helper release_havok_constraint_member (gate word +0x04, count +0x06, deleting call slot 0 arg 1) and const HKP_CONSTRAINT_DATA_BASE_TABLE_WORD=0xdcc494 if present at tip (present in the N2 section).
- No hkArray-free helper exists yet in the file: add one (if (i32)cap>=0 { heap_free(data, (cap&0x3fffffff)*elemSize, 0x17) }).
- A-4 should call the real destroy_hk_process_context on the embedded +0x08 sub-object; A-7 should call the real destroy_hkp_constraint_instance on the embedded +0x44 sub-object; A-8's tail jmp reinterprets the same object as a constraint instance (prefix layout 0x00..0x1c is word-compatible).
- Baseline to confirm: cargo test -p fo3_nif = 180 passed / 0 failed at base.

## Stages
- [x] Ledger verification (9/9)
- [x] Disassembly re-verification (9/9)
- [~] Worktree creation — clone ran and printed the target HEAD/branch/origin, then the flag stopped this lane; finisher must re-verify HEAD and that bhk_runtime_dtors.rs contains the M7 pair + N2 hkp data rows before editing.
- [ ] Implementation in bhk_runtime_dtors.rs (NOT started)
- [ ] Scoped tests cargo test -p fo3_nif (NOT run)
- [ ] Local commit (NOT done; no push)
