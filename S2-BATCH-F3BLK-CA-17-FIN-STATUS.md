# S2-BATCH-F3BLK-CA-17-FIN status — finisher: PC log verification + ledger flip, F3BLK-CA-17 (25 rows)

- Lane: S2-BATCH-F3BLK-CA-17-FIN (finisher for S2-BATCH-F3BLK-CA-17). Target commit a0f49dc on port/s2-w05. RA-CA-17: 25/25 PASS. CK-CA-17: 75/0.

## (1) On-PC log verification (this lane, via PC SSH helper, 2026-12-05 ~09:30 JST)

- Check log `A:\tmp\s2-batch-ca17-check.log`: `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 3.98s`, `CHECK_EXIT=0`. No cargo errors (only pre-existing fo3_esm warnings; the log head's `NativeCommandError` is the PowerShell stderr-redirection artifact for cargo's "Updating crates.io index" progress line, from the predecessor's driver script — not a build error).
- Test log `A:\tmp\s2-batch-ca17-test.log`: `TEST_EXIT=0`; test-result lines = 72 passed / 0 failed + 1 passed / 0 failed + 2 passed / 0 failed + 0 passed / 0 failed = **75 passed / 0 failed** exactly.
- Both seventeenth-block tests present and ok in the test log:
  - line 86: `test setting_collection::tests::register_inserts_each_seventeenth_block_setting_once_and_lookup_finds_it ... ok`
  - line 96: `test setting_collection::tests::seventeenth_block_settings_carry_measured_names_and_value_bits ... ok`
- No re-run needed; Improvement #20 re-run protocol not triggered.

## (2) Cargo-in-snapshot check

- No cargo/rustc from the CA-17 snapshot run is active: the CA-17 logs are complete with exit markers. The only cargo process on the PC at check time was a separate `cargo test -p fo3_esm` invocation (PID 16284, rustup parent 10244) — a different crate/command, not the CA-17 `cargo check/test -p fo3_ui` snapshot run in `A:\tmp\s2snap-w05` (target `A:\tmp\s2t-snap-w05`), which has finished.

## (3) Ledger flip — ledger-S026 only (Improvement #13: only this flip's counts recorded)

- File: `~/workspace/openfallout3/audit/chunks/ledger-S026.tsv`
- Own pre-edit read: **400** 合格 (verdict-field count; baseline matched exactly, flip proceeded).
- Flipped ONLY the verdict field (field 5 of 8) of the 25 RA-PASS rows below, from 関数がない未実装 to 合格; all 8 fields preserved on every row (verified post-write: 1361 data rows, all rows 8 fields).
- Post-flip count verified from disk: **425** 合格 (400 → 425 exactly).
- Flip list (25): 0x00ca97e0, 0x00ca9840, 0x00ca98a0, 0x00ca9900, 0x00ca9960, 0x00ca99c0, 0x00ca9a20, 0x00ca9a80, 0x00ca9ae0, 0x00ca9b40, 0x00ca9ba0, 0x00ca9c00, 0x00ca9c60, 0x00ca9cc0, 0x00ca9d20, 0x00ca9d80, 0x00ca9de0, 0x00ca9e40, 0x00ca9ea0, 0x00ca9f00, 0x00ca9f60, 0x00ca9fc0, 0x00caa020, 0x00caa080, 0x00caa0e0.

- Lane DONE 2026-12-05 ~09:32 JST. BATCH-CA-18 / BATCH-CA-19 unblocked (425 baseline).
