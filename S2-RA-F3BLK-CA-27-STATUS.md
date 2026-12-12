# S2-RA-F3BLK-CA-27 — INDEPENDENT ELEMENT RE-AUDIT of CA-27

- Lane: 2026-12-05 10:41–10:47 JST, VM only (PC read-only via ssh-pc.sh git archive + scp, options inline+quoted). Audit only — no commits/ledger edits/flips/pushes.
- Target: commit 8a3acd97352f06e6a3acd27f8b6cca21b321b18e on PC worktree A:\Project\openfo3-s2-w05 (PC HEAD verified == 8a3acd9, tree clean), base = CA-26 audited 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681.
- Evidence basis: REAL-EXE VAs, VM exe ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane). Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca27/ (audit.py/audit_out.txt/exe_rows.json, port_compare.py/.txt, ra_ca27_new.tar/ra_ca27_base.tar, tree_base/tree_new).

## Stage 1 — chain continuity
- git diff 3e51bd6..8a3acd9 (PC): exactly 2 files — crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs; 300 insertions / 5 deletions.
- Base tar SHA-256 9c6758f6bfdce36d2a6e9dad162831f16e7a3105c57d7f1afeb939cfe705ec05 == CA-27 implementation record's landed base tar hash; new tar SHA-256 0f992aeb17083e9a9d3fedd8a6d922751a43fd9513c6b89f29c83958b744b5b8 == PC certutil hash.
- Scoped diff: removed lines are ONLY the header/count lines in setting_collection.rs (650→675 件, 26→27 ブロック, `[fn(); 650]`→675, registered_count 650→675) and the lib.rs export line (adds TWENTY_SEVENTH_BLOCK_SETTINGS). No earlier block altered.
- Aggregate initializer array: 675 entries; first 650 identical to base in order; tail = the 25 new initializer fns in exe VA order. Header counts 650→675, blocks 26→27 confirmed. Frontier fGunSpreadCondMult NOT present in new code.

## Stage 2 — per-row exe verification (independent disassembly)
All 25 initializers + frontier share ONE identical 28-instruction normalized signature (calls 0x403080, edx = collection vtable +4, 0xc00d1f atexit). Every object: vtable 0x00db3a94, 12-byte object. Object VA read from BOTH initializer push AND thunk (`mov ecx,<obj>; jmp 0x403170`) — match on all 25, never stride-derived. Collection vtable 0x00db3a64 slots [0x403060, 0x402ef0, 0x402ba0] (+4 = Register 0x00402ef0); buckets dword@0xf4d614 = 401. Destructor 0x403170 re-disassembled: 0x53-gate `cmp byte ptr [esi],0x53` at 0x4031ce present; all 25 names start 'f' (0x66, 24 rows) or 'i' (0x69, row 18) — gate branch never taken for this slice (re-verified per row from name first bytes below).

| # | VA | object (push==thunk) | thunk | name (exe, byte-exact) | exe bits | port bits | first byte | verdict |
|---|---|---|---|---|---|---|---|---|
| 1 | 0x00caf5a0 | 0x00f6029c | 0x00d8d400 | fKnockdownDamageBase | 0x00000000 (0.0) | match | 0x66 | PASS |
| 2 | 0x00caf600 | 0x00f602a8 | 0x00d8d410 | fKnockdownDamageMult | 0x3e99999a (0.3) | match | 0x66 | PASS |
| 3 | 0x00caf660 | 0x00f602b4 | 0x00d8d420 | fKnockdownChance | 0x3e800000 (0.25) | match | 0x66 | PASS |
| 4 | 0x00caf6c0 | 0x00f602c0 | 0x00d8d430 | fKnockbackAgilBase | 0x3f800000 (1.0) | match | 0x66 | PASS |
| 5 | 0x00caf720 | 0x00f602cc | 0x00d8d440 | fKnockbackAgilMult | 0xbc03126f (-0.008) | match (0xbc03_126f) | 0x66 | PASS |
| 6 | 0x00caf780 | 0x00f602d8 | 0x00d8d450 | fKnockbackDamageBase | 0x42480000 (50.0) | match | 0x66 | PASS |
| 7 | 0x00caf7e0 | 0x00f602e4 | 0x00d8d460 | fKnockbackDamageMult | 0x41200000 (10.0) | match | 0x66 | PASS |
| 8 | 0x00caf840 | 0x00f602f0 | 0x00d8d470 | fKnockbackForceMax | 0x44000000 (512.0) | match | 0x66 | PASS |
| 9 | 0x00caf8a0 | 0x00f602fc | 0x00d8d480 | fKnockbackTime | 0x3f800000 (1.0) | match | 0x66 | PASS |
| 10 | 0x00caf900 | 0x00f60308 | 0x00d8d490 | fFatigueAttackWeaponBase | 0x41000000 (8.0) | match | 0x66 | PASS |
| 11 | 0x00caf960 | 0x00f60314 | 0x00d8d4a0 | fFatigueAttackWeaponMult | 0x3dcccccd (0.1) | match | 0x66 | PASS |
| 12 | 0x00caf9c0 | 0x00f60320 | 0x00d8d4b0 | fPowerAttackFatiguePenalty | 0x40a00000 (5.0) | match | 0x66 | PASS |
| 13 | 0x00cafa20 | 0x00f6032c | 0x00d8d4c0 | fFatigueBlockBase | 0x00000000 (0.0) | match | 0x66 | PASS |
| 14 | 0x00cafa80 | 0x00f60338 | 0x00d8d4d0 | fFatigueBlockMult | 0x3f800000 (1.0) | match | 0x66 | PASS |
| 15 | 0x00cafae0 | 0x00f60344 | 0x00d8d4e0 | fFatigueBlockSkillBase | 0x40a00000 (5.0) | match | 0x66 | PASS |
| 16 | 0x00cafb40 | 0x00f60350 | 0x00d8d4f0 | fFatigueBlockSkillMult | 0xbd23d70a (-0.04) | match (0xbd23_d70a) | 0x66 | PASS |
| 17 | 0x00cafba0 | 0x00f6035c | 0x00d8d500 | fMarksmanFatigueBurnPerSecond | 0x41700000 (15.0) | match | 0x66 | PASS |
| 18 | 0x00cafc00 | 0x00f60368 | 0x00d8d510 | iMarksmanFatigueBurnPerSecondSkill | 0x00000014 (i32 20) | 0x0000_0014 | 0x69 | PASS |
| 19 | 0x00cafc60 | 0x00f60374 | 0x00d8d520 | fMarksmanFatigueBurnPerShot | 0x40a00000 (5.0) | match | 0x66 | PASS |
| 20 | 0x00cafcc0 | 0x00f60380 | 0x00d8d530 | fFleeDistanceExterior | 0x44fa0000 (2000.0) | match | 0x66 | PASS |
| 21 | 0x00cafd20 | 0x00f6038c | 0x00d8d540 | fFleeDistanceInterior | 0x43960000 (300.0) | match | 0x66 | PASS |
| 22 | 0x00cafd80 | 0x00f60398 | 0x00d8d550 | fFleeDoneDistanceExterior | 0x451c4000 (2500.0) | match | 0x66 | PASS |
| 23 | 0x00cafde0 | 0x00f603a4 | 0x00d8d560 | fFleeDoneDistanceInterior | 0x44160000 (600.0) | match | 0x66 | PASS |
| 24 | 0x00cafe40 | 0x00f603b0 | 0x00d8d570 | fAICombatFleeScoreThreshold | 0x41200000 (10.0) | match | 0x66 | PASS |
| 25 | 0x00cafea0 | 0x00f603bc | 0x00d8d580 | fGunSpreadCondBase | 0x3f800000 (1.0) | match | 0x66 | PASS |

Port side per row: TWENTY_SEVENTH_BLOCK_SETTINGS array (25 entries) in exe order; each static's name byte-identical to exe name string and its GameSetting::new bits == exe bits (ALL_STATICS_MATCH True; total statics 675, each name unique); 25 initializer fns in exe order; block test reads 24× value_as_f32 + 1× value_as_i32 (20).

## Stage 3 — naming grep at 8a3acd9
- setting_collection.rs (whole file): FUN_ 0, DAT_ 0, Cls_ 0, GlobalObjectO2 0 (base also 0).
- lib.rs: FUN_ 26 == base 26 (pre-existing, unchanged by diff); DAT_/Cls_/GlobalObjectO2 0.
- Added lines only (299 in setting_collection.rs): no decompiler identifiers; zero `0x00…` canon-address hits — the only hex literals are value-bit patterns (e.g. 0xbc03_126f, 0xbd23_d70a).

## Seam reliance (explicit)
Relied on the settled canon seams judged NON-BLOCKING in RA-CA-1..26: TLS heap-context, atexit→LIFO registry, alloc-failure expect as crash-equivalent, destructor vtable shell = S001 modernization layer. The one slice-specific seam element — the destructor's 0x53-gate cleanup branch — was RE-VERIFIED for this slice from the binary: gate instruction present at 0x4031ce and all 25 name first bytes are 0x66/0x69, so the branch is never taken here. No other unproven/modelled element was relied on; every per-row element above was proven from the exe and the extracted port tree in this lane.

## FINAL VERDICT: RA PASS (25/25)
