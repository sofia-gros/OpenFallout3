# S2-F4-M6B-STATUS — M6b destructors impl (w88)

Lane: S2-F4-M6B-IMPL. Rows: (ledger-G018.tsv, 0070c9b0) Actor; (ledger-S018.tsv, 00729da0) Creature; (ledger-G021.tsv, 007cbe80) Projectile.
Started 2026-12-06 03:36 JST. Worktree (PC): A:\Project\openfo3-s2-w88, branch port/s2-w88, base w87 tip 34fbfae (M6a chain).

## Progress
- [x] Read SPEC M6b sections + RULES.md (2026-12-06)
- [x] Verify disasm traces vs SPEC (own re-derivation from prep dumps)
- [x] Create w88 worktree: local clone from w87 (tip 34fbfae), branch port/s2-w88, origin re-pointed, identity set
- [x] Study M6a hook pattern (ai_process.rs) + mobile_object.rs (MobileObjectState::destroy flipped there; ProjectileState size 0x11c -> grow 0x140)
- [x] Implement Actor, Creature, Projectile destroy (Actor+Creature in ai_process.rs; Projectile in mobile_object.rs, ProjectileState grown 0x11c -> 0x140, existing size assert updated)
- [x] Scoped tests PC green, committed 58cd673 on port/s2-w88 (worktree A:\Project\openfo3-s2-w88, base 34fbfae)

## Results (actual run output, PC)
- fo3_combat lib: 119 -> 128 passed (+9: 6 Actor + 3 Creature); golden integration 3 passed
- fo3_gamebryo_core lib: 479 -> 486 passed (+7 Projectile)
- Total +16 new tests (SPEC estimate +18, range 15-22). No new warnings in touched files.
- Files changed: crates/fo3_combat/src/ai_process.rs (+767), crates/fo3_gamebryo_core/src/mobile_object.rs (+869/-1)

## Baseline (PC, before changes, actual run)
- fo3_combat lib: 119 passed (+3 golden integration)
- fo3_gamebryo_core lib: 479 passed

## SPEC disagreements (binary wins)
- D-M6B-1 (Actor): SPEC §3.1 steps 7-10 (member dtors 0x76ac80 x2, iterator teardown, +0x184 deleting call + zero, 0x4fc020(0,0)) are presented as unconditional steps after the gated block (step 6). Binary: the bit14 gate jump (0x70caad jne) targets 0x70cbeb = the TAIL phase, so steps 7-10 are INSIDE the bit14 gate. Implemented inside the gate.
- D-M6B-2 (Actor): SPEC step 6 lists "if byte @+0xf8 != 0: 0x7084f0(this, 0); 0x7233c0(this)" — binary gates only 0x7084f0 on the +0xf8 byte (je at 0x70cb8b skips only it); 0x7233c0 runs whenever the outer bit14 gate passes. Implemented per binary.
- D-M6B-3 (Actor, clarification): within the +0x60/mode gate, 0x722620 runs whenever the mode word is 0 or 1, even when the 0xad5a50 query returns 0 (je at 0x70cb5f lands on the 0x722620 call); only the 0xae9010 call is skipped on a zero query result. Implemented per binary.
- D-M6B-4 (Projectile, clarification): SPEC step 10's zero store to +0x10c executes only on the reload-non-null path (je at 0x7cc0a9 skips it); likewise step 14's zero to +0x114 is inside the non-null branch. Final state coincides when the reload is zero; implemented with binary store placement.
- Creature: SPEC §3.2 matches the binary exactly. Projectile head +0x80 proof re-verified in the body (lea ebp,[esi+0x80] at 0x7cc0c8, ebp never reloaded, tail 0x6c8220(ecx=ebp) = second drain of the same head).
