# S2-RA-F3BLK-CA-3 status — independent re-audit, f3blk_00ca0000 third slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run; ledger NOT flipped by this lane.
- Target: commit b4992d7c707afe3a2df775b4d06988ee29d3dc3a on port/s2-w05 (stacked on 483afe1).
- Code audited from the implementation lane's archive `step2-scratch-f3blk-ca-3/ca3_b4992d7.tar` (SHA-256 7be9872ad45884e93ef8e9c3c762875457b685a221fbfa1840155ff3fe0d3f05 — verified this lane, matches implementation record). LF-normalized git blob hashes of the extracted files match the implementation record exactly: setting_collection.rs = 182c559927074da463fda9a563ea9ea9dd73318b, lib.rs = afc2e3ee07a0b602fa576c9a217d8986dc33de7b. Base (483afe1) blobs likewise reproduce RA-2's audited hashes (aefb8f1366963c7d6d80083dc34c158cdade7fb8 / 7841a371ad7621cd88d6d98308c71b20ae9f24e2).

## Own exe evidence (~/workspace/openfallout3/playercam-work/Fallout3.exe, capstone disassembly + section reads this lane; script/output in ~/workspace/openfallout3/ra-f3blk-ca-3-scratch/audit.py / audit_out.txt)

- All 25 initializers (0x00ca12f0 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4, singleton dereferenced unconditionally); `push <thunk>; call 0x00c00d1f` (atexit import). Only the SEH handler address, object pointer, and thunk pointer vary per row. Full disassembly recorded for rows 0x00ca12f0 and 0x00ca1bf0; structured sequence verified for all 25.
- atexit thunks 0x00d8ae80 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case.
- Shared seams re-checked against the binary (settled in slices 1–2, NOT re-litigated): collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register, +4), 0x00402ba0 (Remove, +8)] ✓; setting vtable 0x00db3a94 slot+0 = 0x004031f0 ✓; ensure bucket-count arg dword [0x00f4d614] = 401 ✓. Port-side reuse verified by diff (below): the 483afe1→b4992d7 diff to setting_collection.rs contains ONLY additions (25 statics, THIRD_BLOCK_SETTINGS, 25 initializer fns, 2 new tests, global-initializer test extended 50→75) plus 4 changed lines (2 header-doc lines now saying 75 settings / 3 blocks, and 2 lines in the pre-existing global-initializer test extending its array 50→75 and count assert 50→75). The ensure/Register/Remove/map-set/find/erase machinery, the shared `initialize_setting` helper, and the exit-cleanup code are byte-unchanged from slice 1's audited code — the four shared seams (TLS heap-context no-state, atexit→LIFO cleanup registry, alloc-failure panic ≙ canon crash, destructor vtable-restore shell as S001 現代化層) therefore carry over unchanged.
- Destructor 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → collection vtable +8 (Remove) with the object → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi+8 name], 0x53` / jne skip. All 25 slice-3 names begin 'i' (0x69, 4 rows) or 'f' (0x66, 21 rows) — first bytes read from .rdata this lane — so the cleanup branch is binary-proven NEVER taken for these 25 rows. ✓ (specific check requested in the brief)
- Setting objects in .data (0x00f5e55c + 12·k, 25/25 read this lane): +0x00 vtable = 0x00db3a94 for all 25; +0x04 value bits and +0x08 name pointer → name bytes from .rdata — all 25 match the port statics exactly (table below).

## Specific re-verifications requested in the brief

- **Exact name casing (byte-for-byte vs exe .rdata)**: `fAISocialchanceForConversation` and `fAISocialchanceForConversationInterior` — lowercase 'c' in "chance" confirmed in the exe AND in the port statics ✓; `fDistancetoPlayerforConversations` — lowercase 'f' in "for" confirmed in the exe AND in the port ✓; also `iDistancetoAttackedTarget` (lowercase 't' pattern as in exe). All 25 port name strings are byte-identical to the exe strings (programmatic comparison of the extracted `GameSetting::new(bits, "name")` list against the exe-read list).
- **f32/i32 interpretation (4 i32 rows claimed)**: port `value_as_i32` = bits as i32, `value_as_f32` = f32::from_bits(bits) (unchanged slice-1 code). 0x00ca12f0 iFriendHitNonCombatAllowed bits 0x00000000 = i32 **0** ✓; 0x00ca1350 iAllyHitCombatAllowed bits 0x000003e8 = i32 **1000** ✓; 0x00ca13b0 iAllyHitNonCombatAllowed bits 0x00000003 = i32 **3** ✓; 0x00ca19b0 iDistancetoAttackedTarget bits 0x00000180 = i32 **384** ✓ (all read from exe .data this lane; port statics 0x0000_0000 / 0x0000_03e8 / 0x0000_0003 / 0x0000_0180 and test asserts 0 / 1000 / 3 / 384). All other 21 rows are f-prefixed with f32-sensible bits, each decoded this lane and matching the implementation table.
- **Negative f32 rows decoded from bits by this lane**: 0x00ca1b30 fSneakCombatMod bits 0xbecccccd → f32 = −0.4000000059604645, i.e. exactly the f32 nearest **−0.4** (f32(−0.4) packs to 0xbecccccd — verified); port static carries 0xbecc_cccd and its test asserts value_as_f32() == −0.4 ✓. 0x00ca1bf0 fSneakAmbushNonTargetMod bits 0xbe800000 → f32 = **−0.25** exactly; port static 0xbe80_0000, test asserts −0.25 ✓. (Also 0x00ca1b90 fSneakAmbushTargetMod 0x40200000 = 2.5 ✓.)
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over the whole 483afe1→b4992d7 diff (setting_collection.rs + lib.rs) and over setting_collection.rs as a whole: **ZERO**. The only lib.rs change is adding `THIRD_BLOCK_SETTINGS` to the pub-use list (1 line).
- **Exclusions**: next initializer 0x00ca1c50 read this lane (object 0x00f5e688, name iChanceFleeDialog, bits 0x00000019) — that name and VA 0x00ca1c50 appear NOWHERE in the new code ✓; module contains exactly 75 statics / 75 initializer fns (25+25+25), THIRD_BLOCK_SETTINGS holds exactly the 25 slice-3 statics in address order, and the 25 new initializer fns carry VA doc comments 0x00ca12f0–0x00ca1bf0 in address order ✓. 0x00ca74f0 body re-read this lane = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), untouched and unimplemented by this slice ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4, object dereferenced unconditionally → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper: ensure → register → exit-cleanup registration), in address order in THIRD_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca12f0 | 0x00f5e55c | iFriendHitNonCombatAllowed | 0x00000000 (i32 0) | match | PASS |
| 0x00ca1350 | 0x00f5e568 | iAllyHitCombatAllowed | 0x000003e8 (i32 1000) | match | PASS |
| 0x00ca13b0 | 0x00f5e574 | iAllyHitNonCombatAllowed | 0x00000003 (i32 3) | match | PASS |
| 0x00ca1410 | 0x00f5e580 | fAIAcquireObjectDistance | 0x457a0000 | match | PASS |
| 0x00ca1470 | 0x00f5e58c | fAIFindBedChairsDistance | 0x45fa0000 | match | PASS |
| 0x00ca14d0 | 0x00f5e598 | fAISocialRadiusToTriggerConversation | 0x44fa0000 | match | PASS |
| 0x00ca1530 | 0x00f5e5a4 | fAISocialRadiusToTriggerConversationInterior | 0x43fa0000 | match | PASS |
| 0x00ca1590 | 0x00f5e5b0 | fAISocialchanceForConversation | 0x42700000 | match | PASS |
| 0x00ca15f0 | 0x00f5e5bc | fAISocialchanceForConversationInterior | 0x41c80000 | match | PASS |
| 0x00ca1650 | 0x00f5e5c8 | fAISocialTimerForConversationsMax | 0x41f00000 | match | PASS |
| 0x00ca16b0 | 0x00f5e5d4 | fAISocialTimerForConversationsMin | 0x40a00000 | match | PASS |
| 0x00ca1710 | 0x00f5e5e0 | fAIFurnitureDestinationRadius | 0x40a00000 | match | PASS |
| 0x00ca1770 | 0x00f5e5ec | fAIRadiusToRunDetectionExterior | 0x44fa0000 | match | PASS |
| 0x00ca17d0 | 0x00f5e5f8 | fAIRadiusToRunDetectionInterior | 0x44480000 | match | PASS |
| 0x00ca1830 | 0x00f5e604 | fAISpectatorCommentTimer | 0x41a00000 | match | PASS |
| 0x00ca1890 | 0x00f5e610 | fAISpectatorRememberThreatTimer | 0x41a00000 | match | PASS |
| 0x00ca18f0 | 0x00f5e61c | fDetectionCommentTimer | 0x41a00000 | match | PASS |
| 0x00ca1950 | 0x00f5e628 | fDistancetoPlayerforConversations | 0x453b8000 | match | PASS |
| 0x00ca19b0 | 0x00f5e634 | iDistancetoAttackedTarget | 0x00000180 (i32 384) | match | PASS |
| 0x00ca1a10 | 0x00f5e640 | fIdleChatterCommentTimer | 0x40a00000 | match | PASS |
| 0x00ca1a70 | 0x00f5e64c | fIdleChatterCommentTimerMax | 0x41f00000 | match | PASS |
| 0x00ca1ad0 | 0x00f5e658 | fDistanceProjectileExplosionDetection | 0x43c80000 | match | PASS |
| 0x00ca1b30 | 0x00f5e664 | fSneakCombatMod | 0xbecccccd (f32 −0.4) | match | PASS |
| 0x00ca1b90 | 0x00f5e670 | fSneakAmbushTargetMod | 0x40200000 | match | PASS |
| 0x00ca1bf0 | 0x00f5e67c | fSneakAmbushNonTargetMod | 0xbe800000 (f32 −0.25) | match | PASS |

## Result

- **Flip-ready: 25 / 25** (all PASS, under the same four shared disclosed seams settled in slice 1 — verified reused unchanged by diff, none re-litigated, none unproven).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~07:25 JST.
