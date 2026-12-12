# S2-INT-9 STATUS — Integration lane (PC)

Started: 2026-12-05 14:03 JST
Tree: A:\Project\openfo3-int6, branch port/int-20261205
Expected HEAD before: 03b65aad92d0f241b7f15d2ebf9f90c371e0e70d (INT-8 final, tree clean)

## Caps
1. w05 (A:\Project\openfo3-s2-w05, branch port/s2-w05) -> cap 376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c (CA-49; carries CA-47 3b3ce99, CA-48 785349e, CA-49 376ae2a) — 75 newly flipped rows.
2. w30 (A:\Project\openfo3-s2-w30, branch port/s2-w30) -> cap 3a4fbac1e886aae6f82654789a7625878e0253e9 (GEN-THUNK-3; slices 1-3) — 300 newly flipped rows.
3. w01, w13: UNCHANGED since INT-8 — no merges.

## Excluded tips (must NOT become ancestors)
- w05 9a40e5c32628a50cd5568d2bbcd38e4796b081f0 (CA-50, unverified)
- w30 above cap, incl. f46313e GEN-THUNK-4 (unverified)

## Merge plan / order
- Fetch caps from sibling worktrees via LOCAL file fetch into scratch refs, merge by hash, delete scratch refs after. NO network fetch.
- Order: w05 first, then w30.
- If w05 merge conflicts unexpectedly: STOP and report.
- w30 merge: expect add/add or content conflict in crates/fo3_ui/src/setting_collection.rs (w05 lineage file already in int6 with 1,225 statics; w30 version carries 300 statics, disjoint sets). RESOLUTION = UNION: merged file contains BOTH name sets, shared skeleton once, both initializer lists intact, total statics = 1,225 + 300 = 1,525. Verify mechanically: merged name set == union of w05-cap set (1,225) and w30-cap set (300), no duplicates, no losses. If union check fails: STOP, do not improvise.
- Test modules likewise union; fo3_ui test count NOT pre-stated — report actual post-merge count.

## Smoke
- Telemetry before builds (RAM %, GPU temp, A:/C: free GB — floors >=30 GB).
- cargo = C:\Users\metal\.cargo\bin\cargo.exe; quoted set "CARGO_BUILD_JOBS=3" (no trailing space); CARGO_TARGET_DIR on A: (int6 own target dir).
- cargo check -p fo3_esm -p fo3_ui -p fo3_nif must exit 0.
- cargo test -p fo3_ui on merged tree; report actual count.
- No viewer exe build (EXE-9 separate). No ledger flips. Local commits only, no pushes.

## Integrated-flips arithmetic
- EXE-8 contained 3,570. This round integrates 375 verified flips (CA-47 25 + CA-48 25 + CA-49 25 + GEN-THUNK-1/2/3 300) -> int6 will contain 3,945.

## Stages
- [x] HEAD + clean tree verification — HEAD 03b65aad92d0f241b7f15d2ebf9f90c371e0e70d, branch port/int-20261205, porcelain 0 lines.
- [x] Cap existence + parent chain per sibling — w05 cap 376ae2a <- 785349e (CA-48) <- 3b3ce99 (CA-47) <- 70a71c5 (CA-46, INT-8 cap); w05 HEAD 9b3c3e3 (above excluded 9a40e5c). w30 cap 3a4fbac <- 8476fe4 (slice 2) <- 5feb529 (slice 1); w30 tip 0ceb322 (slice 5) <- f46313e (GEN-THUNK-4, excluded) <- cap. Caps fetched via LOCAL file fetch into refs/int9/w05tip + refs/int9/w30tip.
- [x] Merge 1: w05 cap 376ae2a -> merge commit 17c8747fe4b00aad80c1a725ea5eb027c89a5aae, 0 conflicts (lib.rs, setting_collection.rs auto-merged).
- [x] Merge 2: w30 cap 3a4fbac -> merge commit e5123ec616ae81f904028a77901bac8193459a2f. CONFLICT (add/add) in crates/fo3_ui/src/setting_collection.rs only, as predicted. Resolved by UNION (see below).
- [x] Union verification — PASS. Name sets extracted mechanically (RA regex method: name = 2nd string arg of GameSetting::new / new_string): w05-cap set 1,225 distinct, w30-cap set 300 distinct, intersection EMPTY, merged file 1,525 entries / 1,525 distinct == union, 0 losses, 0 extras. Entry-level (kind+value+name) multiset of merged == ours+theirs exactly; initializer pairings 1,225+300=1,525 in order; statics 1,525; skeleton singles (ensure/register/exit-cleanup/SETTING_COLLECTION/mod tests) exactly 1 each; #[test] count in file 118 (103 w05 + 15 w30, no name collisions). Committed blobs byte-identical to the locally built union files (SHA-256 LF-normalized: setting_collection.rs 5af6c6a3..., lib.rs 288f77d5...).
  - Resolution detail: base = w05 file; GameSetting struct/impl replaced by w30's strict-superset version (adds default_string field, new_string ctor, default_string() — required by w30's 206 string settings; w05 code unaffected, no direct struct literals exist); w30 generated section appended intact after w05's; header updated to 1,525 with w30's string-default layout note merged in. lib.rs auto-merge had silently duplicated `pub mod setting_collection;` and the `pub use setting_collection::{...}` block: deduped to ONE mod decl + ONE use block (the w05 superset list incl. BLOCK_SETTINGS + BUCKET_COUNT) — same union principle, skeleton once.
- [x] Ancestor verification BOTH directions — CAP_W05_IN, CAP_W30_IN; EXCL_CA50 (9a40e5c) OUT, EXCL_GT4 (f46313e62b4d6271d7d1d4eaeb3e816dcca68361) OUT. Scratch refs refs/int9/* deleted. Tree clean.
- [x] Telemetry + smoke — telemetry before builds: RAM 48.9% used, GPU 44 C, A: free 108.19 GB, C: free 31.12 GB (floors >=30 GB PASS). Smoke in int6 (cargo C:\Users\metal\.cargo\bin\cargo.exe, $env:CARGO_BUILD_JOBS='3', int6 own target dir on A:): `cargo check -p fo3_esm -p fo3_ui -p fo3_nif` CHECK_EXIT=0 (warnings only). `cargo test -p fo3_ui` TEST_EXIT=0: lib unittests 160 passed / 0 failed (setting_collection module contributes 118 = 103 w05 + 15 w30, union test modules verified in the real runtime), golden_real_data 2 passed, other targets 1 passed + 0 doc-tests; total 163 passed / 0 failed.
- [x] Final report

## Final state
- int6 HEAD: e5123ec616ae81f904028a77901bac8193459a2f (branch port/int-20261205), tree clean, scratch refs refs/int9/* deleted.
- Merge commits: 17c8747fe4b00aad80c1a725ea5eb027c89a5aae (w05 cap CA-49), e5123ec616ae81f904028a77901bac8193459a2f (w30 cap GEN-THUNK-3, union-resolved).
- Conflicts: 1 add/add (setting_collection.rs) resolved by UNION as briefed; lib.rs duplicate mod/use from auto-merge deduped to single declarations.
- Integrated flips: EXE-8 contained 3,570; this round +375 (CA-47 25 + CA-48 25 + CA-49 25 + GEN-THUNK-1/2/3 300) -> int6 now contains 3,945.
- No exe build in this lane (EXE-9 is separate). No ledger rows flipped. No pushes.

## Log
- 14:03 lane started, status file created.
