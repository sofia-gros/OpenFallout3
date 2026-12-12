# S2-BATCH-F3BLK-CA-30 status — PC batch build/test + ledger flip, F3BLK-CA slice 30 — DONE PASS

- Lane: S2-BATCH-F3BLK-CA-30, 2026-12-05 11:20–11:27 JST
- Audited commit: 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc (w05 lineage, crate fo3_ui)
- Evidence: W3 record, RA PASS 25/25, CK PASS — all read this lane.

## Unproven-marker gate
- Grep of RA record for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named → **0 hits**.
- The only 'spot-check' mentions in RA concern the frontier row 0x00cb1b20 (NOT one of the 25) and the summary's frontier note. All 25 rows enumerated by RA as "all proven / PASS". Gate CLEAN — flip authorized.

## Build/test (PC snapshot protocol, Window-21 hardening)
- Pre-check: no cargo/rustc running (process list empty) — no wait needed.
- Snapshot: `git archive` of named commit 9c68a29 from A:\Project\openfo3-s2-w05 (PC HEAD verified == 9c68a29), tar 10,496,000 bytes, extracted to A:\tmp\s2snap-w05; ALL extracted files' mtimes reset to now before building; target dir A:\tmp\s2t-snap-w05; CARGO_BUILD_JOBS=3; cargo = C:\Users\metal\.cargo\bin\cargo.exe. Script: A:\Project\openfo3-re\staging\s2-ca30-build.ps1 (ASCII-only); logs on PC: A:\tmp\s2-ca30-check.log, A:\tmp\s2-ca30-test.log.
- Telemetry BEFORE: RAM 29% used, A: 109.8 GB free, C: 33.6 GB free, GPU 41.5C. AFTER: RAM 29.6%, A: 109.8 GB, C: 33.6 GB, GPU 41.8C.
- `cargo check -p fo3_ui`: **PASS, exit 0** (only 2 pre-existing fo3_esm warnings).
- `cargo test -p fo3_ui`: **PASS, exit 0 — 101 passed / 0 failed** (98 unit + 1 golden_formulas + 2 golden_real_data + 0 doc-tests).
- TRIPWIRE: expected 101/0 — observed 101/0, NOT the 99/0 stale-binary signature. PASS.
- Named new tests present and ok in log: `thirtieth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_thirtieth_block_setting_once_and_lookup_finds_it`.

## Ledger flip (ledger-S026.tsv)
- Pre-edit 合格 count verified = **725** (matches coordinator baseline exactly; no wait needed).
- Flipped exactly lines 728–752 (25 rows) from 関数がない未実装 to 合格.
- Post-flip 合格 count = **750** (delta = 25, this slice only).
- Flip list (VAs): 0x00cb11c0, 0x00cb1220, 0x00cb1280, 0x00cb12e0, 0x00cb1340, 0x00cb13a0, 0x00cb1400, 0x00cb1460, 0x00cb14c0, 0x00cb1520, 0x00cb1580, 0x00cb15e0, 0x00cb1640, 0x00cb16a0, 0x00cb1700, 0x00cb1760, 0x00cb17c0, 0x00cb1820, 0x00cb1880, 0x00cb18e0, 0x00cb1940, 0x00cb19a0, 0x00cb1a00, 0x00cb1a60, 0x00cb1ac0.

- No pushes, no GitHub writes. Lane DONE.
