# S2-BATCH-F3BLK-CA-40-R STATUS
Lane: S2-BATCH-F3BLK-CA-40-R (PC batch build/test + ledger flip, re-run)
Slice: F3BLK-CA 40, 25 rows, ledger-S026 lines 978-1002
Commit: 0ad48697fbaa0012b08f67a3f2fd5630918fd8d1 on A:\Project\openfo3-s2-w05 (port/s2-w05)
Started: 2026-12-05 13:13 JST
Status: COMPLETE

## Stages
- [x] Gate grep: CLEAN — no hits in S2-RA-F3BLK-CA-40-STATUS.md for the full pattern list. RA = PASS 25/25. No row stopped.
- [x] Serialization: (a) PC process check — one cargo.exe (PID 25736) running `test -p fo3_esm` (another lane, NOT against A:\tmp\s2snap-w05); noted, left alone. No cargo/rustc against snapshot dir. (b) ledger pre-edit count exactly 975 (field-5 awk count and grep -c both 975); lines 978-1002 all 関数がない未実装, 8 fields each, file 1362 lines.
- [x] Telemetry (pre, probe 13:14:41 JST): RAM_PCT=56.3 (<=85% gate PASS), GPU_TEMP=44.27, A_FREE_GB=109.2, C_FREE_GB=31.2.
- Script: ~/workspace/openfallout3/s2batch-ca40.ps1 SHA-256 8bb636281f6c9142a71a3d7edab887174321c17c832703ea4d01619073e72563 (ASCII-only), scp to A:\Project\openfo3-re\staging (SCP_OK, options inline+quoted).
- [x] Snapshot build: launched windowless via WMI Win32_Process.Create launcher (launch-ca40.ps1), PID=29488 RC=0. git_archive_exit=0, tar_exit=0, all extracted mtimes reset to now. CARGO_TARGET_DIR=A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3. In-script telemetry: RAM_PCT=55.9, GPU_TEMP=44.38, A_FREE_GB=109.2, C_FREE_GB=31.2; POST RAM_PCT=56.2, GPU_TEMP=44.08.
- [x] cargo check -p fo3_ui: check_exit=0.
- [x] cargo test -p fo3_ui: test_exit=0. Totals: lib 118 passed / 0 failed + golden 1/0 + golden_real 2/0 + doc 0/0 = 121 passed / 0 failed.
- [x] TRIPWIRE: 121/0 is the expected count, NOT the 119/0 stale-binary signature. PASS. fortieth tests present and ok: fortieth_block_settings_carry_measured_names_and_value_bits ok; register_inserts_each_fortieth_block_setting_once_and_lookup_finds_it ok. Log shows Compiling fo3_ui from A:\tmp\s2snap-w05 (fresh compile).
- [x] LEDGER FLIP DONE: lines 978-1002 verdict (field 5) -> 合格, all 8 fields preserved per row (verified: non-verdict fields byte-identical to pre-edit file, exactly 25 rows changed, file still 1362 lines). Pre-edit count exactly 975; post-flip count exactly 1,000.
- Flip list (25, ledger VAs by line 978-1002): 0x00cb6fd0, 0x00cb7030, 0x00cb7090, 0x00cb70f0, 0x00cb7150, 0x00cb71b0, 0x00cb7210, 0x00cb7270, 0x00cb72d0, 0x00cb7330, 0x00cb7390, 0x00cb73f0, 0x00cb7450, 0x00cb74b0, 0x00cb7510, 0x00cb7570, 0x00cb75d0, 0x00cb7630, 0x00cb7690, 0x00cb76f0, 0x00cb7750, 0x00cb77b0, 0x00cb7810, 0x00cb7870, 0x00cb78d0
- RESULT: COMPLETE. No pushes, no GitHub writes.
