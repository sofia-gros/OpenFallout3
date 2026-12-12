# S2-F4-N4B-IMPL — STATUS (finisher-ready)

Lane: implementation of slice N4-B (SettingT 3 + BST queues 3 = 6 bodies), SPEC ~/workspace/openfallout3/step2-scratch-f4-n4-prep/SPEC.md §3.
Base: b16892b (PC A:\Project\openfo3-s2-w93, branch port/s2-w93) -> worktree A:\Project\openfo3-s2-w100, branch port/s2-w100.
Authorization: owner pre-authorized git/build/test on project worktrees (2026-11-26 / 2026-12-04). Execution-risk flags on project output: note & continue.

## Verified state
- [x] Ledger gate: all 6 rows field5 == 関数がない未実装, physical lines match SPEC:
  (S002,371) 004310a0; (S010,339) 00575420; (S017,189) 006ed320; (S017,160) 006e84f0; (S018,426) 0073a4d0; (S021,77) 00aa4800.
- [x] Binary MD5 cca1519163124089e768cfe336c416a5 re-verified (VM copy p12-3-scratch/Fallout3.exe).
- [x] Own disassembly re-derivation of 6 bodies (VM objdump, disasm_*.txt in lane scratch):
  - SettingT x3 byte-identical except own vtable / manager global / manager vtable (INI db8684/116d6f4/db84ec; Blend de7728/1072b18/de76f4; Reg e113bc/116eb34/e11338). Lazy create: alloc(0x1090a78,0x114) via 0x86b930, init [+0x108]=0, byte[+0x04]=0, [+0x10c]=0, [+0x110]=0, store mgr vtable, store global; alloc-null -> mgr=0 stored, remove call dereferences null (model as-is). Remove = mgr vtable slot +0x08 (mgr,this). Base vtable 0xdb389c. TRAP 1 CONFIRMED: +0x08 string member freed via 0x86ba60 gated on member!=0 && byte[member]==0x53 ('S') — NOT fixed-string release.
  - F-N4-2 CONFIRMED: Blend trace omits lazy creation + 'S'-gated free; binary has both (identical shape to INI/Reg).
  - B-4 ScrapHeap queue: initial own vtable store 0xe11294, lock at +0x04, ExchangeAdd import [0xd9b06c] (lock,1,0) acquire / (lock,0,1) release, TryPop = vtable slot +0x18 (this,&local_task), loop while popped; final base vtable store 0xe1115c, no base call.
  - B-5 LL queue: initial own vtable store 0xe15204; CALL 0x607040(&guard_local) SEH 0->1; same drain loop (TryPop writes into &guard_local); leftover item = guard_local second dword: if !=0 { InterlockedDecrement(item+0x04) via [0xd9b064]; if ==0 call item vtable slot +0x04 }; final base store 0xe150f0.
  - B-6 BSTaskManager: F-N4-3 CONFIRMED: count at +0x28, array at +0x2c, second ptr at +0x30 (trace names m_uCount4c/m_ppItems50 wrong). Loop i< [+0x28]: elem=[+0x2c][i], if !=0 scalar-delete vtable slot +0x00 (elem,1). Unconditional mem-free 0x86ba60 of [+0x2c] then [+0x30]. Tail call 0xaa4780. Own vtable 0xe8968c.
- [x] PC worktree created (local clone from openfo3-s2-w93), branch port/s2-w100 at b16892b; origin re-pointed to GitHub URL; git identity set.
- NOTE: ssh git output triggered an execution-risk flag on the tool result (project's own git output); per owner standing authorization noted here and work CONTINUES.
- [x] Baseline at base b16892b (PC, private CARGO_TARGET_DIR=A:\Project\openfo3-s2-w100\target-w100): fo3_gamebryo_core 555 passed / 0 failed
- [x] setting_dtors.rs implemented + tests (8 new tests)
- [x] bst_queue_dtors.rs implemented + tests (12 new tests)
- [x] Scoped tests on PC: fo3_gamebryo_core 575 passed / 0 failed (555 baseline + 20 new). No warnings in the two new modules.
- [x] Commit on port/s2-w100 (no push): **a34a1f5** "Port N4-B SettingT and BST queue destructors (6 rows)" — 3 files, +1207 lines (setting_dtors.rs, bst_queue_dtors.rs, lib.rs registration).
- Rows implemented: (S002,371) 004310a0 destroy_setting_t_ini; (S010,339) 00575420 destroy_setting_t_blend; (S017,189) 006ed320 destroy_setting_t_reg; (S017,160) 006e84f0 destroy_bst_scrap_heap_message_queue; (S018,426) 0073a4d0 destroy_bst_ll_message_queue; (S021,77) 00aa4800 destroy_bs_task_manager.
- SPEC corrections: none to the SPEC designs — both flagged traps verified in my own disassembly and the SPEC governs correctly (Trap 1: 'S'-gated 0x86ba60 free, NOT fixed-string release — implemented as such; F-N4-2: Blend trace omission confirmed; F-N4-3: BSTaskManager +0x28/+0x2c/+0x30 confirmed). Minor additions the SPEC text under-stated but its shared shape implies: B-4 initial own-table store 0xe11294 and B-5 initial own-table store 0xe15204 (both present in binary, implemented and pinned).
- TEST-PIN: every conditional store/call pinned in an observable state (lazy-create init fields + published global, alloc-null publish + remove-with-null, 'S' gate both ways + null member, acquire-fail exit, release pairing + lock-word identity, guard-local identity for TryPop, leftover decref zero/non-zero, element order + flag 1 + count bound, unconditional double free incl. null). Actual new tests: +20 (SPEC estimate ~27; fewer, denser multi-assert tests).
- In-principle pin limits: (1) the alloc-failure path faults in the original when the null manager is dereferenced for the remove call — the port issues the call with a null manager through the hook; the fault itself is not modelled/pinnable. (2) The popped-local destruction timing is modelled as part of the TryPop step per SPEC (original runs it from SEH scope cleanup after the lock release; the model invokes it at that same point in the sequence, once per TryPop call). (3) The three-argument interlocked entry is modelled by its argument triple and return value; tests give it compare-and-swap behaviour plus scripted results.
- Ledger rows NOT flipped; STEP2-STATUS.md NOT edited (later lanes).

## Remaining work
None for this lane. Ledger flipping / RA / CK are later lanes.
