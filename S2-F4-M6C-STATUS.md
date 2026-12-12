# S2-F4-M6C-STATUS — Character (00728140) + PlayerCharacter (00781910) destructors

Lane: S2-F4-M6C-IMPL, worktree w89 (PC A:\Project\openfo3-s2-w89, branch port/s2-w89, base w88 tip 58cd673)
Started: 2026-12-06 03:45 JST

## State
- [x] SPEC read in full (M6c §4 + repair-round-5 ledger state for Character)
- [x] Ledger rows verified by grep -n on VA: (ledger-S018.tsv, 00728140) line 186 — verdict 関数がない未実装, trace ends with Actor base call; (ledger-S019.tsv, 00781910) line 12 — 関数がない未実装
- [x] Exe MD5 verified: cca1519163124089e768cfe336c416a5
- [x] Re-derive Character trace from own disassembly — 152 B body (0x728140–0x7281d8), six resets 0xe1447c/0xe14470/0xe1441c/0xe143e8/0xe143b8/0xe14374, bit14 gate on [this+8]>>14, 0x4fc020(0,0), base 0x70c9b0. Matches SPEC §4 base description + repaired ledger trace exactly.
- [x] Re-derive PlayerCharacter trace from own disassembly (prep dump PlayerChar_body.txt, 592 lines, re-read instruction by instruction)
- [x] Clone w89 on PC (tip 58cd673 verified), inspect M6a/M6b hook pattern in ai_process.rs
- [x] Implement Character destroy, then PlayerCharacter destroy (base hook = Character)
- [x] Scoped cargo test -p fo3_combat on PC: lib 128 → 142 passed (+14 new), integration 3 passed, 0 failed. Committed c4ebfdd on port/s2-w89.

## Result
- Commit: c4ebfdd "Port Character and PlayerCharacter destructors (F4 M6c)" on port/s2-w89 (base 58cd673)
- File: crates/fo3_combat/src/ai_process.rs only (+1424/−1: PlayerCharacterState trailing pad 0x91c→0x9b8 + its size assertion, CharacterTeardownHooks + CharacterState::destroy, PlayerCharacterTeardownHooks (43 hooks) + PlayerCharacterState::destroy, test module fam4_m6c_dtor_tests with 14 tests)
- Ready for RA: (ledger-S018.tsv, 00728140), (ledger-S019.tsv, 00781910). No ledger edits made.

## SPEC disagreements (binary wins)
- D-1 (minor, §4 step 34): the +0x9a8 array-header zero stores (+0x9ac/+0x9b4/+0x9b0) sit INSIDE the buffer-non-null branch (je at 0x781e8d skips all three when buffer==0); SPEC lists the zeros without the gate. Implemented per binary.
- D-2 (minor, §4 step 20): the +0x6fc array clear loop re-reads the buffer word and the count word from the array object on every iteration, and the deleting call re-checks the reloaded member word; SPEC prose reads as single-load. Implemented per binary (hook re-reads per iteration).
- D-3 (minor, §4 steps 6/17/24): forward checked-decref zero stores (+0x594/+0x5f0/+0x79c/+0x7a0/+0x6fc/+0x578/+0x57c) are on the non-null path only (null path skips the store instruction); tail decrefs have NO zero stores at all. SPEC does not state the placement for M6c; implemented per binary (same placement M6a/M6b used).
- No substantive SPEC errors found in M6c (unlike M6a/M6b): offsets, order, gates, tail steps, 37-head pass, +0x60 first member, ≥0x9b8 size, Character base call all verified against the binary.

## Notes
- R-M6-1 binding: u32 storage + raw-offset destroy access for overlaps (PlayerCharacter +0x7b4 etc.)
- No global counter decrement in M6 bodies; 0x47fd30 is list-owner release helper.
