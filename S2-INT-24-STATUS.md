# S2-INT-24 — STATUS

Lane: S2-INT-24 (PC integration lane, OpenFallout3 STEP 2)
Started: 2026-12-05 19:17 JST
Scratch: ~/workspace/openfallout3/step2-scratch-int24/
Machine: PC (A:\Project\openfo3-int6) via ssh-pc.sh, windowless. Local commits only — NO pushes.

## Scope
Merge two REHOME-BESPOKE caps into integration tree int6:
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205, HEAD before = b88070eb91759a9927490ba3914f0c487952ea3a (INT-23). Contained verified-PASS before = 5,030.
- Merge 1: worktree A:\Project\openfo3-s2-w46, branch port/s2-w46, cap 27d8d6f04108bef0e47255bbbdf7ed5276b253ec (REHOME-BESPOKE-XD; ONLY crates/fo3_gamebryo_core/src/extra_data.rs, +320/-1; post-edit extra_data.rs blob SHA-1 5f5065583aa6aa578884607204387d3365ba8ed6 per RA/CK records).
- Merge 2: worktree A:\Project\openfo3-s2-w47, branch port/s2-w47, cap fc4b831e9d18838f01e5c1a90488929834726b3f (REHOME-BESPOKE-FP; ONLY crates/fo3_gamebryo_core/src/flag_predicates.rs, +1264/-0; post-edit flag_predicates.rs blob SHA-1 09785e5859dfc944f077f276bb9885efc9b7a2f6).
- Both caps based on int6 @ b88070e (merge-base = current HEAD), disjoint files — expect two clean merges.
- Batches PASSED: BATCH-REHOME-BESPOKE-XD snapshot 226/0, BATCH-REHOME-BESPOKE-FP snapshot 246/0, all test names present.

## Expected results
- Smoke after both merges: workspace cargo check exit 0 + cargo test -p fo3_gamebryo_core = exactly 259 passed / 0 failed (213 at INT-23 + 13 XD + 33 FP), verified by NAME-LIST comparison (test --list), not just total.
- Contained verified-PASS after INT-24: 5,030 -> 5,078 (48 of 50 BESPOKE-1/2 flips re-point into int6; 2 STAY rows L353/L408 stay w27-basis, do NOT enter contained).
- NO ledger edits. NO exe build (EXE-19 separate lane).

## Stages
- [x] Stage 0: early status (this file)
- [x] Stage 1: int6 HEAD == b88070eb91759a9927490ba3914f0c487952ea3a, branch port/int-20261205, porcelain empty. Caps fetched from sibling paths (read-only); merge-base for both caps == b88070e; cap diffs single-file as expected; cap blobs verified (XD 5f5065583aa6aa578884607204387d3365ba8ed6, FP 09785e5859dfc944f077f276bb9885efc9b7a2f6). Baseline --list captured to A:\tmp\int24-baseline-list.txt: exactly 213 ": test" entries. Target dir: A:\tmp\s2t-int6.
- [x] Stage 2: merge 1 CLEAN (recursive, no conflicts): merge commit 0ab731d881dbb196ce3e253f528a9ec80892dd6b; extra_data.rs +320/-1; merged blob == 5f5065583aa6aa578884607204387d3365ba8ed6 EXACT; tree clean.
- [x] Stage 3: merge 2 CLEAN (recursive, no conflicts): merge commit 2a273f9ae072ba94471b7d3d4e79415b330a966d (= final int6 HEAD); flag_predicates.rs +1264/-0; merged blob == 09785e5859dfc944f077f276bb9885efc9b7a2f6 EXACT; extra_data.rs blob still 5f506558...; tree clean.
- [x] Stage 4: telemetry before smoke: RAM free 16,977,156 KB (~16.2 GiB); A: free 91,276,537,856 B (~85.0 GiB); C: free 35,164,413,952 B (~32.7 GiB) — both >= 30 GB floor; GPU 50.64 C. Another lane's cargo test -p fo3_esm (PID 10376, ~20 MB, no rustc children) was present and idle; waited 90 s, it did not clear and was not building; smoke proceeded on int6's own target dir A:\tmp\s2t-int6 (no shared target). int6 HEAD re-verified == 2a273f9ae072ba94471b7d3d4e79415b330a966d immediately before launch. Smoke (CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe):
  - cargo check --workspace: exit 0 (CHECK_EXIT_0; log A:\tmp\int24-check.log on PC).
  - cargo test -p fo3_gamebryo_core -- --list: exactly 259 ": test" entries (A:\tmp\int24-list.txt).
  - cargo test -p fo3_gamebryo_core: TEST_EXIT_0, "259 passed; 0 failed" (A:\tmp\int24-test.log).
  - NAME-LIST VERIFIED (scratch step2-scratch-int24/): baseline 213 names all present in post-merge list (0 missing); delta = exactly 46 names = the 13 XD names + the 33 FP names (set-compared against BATCH-REHOME-BESPOKE-XD record + batch FP test-names-33.txt: DELTA_SET_EXACT); all 46 delta tests "... ok" in the run log (46/46).
- [x] Stage 5: results recorded below. Post-smoke int6 HEAD == 2a273f9, porcelain empty.

## Results
- Merge 1 (XD): 0ab731d881dbb196ce3e253f528a9ec80892dd6b — clean, extra_data.rs blob 5f5065583aa6aa578884607204387d3365ba8ed6 EXACT.
- Merge 2 (FP): 2a273f9ae072ba94471b7d3d4e79415b330a966d — clean, flag_predicates.rs blob 09785e5859dfc944f077f276bb9885efc9b7a2f6 EXACT.
- Final int6 HEAD: 2a273f9ae072ba94471b7d3d4e79415b330a966d (branch port/int-20261205), tree clean. Local commits only, NO pushes.
- Smoke: cargo check --workspace exit 0; fo3_gamebryo_core 259 passed / 0 failed, name-list verified (213 baseline + 13 XD + 33 FP).
- Contained verified-PASS after INT-24: 5,030 -> 5,078 (48 of the 50 BESPOKE-1/2 flips now contained in int6; L353/L408 STAY rows remain w27-basis, not contained). NO ledger edits by this lane. NO exe build (EXE-19 separate).

## VERDICT: PASS — both caps merged clean, blobs exact, smoke 259/0 name-list verified, contained 5,078.

## Log
- 19:17 JST: lane started; early status written. XD blob full value confirmed from CK record: 5f5065583aa6aa578884607204387d3365ba8ed6. FP 33 test names on file in batch scratch (test-names-33.txt); XD 13 names from BATCH-REHOME-BESPOKE-XD record.
