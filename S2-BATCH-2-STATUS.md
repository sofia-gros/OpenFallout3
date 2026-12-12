# S2-BATCH-2 STATUS — PC build/test-only batch (NEW PROTOCOL, 2026-12-05)

Lane: S2-BATCH-2 (one PC slot, items run sequentially, no code fixes).
All items had independent re-audit PASS and VM cargo-check PASS already
on record; this lane ran only the scoped cargo check+test at each
item's fixed HEAD and flipped rows on pass. No commits, no pushes.

## Overnight telemetry
- BEFORE first build (2026-12-05 ~00:50 JST):
  - Physical memory used: 27.8 %
  - Commit charge: 12,907,147,264 / 35,352,170,496 bytes
  - GPU (nvidia-smi): temp 38.23, power [N/A], util 7 %,
    memory 1061 / 8188 MiB
  - Disk free: A: 105.14 GB / C: 32.63 GB — both >= 30 GB floor, OK.
- Mid-batch (after MOPP, before SAVE):
  - Physical memory used: 28.1 %
  - Commit charge: 12,858,462,208 / 35,352,170,496 bytes
  - GPU: temp 38.09, power [N/A], util 0 %, memory 1061 / 8188 MiB
  - Disk free: A: 105.05 GB / C: 32.63 GB
- No instability signs during the batch (no driver reset / WHEA / odd
  job death). No ANOMALY.

## HEAD verification (all clean, before builds)
- w26 HEAD=4970aad, w10 HEAD=e98e8ac — both match the brief,
  git status clean (0 entries each).

## Results (CARGO_BUILD_JOBS=6, cargo = C:\Users\metal\.cargo\bin\cargo.exe)

1. **MOPP — PASS, flipped.** w26 @ 4970aad, CARGO_TARGET_DIR=A:\tmp\s2t-w26.
   `cargo check -p fo3_physics` exit 0 (5 warnings, as in VM pre-check).
   `cargo test -p fo3_physics` exit 0 — 4 passed / 0 failed / 0 ignored
   (3 unit + 1 cell_unload; doc-tests 0).
   Scope flipped per S2-V-MOPP-STATUS.md: the MOPP builder rows —
   hkpmoppdefaultassembler.cpp (ledger G308: 49 missing + 1 data) +
   hkpmoppdefaultsplitter.cpp (ledger G312: 19 missing + 1 data) =
   68 function rows + 2 data rows = 70 rows. Re-audit PASS:
   S2-RA-MOPP-R-STATUS.md; VM check PASS: S2-CK-MOPP-STATUS.md.
   (Disclosed modelled items remain as recorded in S2-V-MOPP-STATUS.md.)

2. **SAVE — PASS, flipped.** w10 @ e98e8ac, CARGO_TARGET_DIR=A:\tmp\s2t-w10.
   `cargo check -p fo3_save` exit 0 (2 warnings, both in dependency
   fo3_esm, none in fo3_save — as in VM pre-check).
   `cargo test -p fo3_save` exit 0 — 20 passed / 0 failed / 0 ignored
   (15 lib unit + 5 integration roundtrip; doc-tests 0). The tests
   that failed in the first verification now pass:
   tagged_count_tag3_consumption, string_length_wraps,
   minimal_save_byte_roundtrip.
   Scope flipped per S2-V-SAVE-STATUS.md (items 1–4, as fixed by
   e98e8ac and re-audited PASS in S2-RA-SAVE-R-STATUS.md): the 10
   ledger rows 006cd7b0, 006cd840, 006e07a0, 006e08a0, 006e14e0,
   006e15f0, 006e16c0, 006e16e0, 006e1850, 006e1c10 (S016/S017).
   EXCLUDED, stays open: the 006e0750 diagnostics gap row
   (read_bytes log-and-continue / no diagnostics sink in fo3_save).
   The 10/10 real-save byte-identical oracle from S2-V-SAVE stands
   (re-audit confirms F2 does not fire on real data). Port-written-save
   loading in the original game remains the owner's pending judgement
   (not claimed).

## Summary
- 2/2 items PASS; 80 rows flipped to verified-PASS in STEP2-STATUS.md
  (MOPP 70 + SAVE 10). Step-2 total: 197 -> 277 rows.
- No failures, no code changes, no commits, no pushes by this lane.
- S2-BATCH-2 done; PC slot released.
