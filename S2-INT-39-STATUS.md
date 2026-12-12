# S2-INT-39 STATUS — integration of N4 (23) + N5 (30) = 53 flips into int6

Started: 2026-12-06 06:36 JST (lane start)
Authorization: git/build/test pre-authorized (owner 2026-11-26 / 2026-12-04). Continue on flagged project output, note here.

## Target
- Integration tree: PC A:\Project\openfo3-int6, branch port/int-20261205, HEAD before = a44b4171d0ada0c72832afff09c985578f0c3413 (verify)
- Local merges only, NO PUSH.
- Contained accounting expected after: INT-credited 5,634+53=5,687; presence-verified 5,850+53=5,903

## Tips (9)
- N4-A w99: 2a90c7c6ee3e4c28fde8d235f1133e4fbbb6734b
- N4-B w100: 60f0300d5647676198456b0327665a0f9ed75737 (parent a34a1f5)
- N4-C w101: ee9a7dc642d7a5924f81fe4e5ecd6fba3424d7b7 (full hash from S2-BATCH-N4C-STATUS.md)
- N4-D w102: d04cf844ddd56ebeb064b4db17d10b5e7f98070f
- N4-E w103: 9f9aa0a8c9665042b5b86328a6f80ec3719f3583
- N4-F w104: e52c7ab2cab9af3880c1f09ffbb865decfe0ce40
- N5-A w105: a20779c59021c701dbff83d681d04a1cafe4443d
- N5-B w106: b387656f07389d27115dd97eecb380b6b2a2562f
- N5-C w107: 86f2baa19601a5550f6251a74bbda7c3a8efbfb4

## Ancestry map (PC-verified, log int39-ancestry.log)
- Disk before: A: 81.86 GB, C: 32.67 GB (floors OK). int6 HEAD = a44b417 exactly, branch port/int-20261205, tracked tree clean (only pre-existing untracked staging files).
- All 9 tips fetched locally from sibling worktrees w99..w107; every worktree HEAD matches its briefed tip exactly.
- b16892b IS ancestor of int6 HEAD (exit=0) — integrated via INT-38.
- N4-C ee9a7dc is ALREADY an ancestor of int6 HEAD (merge-base = itself; integrated in INT-38, its 5 flips already inside the 5,634/5,850 baseline). Merging it again is a no-op; it is in the contained set, not the merge set.
- N4-A/B/D/E are single chains on b16892b (N4-B = a34a1f5 -> 60f0300). N5-A/B/C each = e52c7ab (N4-F) + own commit.
- MINIMAL MERGE SET = 7 merges: 2a90c7c (N4-A), 60f0300 (N4-B, subsumes a34a1f5), d04cf84 (N4-D), 9f9aa0a (N4-E), a20779c (N5-A, subsumes N4-F), b387656 (N5-B, subsumes N4-F), 86f2baa (N5-C, subsumes N4-F). Union = 9 unique new commits covering 48 new flips; + N4-C's 5 already-contained = all 53 flips of the brief contained in final HEAD.
- Per-commit runtime test deltas (int39-testdelta.log; #[test] literal adds, all core): 2a90c7c +25, a34a1f5 +20, 60f0300 +0, d04cf84 +17, 9f9aa0a +12, e52c7ab +24, a20779c +3 literal but macro list_box_row_tests! x15 invocations x 3 tests = +45 runtime (verified: batch record 579->624), b387656 +22, 86f2baa +25. Total new runtime tests = +190. Brief's per-slice numbers all confirmed (25/20/15 already-in/17/12/24/45/22/25).

## Pre-declared expectations (BEFORE smoke; baseline INT-38 @a44b417)
- fo3_gamebryo_core: 843 (653 + 190)
- fo3_nif 268, fo3_combat 152, fo3_esm 395, fo3_ui 223, fo3_viewer 54, fo3_bsa 12, fo3_navigation 8, fo3_physics 43, fo3_render 73, fo3_save 23, fo3_script 42, fo3_vfs 8, fo3_testbed 0 — unchanged, 0 failed required, 42 suites.
- Total passed expected: 1,954 + 190 = 2,144.
- Test-name check: baseline 1,956 names (int39-base-names.txt = INT-38 post list) -> post expected 2,146 names, MISSING=0, ADDED=190 exactly.

## Checklist
- [x] Disk check before (A: 81.86 / C: 32.67 GB)
- [x] Verify int6 HEAD/status clean (a44b417, tracked clean)
- [x] Ancestry map -> minimal merge set (7 merges; N4-C already contained)
- [x] Baseline test names recorded (INT-38 post = 1,956)
- [x] Pre-declared per-crate expectations BEFORE smoke
- [x] All merges landed; conflicts only EOF add/add shape, verbatim-concat resolutions with byte proofs

## Merge log — ALL 7 MERGES DONE, HEAD 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c
- [x] 1. 2a90c7c (N4-A) -> 55e690c. Conflict ni_runtime_dtors.rs only (lib.rs + ni_map_dtors.rs clean). Shape proven on VM from stage bytes: ours (stage2) = stage1 + 4 pure inserts (no replace/delete); theirs (stage3) = stage1 + 10 seam replaces + 1 insert, on line ranges DISJOINT from ours' inserts. Resolved constructed by applying both change sets to stage1: proofs — resolved vs stage3 = exactly ours' 4 inserts and nothing else; resolved vs stage2 = exactly theirs' 10 replaces + 1 insert and nothing else; #[test] census 149 = 148+78-77; SHA-256 a87c67f1... matched PC-side before commit.
- [x] 2. 60f0300 (N4-B, subsumes a34a1f5) -> 2e7b70e. Conflict lib.rs only: stage1 prefix of stage3 (theirs = base + 2 EOF lines setting_dtors/bst_queue_dtors); resolved = stage2 + those 2 lines at EOF, bytes 10,634 = exactly s2+s3-s1, each mod line x1, SHA matched.
- [x] 3. d04cf84 (N4-D) -> d7c4388. Conflict lib.rs only: theirs = base + 1 EOF line (bs_temp_effect_dtors); resolved bytes 10,664 exact, SHA matched.
- [x] 4. 9f9aa0a (N4-E) -> 2ddaa53. Conflict lib.rs only: + lock_free_dtors; bytes 10,689 exact, SHA matched.
- [x] 5. a20779c (N5-A, subsumes N4-F e52c7ab) -> 846b047. Conflict lib.rs only: theirs = base + 2 EOF lines (tile_dtors, listbox_dtors); bytes 10,732 exact, SHA matched.
- [x] 6. b387656 (N5-B, subsumes N4-F) -> ecbef2d. Conflict lib.rs only: + menu_dtors; bytes 10,752 exact, SHA matched.
- [x] 7. 86f2baa (N5-C, subsumes N4-F) -> 6a0fa42. Conflict lib.rs only: + small_single_dtors; bytes 10,780 exact, SHA matched.
- N4-C ee9a7dc: no merge needed — already ancestor of HEAD via INT-38 (verified).
- [x] Test-name loss check: MISSING=0, ADDED=190 (exactly predicted)
- [x] Full workspace smoke alone on PC: 42 suites, 0 failed
- [x] Disk check after (A: 78.35 / C: 32.67 GB)
- [x] Final HEAD + results recorded here

## FINAL RESULT — COMPLETE
- Final int6 HEAD: **6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c** (port/int-20261205), tracked tree clean (verified in smoke script), NO PUSH.
- All 10 unique slice commits (incl. already-contained ee9a7dc) verified ancestors of HEAD (exit=0 each in smoke script).
- Contained accounting (for coordinator): INT-credited 5,634+53=**5,687**; presence-verified 5,850+53=**5,903**. Note: N4-C's 5 flips were already inside the 5,634/5,850 baseline via INT-38; the 7 merges here added the other 48 flips (N4-A 6, N4-B 6, N4-D 3, N4-E 3, N4-F 5, N5-A 15, N5-B 7, N5-C 8). Final HEAD contains all 9 tips / all 53 flips of the brief.
- Per-crate smoke (all 0 failed, every pre-declared expectation met exactly):
  core 843/0 (expected 843), nif 268/0, combat 152/0, esm 395/0, ui 223/0, viewer 54 (53 pass + 1 ignored + 1 integration), bsa 12/0, navigation 8/0, physics 43/0, render 73/0, save 23/0, script 42/0, vfs 8/0, testbed 0. Total passed 2,144 (+2 ignored = 2,146 listed names), 42/42 suites ok, cargo exit 0.
- Test-name check: baseline 1,956 -> post 2,146; MISSING=0 (multiset), ADDED=190 = exactly predicted. Added by module: ni_map_dtors 24 + ni_runtime_dtors 1 (=N4-A 25), setting_dtors 8 + bst_queue_dtors 12 (=N4-B 20), bs_temp_effect_dtors 17, lock_free_dtors 12, tile_dtors 24, listbox_dtors 45, menu_dtors 22, small_single_dtors 25. No renames to prove.
- Smoke ran as the sole heavy build via the direct ssh invocation, ~767 s wrapper time. Disk after: A: 78.35 GB, C: 32.67 GB (both above 30 GB floor).
- Scratch/logs: ~/workspace/openfallout3/step2-scratch-int39/ (ancestry, testdelta, conflict stage proofs, merge logs, int39-smoke.log, int39-smoke-status.log, base/post name lists).

## Stage log
- INIT: status file created.
