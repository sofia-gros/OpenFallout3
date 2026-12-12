# S2-BATCH-1 STATUS — PC build/test-only batch (NEW PROTOCOL, 2026-12-05)

Lane: S2-BATCH-1 (one PC slot, items run sequentially, no code fixes).
All items had independent re-audit PASS already on record; this lane ran
only the scoped cargo check+test at each item's fixed HEAD and flipped
rows on pass.

## Overnight telemetry (sampled BEFORE first build, 2026-12-05 ~00:41 JST)
- Physical memory used: 28.1 % (total 32,690 MB)
- Commit charge: 12,936,716,288 / 35,352,170,496 bytes (~36.6 %)
- GPU (nvidia-smi): temp 37.98 (as returned), power [N/A], util 0 %,
  memory 1061 / 8188 MiB
- Disk free: A: 106.01 GB / C: 32.63 GB — both >= 30 GB floor, OK to proceed.
- No instability signs during the batch (no driver reset / WHEA / odd job
  death). No ANOMALY.

## HEAD verification (all clean, before builds)
- w30 HEAD=cfe59d4, w20 HEAD=16ae7d7, w22 HEAD=12e318e, w23 HEAD=b835b87
  — all match the brief, git status clean (0 entries).

## Results (CARGO_BUILD_JOBS=6, cargo = C:\Users\metal\.cargo\bin\cargo.exe)

1. **IMGCONVERT — PASS, flipped.** w30 @ cfe59d4, CARGO_TARGET_DIR=A:\tmp\s2t-w30.
   `cargo check -p fo3_render` exit 0.
   `cargo test -p fo3_render` exit 0 — 42 passed / 0 failed / 1 ignored
   (41 unit + 1 shadow_stability; doc-tests 0 passed / 1 ignored).
   Scope flipped per S2-V-IMGCONVERT-STATUS.md: ledger-G067 rows —
   nidevimageconverter.cpp 31 missing + niddsreader.cpp 20 missing +
   1 divergent = 52 rows. (Lane-disclosed unproven items remain as
   recorded in S2-V-IMGCONVERT-STATUS.md.)

2. **IMAGESPACE — PASS, flipped.** w20 @ 16ae7d7, CARGO_TARGET_DIR=A:\tmp\s2t-w20.
   `cargo check -p fo3_render` exit 0.
   `cargo test -p fo3_render` exit 0 — 54 passed / 0 failed / 1 ignored
   (53 unit + 1 shadow_stability; doc-tests 0 passed / 1 ignored).
   Scope flipped per S2-V-IMAGESPACE-STATUS.md: imagespacemanager.cpp
   50 rows (13 divergent + 37 missing) + 1 defaults data row = 51 rows.

3. **BHKRIGID — PASS, flipped.** w22 @ 12e318e, CARGO_TARGET_DIR=A:\tmp\s2t-w22.
   `cargo check -p fo3_physics` exit 0 (scope per S2-W2-BHKRIGID-FIX2-STATUS.md:
   fo3_physics only).
   `cargo test -p fo3_physics` exit 0 — 4 passed / 0 failed / 0 ignored
   (3 unit + 1 cell_unload; doc-tests 0).
   Scope flipped per S2-V-BHKRIGID-STATUS.md: bhkrigidbody.cpp 18 rows +
   nibsplinebasis.cpp divergent row 008cbd70 + G004 hkRigidBodyInfo
   layout row = 20 rows. (The 7 nibsplinebasisdata.cpp rows were out of
   that verification lane's scope and are NOT flipped.)

4. **TESOBJREFR — PASS, flipped.** w23 @ b835b87, CARGO_TARGET_DIR=A:\tmp\s2t-w23.
   `cargo check -p fo3_physics` exit 0.
   `cargo test -p fo3_physics` exit 0 — 4 passed / 0 failed / 0 ignored
   (3 unit + 1 cell_unload; doc-tests 0).
   Scope flipped per S2-V-TESOBJREFR-STATUS.md: all 38 rows
   (tesobjectrefr_o2_variant 33 + nood_variant 3 + tesobjectrefr.cpp 1 +
   tesobjectcell_o2_variant 1).

## Summary
- 4/4 items PASS; 161 rows flipped to verified-PASS in STEP2-STATUS.md
  (52 + 51 + 20 + 38). Step-2 total: 36 -> 197 rows.
- No failures, no code changes, no commits, no pushes by this lane.
- S2-BATCH-1 done; PC slot released.

## CORRECTION (rule-guard 2026-12-05 00:49 JST) — 90 of the 161 flips REVERTED
- **TESOBJREFR (38 rows) REVERTED to pending**: flipped on build/test
  alone; no independent re-audit existed for the FIX2 code shape
  (b835b87, Fn -> callback/with-accessor). Flips again only after a
  fresh independent element re-audit of the FIX2 shape PLUS build/test.
  **RESOLVED 2026-12-05: S2-RA-TESOBJREFR-FIX2 = PASS on the FIX2
  shape; combined with this batch's build/test PASS for the exact
  HEAD, the 38 rows are RE-FLIPPED in STEP2-STATUS.md.**
- **IMGCONVERT (52 rows) REVERTED to pending**: flipped even though
  S2-V-IMGCONVERT-STATUS.md records unproven / not-element-proven
  items. Flips again only when every element is proven by re-audit.
- Standing BATCH-1 flips: IMAGESPACE 51 + BHKRIGID 20 = 71 rows.
- The build/test results above are genuine and stand as records; the
  error was flipping without the full charter conditions. Batch
  protocol clarified in STEP2-STATUS.md (batching = build/test only;
  per-item independent re-audit mandatory before any flip; never flip
  rows whose verification record contains unproven items).
