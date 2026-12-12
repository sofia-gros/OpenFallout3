# S2-EXE-33 STATUS — milestone exe build

- Started: 2026-12-06 06:59 JST
- Target tree: A:\Project\openfo3-int6 @ 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (branch port/int-20261205)
- Contained accounting (briefed, coordinator-corrected after INT-39 found N4-C already integrated; recount lane verifying in parallel): INT-credited 5,682 / presence-verified 5,898
- HEAD verified before build: 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c, branch port/int-20261205, tracked tree clean (git status showed only untracked ?? lane scratch: int31/int32/int33/int35 *.txt, target-int31/32/33/ — no tracked modifications)
- Disk before: A: 84,130,836,480 bytes free / C: 35,082,399,744 bytes free — both above 30 GB floor
- Old exe (EXE-32): size 10,956,800, SHA-256 64BF39A278C016C5611B77E604B8C4FFFC96618F01AA537196AF769EEAB91E5A, mtime 2026-12-06 06:33:28 JST (UTC 2026-12-05 21:33:28) — matches EXE-32 record exactly
- Preserved fo3_viewer_prev.exe BEFORE build: size 10,956,800, SHA-256 64BF39A278C016C5611B77E604B8C4FFFC96618F01AA537196AF769EEAB91E5A (EXE-32 exe) — re-verified unchanged after build
- Build: cargo build --release -p fo3_viewer via direct ssh PowerShell invocation (sole heavy build on PC, windowless), EXIT=0, "Finished release profile [optimized] in 45.77s" (52 warnings, no errors), wall duration 48s incl. ssh. Logs: A:\tmp\exe33-build.out.log / A:\tmp\exe33-build.err.log on PC
- New exe deployed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe (cargo output path == deployment path): size 10,956,800 bytes, SHA-256 8927C6A1E5E8EEE13F43ABB2B8CE6E44D5493A605E62AB1790366EC57B308DEF, mtime 2026-12-06 07:00:50 JST (UTC 2026-12-05 22:00:50)
- Post-build re-verification: HEAD still 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c, branch port/int-20261205, tracked tree clean, prev exe hash unchanged
- Disk after: A: 84,098,195,456 bytes free / C: 35,080,286,208 bytes free — both above 30 GB floor
- Exe NOT launched (build-verified only). Nothing pushed. STEP2-STATUS.md / ledgers NOT edited (coordinator records landing).
- DONE
