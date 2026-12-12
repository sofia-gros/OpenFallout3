# S2-EXE-27 — PC milestone exe build + deployment

Lane: S2-EXE-27
Target: A:\Project\openfo3-int6 @ b373511146331af3c3f9fe3a118abb5e2af7fd31, branch port/int-20261205
Contained verified-PASS: 5,459 (INT-32 confirmed)
Expected prev exe (EXE-26): 10,955,264 bytes, SHA-256 F5121DEF2046D6E92BA655ECA7923963303BF5CF118739551D3C91317290E027

## Stage log
- [started 2026-12-06 ~00:46 JST] Status file created.
- Stage 1: Verify HEAD / branch / tracked-clean — DONE: HEAD b373511146331af3c3f9fe3a118abb5e2af7fd31, branch port/int-20261205, tracked tree clean (git status --porcelain --untracked-files=no empty), verified both before and after build.
- Stage 2: Verify current exe SHA, preserve — DONE: current exe before build 10,955,264 bytes, SHA-256 F5121DEF2046D6E92BA655ECA7923963303BF5CF118739551D3C91317290E027 MATCHED EXE-26 expected (no stop condition). Copied to fo3_viewer_prev.exe; copy verified 10,955,264 bytes, same SHA-256.
- Stage 3: Build — DONE: `cargo build --release -p fo3_viewer` (C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=2, int6 own target dir, sole heavy job, windowless via ssh-pc.sh). Exit code 0. Duration 60.1 s wall (cargo reported Finished release in 59.89 s; 52 warnings).
- Stage 4: Post-build verification — DONE (see Results).

## Results
- HEAD (before & after): b373511146331af3c3f9fe3a118abb5e2af7fd31, branch port/int-20261205, tracked tree clean both times.
- Contained verified-PASS at this HEAD: 5,459
- New exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
  - Size: 10,955,264 bytes (coincidentally same size as EXE-26; SHA differs, confirming a new binary)
  - SHA-256: 7412C7C3F7D13180A07422A44253DEC45D2BA18A35F552AB3C72F1979F2E0F34
- Prev exe: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe (= EXE-26)
  - SHA-256 before build (source and copy): F5121DEF2046D6E92BA655ECA7923963303BF5CF118739551D3C91317290E027
  - SHA-256 after build: F5121DEF2046D6E92BA655ECA7923963303BF5CF118739551D3C91317290E027 — UNCHANGED, verified.
  - Size: 10,955,264 bytes
- Build: exit 0, 60.1 s
- PC free space:
  - Before: A: 112,691,843,072 bytes (~105.0 GiB), C: 34,865,475,584 bytes (~32.5 GiB)
  - After: A: 112,691,650,560 bytes (~105.0 GiB), C: 34,870,956,032 bytes (~32.5 GiB) — both above 30 GB floor.
- Notes: Build-verified only — exe was NOT launched. No deviations, no tracked modifications, no approval issues.
