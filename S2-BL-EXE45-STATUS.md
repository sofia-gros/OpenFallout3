# S2-BL-EXE45 STATUS — build lane BL-EXE45 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 19:22 JST
Lane: BL-EXE45
Jobs:
- JOB 1: (a)/(b) determination for bsdistanttreeshader.cpp (CALL-01 strengthened standard)
- JOB 2: EXE-45 milestone build in A:\Project\openfo3-int6

## Log
- 19:22 Lane started. Scratch: ~/workspace/openfallout3/bl-exe45/
- Pre-authorization header noted: project git/build/test work pre-authorized; flagged own-output notices will be recorded and work continued.

## JOB 1 — DONE: verdict (a) only
Evidence (all on PC, A:\Project\openfo3-int6, HEAD 417d80b):
- Test-Path crates\fo3_render\src\b010_shader_a.rs = False; b010_shader_b.rs = False; src\b010_* also False.
- Test-Path per-crate src\b010_shader_a.rs / _b.rs for ALL 14 crates (fo3_bsa, fo3_combat, fo3_esm, fo3_gamebryo_core, fo3_navigation, fo3_nif, fo3_physics, fo3_render, fo3_save, fo3_script, fo3_testbed, fo3_ui, fo3_vfs, fo3_viewer): all False.
- Get-ChildItem -Recurse -Filter 'b010*' under A:\Project\openfo3-int6\crates: no files returned.
- Scoped findstr (one absolute directory scope per search, *.rs in that dir only):
  - `distant_tree_lighting` in A:\Project\openfo3-int6\crates\fo3_render\src\*.rs -> no lines, exit 1 (no match)
  - `distant_tree_lighting` in A:\Project\openfo3-int6\crates\fo3_viewer\src\*.rs -> no lines, exit 1
  - `distant_tree_lighting` in A:\Project\openfo3-int6\crates\fo3_gamebryo_core\src\*.rs -> no lines, exit 1
  - `bsdistanttree` in fo3_render\src\*.rs -> no lines, exit 1
  - `distant` (broader) in fo3_render\src\*.rs -> no lines, exit 1
  - Earlier /s scoped variants also returned no lines.
- fo3_render\src listing (31 files) contains no b010 file; fo3_viewer\src listing contains none either.
- Ancillary: git objects 1feea77 / 2eeaf9d are not present in int6 repo (`fatal: Not a valid object name`, merge-base exit 128) — the MG-31 merge commits are not in this tree's object store at all.
Conclusion: payload presence FAILS, so no live call path can exist. Verdict is (a) only, plainly. Running totals unchanged: (b) 8 / (a) 54, completed files 62/1,267.

## JOB 2 — DONE: EXE-45 built, byte-identical to EXE-44
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer
- Result: `Finished release profile [optimized] target(s) in 0.83s` (52 warnings, no errors). Judged by Finished line per brief; ssh wrapper exit was 1 due to warning output on stderr, not a build failure.
- Cargo found the tree up-to-date (HEAD unchanged since EXE-44's build), so no recompilation occurred and the exe was not rewritten (mtime still 2026-12-07 16:32:59).
- EXE-45: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-44: YES (same size, same SHA-256).
- fo3_viewer_prev.exe preserved before build: 10,957,312 bytes, same SHA-256, verified after build as well.
- Post-build: HEAD still 417d80b, no tracked modifications.
- Exe NOT launched. Nothing pushed. No visible windows (all via SSH/PowerShell, hidden session 0).

## Summary
- JOB 1: bsdistanttreeshader.cpp = (a) only — payload absent from int6 (no b010_shader_a/b.rs in any crate, no distant_tree_lighting / distant identifier anywhere in fo3_render, fo3_viewer, fo3_gamebryo_core src). Totals unchanged: (b) 8 / (a) 54, completed 62/1,267.
- JOB 2: EXE-45 milestone complete; exe byte-identical to EXE-44 because int6 HEAD (417d80b) did not change since EXE-44.
Finished: 2026-12-07 ~19:27 JST
Pre-state verified 19:23 JST:
- int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (short 417d80b) — matches expected 417d80b.
- Branch: port/int-20261205
- git status --porcelain: NO tracked modifications; only untracked files (int31/int32/int33/int35-*.txt logs/name lists and target-int31/32/33/40/40fin/41/ dirs) — pre-existing untracked artefacts, reported as difference from a pristine tree but no tracked change.
- Next: preserve current exe to fo3_viewer_prev.exe, verify size/SHA-256 vs EXE-44, then build.
- Preserve DONE: copied fo3_viewer.exe -> fo3_viewer_prev.exe. Source before copy: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C — exactly EXE-44. Prev after copy: same size and SHA-256, verified.
- Build starting: cargo.exe build --release -p fo3_viewer in A:\Project\openfo3-int6.
