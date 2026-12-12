# S2-RA-F3BLK-CA-1 status — independent re-audit, f3blk_00ca0000 first slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run; ledger NOT flipped by this lane.
- Target: commit b039100244fd9b4ff8fefc31e1a66885c9db55b1 on port/s2-w05. Code audited from the lane's own archive `step2-scratch-f3blk-ca-1/b039100.tar` (SHA-256 be411654… verified, matches implementation record) extracted on the VM; the tar's setting_collection.rs is byte-identical to the VM LF original modulo CRLF (diff --strip-trailing-cr clean), and the LF original's git blob hash = 6cdbc46e6df9b19a401d23ee541b12f83011c4ac, matching the implementation record. lib.rs in the tar likewise identical modulo CRLF to lib_new_lf.rs.
- Ledger S026 census re-read this lane: 1,361 rows = 1,360 未実装 / 1 現代化層 (0x00ca74f0) / 0 合格 — matches brief.

## Own exe evidence (~/workspace/openfallout3/playercam-work/Fallout3.exe, capstone disassembly + section reads this lane; scripts in ~/workspace/openfallout3/ra-f3blk-ca-1-scratch/)

- All 25 initializers (0x00ca0030 + 0x60·n), structured disassembly: identical 28-instruction shape for 25/25 — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (singleton dereferenced UNCONDITIONALLY, vtable slot +4); `push <thunk>; call 0x00c00d1f` (atexit import). Only the SEH handler address, object pointer, and thunk pointer vary per row.
- Collection vtable 0x00db3a64 read from .rdata: slot+0=0x00403060, slot+4=0x00402ef0 (Register), slot+8=0x00402ba0 (Remove) — Register/Remove confirmed as the dispatch targets.
- Ensure 0x00403080: if [0x010701a8]==0 → alloc 0x120 → ctor 0x00402fb0 with arg = dword [0x00f4d614] = **401** (read directly) → store vtable 0x00db3a64 → store singleton (null stays null on alloc failure). Collection ctor sets map vtable 0x00db395c, bucket count at +0x110 (=map+4), bucket array +0x114, entry count +0x118 = 0, copy-keys byte +0x11c (=map+0x10) = 0.
- Register 0x00402ef0: TLS heap-context [esi+0x298] set to 9, restored on exit; `if (setting && setting->name)`: find (0x00bea7b0) in map at collection+0x10c; found → log call 0x00a9d9e0 with format at 0x00db3a08, read verbatim from the exe: `DEFAULT: Setting key '%s' already used in map.\nSetting keys must be unique.\n`; not found → map set 0x00402e60. Port `register` matches element-for-element (null setting / null name no-op; duplicate → verbatim diagnostic recorded, no insertion; else set).
- Map keying — POINTER IDENTITY confirmed from the binary: hash 0x004589e0 = `div [ecx+4]` remainder, i.e. key pointer % bucket count (map vtable slot +4); equality 0x007f9e50 = `cmp` of the two pointers + `sete` (map vtable slot +8) — NO string-content comparison anywhere in find/set/erase. Port models exactly: bucket = `key.as_ptr() % 401`, equality = `std::ptr::eq` on data pointers; an equal-content/different-allocation name misses (port test `map_is_keyed_by_name_pointer_identity_not_content` exercises exactly this, and the code path confirms it: a distinct allocation lands in a possibly different bucket and never pointer-equals).
- Map set 0x00402e60: chain walk by eq; existing → if copy byte [map+0x10]==0 stored key pointer is also replaced, value always replaced; new → 12-byte entry linked at bucket HEAD, count+1. Port `set` matches (insert(0), key replaced when !copy_keys, count).
- Map find 0x00bea7b0 / erase 0x00899cf0: same hash+eq walk; erase unlinks head-or-successor, count−1, returns bool. Port `find`/`erase` match.
- Remove 0x00402ba0: `if (setting && setting->name)` → tail-jump erase with key = name pointer. Port `remove` matches.
- atexit thunks 0x00d8ab60 + 0x10·n (25/25 verified): `mov ecx, <object>; jmp 0x00403170`. Destructor 0x00403170: set vtable 0x00db3a94 → ensure → collection vtable +8 (Remove) with the object → restore base vtable 0x00db389c → name-string cleanup gated on first name byte == 0x53. All 25 names begin 'i' (0x69) or 'f' (0x66), so the cleanup branch is binary-proven NEVER taken for this slice; the vtable restore is the disclosed 現代化層 shell of S001 row 0x00403170. Port `run_setting_exit_cleanups` (LIFO, ensure + remove per setting) matches every game-visible element.
- Setting objects in .data (0x00f5e304 + 12·n, 25/25 read this lane): +0x00 vtable = 0x00db3a94 for all 25; +0x04 value bits and +0x08 name pointer → name bytes read from .rdata — all 25 match the port statics exactly (table below). The +0x00 vtable word is type identity (Setting vtable slot +0 = destructor 0x004031f0); the port carries it as the GameSetting type itself — standing ctor precedent in this project (vtable = type identity), no element of these 25 rows reads the word.
- Rows 0x00ca08d0 / 0x00ca0930 ("SettingRegistration" in ledger traces): CLAIM CONFIRMED — their initializer bodies are byte-shape identical to the other 23 (same structured sequence above, objects 0x00f5e418 / 0x00f5e424, thunks 0x00d8acd0 / 0x00d8ace0). No element differs.
- Shared modelled seams (disclosed in the implementation record, equivalence judged here, apply to all 25 rows): (1) TLS heap-context 9 around Register / allocator context in set/erase — no observable effect on map contents, modelled as no state; (2) atexit → explicit LIFO exit-cleanup registry (no CRT exit path in the port); (3) singleton alloc failure — canon crashes on the unconditional dereference, port `expect(...)` panic is crash-equivalent (per brief instruction); (4) destructor vtable-restore/base-string shell — S001 現代化層 row, cleanup branch proven no-op for these 25 names (above).

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4, object dereferenced unconditionally → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (ensure → register → exit-cleanup registration), in address order in FIRST_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca0030 | 0x00f5e304 | iSoundLevelNormal | 0x00000032 | match | PASS |
| 0x00ca0090 | 0x00f5e310 | iSoundLevelLoud | 0x00000064 | match | PASS |
| 0x00ca00f0 | 0x00f5e31c | fPickUpWeaponDelay | 0x3f4ccccd | match | PASS |
| 0x00ca0150 | 0x00f5e328 | fCrimeSoundBase | 0x3f800000 | match | PASS |
| 0x00ca01b0 | 0x00f5e334 | fCrimeSoundMult | 0x3f800000 | match | PASS |
| 0x00ca0210 | 0x00f5e340 | fSneakNoticedMin | 0xc1a00000 | match | PASS |
| 0x00ca0270 | 0x00f5e34c | fSneakSeenMin | 0x00000000 | match | PASS |
| 0x00ca02d0 | 0x00f5e358 | fSneakUnseenMin | 0x00000000 | match | PASS |
| 0x00ca0330 | 0x00f5e364 | fSneakLostMin | 0xc1a00000 | match | PASS |
| 0x00ca0390 | 0x00f5e370 | iSneakSkillUseDistance | 0x000003e8 | match | PASS |
| 0x00ca03f0 | 0x00f5e37c | iSpeakSoundLipDistance | 0x000002ee | match | PASS |
| 0x00ca0450 | 0x00f5e388 | iBoneLODDistMult | 0x000003e8 | match | PASS |
| 0x00ca04b0 | 0x00f5e394 | fActorTeleportFadeSeconds | 0x3f000000 | match | PASS |
| 0x00ca0510 | 0x00f5e3a0 | fPlayerTeleportFadeSeconds | 0x3a83126f | match | PASS |
| 0x00ca0570 | 0x00f5e3ac | fDrinkRepeatRate | 0x3f800000 | match | PASS |
| 0x00ca05d0 | 0x00f5e3b8 | fDispActorCharBase | 0xc1f00000 | match | PASS |
| 0x00ca0630 | 0x00f5e3c4 | fDispActorCharMult | 0x41200000 | match | PASS |
| 0x00ca0690 | 0x00f5e3d0 | fDispTargetCharBase | 0x00000000 | match | PASS |
| 0x00ca06f0 | 0x00f5e3dc | fDispTargetCharMult | 0x40a00000 | match | PASS |
| 0x00ca0750 | 0x00f5e3e8 | fDispTargetKarmaMult | 0x3b03126f | match | PASS |
| 0x00ca07b0 | 0x00f5e3f4 | fDispActorRespBase | 0xc2480000 | match | PASS |
| 0x00ca0810 | 0x00f5e400 | fDispActorRespMult | 0x3f800000 | match | PASS |
| 0x00ca0870 | 0x00f5e40c | fDispTargetRaceMult | 0x3f800000 | match | PASS |
| 0x00ca08d0 | 0x00f5e418 | fDispTargetFactionMult | 0x3f800000 | match | PASS |
| 0x00ca0930 | 0x00f5e424 | fDispTargetFactionRankBase | 0x3f800000 | match | PASS |

## Naming grep

- `grep -nE "FUN_|DAT_|Cls_|GlobalObjectO2"` on the new module setting_collection.rs (code, comments, tests): **ZERO**.
- On the lib.rs lines ADDED by this commit: zero. The base→new lib.rs diff is exactly 5 added lines (`pub mod setting_collection;` + the 4-line `pub use setting_collection::{…}` block) — verified against the lane's lib_base_lf.rs. (lib.rs does contain pre-existing FUN_ mentions in older doc comments; none are in the added lines and none were introduced by this commit.)

## Exclusions / collaborator scope

- 0x00ca74f0 （現代化層）: binary body read this lane = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk, not an initializer; NOT implemented in the new code. ✓ not in slice.
- Rows ≥ 0x00ca0990: NOT implemented — the module contains exactly 25 statics + 25 initializer fns; the next objects' names read from the exe (fDispTargetFactionRankMult, fDispTargetWeaponBase, fDispTargetDiseaseBase, …) appear nowhere in the new code. ✓
- S001 collaborators 0x00403080 (ensure), 0x00402ef0 (Register), 0x00402ba0 (Remove), 0x00402e60 (map set) — plus find 0x00bea7b0 / erase 0x00899cf0 as internal map operations — are implemented ONLY as dependencies inside setting_collection.rs; they belong to a different ledger and flip nowhere in this slice. ✓

## Result

- **Flip-ready: 25 / 25** (all PASS, with the four shared disclosed seams named above — each equivalence-judged against the binary, none unproven).
- NOT-PASS rows: none. Rows 0x00ca08d0/0x00ca0930 byte-identical claim: CONFIRMED.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~07:05 JST.
