# S2-W3-F3BLK-CA-1 status — f3blk_00ca0000 frontier, first slice

- Lane start: 2026-12-05 06:41 JST. Worktree: PC A:\Project\openfo3-s2-w05.
- Worktree verification (PC, git): branch `port/s2-w05`, tree CLEAN (no porcelain output), HEAD `37e53e82d6153916510f06eedaad8f69ec6c433b`. Brief stated base 2413b32; HEAD is a descendant of 2413b32 (merge-base --is-ancestor 2413b32 HEAD = exit 0) with 5 known BARTER test-data commits on top (37e53e8, 42410c3, cfe69d8, 5251671, 059debd). Sane, known base — proceeding on it, recorded here per brief.

## Scope identification (recorded BEFORE coding)

- Ledger: `~/workspace/openfallout3/audit/chunks/ledger-S026.tsv` (chunk S026 per audit/chunks.tsv: `S026 src/f3staging/f3blk_00ca0000_o2.cpp 1361`). 1,361 data rows + header.
- Canon file: `src/f3staging/f3blk_00ca0000_o2.cpp` in ~/workspace/openfallout3/f3_decomp/ (42,424 lines); units.json binding: `~/workspace/openfallout3/f3_decomp/build/units.json`, unit source `src/f3staging/f3blk_00ca0000_o2.cpp`, compiler vs2005 /MT /O2 /GS /EHsc /Gy, function addresses 0x00ca0030… matching ledger VA column 1:1.
- Verdict census of the scope (current ledger, read this lane): **未実装 (関数がない未実装) 1,360; 現代化層 1** (0x00ca74f0, a compiler-generated forwarding cleanup thunk); 合格 0; 中身が違う 0; データ差異 0.
- Crate: **fo3_ui** — the ledger port_trace for every row identifies the port's only INI/setting machinery as fo3_ui/src/ini.rs + ini_registry.rs; the canon objects are INI/game Setting objects registered into the setting collection. New module: `crates/fo3_ui/src/setting_collection.rs`.
- EVIDENCE BASIS (Improvement #8): **real-exe VAs — the binary arbitrates.** The unit's addresses (0x00ca0030–0x00cbffd0) lie inside Fallout3.exe's .text section (VA 0x401000, virtual size 0x9995fd → ends 0xd9a5fd), image base 0x400000. Verified directly against ~/workspace/openfallout3/playercam-work/Fallout3.exe: bytes at file offset 0x89f430 (= VA 0x00ca0030) are the SEH prologue of the initializer; all arbitrations below are from disassembly of that exe (capstone) plus .data/.rdata reads. NOT decomp twin-space.

## What the canon file is (binary-arbitrated)

Every row is a static initializer for one Setting object:
1. `call 0x00403080` — ensure the setting-collection singleton (S001 row 0x00403080, 未実装）: if global 0x010701a8 == 0, allocate 0x120 bytes and construct the collection with bucket count = dword at 0x00f4d614 = **401**, vtable 0x00db3a64.
2. Virtual call via collection vtable slot +4 = Register (S001 row 0x00402ef0, 未実装） with the row's static object pointer. The singleton pointer is dereferenced UNCONDITIONALLY (no null check after ensure).
3. `atexit(thunk)` via CRT import call 0x00c00d1f; each thunk (0x00d8ab60 + 0x10·n) sets ecx = the object and jumps to the destructor 0x00403170 (S001 row, 現代化層）: ensure + virtual slot +8 = Remove (S001 row 0x00402ba0, 未実装）.

Setting object layout (12 bytes, statically initialised in .data): +0x00 vtable 0x00db3a94; +0x04 value union (u32 bits; read as i32/f32 by consumers); +0x08 name (const char* into .rdata).

Register 0x00402ef0 (binary): TLS heap-context set to 9 for the call duration (restored after); `if (setting && setting->name)`: find in the map at collection+0x10c; if found → log call 0x00a9d9e0 with format at 0x00db3a08 = "DEFAULT: Setting key '%s' already used in map.\nSetting keys must be unique.\n"; else map set (S001 row 0x00402e60, 未実装）.
Remove 0x00402ba0 (binary): `if (setting && setting->name)` → tail-call map erase 0x00899cf0 with key = setting->name.
Map (at collection+0x10c; vtable 0x00db395c): bucket count at map+4 (=401), bucket array at map+8, entry count at map+0xc, copy-keys byte at map+0x10 (=0). Entry: +0 next, +4 key, +8 value; new entries link at bucket HEAD; set-on-existing: if copy byte == 0 the stored key pointer is also replaced, then value replaced. **Hash = key POINTER modulo bucket count (0x004589e0: `ptr % [ecx+4]`); equality = POINTER identity (0x007f9e50: `a == b`)** — the map is keyed by name-string identity, not content. Find 0x00bea7b0 uses the same two virtuals. Modelled exactly (bucket = name data pointer % 401, chain walk, pointer equality).

## Pre-code candidate list WITH verdicts (Improvement #10)

First 25 rows in address order — ALL verdict 未実装 （関数がない未実装）, none 合格， none 現代化層. Binary pattern check: all 25 initializers + all 25 atexit thunks verified byte-shape identical (ensure call, push object, vtable+4 Register, push thunk, atexit call) — 25/25. Object data read from exe .data (name string from .rdata):

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca0030 | 0x00f5e304 | iSoundLevelNormal | 0x00000032 (i32 50) | 未実装 |
| 0x00ca0090 | 0x00f5e310 | iSoundLevelLoud | 0x00000064 (i32 100) | 未実装 |
| 0x00ca00f0 | 0x00f5e31c | fPickUpWeaponDelay | 0x3f4ccccd (f32 0.8) | 未実装 |
| 0x00ca0150 | 0x00f5e328 | fCrimeSoundBase | 0x3f800000 (1.0) | 未実装 |
| 0x00ca01b0 | 0x00f5e334 | fCrimeSoundMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca0210 | 0x00f5e340 | fSneakNoticedMin | 0xc1a00000 (-20.0) | 未実装 |
| 0x00ca0270 | 0x00f5e34c | fSneakSeenMin | 0x00000000 (0.0) | 未実装 |
| 0x00ca02d0 | 0x00f5e358 | fSneakUnseenMin | 0x00000000 (0.0) | 未実装 |
| 0x00ca0330 | 0x00f5e364 | fSneakLostMin | 0xc1a00000 (-20.0) | 未実装 |
| 0x00ca0390 | 0x00f5e370 | iSneakSkillUseDistance | 0x000003e8 (i32 1000) | 未実装 |
| 0x00ca03f0 | 0x00f5e37c | iSpeakSoundLipDistance | 0x000002ee (i32 750) | 未実装 |
| 0x00ca0450 | 0x00f5e388 | iBoneLODDistMult | 0x000003e8 (i32 1000) | 未実装 |
| 0x00ca04b0 | 0x00f5e394 | fActorTeleportFadeSeconds | 0x3f000000 (0.5) | 未実装 |
| 0x00ca0510 | 0x00f5e3a0 | fPlayerTeleportFadeSeconds | 0x3a83126f (0.001) | 未実装 |
| 0x00ca0570 | 0x00f5e3ac | fDrinkRepeatRate | 0x3f800000 (1.0) | 未実装 |
| 0x00ca05d0 | 0x00f5e3b8 | fDispActorCharBase | 0xc1f00000 (-30.0) | 未実装 |
| 0x00ca0630 | 0x00f5e3c4 | fDispActorCharMult | 0x41200000 (10.0) | 未実装 |
| 0x00ca0690 | 0x00f5e3d0 | fDispTargetCharBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca06f0 | 0x00f5e3dc | fDispTargetCharMult | 0x40a00000 (5.0) | 未実装 |
| 0x00ca0750 | 0x00f5e3e8 | fDispTargetKarmaMult | 0x3b03126f (0.002) | 未実装 |
| 0x00ca07b0 | 0x00f5e3f4 | fDispActorRespBase | 0xc2480000 (-50.0) | 未実装 |
| 0x00ca0810 | 0x00f5e400 | fDispActorRespMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca0870 | 0x00f5e40c | fDispTargetRaceMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca08d0 | 0x00f5e418 | fDispTargetFactionMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca0930 | 0x00f5e424 | fDispTargetFactionRankBase | 0x3f800000 (1.0) | 未実装 |

Note on rows 0x00ca08d0/0x00ca0930: the ledger traces label their ctor kind "SettingRegistration", but the binary initializer bodies are identical in shape to the other 23 (ensure → vtable+4 Register → atexit); the label is a decomp-unit declaration artifact. Included, with this arbitration recorded.

Exclusions up front:
- 0x00ca74f0 — 現代化層 per ledger (compiler-generated forwarding cleanup thunk). Excluded.
- All rows from 0x00ca0990 onward — beyond the ~25-row slice; not examined individually this lane.
- Collaborator rows implemented as dependencies (their ledger rows belong to S001; NOT flipped by this lane, listed for the coordinator): 0x00403080 (ensure singleton), 0x00402ef0 (Register), 0x00402ba0 (Remove), 0x00402e60 (map set), plus find 0x00bea7b0 / erase 0x00899cf0 modelled inside the map (their chunks are S0??/other files — find is in the 0x00be0000 block, erase in 0x00890000 block; both used only as internal map operations here).
- The destructor body 0x00403170 is a 現代化層 row in S001: its vtable-restore/string-cleanup shell is not modelled; its one game-visible element (ensure + Remove of the object at exit) IS modelled as the exit-cleanup behaviour. The base string cleanup (S001 0x00401e90) frees only heap-owned strings; the 25 names are static .rdata strings, so no element is lost for this slice.

Seams (modelled, not invented):
- TLS heap-context (9) around Register and the allocator context in map set/erase: thread-local heap selection has no observable effect on map contents; modelled as no state.
- atexit: the port has no CRT exit path; modelled as an explicit exit-cleanup registry executed in LIFO order by `run_setting_exit_cleanups` (each cleanup = destructor's ensure + Remove elements).
- Singleton allocation failure (canon: alloc returns null → singleton stays 0 → Register dereferences null and crashes): Rust allocation is infallible in this model; the unconditional dereference is expressed as `expect(...)` on the ensured singleton (crash-equivalent if it were absent).
- Collection/map iteration order (used by other canon functions for INI save/load) is outside this slice; the map preserves bucket/chain structure (head insertion) so bucket order matches canon, but no iteration API is claimed.

## Implementation

- Module drafted locally: step2-scratch-f3blk-ca-1/setting_collection.rs (GameSetting / SettingMap with pointer-identity keys / SettingCollection register+remove / singleton ensure / exit-cleanup registry / 25 statics + 25 initializer functions / in-module tests) + lib.rs registration edit. Naming grep on the new module and on the added lib.rs lines: zero decompiler-identifier matches.
- Staged SHA-256 verified on PC (both files match local). Staged lib.rs diff reviewed: exactly the 5 intended added lines. Copied into worktree, committed.
- COMMIT: **69efabc** on port/s2-w05 (local only, no push). Diff naming grep: 0 forbidden matches. Blob verification: committed blob setting_collection.rs = 684d69364371f442c653a8858a8fa887ee5350d2 and lib.rs = 44b8c3d1db21cd17d0a591276301db3e6ae1d08b — both identical to the VM originals' git blob hashes.
- Archive transfer: git archive tar of 69efabc, SHA-256 1ea643c392d172c801d3e3a366aa28ed31781bb82f94746f43e463faf8812796 verified after scp pull to the VM scratch.
- Status touch 2026-12-05 ~07:00 JST: extracting the archive and locating the 1.99.1 toolchain on the VM (command running since ~07:00), then flock cargo check -p fo3_ui. Waiting, not stalled.
- Two fix rounds after first check: (1) test-only helper `without_name` dead-code warning in lib build → `#[cfg(test)]`; (2) test compile error E0716 (temporary borrowed as 'static) → unnamed setting made a test-module static. Each round re-staged with SHA-256 verification and the commit amended (local only).
- FINAL COMMIT: **b039100244fd9b4ff8fefc31e1a66885c9db55b1** on port/s2-w05 (amended from 69efabc → 5ced0e9 → b039100; local only, NO push). Final blobs: setting_collection.rs = 6cdbc46e6df9b19a401d23ee541b12f83011c4ac (= VM original), lib.rs = 44b8c3d1db21cd17d0a591276301db3e6ae1d08b (= VM original). Final diff naming grep: 0 forbidden matches. Worktree clean after commit.
- VM VERIFICATION of b039100 (fresh git archive, tar SHA-256 be41165408230ffd3a764402e5e2365f7243a2220ab60e50dfa754d00a6359a9 verified after transfer; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = 2 pre-existing warnings in the untouched dependency crate fo3_esm (records/image_space.rs unused import, records/dial.rs unused mut), present before this lane and unchanged. Scoped `cargo test -p fo3_ui setting_collection`: **7 passed, 0 failed** (33 filtered out).
- Rows implemented: **25** (0x00ca0030–0x00ca0930, all 未実装 at candidate time). Rows excluded: 0x00ca74f0 （現代化層）, all rows ≥ 0x00ca0990 (beyond slice). Collaborators implemented as dependencies (S001 rows 0x00403080 / 0x00402ef0 / 0x00402ba0 / 0x00402e60 + map find 0x00bea7b0 / erase 0x00899cf0 as internal map operations) — NOT flipped by this lane. Ledger rows NOT flipped by this lane (coordinator verification queue).
- Lane DONE 2026-12-05 ~07:12 JST.
