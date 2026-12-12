# S2-EXE-29 — PC milestone exe build + deployment

Lane: S2-EXE-29
Target: A:\Project\openfo3-int6 @ ac24495b532fdc39639610b6811e0188226bea59, branch port/int-20261205
Contained flips in this build: 5,524 INT-credited (5,464 + 60); presence-verified contained 5,740. Total ledger PASS at build time: 5,788.
Expected current exe (EXE-28): SHA-256 D33F06AF80131EFE1366AC81C731DCB7D3829D26C7770959A58F47E778C2B688

## Stage log
- [started 2026-12-06 ~02:18 JST] Status file created (EARLY-STATUS).
- Stage 1: Verify HEAD / branch / tracked-clean — DONE: HEAD ac24495b532fdc39639610b6811e0188226bea59, branch port/int-20261205, tracked tree clean (git status --porcelain --untracked-files=no empty).
- Stage 2: Verify current exe SHA == EXE-28, preserve as fo3_viewer_prev.exe — DONE: current exe before build 10,955,264 bytes, SHA-256 D33F06AF80131EFE1366AC81C731DCB7D3829D26C7770959A58F47E778C2B688 MATCHED EXE-28 expected. Copied to fo3_viewer_prev.exe; copy verified 10,955,264 bytes, same SHA-256.
- Stage 3: Release build cargo build --release -p fo3_viewer (sole heavy job, windowless) — DONE: `cargo build --release -p fo3_viewer` (C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=2, int6 own target dir A:\Project\openfo3-int6\target, sole heavy job, windowless via ssh-pc.sh). Exit code 0. Cargo reported Finished release in 1m 02s; 52 warnings in fo3_viewer bin, warnings only. Genuine compile evidence: new exe timestamp 2026-12-06T02:20:40+09:00, size changed 10,955,264 -> 10,955,776 bytes, SHA changed.
- Stage 4: Post-build verification (new exe size+SHA, prev re-verify, HEAD re-verify, free space) — DONE (see Results).
- Note: Build-verified only — exe was NOT launched.

## Results
- HEAD (before & after): ac24495b532fdc39639610b6811e0188226bea59, branch port/int-20261205, tracked tree clean both times.
- Contained flips in this build: 5,524 INT-credited (headline, as previous EXE records); presence-verified contained 5,740. Total ledger PASS at build time: 5,788.
- New exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (desktop-shortcut target; cargo build output deployed in place, as in EXE-25..28)
  - Size: 10,955,776 bytes
  - SHA-256: EE4DC82DB1098150DB5033B4719061AA1C3447E04019671406D27C7E7EB96B81
  - LastWriteTime: 2026-12-06T02:20:40.6777665+09:00
- Prev exe: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe (= EXE-28)
  - SHA-256 before build (source and copy): D33F06AF80131EFE1366AC81C731DCB7D3829D26C7770959A58F47E778C2B688
  - SHA-256 after build: D33F06AF80131EFE1366AC81C731DCB7D3829D26C7770959A58F47E778C2B688 — UNCHANGED, verified.
  - Size: 10,955,264 bytes
- Build: exit 0, cargo Finished release in 1m 02s. No telemetry anomaly observed (post-build free RAM ~23.2 GB of 32 GB).
- PC free space:
  - Before: A: 108,863,475,712 bytes, C: 34,612,953,088 bytes
  - After: A: 108,863,160,320 bytes (~108.9 GB), C: 34,611,294,208 bytes (~34.6 GB) — both above 30 GB floor.
- Notes: Build-verified only — exe was NOT launched. No deviations, no tracked modifications, no approval issues.
