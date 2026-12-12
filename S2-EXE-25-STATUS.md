# S2-EXE-25 STATUS — PC exe milestone lane (fo3_viewer release build, int6 @ ef78ff4)

- Started: 2026-12-05 23:34 JST (label from parent handoff; VM date 2026-12-05 14:34 UTC)
- Target HEAD: ef78ff4d69ce22d07aa782f6fdbbe59c89181615 (branch port/int-20261205, A:\Project\openfo3-int6)
- Contained verified-PASS to record: 5,436
- Previous exe (EXE-24): 10,955,264 bytes, SHA-256 F437245872DA4E5437FA1FAAE6EE188F8F385B8E87F9E01F450C66317FE04864, contained 5,381

## Stages
- [x] Status file written
- [x] HEAD verified == ef78ff4d69ce22d07aa782f6fdbbe59c89181615, branch port/int-20261205, tree clean (porcelain empty)
- [x] Backup fo3_viewer_prev.exe hash-verified == EXE-24 (before build): 10,955,264 bytes, SHA-256 F437245872DA4E5437FA1FAAE6EE188F8F385B8E87F9E01F450C66317FE04864
- [x] Release build (cargo build --release, CARGO_BUILD_JOBS=2): PASS, exit 0, Finished release profile in 58.47s (warnings only)
- [x] Deploy + record size / SHA-256: cargo output is the shortcut target itself — A:\Project\openfo3-int6\target\release\fo3_viewer.exe = 10,955,264 bytes, SHA-256 D783C7143AF6F916D5EF305A2D7D4B4AA58C07475E2D1E837121A906E934E8C1, contained verified-PASS 5,436
- [x] Backup hash re-verified (after deployment): fo3_viewer_prev.exe = 10,955,264 bytes, SHA-256 F437245872DA4E5437FA1FAAE6EE188F8F385B8E87F9E01F450C66317FE04864 == EXE-24
- [x] STEP2-STATUS.md milestone entry appended
- [x] Telemetry (A:/C: free space) recorded: A: 114.09 GB free, C: 32.48 GB free (both above the 30 GB floor)

## Result: PASS
- EXE-25: deployed 2026-12-05 23:36 JST, int6 @ ef78ff4d69ce22d07aa782f6fdbbe59c89181615, contained verified-PASS 5,436, 10,955,264 bytes, SHA-256 D783C7143AF6F916D5EF305A2D7D4B4AA58C07475E2D1E837121A906E934E8C1; prev = EXE-24 verified before and after.
- Post-build HEAD re-check: still ef78ff4, tree clean.

## Log
- Lane started 2026-12-05 23:34 JST.
- HEAD verified immediately before build: ef78ff4d69ce22d07aa782f6fdbbe59c89181615, branch port/int-20261205, porcelain empty.
- Backup taken and hash-verified == EXE-24 before build; re-verified after deployment.
- Build: cargo build --release -p fo3_viewer, CARGO_BUILD_JOBS=2, exit 0 in 58.47s.
