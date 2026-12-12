# S2-F4-N4F-IMPL — STATUS (FINISHER-READY)

Slice: N4-F Tile, 5 destructor bodies. Base: w93 tip b16892b. Worktree: PC A:\Project\openfo3-s2-w104, branch port/s2-w104. Target: cargo test -p fo3_gamebryo_core, base 555/0, expected ≈579/0 (+24).

## Verified state
- [x] SPEC §7 (N4-F) + §0/shared notes read.
- [x] Ledger gate: all 5 rows in ledger-S024.tsv still field5 == 関数がない未実装 (anchored by VA):
  - 00beb270 line 236 Tile::Extra
  - 00bf1040 line 301 Tile
  - 00bf1a20 line 307 TileText
  - 00bfc1b0 line 401 TileMenu
  - 00bfe0e0 line 432 Tile3D
- [x] Own disassembly read for all 5 bodies (prep lane dumps in step2-scratch-f4-n4-prep/disasm/, re-read instruction by instruction).

## SPEC corrections (BINARY governs — implement per binary)
- C1 (F-1 Tile, step 8 area): after the second set-erase call + counter step, the binary loads parent=[+0x2c], then does [+0x30] &= ~0x1800 (clears bits 11 AND 12) BEFORE calling parent-detach 0xaaace0(parent). SPEC §7 F-1 omits this flag clear entirely.
- C2 (F-1 Tile, step 12): the string-array member zero stores ([+0x14]=0, [+0x1c]=0, [+0x18]=0) are INSIDE the [+0x14]!=0 branch (je skips call AND stores). When [+0x14]==0 the +0x18/+0x1c fields are NOT zeroed. SPEC lists them without the gate.
- C3 (F-4 TileMenu): hook 0xbfcc60 is called with TWO args (second_id, 0) — the push 0 precedes the second GetID call and add esp,8 cleans both bfcc60 args. SPEC says (result) only.
- C4 (F-5 Tile::Extra): the 0xbea8d0 call argument is [[this+0x10]+0x18] — loaded through THIS (the Extra), NOT through the owner. SPEC says "loaded through the owner". Also [owner+0x2c]=0 store is inside the extra!=0 branch (skipped when extra==0; value already 0 then, but store trace differs).
- Note: brief calls Tile::Extra trace defect "F-N4-7"; SPEC §10 names it F-N4-5 (SPEC's F-N4-7 is LockFreeMap). Implement per binary regardless.

## COMMIT (recorded immediately after commit)
- Commit: **e52c7ab** "Port N4-F Tile destructors (5 rows)" on branch port/s2-w104, parent b16892b. LOCAL ONLY, no push.
- Files: crates/fo3_gamebryo_core/src/tile_dtors.rs (new, +1455) + lib.rs (+1 module registration). 2 files, 1456 insertions.
- Tests: **cargo test -p fo3_gamebryo_core = 579 passed / 0 failed** (base 555 + exactly +24, matching the SPEC estimate; no deviation). Private CARGO_TARGET_DIR target-w104 in the worktree (left untracked on PC). No new warnings from tile_dtors.rs.
- Rows implemented (all 5):
  - 00bf1040 Tile — destroy_tile
  - 00bf1a20 TileText — destroy_tile_text (chains to destroy_tile)
  - 00bfe0e0 Tile3D — destroy_tile_3d (chains to destroy_tile)
  - 00bfc1b0 TileMenu — destroy_tile_menu (base hook 0x51e0b0, NOT the Tile body)
  - 00beb270 Tile::Extra — destroy_tile_extra (per binary, not the ledger's assignment-operator trace)

## Remaining work
- [x] Create w104 local clone from w93 (tip b16892b), re-point origin, set git identity
- [x] Inspect sibling dtor patterns in base tree (ni_runtime_dtors.rs pattern followed)
- [x] Implement tile_dtors.rs + lib.rs registration, tests pinning every conditional store/call (24 tests)
- [x] cargo test -p fo3_gamebryo_core on PC (windowless, private CARGO_TARGET_DIR target-w104) — 579/0
- [x] Commit (local only, no push), record hash + 5 rows here immediately
- RA + CK lanes follow from the coordinator. Ledger rows NOT flipped, STEP2-STATUS.md NOT edited (per brief).

## Test-pin impossibilities
- None. Every conditional store/call in all 5 bodies is pinned by a test in a non-no-op state, including: F-1 counter gate (result!=0 AND bit11, both sides), gated string-member zero stores (C2: null-data path leaves +0x18/+0x1c untouched), ungated parent detach with null, TileText/Tile3D double-unlink via the chained Tile body, TileMenu id range boundaries 1000/1001/1060/1061 + second-GetID value used for unregister, Tile::Extra resolve argument provenance ([[this+0x10]+0x18]) and owner +0x2c clear on both decref outcomes.
- Host note: the owner's extra pointer at +0x2c is not 8-aligned on a 64-bit host, so the port moves it with unaligned accesses (the 32-bit original is 4-aligned); computation trace unchanged.
