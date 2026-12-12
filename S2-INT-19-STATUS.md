# S2-INT-19 — Integration round 19: ACC-5 accessor slice — FAILED (semantic conflict), int6 restored clean

- Lane started: 2026-12-05 17:14 JST. Outcome: merge STOPPED per conflict discipline; int6 restored exactly as found. No smoke run. Contained figure unchanged: 4,997 (ACC-5's +33 NOT integrated).

## Pre-state (all verified on PC)
- int6 HEAD == 23d1ba9abe8be21a817aeba10851441fa323796c, branch port/int-20261205, tree clean (porcelain empty). No cargo/rustc processes running.
- w31 is a separate clone; cap fetched from local path A:\Project\openfo3-s2-w31 (FETCH_HEAD == e78ad892f41f25cad2f89d2ae0268291172740f0).
- Merge-base VERIFIED: 2062aec803fe3837475e97f42797c72d52d0bb17 == expected 2062aec (ACC-4 cap). ✓
- Delta HEAD...e78ad89 = exactly the 8 expected files, 552 insertions / 10 deletions. ✓
- Telemetry PRE: RAM free ~21.0 GB, A free 96.6 GB, C free 30.86 GB (floor 30 GB OK), GPU 38 C.

## Merge attempt
`git merge --no-ff FETCH_HEAD` produced conflicts in 2 files; the other 6 files merged cleanly (form_accessors.rs M, facegen_accessors.rs A, havok_accessors.rs A, fo3_physics/src/lib.rs M, menu_accessors.rs M, tile_accessors.rs M):
1. crates/fo3_gamebryo_core/src/lib.rs — PURELY ADDITIVE (HEAD side empty, w31 side adds `pub mod facegen_accessors;`). Resolvable mechanically, as expected.
2. crates/fo3_combat/src/ai_process.rs — **NOT purely additive. 2 conflict hunks, both are the same struct's field layout edited on both sides with different content:**
   - Hunk 1 (struct region 0x129–0x158): int6/HEAD side has `_pad_0x129: [u8; 15]`, `field_0x138: i32`, `field_0x13c: i8`, `_pad_0x13d: [u8; 7]`, `field_0x144: u8`, `_pad_0x145: [u8; 19]`. w31/ACC-5 side has `_pad_0x129: [u8; 11]`, `field_0x134: u8`, `field_0x135: u8`, `_pad_0x136: [u8; 6]`, `field_0x13c: i8`, `_pad_0x13d: [u8; 11]`, `field_0x148: i32`, `_pad_0x14c: [u8; 12]`. Both sides define `field_0x13c` and `_pad_0x13d` with different pad sizes and place different fields (0x138/0x144 vs 0x134/0x135/0x148) in the same byte range — a naive union duplicates names and double-covers offsets; a correct resolution requires recomputing the padding decomposition = semantic merge.
   - Hunk 2 (region 0x1da–0x224): HEAD has `_pad_0x1da: [u8; 62]` then fields at 0x218/0x21c/0x220; ACC-5 has `field_0x1da: u8`, `_pad_0x1db: [u8; 73]` then field at 0x224. Same pattern: same region, different layout.
   - Provenance: int6-side layout came in via earlier integrations of other accessor slices touching ai_process.rs (log 2062aec..HEAD for the file: INT-17 ACC-4 merge 39d7d22, INT-15 cc04a9d, INT-13B b26b6d5/b45bf67, incl. GEN-ACC-3 commit 40a3662 — HighProcess/MiddleHighProcess field getters). ACC-5 (e78ad89) independently extended the same MiddleHighProcess/BaseProcess struct regions from the same base 2062aec. The two lineages' field sets are complementary in intent but their pad splits collide.

## Action taken
- Per the brief's conflict discipline, did NOT improvise a semantic merge. `git merge --abort` executed.
- Post-restore verification: HEAD == 23d1ba9abe8be21a817aeba10851441fa323796c, `git status` = "nothing to commit, working tree clean", branch port/int-20261205. Tree exactly as found.
- No commits made, no pushes. Smoke not run (no merge to smoke).

## What unblocks this
A fix slice on one lineage that reconciles the ai_process.rs struct layout (union of both field sets with recomputed pads, verified against the canon offsets — both sides' named fields sit at fixed byte offsets, so the union layout is determined: e.g. region 0x129–0x158 must carry 0x134, 0x135, 0x138, 0x13c, 0x144, 0x148 with pads filling the gaps), then re-run this integration. The other 7 files merge cleanly / additively, so a layout-fix commit on top of either side should make INT-19 a clean re-run.
