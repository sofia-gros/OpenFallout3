# S2-EXE-26 — PC milestone exe build + deployment

- Lane: S2-EXE-26
- Started: 2026-12-06 00:15 JST
- Target: A:\Project\openfo3-int6 @ 31ec5b8188b5dd20ceebcb710fdfdaef8437d621, branch port/int-20261205
- Contained verified-PASS at HEAD: 5,441 (INT-31 confirmed)
- Expected prev exe: 10,955,264 bytes, SHA-256 D783C7143AF6F916D5EF305A2D7D4B4AA58C07475E2D1E837121A906E934E8C1

## Stage log
- [x] Status file created (EARLY-STATUS)
- [x] Verify HEAD / branch / clean tree — HEAD 31ec5b8188b5dd20ceebcb710fdfdaef8437d621 ✓, branch port/int-20261205 ✓, tracked tree clean (no modified/staged tracked files). Note: untracked items present only: int31-base-combat-names.txt, int31-base-core-names.txt, int31-m1-core-names.txt, int31-m2-combat-names.txt, int31-m2-core-names.txt, target-int31/ (INT-31 leftovers, not tracked changes).
- [x] Verify current fo3_viewer.exe SHA-256 == EXE-25 value — size 10,955,264 ✓, SHA-256 D783C7143AF6F916D5EF305A2D7D4B4AA58C07475E2D1E837121A906E934E8C1 ✓
- [x] Copy to fo3_viewer_prev.exe and verify copy SHA-256 — copy size 10,955,264, SHA-256 D783C7143AF6F916D5EF305A2D7D4B4AA58C07475E2D1E837121A906E934E8C1 ✓ (matches EXE-25)
- [x] Build: cargo build --release -p fo3_viewer (CARGO_BUILD_JOBS=2) — exit code 0, duration 59.2 s (cargo: Finished release in 59.02s; 52 warnings in fo3_viewer bin, warnings only)
- [x] Verify new exe size + SHA-256; re-verify prev SHA-256 after build
- [x] Re-verify HEAD + clean tree after build; PC free space A:/C:

## Results — COMPLETE
- HEAD: 31ec5b8188b5dd20ceebcb710fdfdaef8437d621 (branch port/int-20261205), verified before and after build
- Tracked tree: clean before and after (no modified/staged tracked files). Untracked only, unchanged before/after: int31-base-combat-names.txt, int31-base-core-names.txt, int31-m1-core-names.txt, int31-m2-combat-names.txt, int31-m2-core-names.txt, target-int31/
- Contained verified-PASS at this HEAD: 5,441 (INT-31 confirmed, per assignment)
- Prev exe (fo3_viewer_prev.exe): preserved BEFORE build from EXE-25 exe; size 10,955,264; SHA-256 D783C7143AF6F916D5EF305A2D7D4B4AA58C07475E2D1E837121A906E934E8C1 — verified before build (source and copy) AND re-verified AFTER build (still D783C714..., size 10,955,264) ✓
- New exe (fo3_viewer.exe, deployed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe): size 10,955,264 bytes; SHA-256 F5121DEF2046D6E92BA655ECA7923963303BF5CF118739551D3C91317290E027
  - Note: same byte size as EXE-25 but different SHA-256 — binary content differs.
- Build: cargo build --release -p fo3_viewer, CARGO_BUILD_JOBS=2, cargo at C:\Users\metal\.cargo\bin\cargo.exe, int6 own target dir; exit 0; duration 59.2 s
- PC free space after build: A: 117,313,081,344 bytes (109.26 GB), C: 34,874,122,240 bytes (32.48 GB) — both above 30 GB floor (C: margin ~2.48 GB)
- Telemetry: no anomaly observed cheaply; free physical memory 21.89 GB / 31.92 GB total after build. No heavy diagnostics run.
- Exe NOT launched (build-verified only).

## Notes
- Build-verified only — do NOT launch the exe.
- PC work windowless only via ssh-pc.sh; no schtasks.
