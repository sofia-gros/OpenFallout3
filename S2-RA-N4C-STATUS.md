# S2-RA-N4C — Independent re-audit of slice N4-C
Status: COMPLETE 2026-12-06 — VERDICT: PASS (5/5 rows)
Target commit: ee9a7dc642d7a5924f81fe4e5ecd6fba3424d7b7 on branch port/s2-w101 (parent b16892b, confirmed by git log on PC worktree)

## Method
- Ledgers: all 5 rows re-checked, field 5 == 関数がない未実装 (S020:157/159/167, G014:5/234).
- Exe: p12-3-scratch/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (matches brief).
- Own objdump disassembly of all 5 bodies (133 B each, ret at base+0x84) in step2-scratch-ra-n4c/dis_*.txt.
- Implementation file retrieved via git show from PC worktree; git hash-object of retrieved bytes == ls-tree blob d06288710a16e00fe9bba92aaec7b7d5ff67e707 (exact match). lib.rs blob 521e5b1; diff = +1 line `pub mod bs_scrap_array_dtors;` only. git show --stat: 2 files, +492/-0, nothing else touched.
- Decompiler-identifier scan of added file: FUN_/DAT_/param_/Cls_ — none present. No InterlockedDecrement anywhere in code or in any binary body.

## Per-row binary facts (own disassembly)
Common shape (all 5): store own table [esi]; eax=[esi+4]; cmp eax,0; je skips call AND zero stores; if non-null: push eax(buffer), call dword ptr [own+8] (this in ecx, buffer on stack); zero stores [esi+4]=0,[esi+0xc]=0,[esi+8]=0 AFTER the call returns; reload [esi+4], cmp; SEH state -> -1; store base table; je skips second call dword ptr [base+8] (ecx reloaded = esi) + same 3 zero stores. Exactly 2 calls per body, both indirect through table+0x08 slots. No other calls, no checked decref.
- C-1 007a9ed0: own store 0xe1ab6c @7a9ef9; call [0xe1ab74] @7a9f0d; zeros @7a9f13/16/19; base store 0xe1ab58 @7a9f29; call [0xe1ab60] @7a9f34; zeros @7a9f3a/3d/40.
- C-2 007a9f90: own 0xe1ab94 @7a9fb9; call [0xe1ab9c] @7a9fcd; zeros @7a9fd3/d6/d9; base 0xe1ab80 @7a9fe9; call [0xe1ab88] @7a9ff4; zeros @7a9ffa/fd/7aa000.
- C-3 007aa270: own 0xe1aba8 @7aa299; call [0xe1abb0] @7aa2ad; zeros @7aa2b3/b6/b9; base 0xe1ab44 @7aa2c9; call [0xe1ab4c] @7aa2d4; zeros @7aa2da/dd/e0.
- C-4 005e0120: own 0xe01b08 @5e0149; call [0xe01b10] @5e015d; zeros @5e0163/66/69; base 0xe01ad8 @5e0179; call [0xe01ae0] @5e0184; zeros @5e018a/8d/90.
- C-5 005f38c0: own 0xe02154 @5f38e9; call [0xe0215c] @5f38fd (F-N4-4 CONFIRMED: call THROUGH slot address 0xe0215c = own+8, not a call to it); zeros @5f3903/06/09; base 0xe02100 @5f3919; call [0xe02108] @5f3924; zeros @5f392a/2d/30.

## Flagged points
(a) SPEC correction CONFIRMED: zero stores are inside the non-null branch (je jumps over call+stores together) and run after the release call returns, in all 5 bodies.
(b) Dead second teardown CONFIRMED: reload of [esi+4] happens after post-call zero stores; any buffer word written by the first release during its call is clobbered by the [esi+4]=0 store before the reload, so the reload is always 0 and the base call/stores never execute. Port keeps the dead teardown in position (destroy_bs_scrap_array step 4); rearmed tests pin the clobber.
(c) Pin limits — all 3 CONFIRMED: (1) base teardown unreachable in the binary itself (proof in (b)); (2) own-table store on null path is overwritten by the base store with no intervening call (own store -> je -> reload/cmp/SEH-state -> base store); (3) the three zero stores write distinct words with no intervening read/call, so their mutual order has no observable intermediate state.

## Blast radius (shared helper destroy_bs_scrap_array / scrap_array_member_teardown)
Helper arithmetic verified PER SITE against each binary body: gate offset +0x04; release target = [table+0x08] (own+8 and base+8 slots listed per row above — all equal table+8 exactly); release args (this, buffer); zero-store order +0x04,+0x0c,+0x08 in both runs; wrapper constants (own/base) match the binary stores at all 5 sites (C-1 e1ab6c/e1ab58, C-2 e1ab94/e1ab80, C-3 e1aba8/e1ab44, C-4 e01b08/e01ad8, C-5 e02154/e02100). State layout in code (vtable 0, buffer +4, size +8, capacity +0xc) matches binary offsets.

## Test-pin gate
15 tests (grep count == 15), 3 per wrapper, each invoking its own wrapper function with that wrapper's own constants: non-null (hook records vtable at call time == own table, buffer arg, final base word + all-zero header, base entry absent), null (no events, size 7 / capacity 9 preserved — pins branch-scoped zero stores — base word stored), rearmed (hook rewrites buffer word during call; final buffer null, size/capacity 0, no base event — pins post-call clobber + dead base). PASS.

## Verdicts
- C-1 (S020:157, 007a9ed0) PASS
- C-2 (S020:159, 007a9f90) PASS
- C-3 (S020:167, 007aa270) PASS
- C-4 (G014:5, 005e0120) PASS
- C-5 (G014:234, 005f38c0) PASS
No ledgers flipped, STEP2-STATUS.md untouched. Note: SEH prologue/state is not modelled in the port (same precedent as sibling dtor slices); it carries no element-trace effect.
