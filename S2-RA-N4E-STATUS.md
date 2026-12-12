# S2-RA-N4E Status — independent re-audit of slice N4-E (LockFree, 3 dtors)
Target: commit 9f9aa0a on port/s2-w103 (parent b16892b), PC worktree A:\Project\openfo3-s2-w103
Completed: 2026-12-06 JST — VERDICT: PASS / PASS / PASS (details in final report to coordinator)

## Provenance (own checks)
- git diff b16892b..9f9aa0a (PC): exactly 2 files, +701/-0 — new lock_free_dtors.rs (700) + one line `pub mod lock_free_dtors;` in lib.rs. Worktree clean except untracked target-w103/.
- Blob match: LF-normalized hash-object of scp'd worktree copies = git ls-tree 9f9aa0a exactly: lock_free_dtors.rs ad1c7864f8f9e1fd763c005e5a671b894d452f5b; lib.rs 06bdfd89a88d4562dd977c436c39a44ef3d317f5.
- grep added code for FUN_/DAT_/param_/Cls_ = 0 hits.
- HELD 004307f0 LockFreeStringMapIterator: NOT implemented (no trace in new module; only the 3 destroy fns exist).

## Own disassembly (VM objdump, exe MD5 cca1519163124089e768cfe336c416a5 verified)
Scratch dumps: step2-scratch-ra-n4e/disasm_{00608ff0,00aa2d10,00aa4f70}.txt
- 00608ff0: store [esi]=0xe0282c; push 1, call 0x4312c0 (ecx=this); eax=[esi+0x0c], call 0x86ba60 (ecx=0x1090a78); ecx=[esi+0x04] via [esp+0x08] stack slot, call 0x86ba60; store [esi]=0xdb7758; ret. No other effects.
- 00aa2d10: no SEH; edi=0; cmp [esi+0x08],edi; store [esi]=0xe89630; jbe end; loop: eax=[esi+0x04], ecx=[eax+edi*4], test/jz skip, eax=[[ecx]+0x00], push 1, call eax; edi++, cmp edi,[esi+0x08], jb loop; then ecx=[esi+0x04], call 0x86ba60 unconditional; ret. No base store/call.
- 00aa4f70: store [esi]=0xe89618; push 1, call 0xaa4df0; eax=[esi+0x10] via stack slot, call 0x86ba60; store [esi]=0xdb7758; ret.
- No Interlocked*/lock-prefixed op in any of the 3 bodies; port destroy paths use no atomics/sync (Mutex only in test harness). No substituted synchronisation.

## F-N4-7 arbitration: CONFIRMED (impl correct, ledger trace simplified)
Binary order for 00608ff0 = clear hook (this,1) FIRST, then mem-free [+0x0c], then mem-free [+0x04]. Ledger trace lists the [+0x0c] ("buckets") free before the clear in its narrative sequence and only generically; port follows the binary.
E-3 base word: CONFIRMED — body at 00aa4fc5 stores 0xdb7758; ledger's 0x10a24b8 appears only in the trace's base-class annotation (Base2889 dtor note), not in the body. Port stores 0xdb7758.

## Code comparison (element-for-element)
All 3 port functions match the binary trace: order, offsets, constants (own/base table words supplied as 0xe0282c/0xdb7758, 0xe89630, 0xe89618/0xdb7758 in tests and matching binary immediates), flag arg 1 on both clear hooks and on the scalar delete, slot +0x00 for the element delete, unsigned u32 loop in E-2, unconditional manager frees (incl. null args), no member-slot writes, no base calls. E-2's binary re-reads count/array per iteration; the port re-reads count per iteration and the delete hook receives only the element, so no observable divergence within the model seam (standard for this slice family).

## TEST-PIN GATE
- E-1/E-3 (no conditionals in binary): every unconditional effect pinned — clear hook identity + flag exactly 1 + own table word observed from inside the hook at call time; each manager free pinned in order with distinct non-null pointers and with null arguments; final base word asserted; member/reserved slots asserted unchanged. PASS.
- E-2: the single conditional (per-element null gate) pinned BOTH ways — mixed [non-null, null, non-null] array deletes elements 1 and 3 in index order with flag 1 and skips the null; all-null array deletes none; zero count deletes none; unconditional array free pinned in every case incl. null array; own table word asserted as final state. No conditional asserted only in a no-op state. PASS.
- Re-ran scoped tests on PC: cargo test -p fo3_gamebryo_core --lib lock_free_dtor → CARGO_EXIT=0, 12 passed / 0 failed, 555 filtered out (lib total 567 = base 555 + 12, consistent with the claimed 567/0 core result). Warnings in build are pre-existing in other files; none from lock_free_dtors.rs.

## Ledger state
All 3 rows still field 5 == 関数がない未実装 (anchored: ledger-S013.tsv line 181 VA 00608ff0; ledger-S021.tsv line 48 VA 00aa2d10; line 86 VA 00aa4f70). No ledgers flipped by this lane; no code or STEP2-STATUS edits.
