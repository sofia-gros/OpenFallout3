# S2-RA-F3BLK-CA-38 status — independent re-audit, slice 38 (25 rows) — COMPLETE

- Lane: S2-RA-F3BLK-CA-38, VM read-only, NO ledger/code edits, NO flips.
- Subject: commit f182295623ea7269dd827e061f4090ee17992bc4 on PC A:\Project\openfo3-s2-w05 (port/s2-w05), parent b990c1d (CA-37) VERIFIED via git log; tree clean.
- Exe: MD5 cca1519163124089e768cfe336c416a5 VERIFIED by this lane.
- Fetch integrity: PC-side SHA-256 of git-show blobs == VM scp copies (sc 6ebe8d0f…, lib 273e21c7…, ca37-sc d0308c1f…); committed files == impl staged tree modulo CRLF→LF only (hash-identical after CR strip).
- Exe re-derivation (own audit_ra.py, scratch step2-scratch-ra-ca38/): all 25 rows — name byte-exact from .rdata, value bits, object VA from BOTH initializer push AND atexit thunk mov ecx (thunk_ok 25/25, jmp 0x403170), vtable 0x00db3a94 25/25, ONE shared 28-insn signature, calls [0x403080, edx, 0xc00d1f]. Buckets @0xf4d614=401; collection vtable 0xdb3a64 slots [0x403060, 0x402ef0(Register +4), 0x402ba0].
- 0x53-gate: all names start 0x66 ('f') or 0x69 ('i'), never 0x53 — gate never taken, 25/25.
- Type split CONFIRMED: 23 f32 + 2 i32 (row7 iActorLuckSkillBase bits 0xffffffec = -20; row10 iArmorBaseSkill bits 0x32 = 50).
- VA-OFFSET JUDGEMENT: CONFIRMED — ledger FUN VAs (lines 928-952, col1) equal the TRUE initializer entries (SEH prologue); chain convention = ledger + 0x20. Stride break at line 933 CONFIRMED (row5→6 VA gap 0xb0, obj gap 0x54; interleaved non-Setting helpers), identity pinned by obj+thunk, not stride.
- Aggregate: 950 statics (950 distinct names), first 925 EXACT prefix of b990c1d array; aggregate [fn(); 950] 950 distinct, first 925 exact prefix, tail = 25 block-38 init fns in exe order; THIRTY_EIGHTH_BLOCK_SETTINGS[25] == tail statics; header 925→950 / 37→38 blocks; lib.rs exports THIRTY_EIGHTH_BLOCK_SETTINGS. Tests: block-38 test asserts value_as_f32 x23, value_as_i32 for the two i32 rows (-20, 50).
- Frontier: exe fMoveSwimWalkAthleticsMult (true 0xcb6670 / chain 0xcb6690, obj 0xf610f4, bits 0x3ca3d70a, thunk 0xd8e6c0) ABSENT from committed code — CONFIRMED.
- Naming grep (300 added lines, both files, from PC git diff): zero FUN_/DAT_/Cls_/GlobalObjectO2, zero canon addresses.
- VERDICT: 25/25 PASS, 0 FAIL. See final report.
