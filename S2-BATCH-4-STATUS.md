# S2-BATCH-4 STATUS — PC build/test-only batch (NEW PROTOCOL, 2026-12-05)

Lane: S2-BATCH-4 (one PC slot = slot 2 of 3 parallel batch slots;
items run sequentially inside the slot; NO code fixes). All items had
independent re-audit PASS and VM cargo-check PASS already on record;
this lane ran only the scoped cargo check+test at each item's fixed
HEAD and flipped rows on pass. No commits, no pushes.
CARGO_BUILD_JOBS=5 (3 slots x 5 = 15 <= 16 threads), cargo =
C:\Users\metal\.cargo\bin\cargo.exe, private CARGO_TARGET_DIR per
worktree on A:. Runner script (ASCII-only):
A:\Project\openfo3-re\staging\s2-batch4.ps1 (SHA-256 b38ea893...,
verified identical on PC after scp); full log:
A:\Project\openfo3-re\staging\s2-batch4-log.txt.
First launch attempt failed on shell parsing (a stray ';' joined the
script path in the SSH command; nothing ran, no log created) and was
relaunched cleanly — recorded here for completeness.

## Overnight telemetry
- BEFORE first build (2026-12-05 00:59:27 JST):
  - Physical memory used: 27.8 %
  - Commit charge: 12,874,493,952 / 35,352,170,496 bytes
  - GPU (nvidia-smi): temp 39.29, power [N/A], util 0 %,
    memory 1061 / 8188 MiB
  - Disk free: A: 104.89 GB / C: 32.63 GB — both >= 30 GB floor, OK.
- MID-batch 1 (after ANIMCTL, 01:00:39 JST):
  - Memory used 34.6 %; commit 15,441,727,488 bytes
  - GPU temp 40.79, util 0 %, memory 1061 / 8188 MiB
  - Disk free: A: 104.34 GB / C: 32.63 GB
- MID-batch 2 (after SHADOWSCENE, 01:00:55 JST):
  - Memory used 34.7 %; commit 15,186,288,640 bytes
  - GPU temp 41.10, util 0 %, memory 1061 / 8188 MiB
  - Disk free: A: 103.61 GB / C: 32.63 GB
- AFTER (01:01:37 JST): memory 29.5 %, commit 13,204,656,128 bytes,
  GPU temp 40.02, disk A: 103.11 GB / C: 32.63 GB.
- No instability signs during the batch (no WHEA / driver reset /
  odd job death). No ANOMALY. Slot-2 stagger honoured: 60 s sleep
  after telemetry/HEAD verification, before the first build.

## HEAD verification (all clean, before builds)
- w21 HEAD=f5705c028634073b443047adeafb784b74c4b106 (f5705c0), 0 status entries.
- w25 HEAD=88fa58e9799d518267f9af2f992fcba1225e3485 (88fa58e), 0 status entries.
- w06 HEAD=8803869932b6ffc1d1f29e3966b6455992357ee4 (8803869), 0 status entries.

## Results

1. **ANIMCTL — PASS, flipped.** w21 @ f5705c0,
   CARGO_TARGET_DIR=A:\tmp\s2t-w21.
   `cargo check -p fo3_render` exit 0.
   `cargo test -p fo3_render` exit 0 — 42 passed / 0 failed /
   1 ignored (41 unit + 1 integration; doc-tests 0 passed / 1 ignored).
   Scope flipped per S2-V-ANIMCTL-STATUS.md + S2-RA-ANIMCTL-R-STATUS.md:
   nigeommorphercontroller.cpp 36 rows (1 divergent + 35 missing) +
   nicontrollermanager.cpp 36 rows (1 divergent + 35 missing) = 72 rows.
   Re-audit PASS: S2-RA-ANIMCTL-R (quadrature constants bit-exact,
   completing S2-V-ANIMCTL's element PASS); VM check PASS:
   S2-CK-BATCH-C. (Lane-disclosed modelled seam items remain as
   recorded in S2-V-ANIMCTL-STATUS.md.)

2. **SHADOWSCENE — PASS, flipped.** w25 @ 88fa58e,
   CARGO_TARGET_DIR=A:\tmp\s2t-w25.
   `cargo check -p fo3_render` exit 0.
   `cargo test -p fo3_render` exit 0 — 42 passed / 0 failed /
   1 ignored (41 unit + 1 integration; doc-tests 0 passed / 1 ignored).
   Scope flipped per S2-V-SHADOWSCENE-STATUS.md +
   S2-RA-SHADOWSCENE-R-STATUS.md: shadowscenenode.cpp 54 missing
   rows = 54 rows (incl. blend row 00ae2550, element-exact after
   FIX1). Re-audit PASS: S2-RA-SHADOWSCENE-R (scoped to FIX1
   88fa58e; the other 53/54 PASS findings of S2-V-SHADOWSCENE
   stand); VM check PASS: S2-CK-BATCH-A. (Modelled/unproven items
   remain disclosed as recorded in S2-V-SHADOWSCENE-STATUS.md.)

3. **DAMAGE — PASS, flipped.** w06 @ 8803869,
   CARGO_TARGET_DIR=A:\tmp\s2t-w06.
   `cargo check -p fo3_combat` exit 0.
   `cargo test -p fo3_combat` exit 0 (full suite, per brief) —
   31 passed / 0 failed / 0 ignored (28 lib + 3 integration incl.
   the ported golden tests; doc-tests 0). The Phase-7 stale-golden
   compile block recorded in S2-V-DAMAGE-STATUS.md is gone.
   Scope flipped per S2-V-DAMAGE-STATUS.md + S2-RA-DAMAGE-R-STATUS.md:
   the 4 S011 rows 00583cb0 (expected_damage) / 00582c90 (gun
   spread) / 005830a0 (VATS chance) / 00582b90 (arm usability)
   = 4 rows. Re-audit PASS: S2-RA-DAMAGE-R (GOLDENFIX scoped) on
   top of S2-V-DAMAGE's code re-audit PASS; VM check PASS
   (--all-targets): S2-CK-BATCH-G.

## Summary
- 3/3 items PASS; 130 rows flipped to verified-PASS in
  STEP2-STATUS.md (ANIMCTL 72 + SHADOWSCENE 54 + DAMAGE 4).
  Step-2 total at flip time: 475 -> 605 rows (the ledger had been
  concurrently advanced by the BATCH-3/6/7 lanes from the 187 rows
  standing when this lane was briefed; this lane's +130 was applied
  on top of the current 475, preserving the recorded chain
  403 -> 423 -> 475 -> 605).
- No failures, no code changes, no commits, no pushes by this lane.
- S2-BATCH-4 done; PC slot released.
