# S2-BATCH-F3BLK-CA-33 status — PC batch build/test + ledger flip, F3BLK-CA slice 33 — DONE PASS

- Lane: S2-BATCH-F3BLK-CA-33, 2026-12-05 11:42–~11:52 JST
- Audited commit: f19f8c3593f4b495b9f6ae87445dc3006a2106af (w05 lineage, crate fo3_ui)
- Evidence: W3 record (S2-W3-F3BLK-CA-33-STATUS.md), RA PASS 25/25 (S2-RA-F3BLK-CA-33-STATUS.md), CK PASS (S2-CK-F3BLK-CA-33-STATUS.md) — all read this lane.

## Unproven-marker gate
- Grep of RA record for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named → **0 hits** (ZERO, matches coordinator grep).
- RA enumerates all 25 rows as PASS / fully proven. Gate CLEAN — flip authorized.

## Build/test (PC snapshot protocol, Window-21 hardening)
- Pre-check: cargo/rustc running on PC was a fo3_viewer release build in A:\Project\openfo3-int6 (command lines inspected), NOT in the s2snap-w05 snapshot dir — no snapshot-batch conflict, no wait needed per protocol step (1). Snapshot built from the NAMED audited commit only, rev-parse verified == f19f8c3593f4b495b9f6ae87445dc3006a2106af.
- Snapshot: `git archive` of f19f8c3 from A:\Project\openfo3-s2-w05, tar 10,547,200 bytes, extracted to A:\tmp\s2snap-w05; ALL extracted files' mtimes reset to now before building; target dir A:\tmp\s2t-snap-w05; CARGO_BUILD_JOBS=3; cargo = C:\Users\metal\.cargo\bin\cargo.exe. Script: A:\Project\openfo3-re\staging\s2-ca33-build.ps1 (ASCII-only); logs on PC: A:\tmp\s2-ca33-check.log, A:\tmp\s2-ca33-test.log.
- Telemetry BEFORE: RAM 31.2% used, A: 117,771,304,960 bytes free (~109.7 GB), C: 33,943,588,864 bytes free (~31.6 GB), GPU 37.82C (nvidia-smi csv value as returned). AFTER (run completed in ~11 s, so no separate mid-run sample was possible): RAM 30.3%, A: 117,737,615,360 bytes free (~109.7 GB), C: 33,943,203,840 bytes free (~31.6 GB), GPU 37.65C.
- `cargo check -p fo3_ui`: **PASS, exit 0** (only 2 pre-existing fo3_esm warnings).
- `cargo test -p fo3_ui`: **PASS, exit 0 — 107 passed / 0 failed** (104 unit + 1 golden_formulas + 2 golden_real_data + 0 doc-tests).
- TRIPWIRE: expected 107/0 — observed 107/0, NOT the 105/0 stale-binary signature. PASS.
- Named new tests present and ok in log: `thirty_third_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_thirty_third_block_setting_once_and_lookup_finds_it`.

## Ledger flip (ledger-S026.tsv)
- Pre-edit 合格 count verified = **800** (matches coordinator baseline exactly; no wait needed).
- Flipped exactly lines 803–827 (25 rows) from 関数がない未実装 to 合格 (verdict field only).
- Post-flip 合格 count = **825** (delta = 25, this slice only).
- Flip list (VAs, lines 803–827): 0x00cb2de0, 0x00cb2e40, 0x00cb2ea0, 0x00cb2f00, 0x00cb2f60, 0x00cb2fc0, 0x00cb3020, 0x00cb3080, 0x00cb30e0, 0x00cb3140, 0x00cb31a0, 0x00cb3200, 0x00cb3260, 0x00cb32c0, 0x00cb3320, 0x00cb3380, 0x00cb33e0, 0x00cb3440, 0x00cb34a0, 0x00cb3500, 0x00cb3560, 0x00cb35c0, 0x00cb3620, 0x00cb3680, 0x00cb36e0.

- No pushes, no GitHub writes. Lane DONE.
