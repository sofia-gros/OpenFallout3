# S2-INT-38 STATUS — integration of 54 verified flip slices into int6

Started: 2026-12-06 06:01 JST (lane start)
Authorization: git/build/test pre-authorized (owner 2026-11-26 / 2026-12-04). Continue on flagged project output, note here.

## Target
- Integration tree: PC A:\Project\openfo3-int6, branch port/int-20261205, HEAD before = 83a6315 (INT-37)
- Local commits only, NO push.
- Contained accounting expected after: INT-credited 5,580+54=5,634; presence-verified 5,796+54=5,850

## Slice tips to merge (54 rows)
- N2 (13): w92 tip 83c95e9
- N3-C (5): w93 tip b16892b
- N3-A (9): w94 tip 36905df
- N3-B (4): w95 tip 4a16861
- N3-D (6): w96 tip 017d71f
- N3-E (5): w97 tip 056a8c4
- N3-F (7): w98 tip f0f226f
- N4-C (5): w101 tip ee9a7dc

## Checklist
- [x] Disk check before (A: 86.0 / C: 32.69 GB)
- [x] Verify int6 HEAD/status clean (83a6315, tracked clean)
- [x] Ancestry map -> minimal merge set (5 merges)
- [x] Baseline test names recorded (1,753, INT-37 post list)
- [x] Pre-declared per-crate expectations BEFORE smoke
- [x] All 5 merges landed; conflicts only EOF add/add shape, verbatim-concat resolutions with byte proofs
- [x] Test-name loss check: MISSING=0, ADDED=203 (exactly predicted)
- [x] Full workspace smoke alone on PC: cargo exit 0, 42/42 suites ok, 0 failed
- [x] Disk check after (A: 81.91 / C: 32.67 GB, both above 30 GB floor)
- [x] Final HEAD + results recorded here

## FINAL RESULT — COMPLETE
- Final int6 HEAD: **a44b4171d0ada0c72832afff09c985578f0c3413** (port/int-20261205), tracked tree clean, NO PUSH.
- All 11 unique slice commits verified ancestors of HEAD (exit=0 each in smoke script).
- Contained accounting (for coordinator): INT-credited 5,580+54=**5,634**; presence-verified 5,796+54=**5,850**.
- Per-crate smoke (all 0 failed, every pre-declared expectation met exactly):
  core 653/0 (expected 653), nif 268/0 (268), combat 152/0, esm 395/0, ui 223/0, viewer 54 (53 pass + 1 ignored + 1 integration), bsa 12/0, navigation 8/0, physics 43/0, render 73/0, save 23/0, script 42/0, vfs 8/0, testbed 0. Total passed 1,954 (+2 ignored = 1,956 listed names).
- Test-name check: baseline 1,753 -> post 1,956; MISSING=0 (multiset), ADDED=203 = exactly predicted. No renames to prove.
- Note: first smoke launch via Start-Process -WindowStyle Hidden did not start (no status log, no cargo process — verified); smoke was then run via the INT-37-proven direct ssh invocation and completed in ~774 s, cargo exit=0. No parallel cargo ran during it.
- Scratch/logs: ~/workspace/openfallout3/step2-scratch-int-38/ (ancestry, testdelta, conflict stage proofs, merge logs, int38-smoke.log, base/post name lists).

## Ancestry map (PC-verified 2026-12-06, log int38-ancestry.log in scratch)
- Disk before: A: 86.0 GB free, C: 32.69 GB free (floors 30 GB OK). int6 HEAD 83a6315, branch port/int-20261205, tracked tree clean (only pre-existing untracked staging files).
- All 8 tips fetched LOCALLY into int6 from sibling clones (refs/remotes/wNN/HEAD). All tips' merge-base vs int6 = 31e065d (M7, in int6). Slices branched BEFORE INT-37's merges (6ffe979 N1 + 7f61fc3 M5B fork), so diffstat vs HEAD is misleading; unique-commit analysis is authoritative.
- Graph (verified by ancestor matrix):
  - 31e065d -> N2 chain: dbe619f -> 643eb4d (FIX) -> 83c95e9 (FIX2). 83c95e9 is ancestor of ALL other tips.
  - Branch A: 83c95e9 -> b16892b (N3-C) -> { a8a920f -> 017d71f (N3-D), 056a8c4 (N3-E), ee9a7dc (N4-C) }
  - Branch B: 83c95e9 -> 36905df (N3-A) -> 4a16861 (N3-B)
  - Branch C: 83c95e9 -> f0f226f (N3-F)
- MINIMAL MERGE SET = 5 maximal tips: f0f226f, 4a16861, 017d71f, 056a8c4, ee9a7dc. Union = 11 unique commits, exactly the 54 rows (13+5+6+5+5+9+4+7=54).
- Per-commit #[test] net deltas (int38-testdelta.log, all pure appends except N2 FIX commits which change no test count):
  dbe619f core+28/nif+8; 643eb4d 0; 83c95e9 0; b16892b core+26; a8a920f core+9/nif+18; 017d71f nif+1; 056a8c4 core+19; ee9a7dc core+15; 36905df nif+37; 4a16861 nif+9; f0f226f core+33.
  Cross-checked vs batch records: N2 tip core529/nif180 (base 31e065d = core501/nif172), N3C core555, N3A nif217, N3B nif226, N3D core564/nif199, N3E core574, N3F core562, N4C core570 — all consistent.

## Pre-declared expectations (BEFORE smoke; baseline INT-37 @83a6315)
- fo3_gamebryo_core: 653 (523 + 130)
- fo3_nif: 268 (195 + 73)
- fo3_combat 152, fo3_esm 395, fo3_ui 223, fo3_viewer 54, fo3_bsa 12, fo3_navigation 8, fo3_physics 43, fo3_render 73, fo3_save 23, fo3_script 42, fo3_vfs 8, fo3_testbed 0 — all unchanged, 0 failed required, 42 suites.
- Test-name check: baseline 1,753 names (step2-scratch-int37/int37-post-names.txt copied to scratch/int38-base-names.txt) -> post expected 1,956 names, MISSING=0, ADDED=203.

## Merge log — ALL 5 MERGES DONE, HEAD a44b4171d0ada0c72832afff09c985578f0c3413
- [x] 1. f0f226f (N2+N3-F) -> merge commit 16d870e. Conflicts in ni_runtime_dtors.rs + bhk_runtime_dtors.rs, both proven EOF add/add: stage1 (31e065d) byte-prefix of both stages. NI: tests 23/33/84 -> resolved 94 (=33+61), bytes 238474, stage2 prefix + theirs append verbatim suffix, 0 markers. BHK: tests 54/77/62 -> resolved 85, bytes 153483, same proofs.
- [x] 2. 4a16861 (N3-A+N3-B) -> 686dd85 CLEAN auto-merge, bhk +3521 lines (=2333+1188 exactly).
- [x] 3. 017d71f (N3-C+N3-D) -> f10e873 CLEAN auto-merge, ni +2634 (=1965+669), bhk +1175 (=1147+28).
- [x] 4. 056a8c4 (N3-E) -> 7769a7f. Conflict ni_runtime_dtors.rs only: interleaved add/add hunks in the appended tail (INT-37 form_accessors shape). Stage1 (b16892b) is NOT byte-prefix of ours (earlier merges reordered appended blocks) but IS byte-prefix of theirs (theirs = base + pure 1320-line append, del=0, verified on VM from stage bytes; append begins with new N3-E type definitions). Resolution = ours (stage2) verbatim + theirs append verbatim at EOF: bytes 393999, tests 148 (=129+19), 0 markers.
- [x] 5. ee9a7dc (N4-C) -> a44b417. New file bs_scrap_array_dtors.rs added cleanly; conflict in lib.rs only: single EOF add/add hunk (ours `pub mod stdcall_noops;` vs theirs `pub mod bs_scrap_array_dtors;` after shared anchor) — INT-37-identical shape. Stage diffs prove theirs = base + exactly that 1 line. Resolved on VM (CRLF preserved), SHA-256 verified both sides (bfbdbdb0...), resolved == stage2 + theirs line inserted after ours line (exact), each mod line x1, 0 markers.

## Smoke results
See FINAL RESULT above. Full log: step2-scratch-int-38/int38-smoke.log + int38-smoke-status.log.
