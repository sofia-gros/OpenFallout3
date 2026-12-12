# S2-BL-04 — EXE-35 Milestone Build (OpenFallout3 Step 2)

- Lane: BL-04 (build lane)
- Date/time (JST): 2026-12-07 16:31–16:33
- Owner instruction: 2026-12-07 16:30 — EXE-35 milestone build per the milestone rule (rebuild fo3_viewer in release from the tree reflecting the latest integrated state, replace the shortcut target, preserve the previous exe).
- Basis (from brief, BL-02 blob verification): execution tree payload files byte-identical to main @ 3088410 (latest integrated state); 7 newest integrated files are new modules with no counterpart in the execution tree.
- Basis numbers: PASS cumulative 7,169 / remaining 22,738 / completed files 38/1,267.
- Method: all PC work windowless via ~/workspace/horizon-pc-setup/ssh-pc.sh (SSH session 0 only; no schtasks /IT, no visible window). Build confirmation only — the exe was NOT launched/run (no startup test, per standing rule).

## 1. Tree state (A:\Project\openfo3-int6)

- Branch: port/int-20261205
- HEAD: 417d80bcb03b6c9fce3ddf5c778576a362474e5e (verified before the build and re-verified after the build — unchanged)
- Tracked working tree: clean (`git status --porcelain --untracked-files=no` returned no entries)
- Untracked (pre-existing, known, ignored): int31-*.txt, int32-*.txt, int33-*.txt, int35-*.txt files and target-int31/, target-int32/, target-int33/, target-int40/, target-int40fin/, target-int41/ directories

## 2. Previous exe preserved

Current exe recorded BEFORE replacing:
- target\release\fo3_viewer.exe — size 10,956,800 bytes, timestamp 2026-12-06 12:49:29
- (older prev on disk before this run: fo3_viewer_prev.exe — 10,956,800 bytes, 2026-12-06 07:00:50)

Preservation copy executed: `Copy-Item target\release\fo3_viewer.exe target\release\fo3_viewer_prev.exe -Force`
- Resulting fo3_viewer_prev.exe: 10,956,800 bytes, timestamp 2026-12-06 12:49:29 (matches the pre-build exe)

## 3. Release build

- Command (in A:\Project\openfo3-int6, tree's own target dir): `cargo build --release -p fo3_viewer`
- Exit status: 0 (success)
- Duration: 19.5 s wall (cargo reported: Finished `release` profile [optimized] target(s) in 19.32s)
- Errors: none. Warnings only (pre-existing style warnings across fo3_esm, fo3_gamebryo_core, fo3_bsa, fo3_navigation, fo3_render, fo3_physics, fo3_viewer — unused imports/variables, deprecated wgpu aliases, dead code, etc.). No code was patched.

## 4. New exe confirmed (NOT run)

- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target location)
- Size: 10,957,312 bytes (+512 bytes vs previous)
- Timestamp: 2026-12-07 16:32:59 (fresh, from this build)
- The exe was not launched; build confirmation only.

## Result

EXE-35 milestone build: SUCCESS. New fo3_viewer.exe is in place at the shortcut target; the previous exe is preserved as fo3_viewer_prev.exe.
