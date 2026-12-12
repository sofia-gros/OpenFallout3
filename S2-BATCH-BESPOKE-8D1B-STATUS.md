# S2-BATCH-BESPOKE-8D1B — STATUS

Lane: PC snapshot verification + ledger flips for TEN rows in ledger-S001
Implementation tip: e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08 on port/s2-w71
Rows: L414, L627, L628, L409, L620, L621, L603, L615, L575, L654
Started: 2026-12-06 00:24 JST

## Stages
- [x] Pre-flip ledger count verification — total 合格 = 5764 ✓, S001 合格 = 552 ✓ (own count)
- [x] Row field-5 verification — all 10 rows (by line number in ledger-S001.tsv) read 関数がない未実装 ✓
  - L414 0x0040cc60, L627 0x00414490, L628 0x00414520, L409 0x0040cb30, L620 0x00413e70, L621 0x00413f80, L603 0x00413330, L615 0x00413b40, L575 0x00411d80, L654 0x004174f0
- [x] PC snapshot: git archive e93e54c -> A:\Project\openfo3-s2-snap-b8d1b (460 files), ALL mtimes reset to now. extra_data.rs blob in snapshot = 9882eba2b3e75a22dba4a95f2a9d2b84f4b065d7 ✓ (matches brief 9882eba2)
- [x] Snapshot cargo test -p fo3_gamebryo_core — **413 passed / 0 failed** ✓ exactly as expected.
  - Compile evidence: `Compiling fo3_gamebryo_core v0.1.0 (A:\Project\openfo3-s2-snap-b8d1b\crates\fo3_gamebryo_core)`, Finished test profile in 16.95s, `test result: ok. 413 passed; 0 failed`.
  - Note: first attempt failed instantly due to a trailing space in CARGO_TARGET_DIR (cmd `set` quirk, `target \debug` os error 3); re-ran with quoted `set "VAR=..."` — clean cold build, counts exact.
- [x] Flips — all 10 rows (L414, L627, L628, L409, L620, L621, L603, L615, L575, L654) field 5: 関数がない未実装 -> 合格. Diff vs pre-flip backup = exactly 20 lines (10 old + 10 new); with field 5 blanked, old/new files are md5-identical (ff9e766a27af99841c4d0a2b91346c9b) — nothing else touched.
- [x] Recount — total 合格 = **5,774** ✓, ledger-S001 合格 = **562** ✓ (exact TO values).
- [x] Snapshot cleanup — A:\Project\openfo3-s2-snap-b8d1b (incl. its target dir) deleted; Test-Path = False ✓.
- PC free space after cleanup: A: 108.4 GB free, C: 32.5 GB free.

## RESULT: COMPLETE — snapshot proof passed (413/0 with genuine snapshot-path compile), 10 flips done, recount exact, snapshot removed.
