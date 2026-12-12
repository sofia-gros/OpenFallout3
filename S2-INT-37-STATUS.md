# S2-INT-37 — integration of 50 verified flips into int6 (PC lane)
Started: 2026-12-06 04:28 JST (dispatch). Governing: owner pre-authorized git/build/test on project PC worktrees (2026-11-26 + 2026-12-04 23:33). LOCAL COMMITS ONLY, NO PUSH.
Target: A:\Project\openfo3-int6, branch port/int-20261205, HEAD e219349 (INT-36).
Scope tips: w82 7f61fc3 (M5B, fork side), w91 6ffe979 (N1, main chain via w86/w87/w88/w89/w90). NOT in scope: w92, w27, w51 (already in).
Status: COMPLETE — all 6 merges landed, full workspace smoke green, every pre-declared expectation met exactly, test-name check MISSING=0 / ADDED=205 (exactly predicted). Final int6 HEAD: 83a63152d3323f6b1ad7fd2e76e7e0a6cb9f4f86 (port/int-20261205), tracked tree clean, NO PUSH.
Note on smoke execution: the VM-side ssh session carrying the smoke script was SIGTERM-killed at ~591 s by the runtime, but the PC-side script continued detached and completed (cargo log + post-merge name list both produced; cargo count=0 at final check). All 42 suite result lines in int37-smoke.log are "ok".

## Ancestry map (PC-verified 2026-12-06, logs ancestry2/3/4.log in scratch)
- int6 e219349 does NOT natively contain the w73-w91 objects; they live in sibling local clones. Fetched LOCALLY into int6 from A:\Project\openfo3-s2-w73/w74/w76/w77/w82/w91 (refs/remotes/wNN/*). No network fetch.
- The brief's expected 2-tip set is WRONG for the early slices (verified, not assumed): w73/w74/w76/w77 are NOT ancestors of w91/w82 and NOT in int6. True graph:
  - w73 ee9355a (NISKIN 1): single commit, parent b373511 (in int6). Files: core geometry.rs +109, lib.rs +6.
  - w74 b7affe2 (M2, 2 flips): single commit, parent b373511 (in int6). Files: bsa archive_accessors.rs, navigation path_handler.rs.
  - w76 115bafb (M1, 2 flips): 2 commits (0e4f4ee + 115bafb) on b373511. Files: esm form_accessors.rs, core tes_form.rs.
  - w77 4864ea6 (M3, 1 flip): single commit, parent e72a558 (in int6). File: esm form_accessors.rs +430 (same file as M1 — EOF add/add conflict possible at second merge).
  - Main chain (13 commits, base e72a558 in int6): 8fc42e2 M4a -> 185d1ec M4b -> e9bd36b M4c -> b6192dc M5 -> e52a6b9 R4-A -> 81fcfab R4-B -> d4a0025 R4-C -> 658110e R4-D -> 34fbfae M6A -> 58cd673 M6B -> c4ebfdd M6C -> 31e065d M7 -> 6ffe979 N1. Files vs e72a558: combat ai_process.rs, core bs_simple_array_dtors.rs/lib.rs/mobile_object.rs/ni_runtime_dtors.rs, nif bhk_runtime_dtors.rs/lib.rs.
  - Fork at b6192dc CONFIRMED: 7f61fc3 (M5B) is ancestor of neither 6ffe979 nor vice versa; its only unique commit adds core ni_runtime_dtors.rs +782 (same file the main chain also extends — EOF add/add conflict possible).
- MINIMAL MERGE SET = 6 merges: ee9355a, b7affe2, 115bafb, 4864ea6, 6ffe979, 7f61fc3. Union = exactly the 50 flips' commits (18 F4 early+main M4/M5 + 2 M5B + 13 bhk + 7 M6 + 5 M7 + 7 N1 = 50 with NISKIN/M1/M2/M3 counted in F4 18: 1+2+2+1+3+2+3+2+2=18 ✓).
- Disk before merges: A: 92.92 GB free, C: 32.92 GB free (floors 30 GB — C: tight, all targets on A:).

## Pre-declared expected test counts (BEFORE smoke; INT-36 run-count basis + #[test] deltas counted from each merge diff, cross-checked vs chain tip records)
- fo3_gamebryo_core: 523 (INT36 450 + w73 4 + w76 4 + main 55 + fork 10; chain cross-check: main tip 501 = base 446 + 55 ✓, fork +10 on top)
- fo3_nif: 195 (INT36 118 + main 77; = N1 tip record 195 ✓)
- fo3_combat: 152 total = lib 149 + golden integration 3 (INT36 115 + main 37; chain cross-check: M6C tip lib 142 on chain base lib 105)
- fo3_esm: 395 (INT36 385 + w76 4 + w77 6)
- fo3_bsa: 12 (INT36 8 + w74 4; chain cross-check: M2 tip 9 on base 5)
- fo3_navigation: 8 (INT36 4 + w74 4; chain cross-check: M2 tip 7 on base 3)
- Untouched crates at INT-36 values: fo3_physics 43, fo3_render 73, fo3_save 23, fo3_script 42, fo3_ui 223, fo3_vfs 8, fo3_viewer 54. fo3_testbed 0.
- All crates: 0 failed required.

## Stage log
- [x] 1. Ancestry map (before any merge) — above
- [x] 2. Pre-declared expected test counts (before smoke) — above
- [x] 3. Merge(s) into int6 — 6/6 done. HEAD 83a6315:
  - 6ffe979 (w91 main) CONFLICT in fo3_gamebryo_core/src/lib.rs only: single EOF add/add hunk at EOF (ours `pub mod stdcall_noops;` vs theirs `pub mod ni_runtime_dtors;` after shared last line) — resolved by verbatim concatenation ours-then-theirs; census: each mod line exactly x1, no markers. ai_process.rs and all other files auto-merged cleanly. -> merge commit 050e162.
  - 7f61fc3 (w82 fork) CONFLICT in fo3_gamebryo_core/src/ni_runtime_dtors.rs only: 7 interleaved hunks, ALL after base (b6192dc, 615 lines) EOF — EOF add/add pattern. NOTE: stage extraction via PowerShell Set-Content ASCII was rejected for this file (contains UTF-8 byte 0xe2); stages re-extracted byte-exact via cmd git show redirection. Proofs: stage1 is byte-exact prefix of both stages; workfile prefix == stage1; resolved = base + ours append (998 lines) + theirs append (782 lines) = 2395 lines, both appends byte-verbatim in resolved, #[test] census 33 = 8 base + 15 ours + 10 theirs. -> merge commit 83a6315.
  - (earlier 4/6 detail follows)
  - ee9355a (w73) CLEAN -> merge commit dfa520a
  - b7affe2 (w74) CLEAN -> 419ebab
  - 115bafb (w76) CLEAN -> 9a7110f
  - 4864ea6 (w77) CONFLICT in fo3_esm/src/form_accessors.rs only: interleaved EOF add/add (3 hunks, INT-36 shape) — both sides appended a test module after the same EOF anchor while theirs' mid-file TesNpcState edits auto-merged cleanly. Resolution: verbatim sequential concatenation (workfile auto-merged prefix lines 1-1101 + ours magic_hit_effect_dtor_tests block 224 lines + theirs fam4_m3_dtor_tests block 278 lines = 1604 lines). Proofs: both blocks byte-verbatim substrings of resolved file; #[test] census 33 = ours 27 + theirs-added 6; theirs mid-file symbols (TesNpcTeardownHooks x4, 0x1ec x2, element_array x2) all present at stage-3 counts. -> merge commit 83430d5.
- [x] 4. Full workspace smoke (cargo test --workspace, CARGO_TARGET_DIR=A:\tmp\int37-target) — ALL 42 suites ok, 0 failed. Per-crate vs pre-declared expectations:
  | crate | result | expected |
  |---|---|---|
  | fo3_gamebryo_core | 523/0 | 523 ✓ |
  | fo3_nif | 195/0 | 195 ✓ |
  | fo3_combat | 152/0 (lib 149 + golden 3) | 152 ✓ |
  | fo3_esm | 395/0 (lib 358 + integration 37) | 395 ✓ |
  | fo3_bsa | 12/0 | 12 ✓ |
  | fo3_navigation | 8/0 | 8 ✓ |
  | fo3_physics | 43/0 | 43 ✓ |
  | fo3_render | 73/0 | 73 ✓ |
  | fo3_save | 23/0 | 23 ✓ |
  | fo3_script | 42/0 | 42 ✓ |
  | fo3_ui | 223/0 | 223 ✓ |
  | fo3_vfs | 8/0 | 8 ✓ |
  | fo3_viewer | 54/0 (53 + 1 ignored, + 1 integration) | 54 ✓ |
  | fo3_testbed | 0 | 0 ✓ |
  Test-name check: baseline (e219349) 1,548 names -> post-merge 1,753; MISSING=0 (multiset diff), ADDED=205 = exactly the predicted sum of merged #[test] deltas (4+8+8+6+169+10). No renames to prove — nothing disappeared.
  Ancestry re-verified in the smoke script: all 19 chain commits (incl. 0e4f4ee) are ancestors of HEAD (exit=0 each).
  Disk after smoke: A: 88.77 GB free, C: 32.91 GB free — both above the 30 GB floor.
- [x] 5. Final report — this file + parent report. Scratch/logs: ~/workspace/openfallout3/step2-scratch-int37/ (ancestry*.log, testdelta.log, conflict proofs, int37-smoke.log, base/post name lists).
