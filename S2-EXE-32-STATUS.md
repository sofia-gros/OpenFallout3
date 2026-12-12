# S2-EXE-32 STATUS - milestone exe build

- Started: 2026-12-06 06:31 JST
- Target tree: A:\Project\openfo3-int6 @ a44b4171d0ada0c72832afff09c985578f0c3413 (branch port/int-20261205)
- Contained accounting: INT-credited 5,634 / presence-verified 5,850 (total flips 5,906; N4-series 23 rows and N5-series in-flight rows NOT in this exe)
- Steps: pending verification
- HEAD verified: a44b4171d0ada0c72832afff09c985578f0c3413, branch port/int-20261205, tracked tree clean
- Disk before: A: 87,928,246,272 bytes free (81.89 GB) / C: 35,081,428,992 bytes free (32.67 GB) - both above 30 GB floor
- Old exe (EXE-31): size 10,957,824, SHA-256 727E11DE973F7E9F57B44B3D9AEA262F853AE16E23FD38CE74F539B8CE2BC6E2, mtime 2026-12-06 04:53:44 JST - matches EXE-31 record
- Build: starting (prev preservation is first step inside build script, before cargo overwrites exe)
- Preserved fo3_viewer_prev.exe BEFORE build: size 10,957,824, SHA-256 727E11DE973F7E9F57B44B3D9AEA262F853AE16E23FD38CE74F539B8CE2BC6E2 (EXE-31 exe) - re-verified unchanged after build
- Build: cargo build --release -p fo3_viewer, EXIT=0, "Finished release profile [optimized] in 24.14s" (52 warnings, no errors), script-measured duration 24.22s. Logs: A:\tmp\exe32-build.out.log / exe32-build.err.log on PC
- New exe deployed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe (cargo output path == deployment path): size 10,956,800 bytes, SHA-256 64BF39A278C016C5611B77E604B8C4FFFC96618F01AA537196AF769EEAB91E5A, mtime 2026-12-06 06:33:28 JST
- Post-build re-verification: HEAD still a44b4171d0ada0c72832afff09c985578f0c3413, branch port/int-20261205, tracked tree clean, exe hash matches
- Disk after: A: 87,893,950,464 bytes free (81.86 GB) / C: 35,080,396,800 bytes free (32.67 GB) - both above 30 GB floor
- Exe NOT launched (build-verified only)
- DONE
