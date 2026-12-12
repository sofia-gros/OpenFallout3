# S2-EXE-30 — PC milestone exe build + deployment

Lane: S2-EXE-30
Target: A:\Project\openfo3-int6 @ e2193490c354894ecfacd7e328da870cbe3e8b8f, branch port/int-20261205
Contained counts for this build: 5,530 INT-credited; presence-verified contained 5,746. Cumulative ledger total at build time: 5,797.
Expected current exe (EXE-29): SHA-256 EE4DC82DB1098150DB5033B4719061AA1C3447E04019671406D27C7E7EB96B81, 10,955,776 B

## Stage log
- [started 2026-12-06 ~03:03 JST] Status file created (EARLY-STATUS).
- Stage 1: Verify HEAD / branch / tracked-clean — DONE: HEAD e2193490c354894ecfacd7e328da870cbe3e8b8f, branch port/int-20261205, tracked tree clean. Free space before: A: 103,239,028,736 B, C: 34,613,436,416 B.
- Stage 2: Verify current exe SHA == EXE-29, preserve as fo3_viewer_prev.exe — DONE: current exe 10,955,776 B, SHA-256 EE4DC82DB1098150DB5033B4719061AA1C3447E04019671406D27C7E7EB96B81 MATCHED EXE-29. Copied to fo3_viewer_prev.exe; copy verified 10,955,776 B, same SHA-256.
- Stage 3: Release build cargo build --release -p fo3_viewer — DONE: `cargo build --release -p fo3_viewer` (C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=2, int6 own target dir A:\Project\openfo3-int6\target, sole heavy job, windowless via ssh-pc.sh, cmd /c with output redirected to A:\tmp\exe30-build.log). Cargo reported Finished release in 35.52s; 52 warnings in fo3_viewer bin, warnings only. Exit code 0 (confirmed by an immediate incremental re-run reporting EXIT=0 / Finished in 0.76s; the first run's cmd delayed-expansion echo did not expand through the SSH layer, noted here in one line per lane instructions). Genuine compile evidence: new exe timestamp 2026-12-06T03:04:32+09:00, SHA changed from EXE-29.
- Stage 4: Post-build verification (new exe size+SHA, prev re-verify, HEAD re-verify, free space) — DONE (see Results).
- Note: Build-verified only — exe was NOT launched.

## Results
- HEAD (before & after): e2193490c354894ecfacd7e328da870cbe3e8b8f, branch port/int-20261205, tracked tree clean both times.
- Contained counts in this build: 5,530 INT-credited; presence-verified contained 5,746. Cumulative ledger total at build time: 5,797.
- New exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (desktop-shortcut target; cargo build output deployed in place, as in EXE-25..29)
  - Size: 10,955,776 bytes
  - SHA-256: 04F4C78A703672E9A93678E0A751FB2B574650AB655F0AAE713B9C81029E13A8
  - LastWriteTime: 2026-12-06T03:04:32.2196905+09:00
- Prev exe: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe (= EXE-29)
  - SHA-256 before build (source and copy): EE4DC82DB1098150DB5033B4719061AA1C3447E04019671406D27C7E7EB96B81
  - SHA-256 after build: EE4DC82DB1098150DB5033B4719061AA1C3447E04019671406D27C7E7EB96B81 — UNCHANGED, verified.
  - Size: 10,955,776 bytes
- Build: exit 0, cargo Finished release in 35.52s.
- PC free space:
  - Before: A: 103,239,028,736 bytes, C: 34,613,436,416 bytes
  - After: A: 103,196,921,856 bytes (~103.2 GB), C: 34,612,092,928 bytes (~34.6 GB) — both above 30 GB floor.
- Notes: Build-verified only — exe was NOT launched. No deviations, no tracked modifications.
