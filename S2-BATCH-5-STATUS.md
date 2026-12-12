# S2-BATCH-5 status — PC build/test-only batch (slot 3)

Lane: S2-BATCH-5 (PC build/test ONLY, no code fixes, no commits, no pushes).
Start stagger: waited 120 s before the first build (slot-3 power-spike discipline).
CARGO_BUILD_JOBS=5 (3 slots x 5 = 15 <= 16 threads). cargo =
C:\Users\metal\.cargo\bin\cargo.exe. Private CARGO_TARGET_DIR per worktree
(A:\tmp\s2t-wNN). Scripts staged ASCII-only in A:\Project\openfo3-re\staging
(tele-batch5.ps1, batch5.ps1; full log batch5-log.txt on the PC).

State: **DONE 2026-12-05 — 3/3 PASS, 141 rows flipped to verified-PASS; slot released.**

## Telemetry (overnight safety mode)

- BEFORE first build (2026-12-05 ~01:00 JST): memory used 28%,
  commit 12,954,071,040 / 35,352,170,496 bytes, GPU temp 39.29 C /
  util 0% / 1061 MiB (nvidia-smi), disk A: 104.89 GB free /
  C: 32.63 GB free (floor 30 GB each — OK). No anomaly.
- SECOND sample (after the batch): memory used 27.6%,
  commit 12,815,912,960 / 35,352,170,496 bytes, GPU temp 38.37 C /
  util 0% / 1061 MiB, disk A: 102.92 GB free / C: 32.63 GB free.
  No anomaly; no WHEA / driver reset / odd job death observed.

## Per-item results

### 1. TESCORE — A:\Project\openfo3-s2-w14 @ 1b77ea7, crate fo3_esm — PASS

- HEAD verified 1b77ea779f152e7da286ac0bef2e2df4ef517dc0, tree CLEAN.
- CARGO_TARGET_DIR=A:\tmp\s2t-w14.
- `cargo check -p fo3_esm` — exit 0.
- `cargo test -p fo3_esm` — exit 0: **117 passed / 0 failed / 0 ignored**
  (80 lib + 9 + 1 + 6 + 8 + 5 + 6 + 2 + 0 doc).
- Flip: **65 rows** — the 66 covered rows of S2-V-TESCORE (TESCORE 26 +
  TESCOMP 38 + S002 0043bd80/0043bd30), every row individually
  element-proven in S2-V-TESCORE-STATUS.md + S2-RA-TESCORE-R-STATUS.md
  (re-audit PASS; VM check PASS --all-targets in S2-CK-BATCH-H-STATUS.md).
- **HARD EXCLUSION honoured: row 00449210 (open_file tail) NOT flipped —
  OPEN OWNER ARBITRATION (Arbitration A in S2-RA-TESCORE-R).**
  Diagnostic items 00447d60 / 0044ab80 remain as recorded in the
  re-audit (blocked on the diagnostics-sink decision).

### 2. HKPWORLD — A:\Project\openfo3-s2-w18 @ 1f0d843, crate fo3_physics — PASS

- HEAD verified 1f0d843c80900eb9711351aa51ac1e6e4f63da55, tree CLEAN.
- CARGO_TARGET_DIR=A:\tmp\s2t-w18.
- `cargo check -p fo3_physics` — exit 0.
- `cargo test -p fo3_physics` — exit 0: **14 passed / 0 failed / 0 ignored**
  (13 + 1 + 0 doc).
- Flip: **61 scoped rows** — hkpworld.cpp (ledger-G294) implemented-row
  disposition per S2-W2-HKPWORLD-STATUS.md: 3 divergent + 52 missing
  implemented + 3 data-divergent + 3 gap rows (00c67aa0 /
  bhkWorld::StepSimulation / 00c6d3f0), all element-audited in
  S2-V-HKPWORLD-STATUS.md + scoped re-audit PASS S2-RA-HKPWORLD-R-STATUS.md;
  VM check PASS in S2-CK-BATCH-A-STATUS.md. Disclosed modelled items
  remain as recorded in S2-W2-HKPWORLD-STATUS.md.
- NOT flipped (stay pending / out of scope as recorded): the 11
  not-implemented/forwarder missing rows (009029c0, 00908890, 0091c220,
  009021e0, 00909a60, 0091a520, 0073b010, 00902340, 00902350, 009023c0,
  009023d0), the modelled 006f7750 row, and the 9 modernization rows.

### 3. NIAVOBJECT — A:\Project\openfo3-s2-w16 @ f6a3315, crates fo3_gamebryo_core + fo3_nif — PASS

- HEAD verified f6a33150653800a25f900bc6b466ae401fbf7e0e, tree CLEAN.
- CARGO_TARGET_DIR=A:\tmp\s2t-w16.
- `cargo check -p fo3_gamebryo_core` — exit 0;
  `cargo test -p fo3_gamebryo_core` — exit 0: **20 passed / 0 failed / 0 ignored**.
- `cargo check -p fo3_nif` — exit 0;
  `cargo test -p fo3_nif` — exit 0: **7 passed / 0 failed / 0 ignored**.
- Flip: **15 scoped rows** — only the rows individually element-proven in
  S2-V-NIAVOBJECT-STATUS.md + S2-RA-NIAVOBJECT-R-STATUS.md (re-audit PASS;
  VM check PASS in S2-CK-BATCH-F-STATUS.md): divergent 00826d00 /
  00827480 / 0082db60 / 0082e780 + spot-checked missing 008264f0 /
  00826720 / 00826c40 / 00826830 / 0082d750 / 0082daa0 / 0082db90 /
  0082dcf0 / 0082dee0 / 0082e110 / 0082e3b0.
- NOT flipped: the remaining 55 missing rows of niavobject.cpp /
  ninode.cpp (implemented, but the original re-audit spot-checked only
  the 11 above — they stay pending a fuller re-audit, per the batch
  protocol clarification), and the 3 modernization rows
  (00827200, 0082eae0, 00854c00).

## Totals

- Flips this batch: 65 + 61 + 15 = **141 rows**.
- STEP2-STATUS.md updated: semaphore line (BATCH-5 DONE, slot released),
  PC QUEUE STATE line, per-file entry, totals 605 → **746**.
- No code was fixed, committed or pushed in this lane. No project
  output was flagged.
