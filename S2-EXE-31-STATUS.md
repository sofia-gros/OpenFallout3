# S2-EXE-31 STATUS — milestone exe build

- Started: 2026-12-06 04:52 JST
- Target tree: A:\Project\openfo3-int6 @ 83a63152d3323f6b1ad7fd2e76e7e0a6cb9f4f86 (branch port/int-20261205)
- Contained verified total: INT-credited 5,580 / presence-verified 5,796 (total flips 5,842 at build time)
- Precedent: EXE-30 (old exe SHA-256 expected 04F4C78A703672E9A93678E0A751FB2B574650AB655F0AAE713B9C81029E13A8)
- Steps: pending
- HEAD verified: 83a63152d3323f6b1ad7fd2e76e7e0a6cb9f4f86, branch port/int-20261205, tracked tree clean (untracked lane scratch files only)
- Disk before: A: 88.77 GB / C: 32.91 GB (both above 30 GB floor)
- Old exe: size 10,955,776, SHA-256 04F4C78A703672E9A93678E0A751FB2B574650AB655F0AAE713B9C81029E13A8 == EXE-30 record ✓
- Preserved fo3_viewer_prev.exe: SHA-256 04F4C78A703672E9A93678E0A751FB2B574650AB655F0AAE713B9C81029E13A8 ✓
- Build: running
- Build: cargo build --release -p fo3_viewer, EXIT=0, "Finished release profile [optimized] in 30.00s" (52 warnings, no errors). Log: A:\Project\openfo3-int6\exe31-build.log
- New exe deployed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe (cargo output path == deployment path): size 10,957,824 bytes, SHA-256 727E11DE973F7E9F57B44B3D9AEA262F853AE16E23FD38CE74F539B8CE2BC6E2, mtime 2026-12-06 04:53:44 JST
- fo3_viewer_prev.exe re-verified after build: 04F4C78A703672E9A93678E0A751FB2B574650AB655F0AAE713B9C81029E13A8 ✓
- Disk after: A: 88.73 GB / C: 32.92 GB (both above 30 GB floor)
- Exe NOT launched (build-verified only)
- DONE
