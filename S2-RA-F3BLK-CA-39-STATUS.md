# S2-RA-F3BLK-CA-39 — Independent Element Re-Audit

- Lane: S2-RA-F3BLK-CA-39 (VM, read-only)
- Subject commit: 39b7d08ca72ac147ed16dec88ed8ca2f1a7ff71e on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05), stacked on f182295 (CA-38)
- Scope: F3BLK-CA slice 39, 25 rows, ledger-S026 lines 953–977
- Rules: NO ledger edits, NO code edits, NO flips. Read-only git use.
- Evidence basis: REAL exe ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 = cca1519163124089e768cfe336c416a5 — VERIFIED this lane (matches brief). Committed code fetched via PC `git show` (scratch: step2-scratch-ra-ca39/sc_39.rs, sc_38.rs, diff39.txt; audit scripts audit.py/compare.py, output audit_out.txt, exe_rows.json).

## VERDICT: PASS — 25/25 rows, all elements

### Per-row (exe-derived independently by linear walk from 0x00cb6670; object VA from BOTH initializer push AND thunk mov ecx — equal on every row; vtable 0x00db3a94 on every object; chain_ins at entry+0x20 = `mov dword ptr [esp+0xc], 0` on every row; name first byte 0x66 'f' or 0x69 'i', never 0x53)

| # | line | entry (true) | chain | object | thunk | name (exe byte-exact) | bits | verdict |
|---|---|---|---|---|---|---|---|---|
| 1 | 953 | 0x00cb6670 | 0x00cb6690 | 0x00f610f4 | 0x00d8e6c0 | fMoveSwimWalkAthleticsMult | 0x3ca3d70a | PASS |
| 2 | 954 | 0x00cb66d0 | 0x00cb66f0 | 0x00f61100 | 0x00d8e6d0 | fMoveSwimRunBase | 0x3f000000 | PASS |
| 3 | 955 | 0x00cb6730 | 0x00cb6750 | 0x00f6110c | 0x00d8e6e0 | fMoveSwimRunAthleticsMult | 0x3dcccccd | PASS |
| 4 | 956 | 0x00cb6790 | 0x00cb67b0 | 0x00f61118 | 0x00d8e6f0 | fMoveMinFlySpeed | 0x40a00000 | PASS |
| 5 | 957 | 0x00cb67f0 | 0x00cb6810 | 0x00f61124 | 0x00d8e700 | fMoveMaxFlySpeed | 0x43960000 | PASS |
| 6 | 958 | 0x00cb6850 | 0x00cb6870 | 0x00f61130 | 0x00d8e710 | fJumpFallHeightMin | 0x43800000 | PASS |
| 7 | 959 | 0x00cb68b0 | 0x00cb68d0 | 0x00f6113c | 0x00d8e720 | fJumpFallHeightExponent | 0x40000000 | PASS |
| 8 | 960 | 0x00cb6910 | 0x00cb6930 | 0x00f61148 | 0x00d8e730 | fJumpFallHeightMult | 0x3ccccccd | PASS |
| 9 | 961 | 0x00cb6970 | 0x00cb6990 | 0x00f61154 | 0x00d8e740 | fJumpFallVelocityMin | 0x44160000 | PASS |
| 10 | 962 | 0x00cb69d0 | 0x00cb69f0 | 0x00f61160 | 0x00d8e750 | fJumpFallSkillBase | 0x3fa00000 | PASS |
| 11 | 963 | 0x00cb6a30 | 0x00cb6a50 | 0x00f6116c | 0x00d8e760 | fJumpFallSkillMult | 0xbc23d70a | PASS |
| 12 | 964 | 0x00cb6a90 | 0x00cb6ab0 | 0x00f61178 | 0x00d8e770 | fJumpFallRiderMult | 0x00000000 | PASS |
| 13 | 965 | 0x00cb6af0 | 0x00cb6b10 | 0x00f61184 | 0x00d8e780 | fJumpHeightMin | 0x42800000 | PASS |
| 14 | 966 | 0x00cb6b50 | 0x00cb6b70 | 0x00f61190 | 0x00d8e790 | fJumpSwimmingMult | 0x40000000 | PASS |
| 15 | 967 | 0x00cb6bb0 | 0x00cb6bd0 | 0x00f6119c | 0x00d8e7a0 | fJumpDoubleMult | 0x3f000000 | PASS |
| 16 | 968 | 0x00cb6c10 | 0x00cb6c30 | 0x00f611a8 | 0x00d8e7b0 | fJumpMoveBase | 0x00000000 | PASS |
| 17 | 969 | 0x00cb6c70 | 0x00cb6c90 | 0x00f611b4 | 0x00d8e7c0 | fJumpMoveMult | 0x3e99999a | PASS |
| 18 | 970 | 0x00cb6cd0 | 0x00cb6cf0 | 0x00f611c0 | 0x00d8e7d0 | iPerkHeavyArmorJumpSum | 0x00000023 (i32 35) | PASS |
| 19 | 971 | 0x00cb6d30 | 0x00cb6d50 | 0x00f611cc | 0x00d8e7e0 | iPerkHeavyArmorSinkSum | 0x00000023 (i32 35) | PASS |
| 20 | 972 | 0x00cb6d90 | 0x00cb6db0 | 0x00f611d8 | 0x00d8e7f0 | fPerkHeavyArmorSinkGravityMult | 0x41700000 | PASS |
| 21 | 973 | 0x00cb6df0 | 0x00cb6e10 | 0x00f611e4 | 0x00d8e800 | fPerkHeavyArmorExpertSpeedMult | 0x3f000000 | PASS |
| 22 | 974 | 0x00cb6e50 | 0x00cb6e70 | 0x00f611f0 | 0x00d8e810 | fPerkHeavyArmorMasterSpeedMult | 0x00000000 | PASS |
| 23 | 975 | 0x00cb6eb0 | 0x00cb6ed0 | 0x00f611fc | 0x00d8e820 | fPerkLightArmorExpertSpeedMult | 0x00000000 | PASS |
| 24 | 976 | 0x00cb6f10 | 0x00cb6f30 | 0x00f61208 | 0x00d8e830 | fPerkLightArmorNoviceDamageMult | 0x3fc00000 | PASS |
| 25 | 977 | 0x00cb6f70 | 0x00cb6f90 | 0x00f61214 | 0x00d8e840 | fPerkHeavyArmorNoviceDamageMult | 0x3fc00000 | PASS |

Every row: committed static (name + bits in sc_39.rs), THIRTY_NINTH_BLOCK_SETTINGS order, initializer-fn order, and block-39 test expected table all equal the exe-derived values above, in exe order. Each initializer's call pattern = call 0x403080, then collection vtable+4 (Register) via edx with object pushed, then push thunk + call 0xc00d1f (atexit). Each thunk = `mov ecx, <same object>`; jmp 0x403170.

### Shared elements — CONFIRMED from binary
- Initializer signature: ONE distinct normalized signature across all 25 rows (and the frontier row). Fixed 0x60 window from each true entry = exactly 28 instructions (24 real + 4 int3 pad), identical normalized form for all 26 functions — the established "28-instruction" convention holds.
- Collection buckets dword @0x00f4d614 = 401 (re-read this lane).
- Collection vtable 0x00db3a64 = [0x00403060, 0x00402ef0, 0x00402ba0]; slot +4 = Register 0x00402ef0. ✓
- Object vtable 0x00db3a94 on all 25 objects; slot0 = 0x004031f0 (wrapper → destructor 0x00403170).
- 0x53-gate: located in destructor 0x00403170 at 0x004031ce `cmp byte ptr [esi], 0x53` (esi = object name pointer at +8), jne skips the extra call. Premise re-verified per row: all 25 names begin 0x66 ('f') or 0x69 ('i') → gate never taken for all 25 rows. Destructor also restores vtable shell 0x00db389c after unregister (vtable+8) — consistent with the established S001 現代化層 basis, NON-BLOCKING.
- Pointer-identity keying: consistent (Register receives the object address itself; committed register/lookup test exercises identity) — standing on established basis.

### Type split — CONFIRMED
23 f32 rows + 2 i32 rows: #18 iPerkHeavyArmorJumpSum = 35, #19 iPerkHeavyArmorSinkSum = 35 (bits 0x00000023). Committed block-39 tests use value_as_f32 ×23 and value_as_i32 ×2 (for exactly those two rows, asserting 35/35). ✓

### Aggregate / prefix — CONFIRMED
- Committed aggregate = 975 GameSetting statics; first 950 EXACTLY equal (name+bits, in order) the full CA-38 (f182295) array; 975 distinct names; tail 25 = block-39 initializers in exe order (== exe-derived table above).
- Initializer fn list: declared [fn(); 975], actual 975 entries; first 950 an exact prefix of CA-38's list; tail 25 = the 25 new block-39 initializer fns in order, matching their definitions.
- Header counts: module header now 975 件 / 39 ブロック (was 950/38); lib.rs exports THIRTY_NINTH_BLOCK_SETTINGS. Diff = 2 files, 300 insertions / 5 deletions, exactly this slice.

### VA-convention — CONFIRMED (record for repair pass)
Ledger FUN VAs = TRUE function entries (SEH prologue at entry, ret+int3 boundary before the next function); chain VA = entry + 0x20, landing exactly on `mov dword ptr [esp+0xc], 0` in every function. Uniform on all 25 rows of this span AND the frontier row, with NO interleaved non-Setting helper functions — functions are back-to-back separated only by int3 padding (independently established by linear walk, not by stride assumption).

### Frontier spot-check — CONFIRMED ABSENT
Exe row 26: entry 0x00cb6fd0, chain 0x00cb6ff0, object 0x00f61220, thunk 0x00d8e850, bits 0x3f000000, name fPerkHeavyArmorJourneymanDamageMult — all as stated in the brief. The exact name appears ZERO times in the committed setting_collection.rs at 39b7d08 and in the commit's added lines (other "Journeyman" hits in the file are pre-existing fPerkSneakAttack*JourneymanMult settings from earlier blocks). NOT implemented. ✓

### Naming grep on added lines — CLEAN
300 added lines in commit 39b7d08: FUN_ 0, DAT_ 0, Cls_ 0, GlobalObjectO2 0, canon-address pattern 0x00xxxxxx 0. (Block-39 doc comments use the name-only form, no addresses.)

## Stages
- [x] Stage 0: status file, scratch dir, exe MD5 verified
- [x] Stage 1: implementation record read; committed code fetched via PC git show (39b7d08 on top of f182295 confirmed by git log)
- [x] Stage 2: per-row element re-derivation from exe — all PASS
- [x] Stage 3: aggregate/prefix, VA-convention, frontier, naming grep — all CONFIRMED
- [x] Stage 4: verdict written — PASS 25/25

## Log
- 2026-12-05 13:07 JST: lane started.
- Stage 0 DONE: exe MD5 = cca1519163124089e768cfe336c416a5 VERIFIED (matches brief). Implementation record read (25 rows, CA-39 table captured).
- Stage 1 DONE: PC git log confirms 39b7d08 stacked on f182295; diff = 2 files (lib.rs, setting_collection.rs), 300+/5-.
- Stage 2 DONE: independent linear-walk disassembly (audit.py) — all 25 rows + frontier match impl table on every element; one shared 28-instruction (fixed-window) signature; 0x53-gate premise holds per row.
- Stage 3 DONE: compare.py — prefix-950 exact, 975 distinct, tail == exe order; tests use value_as_f32 ×23 / value_as_i32 ×2; frontier absent; naming grep clean.
- Stage 4 DONE: VERDICT PASS 25/25. No ledger/code edits made; no flips.
