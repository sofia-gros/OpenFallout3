# S2-RA-F3BLK-CA-20 status — independent re-audit, f3blk_00ca0000 twentieth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 6751532523ab459f31ca02b0b9084f773c974bd8 on port/s2-w05 (stacked on 8a9579f, CA-19).
- Code obtained independently: PC HEAD verified = 6751532523ab459f31ca02b0b9084f773c974bd8, tree clean; PC `git archive` of 6751532 → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-20/ra_ca20_6751532.tar, SHA-256 **0aefab791cc46f9fc62141e8a31fd31b78d7d41b86db0a60f81e53f7f4c9cd5f** verified on VM after transfer (matches PC Get-FileHash; size 10,362,880 bytes matches PC). Base archive of 8a9579f obtained the same way: SHA-256 22383b2f6f1364624a6b5504d975773ef8f3862468339b58c29b3f5f6dc0b9fc (matches PC AND the RA-CA-19 lane's independently recorded hash for its own 8a9579f archive; size 10,342,400 bytes). Both size AND hash verified BEFORE extraction; the implementation lane's own copies were NOT used as the audit source.
- Archive quirk: GNU tar stops with "Unexpected EOF" and Python tarfile's `extract()` also fails partway on these archives despite the verified hashes (same family as RA-CA-19's note); extraction was completed by iterating members with `tarfile.next()` and writing each file from `extractfile()` reads (every member's full data read and length-checked): 440 members, 377/377 files for BOTH trees. All port comparisons were run on the CR-normalized archive text, and the full-tree diff was run on the extracted trees.
- Hash chain: after CR normalization, the extracted setting_collection.rs / lib.rs hash to e0050a79… / b838ec9b… — exactly the implementation record's recorded hashes; the base extractions hash to 6d55dfdf… / b6341f08… — exactly RA-CA-19's verified new-file hashes (chain continuity).
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-20/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_setting_collection.rs.txt / diff_lib.rs.txt (normalized file diffs vs 8a9579f).

## Own exe evidence (this lane)

- All 25 initializers (0x00cab400 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (object = the push immediately before `call edx`; thunk = the push immediately before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8c910 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison: every name present exactly once with matching bits, ALL True). Port totals: exactly 500 statics and 500 `initialize_setting_*` fns parsed; TWENTIETH_BLOCK_SETTINGS holds exactly the 25 slice-20 statics in exe VA order (array order == exe order verified programmatically); the 25 new initializer fns carry VA doc comments 0x00cab400–0x00cabd00 in ascending file order, each body = `initialize_setting(&<its static>)` (port_compare.txt: VA order and per-row static name both match for 25/25).

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5fa68 → 0x00f5fb88 with NO interruption in this slice. The frontier continues at 0x00f5fb94 (next row, below).

## Diff scope vs 8a9579f — additive twentieth block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat 8a9579f 6751532` = 2 files, 291 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Normalized local diffs: setting_collection.rs = 290 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 291/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding TWENTIETH_BLOCK_SETTINGS), header doc 475→500 settings / 19→20 blocks (2 lines), initializer array `[fn(); 475]`→`[500]`, registered-count assert 475→500. Added hunks are only: the 25 statics, TWENTIETH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–19, re-judged below for these 25 rows. Header counts 475→500 / 19→20 blocks confirmed in the new file (Japanese header text: 「500 件の初期化関数 (25 件ずつ 20 ブロック)」).

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for ALL 25 rows (verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32-vs-f32 per row, decoded by this lane**: ALL 25 rows are f-prefixed f32 — every name's first byte is 'f' (0x66) and every value decodes as the listed f32 from the exe .data bits; there is NO i-prefixed row in this slice. The lane's "all 25 are f32" claim is VERIFIED. Spot-anchored bits: fCombatConfidenceModifierMin = **0xbf000000** (−0.5, negative value present and exact) and fAIPowerAttackCreatureChance = **0x42960000** (75.0), both read from .data this lane and matched exactly in the port statics. f32 values decoded from bits for all 25 (all match port bits exactly, programmatic): 1.0 / 5.0 / 2500.0 / 3500.0 / 2.0 / 1.0 / 0.5 / 2.0 / 1.0 / 35000.0 / 1.0 / 10.0 / 600.0 / 1.0 / 5.0 / 2.0 / −0.5 / 0.5 / 0.5 / 0.25 / 2048.0 / 75.0 / 20.0 / 10.0 / 15.0. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. (lib.rs carries 15 lines with such identifiers in its pre-existing module-header comments — identical count in the 8a9579f base; none are in this slice's added lines.)
- **Exclusions**: next row 0x00cabd60 read this lane (initializer pushes object 0x00f5fb94, thunk 0x00d8caa0 = `mov ecx,0x00f5fb94; jmp 0x00403170`, vt 0x00db3a94, bits 0x41700000 = 15.0, name fAIPowerAttackFatigueBase, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in TWENTIETH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00cab400 | 0x00f5fa68 | fCombatMusicUpdateTime | 0x3f800000 (1.0) | match | PASS |
| 0x00cab460 | 0x00f5fa74 | fCombatMusicStopTime | 0x40a00000 (5.0) | match | PASS |
| 0x00cab4c0 | 0x00f5fa80 | fCombatMusicNearCombatInnerRadius | 0x451c4000 (2500.0) | match | PASS |
| 0x00cab520 | 0x00f5fa8c | fCombatMusicNearCombatOuterRadius | 0x455ac000 (3500.0) | match | PASS |
| 0x00cab580 | 0x00f5fa98 | fCombatMusicPlayerTargetedThreatRatio | 0x40000000 (2.0) | match | PASS |
| 0x00cab5e0 | 0x00f5faa4 | fCombatMusicGroupThreatRatioTimer | 0x3f800000 (1.0) | match | PASS |
| 0x00cab640 | 0x00f5fab0 | fCombatMusicGroupThreatRatioMin | 0x3f000000 (0.5) | match | PASS |
| 0x00cab6a0 | 0x00f5fabc | fCombatMusicGroupThreatRatioMax | 0x40000000 (2.0) | match | PASS |
| 0x00cab700 | 0x00f5fac8 | fCombatMusicPlayerNearStrengthMult | 0x3f800000 (1.0) | match | PASS |
| 0x00cab760 | 0x00f5fad4 | fCombatMusicPlayerCombatStrengthCap | 0x4708b800 (35000.0) | match | PASS |
| 0x00cab7c0 | 0x00f5fae0 | fCombatClusterUpdateTime | 0x3f800000 (1.0) | match | PASS |
| 0x00cab820 | 0x00f5faec | fCombatYieldTime | 0x41200000 (10.0) | match | PASS |
| 0x00cab880 | 0x00f5faf8 | fCombatYieldRetryTime | 0x44160000 (600.0) | match | PASS |
| 0x00cab8e0 | 0x00f5fb04 | fCombatStrengthUpdateTime | 0x3f800000 (1.0) | match | PASS |
| 0x00cab940 | 0x00f5fb10 | fCombatThreatRatioUpdateTime | 0x40a00000 (5.0) | match | PASS |
| 0x00cab9a0 | 0x00f5fb1c | fCombatGroupCombatStrengthUpdateTime | 0x40000000 (2.0) | match | PASS |
| 0x00caba00 | 0x00f5fb28 | fCombatConfidenceModifierMin | 0xbf000000 (-0.5) | match | PASS |
| 0x00caba60 | 0x00f5fb34 | fCombatConfidenceModifierMax | 0x3f000000 (0.5) | match | PASS |
| 0x00cabac0 | 0x00f5fb40 | fCombatLowTargetHitPercent | 0x3f000000 (0.5) | match | PASS |
| 0x00cabb20 | 0x00f5fb4c | fCombatLowFleeingTargetHitPercent | 0x3e800000 (0.25) | match | PASS |
| 0x00cabb80 | 0x00f5fb58 | fCombatLowMaxAttackDistance | 0x45000000 (2048.0) | match | PASS |
| 0x00cabbe0 | 0x00f5fb64 | fAIPowerAttackCreatureChance | 0x42960000 (75.0) | match | PASS |
| 0x00cabc40 | 0x00f5fb70 | fAIPowerAttackNPCChance | 0x41a00000 (20.0) | match | PASS |
| 0x00cabca0 | 0x00f5fb7c | fAIPowerAttackRecoilBonus | 0x41200000 (10.0) | match | PASS |
| 0x00cabd00 | 0x00f5fb88 | fAIPowerAttackKnockdownBonus | 0x41700000 (15.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00cab400, 0x00cab460, 0x00cab4c0, 0x00cab520, 0x00cab580, 0x00cab5e0, 0x00cab640, 0x00cab6a0, 0x00cab700, 0x00cab760, 0x00cab7c0, 0x00cab820, 0x00cab880, 0x00cab8e0, 0x00cab940, 0x00cab9a0, 0x00caba00, 0x00caba60, 0x00cabac0, 0x00cabb20, 0x00cabb80, 0x00cabbe0, 0x00cabc40, 0x00cabca0, 0x00cabd00 (all PASS, under the same shared disclosed seams settled in slices 1–19 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5fa68→0x00f5fb88, push- and thunk-verified per row); frontier continues at 0x00f5fb94.
- All-f32 claim CONFIRMED: all 25 rows are f-prefixed f32 (first byte 0x66 for 25/25); no i32 row in this slice; fCombatConfidenceModifierMin bits 0xbf000000 (−0.5) and fAIPowerAttackCreatureChance bits 0x42960000 (75.0) verified exactly.
- Next row 0x00cabd60 (fAIPowerAttackFatigueBase, object 0x00f5fb94, bits 0x41700000 = 15.0, thunk 0x00d8caa0) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~09:35 JST.
