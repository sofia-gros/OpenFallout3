# S2-BATCH-F3BLK-CA-32 status — PC batch build/test + ledger flip, F3BLK-CA slice 32 — DONE PASS

- Lane: S2-BATCH-F3BLK-CA-32, 2026-12-05 11:33–11:44 JST
- Audited commit: 2856bb1a436a33abb823d963950b5c5896a5e3c8 (w05 lineage, crate fo3_ui)
- Evidence: W3 record (S2-W3-F3BLK-CA-32-STATUS.md), RA PASS 25/25 (S2-RA-F3BLK-CA-32-STATUS.md), CK PASS (S2-CK-F3BLK-CA-32-STATUS.md) — all read this lane.

## Unproven-marker gate
- Grep of RA record for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named → **0 hits** (ZERO, matches coordinator grep).
- RA enumerates all 25 rows as PASS / fully proven. Gate CLEAN — flip authorized.

## Build/test (PC snapshot protocol, Window-21 hardening)
- Pre-check: NO cargo/rustc process running on PC at check time — no snapshot-batch conflict, no wait needed. w05 live HEAD = f19f8c3 (CA-33 advancing, as expected); snapshot built from the NAMED audited commit only, rev-parse verified == 2856bb1a436a33abb823d963950b5c5896a5e3c8.
- Snapshot: `git archive` of 2856bb1 from A:\Project\openfo3-s2-w05, tar 10,526,720 bytes, extracted to A:\tmp\s2snap-w05; ALL extracted files' mtimes reset to now before building; target dir A:\tmp\s2t-snap-w05; CARGO_BUILD_JOBS=3; cargo = C:\Users\metal\.cargo\bin\cargo.exe. Script: A:\Project\openfo3-re\staging\s2-ca32-build.ps1 (ASCII-only); logs on PC: A:\tmp\s2-ca32-check.log, A:\tmp\s2-ca32-test.log.
- Telemetry BEFORE: RAM 29.9% used, A: 109.7 GB free, C: 33.1 GB free, GPU 39C. MID-RUN: RAM 30.0%, A: 109.7 GB, C: 33.1 GB, GPU 39C. AFTER: RAM 30.2%, A: 109.7 GB, C: 33.1 GB, GPU 39C.
- `cargo check -p fo3_ui`: **PASS, exit 0** (only 2 pre-existing fo3_esm warnings).
- `cargo test -p fo3_ui`: **PASS, exit 0 — 105 passed / 0 failed** (102 unit + 1 golden_formulas + 2 golden_real_data + 0 doc-tests).
- TRIPWIRE: expected 105/0 — observed 105/0, NOT the 103/0 stale-binary signature. PASS.
- Named new tests present and ok in log: `thirty_second_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_thirty_second_block_setting_once_and_lookup_finds_it`.

## Ledger flip (ledger-S026.tsv)
- Pre-edit 合格 count verified = **775** (matches coordinator baseline exactly; no wait needed).
- Flipped exactly lines 778–802 (25 rows) from 関数がない未実装 to 合格 (verdict field only).
- Post-flip 合格 count = **800** (delta = 25, this slice only).
- Flip list (VAs, lines 778–802): 0x00cb2480, 0x00cb24e0, 0x00cb2540, 0x00cb25a0, 0x00cb2600, 0x00cb2660, 0x00cb26c0, 0x00cb2720, 0x00cb2780, 0x00cb27e0, 0x00cb2840, 0x00cb28a0, 0x00cb2900, 0x00cb2960, 0x00cb29c0, 0x00cb2a20, 0x00cb2a80, 0x00cb2ae0, 0x00cb2b40, 0x00cb2ba0, 0x00cb2c00, 0x00cb2c60, 0x00cb2cc0, 0x00cb2d20, 0x00cb2d80.

- No pushes, no GitHub writes. Lane DONE.
