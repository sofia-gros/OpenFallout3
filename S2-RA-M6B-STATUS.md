# S2-RA-M6B — Independent re-audit of 3 M6b destructors vs commit 58cd673
VM-only, read-only. No code/ledger edits made.

## Provenance
- Canon: Fallout3.exe MD5 **cca1519163124089e768cfe336c416a5** verified (matches brief) before any disassembly. Own objdump of 0x70c9b0 / 0x729da0 / 0x7cbe80 (scratch: actor_dis.txt, creature_dis.txt, projectile_dis.txt in step2-scratch-ra-m6b/).
- Target files fetched from PC worktree A:\Project\openfo3-s2-w88 (HEAD = 58cd6737f449…), LF-normalised, **git hash-object matches PC git blob at 58cd673 exactly** for both files (ai_process.rs 24994d19…, mobile_object.rs 5491bf79…); PC working tree clean.
- RTTI walked myself (vtable→COL→TD→name): all 6 Actor tables → TD 0xf47ac4 `.?AVActor@@`; all 6 Creature tables → TD 0xf6bc74 `.?AVCreature@@`; both Projectile tables → TD 0xf4d7c8 `.?AVProjectile@@`. Reset values in code are caller-supplied words; canon reset constants match SPEC.
- Ledger rows confirmed by (file, VA): ledger-G018.tsv:123 = 0070c9b0; ledger-S018.tsv:228 = 00729da0 (audit/chunks/ledger-S018.tsv); ledger-G021.tsv:140 = 007cbe80.

## SPEC-disagreement points — all 4 verified in MY disassembly; implementer correct, SPEC wrong
1. **Actor steps 7–10 inside bit14 gate**: jne at 0x70caad → 0x70cbeb (tail phase, lea +0xf0). Steps 7–10 sit at 0x70cb9c–0x70cbe6, before the target. Impl places them inside the gate. ✓
2. **Actor 0x7233c0 not gated by +0xf8 byte**: cmp byte [esi+0xf8] at 0x70cb85, je 0x70cb8b → 0x70cb95 skips only 0x7084f0; 0x7233c0 at 0x70cb97 unconditional (inside bit14 gate). Impl matches. ✓
3. **Actor 0x722620 runs on zero query**: je at 0x70cb5f → 0x70cb6c = the 0x722620 call; only 0xae9010 skipped. Also: 0x722620 only when +0x60 mode word ∈ {0,1} (jne 0x70cb56 → 0x70cb73); 0x722cc0 runs whenever +0x60 ≠ 0 regardless of mode. Impl matches both. ✓
4. **Projectile zero placement**: +0x10c zero at 0x7cc0c2 executes only on reload-non-null path (je 0x7cc0a9 → 0x7cc0c8 skips decref AND zero); +0x114 zero at 0x7cc1ad inside the non-null branch only. Impl matches both. ✓ (SPEC §3.3 steps 10/14 worded these loosely.)

## Projectile head pin — verified
ebp = lea [esi+0x80] at 0x7cc0c8, never reloaded in the body; tail at 0x7cc228 mov ecx,ebp → 0x6c8220 is the second drain of the SAME head {data@+0x80, next@+0x84}; per entry resource @entry+0x1c → 0x9316f0, then zero entry+0x1c, then free via 0x86ba60; splice via node next-zero + 0x6c8220(node) + free. Impl reproduces exactly, incl. loop condition (data≠0 OR next≠0) and the no-next case zeroing head.data only.
Distinguishing test `projectile_second_drain_uses_the_same_head`: JUDGED VALID — an entry enqueued at +0x80 between drains (via the unreg-mgr hook, which sits after the forward drain) is observed by the tail probe at address base+0x80 with data 0xe777; a two-head impl would call the tail hook on a different address and/or observe zeros and fail.

## Body-by-body
### Actor 0x70c9b0 — matches canon element-for-element
6 resets in order; deleting calls +0xa4/+0xa8 (no zeros); local handle init {−1, byte@+4=0, word@+8=0} → 0x40ad40(this+0x40) → valid? 0xbd03b0; 0x6c1090; deleting +0x120/+0x124; bit14 gate with hook order 76b760, 77a250, 78bea0, 6faa90, 748fd0, 792670; shutdown sub-block (6b7240(+0x8c), 5a21d0, 7665f0(1), 704050(0), 791ca0, 78f410(1), 791440, +0x60 block); 78f2d0; +0xf8/7233c0 per point 2; steps 7–10 per point 1 (+0x184 deleting + zero on non-null path only; 4fc020(0,0)); tail SEH 5→0: 6c8220(+0xf0), 6c8220(+0xe8), 76b220(+0xd4), 76b220(+0xc4), 6b7600(+0x8c), 6ad940(+0x80); base 0x764da0 = flipped MobileObjectState::destroy, called not modified. No global counter decrement anywhere (impl invents none; 0x47fd30 not used here).
### Creature 0x729da0 — exact match with SPEC §3.2 (spot-verified at the risky placements)
6 resets (Creature tables, in offset order); bit14 gate jne 0x729e0d skips only 0x4fc020(0,0); base call is **0x70c9b0 (Actor) directly** at 0x729e22 — impl's destroy_base hook is the Actor destroy, so the composition Creature→Actor→MobileObject reproduces canon. No tail phase exists in canon beyond the base call (SEH state 0 → −1 before it); impl has none. Nothing else in the body. Size 0x1a1, field_0x1a0 untouched.
### Projectile 0x7cbe80 — matches canon element-for-element
2 resets; +0x13c: 47fd30 (list-owner release helper, NOT a counter decref — impl hook/doc correct) + free, zero **unconditional** (0x7cbeef, after the branch, before proc chain); proc chain with re-derivation at each use, vtable+0x0c twice, 4e8d80 gate, 4ef150(424eb0()->vtable+0x0c); 4fc020(0,1); sound +0x12c valid→stop→re-valid→release; sound +0x120 gated on [this+0x1c]≠0 && bit7 of [[+0x1c]+0x60] clear, no validity check; tracked globals 108d0b4/108d0b8 → 7cf040(0)/7d0830(0); bit7@+0xc0 → 421610; bit10@+0xc0 && actor@+0xf8: vtable+0x100 true && [actor+0x60]≠0 → vtable+0x380(0), then unconditional-in-gate vtable+0x17c(base@+0x1c, 0,1,0,0,0,0,0,1,0); +0x10c per point 4; head drain per pin above; shutdown pair 7665f0(this,0) + 7b6530; wrapper +0x138 inner checked decref (RC+4, slot+4) + free + zero inside branch; +0x114 checked decref + zero inside branch; +0x118 reset call 0x5a22f0 **on the stored u32 value** + zero inside branch; tail SEH 3→0: +0x118 reset re-run, +0x114 decref re-run, +0x10c decref re-run (no unregister, no zeros in tail), 6c8220(this+0x80), base 764da0. All in impl, in order.
### R-M6-1 widths
All destroy accesses are u32 (dword movs in canon; teardown_read/write_word in impl). Projectile +0x118 is a proven u32 field (offset assert 0x118, size assert 0x140 — struct grown 0x11c→0x140 exactly as canon max touch +0x13c+4). Sound handles modelled as 0x0c {id, byte@+4, word@+8} via address-passed hooks — no neighbour folding anywhere.
### Naming
grep over both fetched files: no FUN_/DAT_/Cls_/mangled ??1 identifiers in code or comments.

## Tests (16 new claimed: combat +9, core +7 — counts confirmed in the fetched files)
- Combat (6 Actor + 3 Creature): full-order exact event vec; bit14 test asserts steps 7–10 skipped AND +0x184 value retained (pins disagreement 1); +0xf8 test pins point 2 (clear absent, final_cleanup present); extra-gate matrix pins point 3 both ways (mode 2 → post_second only; mode 1 + renderer 0 → post_first runs, register skipped); shutdown sub-block; sound invalid; Creature resets/gate/base-last + size 0x1a1.
- Core (7 Projectile): full-order exact vec + zero-store map {0x13c,0x10c,0x138,0x114,0x118,0x80,0x84}; same-head distinguishing test (above); drain variants (empty head; zero-resource entry still zeroed+freed); sound sequences incl. re-valid failure and bit7-gated second handle; flag matrix bit7/bit10 × active × target-zero; proc-chain gates (resolve counts 1/2, first-zero, unrecognised); size pin 0x140 + +0x118 reset-on-value exactly once.
- MINOR test-coverage findings (impl is correct; tests alone would not catch these regressions):
  (a) Projectile tail re-runs of +0x118/+0x114/+0x10c are no-ops in every test scenario (forward steps zero the members and no hook re-populates them, unlike the head enqueue test) — an impl omitting those three tail re-runs would still pass all 7 tests.
  (b) Projectile +0x10c reload-null path (point 4's skip) is untestable as written: the unregister hook never mutates +0x10c, so reload always equals the original value; the decref-on-reloaded-value and zero-skip are not distinguished.
  (c) Creature→Actor composition is exercised only through a stub base hook, not chained into the real ActorState::destroy (consistent with the hook-seam precedent in this codebase).
- Crate totals 128 / 486 NOT independently verified (would require running the full suites on the PC tree; this lane is VM read-only). The +9/+7 new-test counts in the two target files are verified.

## VERDICTS
- (ledger-G018.tsv, 0070c9b0) Actor: **PASS**
- (ledger-S018.tsv, 00729da0) Creature: **PASS**
- (ledger-G021.tsv, 007cbe80) Projectile: **PASS**
No diverging element found in any body. Minor test-coverage gaps (a)–(c) above do not affect the verdicts.
