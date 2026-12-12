# S2-BATCH-12 STATUS — PC build/test-only batch (slot: NIAVOBJECT FIX2)

Lane: S2-BATCH-12-NIAVOBJECT-FIX2 (PC build/test only; NO code changes,
no re-audit, no commits, no pushes). CARGO_BUILD_JOBS=5, cargo =
C:\Users\metal\.cargo\bin\cargo.exe, private CARGO_TARGET_DIR=
A:\tmp\s2t-w16. Script staged ASCII-only at
A:\Project\openfo3-re\staging\s2-batch12-run.ps1 (SHA-256
9d5b454e0134c36c9551e5afad6f87c522a02edbf946e3371f053f85d44e3713,
verified identical on PC); main log
A:\Project\openfo3-re\staging\s2-batch12-log.txt; per-crate logs
s2-batch12-check-fo3_gamebryo_core.log /
s2-batch12-test-fo3_gamebryo_core.log in the same staging folder.

## Telemetry (overnight safety mode)

- BEFORE first build: memory used 27.2%, commit charge
  12,834,504,704 / 35,352,170,496 bytes, GPU temp 37.04 C / power
  [N/A] / util 0% / 1061 MiB, disk A: 102.57 GB / C: 32.63 GB
  (floor 30 GB each — OK).
- MID-batch (after check, before test): memory used 27.3%, commit
  12,840,574,976 bytes, GPU temp 37.04 C / util 0% / 1061 MiB,
  disk A: 102.57 GB / C: 32.63 GB.
- END: memory used 27.4%, commit 12,885,323,776 bytes, GPU temp
  37.06 C / util 4% / 1061 MiB, disk A: 102.57 GB / C: 32.63 GB.
- No ANOMALY (no WHEA / driver reset / odd job death observed).
  Concurrent S2-BATCH-11 (INI, own slot/target dir) was not disturbed.

## Item — NIAVOBJECT FIX2 (w16 @ d19e91c, crate fo3_gamebryo_core)

- HEAD verified: d19e91caf2b4e5309a98a2da20dffa8465dc6d13, branch
  port/s2-w16, tree clean (git status --porcelain = 0 entries).
- Records on file before this run: scoped re-audit PASS
  S2-RA-NIAVOBJECT-FIX2 (00826550 PASS, 0082e990 PASS, side effect
  on already-flipped 0082ebc0 confirmed CORRECT — no regression, no
  action); VM cargo-check PASS S2-CK-NIAVOBJECT-FIX2 at this HEAD;
  fix commit d19e91c (base f6a3315, one file scene_graph.rs) per
  S2-W2-NIAVOBJECT-FIX2.
- `cargo check -p fo3_gamebryo_core` exit **0** (2 pre-existing
  manifest warnings: unused dependencies slotmap / thiserror).
- `cargo test -p fo3_gamebryo_core` exit **0** — **20 passed /
  0 failed / 0 ignored** (all scene_graph tests incl.
  child_array_insert_at_shifts ... ok; doc-tests 0). Test log shows
  a genuine `Compiling fo3_gamebryo_core v0.1.0
  (A:\Project\openfo3-s2-w16\crates\fo3_gamebryo_core)`.
- **Result: full PASS.**

## Flips (both flip conditions on record for every row below)

**FLIPPED 2 rows to verified-PASS:**

1. **00826550** (update_held_scene_object, niavobject.cpp) —
   S2-RA-NIAVOBJECT-FIX2 PASS: the port's unwrap() faithfully
   translates canon's unconditional dereference (binary-verified:
   no branch, null held node faults in canon); the port-only silent
   skip is eliminated.
2. **0082e990** (child_array_insert_at, ninode.cpp) —
   S2-RA-NIAVOBJECT-FIX2 PASS: null → u32::MAX, in-range shift-up
   insert, out-of-range grow-to-index+1 with None gap slots,
   return = requested index.

**NOT flipped (stay pending):**
- The 12 MODELLED-UNPROVEN NIAVOBJECT rows (named in
  S2-RA-NIAVOBJECT-FULL-STATUS.md).
- All other pending rows. Row 0082ebc0 was already flipped and
  stands (side effect confirmed CORRECT by the re-audit).

## Totals

- Batch flips: **2 PASS rows**.
- Step-2 PASS flips: the lane brief stated an 806 baseline, but
  STEP2-STATUS.md had already advanced to **819** via S2-BATCH-11
  (INI, 13 rows) before this batch's bookkeeping; 819 + 2 =
  **821**. Remaining = 29,907 − 821 = **29,086**.
- STEP2-STATUS.md totals line + per-file state (NIAVOBJECT)
  updated. PC slot released.
