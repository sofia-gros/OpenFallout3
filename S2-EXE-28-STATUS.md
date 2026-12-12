# S2-EXE-28 — PC milestone exe build + deployment

Lane: S2-EXE-28
Target: A:\Project\openfo3-int6 @ e72a558a4102af8cbb491180ac34386cbc0fa7f9, branch port/int-20261205
Contained flips in this build: 5,464 (INT-33 confirmed: 5,459 + w72's 5). Total ledger PASS at build time: 5,782 (difference is unintegrated lineages, expected).
Expected current exe (EXE-27): SHA-256 7412C7C3F7D13180A07422A44253DEC45D2BA18A35F552AB3C72F1979F2E0F34

## Stage log
- [started 2026-12-06 ~01:09 JST] Status file created (EARLY-STATUS).
- Stage 1: Verify HEAD / branch / tracked-clean — DONE: HEAD e72a558a4102af8cbb491180ac34386cbc0fa7f9, branch port/int-20261205, tracked tree clean (git status --porcelain --untracked-files=no empty).
- Stage 2: Verify current exe SHA == EXE-27, preserve as fo3_viewer_prev.exe — DONE: current exe before build 10,955,264 bytes, SHA-256 7412C7C3F7D13180A07422A44253DEC45D2BA18A35F552AB3C72F1979F2E0F34 MATCHED EXE-27 expected. Copied to fo3_viewer_prev.exe; copy verified 10,955,264 bytes, same SHA-256.
- Stage 3: Release build cargo build --release -p fo3_viewer (sole heavy job, windowless) — DONE: `cargo build --release -p fo3_viewer` (C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=2, int6 own target dir A:\Project\openfo3-int6\target, sole heavy job, windowless via ssh-pc.sh). Exit code 0. Duration 66.5 s wall (cargo reported Finished release in 1m 03s; 52 warnings in fo3_viewer bin, warnings only). Genuine compile evidence: Compiling fo3_gamebryo_core, fo3_nif, fo3_render, fo3_physics, fo3_navigation, fo3_viewer.
- Stage 4: Post-build verification (new exe size+SHA, prev re-verify, HEAD re-verify, free space) — DONE (see Results).
- Note: Build-verified only — exe was NOT launched.

## Results
- HEAD (before & after): e72a558a4102af8cbb491180ac34386cbc0fa7f9, branch port/int-20261205, tracked tree clean both times.
- Contained flips in this build: 5,464 (INT-33 confirmed: 5,459 + w72's 5). Total ledger PASS at build time: 5,782.
- New exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (desktop-shortcut target; cargo build output deployed in place, as in EXE-25/26/27)
  - Size: 10,955,264 bytes
  - SHA-256: D33F06AF80131EFE1366AC81C731DCB7D3829D26C7770959A58F47E778C2B688
- Prev exe: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe (= EXE-27)
  - SHA-256 before build (source and copy): 7412C7C3F7D13180A07422A44253DEC45D2BA18A35F552AB3C72F1979F2E0F34
  - SHA-256 after build: 7412C7C3F7D13180A07422A44253DEC45D2BA18A35F552AB3C72F1979F2E0F34 — UNCHANGED, verified.
  - Size: 10,955,264 bytes
- Build: exit 0, 66.5 s wall / 1m 03s cargo. No telemetry anomaly observed.
- PC free space:
  - Before: A: 105,416,523,776 bytes, C: 34,873,057,280 bytes
  - After: A: 105,358,602,240 bytes (~105.4 GB), C: 34,871,676,928 bytes (~34.9 GB) — both above 30 GB floor.
- Notes: Build-verified only — exe was NOT launched. No deviations, no tracked modifications, no approval issues.
