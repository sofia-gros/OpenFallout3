# S2-RA-F3BLK-CA-26 — INDEPENDENT ELEMENT RE-AUDIT of CA-26

- Lane: 2026-12-05 10:31–10:36 JST, VM only (PC read-only via ssh-pc.sh git archive). Audit only — no commits/ledger edits/flips/pushes.
- Target: commit 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681 on PC worktree A:\Project\openfo3-s2-w05 (PC HEAD verified == 3e51bd6, tree clean), base = CA-25 audited 57ce305c1bd447ae5d260134d4de58bd757fffbb.
- Evidence basis: REAL-EXE VAs, VM exe ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane). Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca26/ (audit.py/audit_out.txt/exe_rows.json, port_compare.py/.txt, diff_sc.txt, tree_base/tree_new).

## Stage 1 — chain continuity
- git diff 57ce305..3e51bd6 (PC): exactly 2 files — crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs; 299 insertions / 5 deletions.
- Base tar SHA-256 a990730740a0b2315b9a34fa0d9265216b60deba88bd506860b4bfead143d43b == CA-25 recorded base; base CR-normalized hashes setting_collection.rs 0bdeddb9… / lib.rs 64d2ae66… == CA-25 recorded.
- Scoped diff: removed lines are ONLY the 4 header/count lines (625→650, 25→26 blocks, `[fn(); 625]`→650, registered_count 625→650) in setting_collection.rs and the lib.rs export line (adds TWENTY_SIXTH_BLOCK_SETTINGS). No earlier block altered.
- Aggregate initializer array: 650 entries; first 625 identical to base in order; tail = the 25 new initializer fns in exe VA order. Header counts 625→650, blocks 25→26 confirmed. Frontier fKnockdownDamageBase NOT present in new code.

## Stage 2 — per-row exe verification (independent disassembly)
All 25 initializers + frontier share ONE identical 28-instruction normalized signature (calls 0x403080, edx = collection vtable +4, 0xc00d1f atexit). Every object: vtable 0x00db3a94, 12-byte object. Object VA read from BOTH initializer push AND thunk (`mov ecx,<obj>; jmp 0x403170`) — match on all 25, never stride-derived. Collection vtable 0x00db3a64 slots [0x403060, 0x402ef0, 0x402ba0] (+4 = Register 0x00402ef0); buckets dword@0xf4d614 = 401. Destructor 0x403170 re-disassembled: 0x53-gate `cmp byte ptr [esi],0x53` at 0x4031ce present; all 25 names start 'i' (0x69, rows 1–3) or 'f' (0x66, rows 4–25) — gate branch never taken for this slice (re-verified per row from name first bytes below).

| # | VA | object (push==thunk) | thunk | name (exe, byte-exact) | exe bits | port bits | first byte | verdict |
|---|---|---|---|---|---|---|---|---|
| 1 | 0x00caec40 | 0x00f60170 | 0x00d8d270 | iArmorDamageGauntletsChance | 0x0000000a (i32 10) | 0x0000_000a | 0x69 | PASS |
| 2 | 0x00caeca0 | 0x00f6017c | 0x00d8d280 | iArmorDamageBootsChance | 0x0000000a (i32 10) | 0x0000_000a | 0x69 | PASS |
| 3 | 0x00caed00 | 0x00f60188 | 0x00d8d290 | iArmorDamageShieldChance | 0x0000001e (i32 30) | 0x0000_001e | 0x69 | PASS |
| 4 | 0x00caed60 | 0x00f60194 | 0x00d8d2a0 | fBlockSkillBase | 0x00000000 (0.0) | match | 0x66 | PASS |
| 5 | 0x00caedc0 | 0x00f601a0 | 0x00d8d2b0 | fBlockSkillMult | 0x3f800000 (1.0) | match | 0x66 | PASS |
| 6 | 0x00caee20 | 0x00f601ac | 0x00d8d2c0 | fBlockMax | 0x3f400000 (0.75) | match | 0x66 | PASS |
| 7 | 0x00caee80 | 0x00f601b8 | 0x00d8d2d0 | fBlockAmountWeaponMult | 0x3f000000 (0.5) | match | 0x66 | PASS |
| 8 | 0x00caeee0 | 0x00f601c4 | 0x00d8d2e0 | fBlockAmountHandToHandMult | 0x3e800000 (0.25) | match | 0x66 | PASS |
| 9 | 0x00caef40 | 0x00f601d0 | 0x00d8d2f0 | fBlockScoreNoShieldMult | 0x3f000000 (0.5) | match | 0x66 | PASS |
| 10 | 0x00caefa0 | 0x00f601dc | 0x00d8d300 | fCombatMinEngageDistance | 0x42800000 (64.0) | match | 0x66 | PASS |
| 11 | 0x00caf000 | 0x00f601e8 | 0x00d8d310 | fCombatDistance | 0x43000000 (128.0) | match | 0x66 | PASS |
| 12 | 0x00caf060 | 0x00f601f4 | 0x00d8d320 | fCombatHitConeAngle | 0x420c0000 (35.0) | match | 0x66 | PASS |
| 13 | 0x00caf0c0 | 0x00f60200 | 0x00d8d330 | fCombatDeadActorHitConeMult | 0x40000000 (2.0) | match | 0x66 | PASS |
| 14 | 0x00caf120 | 0x00f6020c | 0x00d8d340 | fCombatStepAdvanceDistance | 0x43000000 (128.0) | match | 0x66 | PASS |
| 15 | 0x00caf180 | 0x00f60218 | 0x00d8d350 | fCombatSpeakAttackChance | 0x3dcccccd (0.1) | match | 0x66 | PASS |
| 16 | 0x00caf1e0 | 0x00f60224 | 0x00d8d360 | fCombatSpeakPowerAttackChance | 0x3f000000 (0.5) | match | 0x66 | PASS |
| 17 | 0x00caf240 | 0x00f60230 | 0x00d8d370 | fCombatSpeakTauntChance | 0x3c23d70a (0.01) | match | 0x66 | PASS |
| 18 | 0x00caf2a0 | 0x00f6023c | 0x00d8d380 | fCombatSpeakHitChance | 0x3eb33333 (0.35) | match | 0x66 | PASS |
| 19 | 0x00caf300 | 0x00f60248 | 0x00d8d390 | fCombatSpeakHitThreshold | 0x3dcccccd (0.1) | match | 0x66 | PASS |
| 20 | 0x00caf360 | 0x00f60254 | 0x00d8d3a0 | fCombatForwardAttackChance | 0x3e800000 (0.25) | match | 0x66 | PASS |
| 21 | 0x00caf3c0 | 0x00f60260 | 0x00d8d3b0 | fCombatAdvanceNormalAttackChance | 0x00000000 (0.0) | match | 0x66 | PASS |
| 22 | 0x00caf420 | 0x00f6026c | 0x00d8d3c0 | fCombatBetweenAdvanceTimer | 0x40000000 (2.0) | match | 0x66 | PASS |
| 23 | 0x00caf480 | 0x00f60278 | 0x00d8d3d0 | fCombatStaffTimer | 0x40000000 (2.0) | match | 0x66 | PASS |
| 24 | 0x00caf4e0 | 0x00f60284 | 0x00d8d3e0 | fKnockdownAgilBase | 0x00000000 (0.0) | match | 0x66 | PASS |
| 25 | 0x00caf540 | 0x00f60290 | 0x00d8d3f0 | fKnockdownAgilMult | 0x3f800000 (1.0) | match | 0x66 | PASS |

Port side per row: TWENTY_SIXTH_BLOCK_SETTINGS array (25 entries) in exe order; each static's name byte-identical to exe name string and its GameSetting::new bits == exe bits (ALL_STATICS_MATCH True; total statics 650, each name unique); 25 initializer fns in exe order; block test reads 22× value_as_f32 + 3× value_as_i32 (10/10/30).

## Stage 3 — naming grep at 3e51bd6
- setting_collection.rs (whole file): FUN_ 0, DAT_ 0, Cls_ 0, GlobalObjectO2 0 (base also 0).
- lib.rs: FUN_ 26 == base 26 (pre-existing, unchanged by diff); DAT_/Cls_/GlobalObjectO2 0.
- Added lines only: no decompiler identifiers; the only `0x00…` hits (12) are value-bit literals (0x0000_000a / 0x0000_001e / 0x0000_0000) in statics and test table — NO canon addresses in added code or comments.

## Seam reliance (explicit)
Relied on the settled canon seams judged NON-BLOCKING in RA-CA-1..25: TLS heap-context, atexit→LIFO registry, alloc-failure expect as crash-equivalent, destructor vtable shell = S001 modernization layer. The one slice-specific seam element — the destructor's 0x53-gate cleanup branch — was RE-VERIFIED for this slice from the binary: gate instruction present at 0x4031ce and all 25 name first bytes are 0x66/0x69, so the branch is never taken here. No other unproven/modelled element was relied on; every per-row element above was proven from the exe and the extracted port tree in this lane.

## FINAL VERDICT: RA PASS (25/25)
