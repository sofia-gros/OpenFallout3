# S2-BATCH-F3BLK-CA-31 status — PC batch build/test + ledger flip, F3BLK-CA slice 31 — DONE PASS

- Lane: S2-BATCH-F3BLK-CA-31, 2026-12-05 11:28–11:36 JST
- Audited commit: 1a4d51c2decd9508074b68bdf7390e84d8107b60 (w05 lineage, crate fo3_ui)
- Evidence: W3 record (S2-W3-F3BLK-CA-31-STATUS.md), RA PASS 25/25 (S2-RA-F3BLK-CA-31-STATUS.md, incl. string-pointer rows #22–25 judged element-faithful under the sFirstPersonSkeleton precedent), CK PASS (S2-CK-F3BLK-CA-31-STATUS.md) — all read this lane.

## Unproven-marker gate
- Grep of RA record for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named → **0 hits** (all 11 terms).
- RA enumerates all 25 rows as PASS / fully proven. Gate CLEAN — flip authorized.

## Build/test (PC snapshot protocol, Window-21 hardening)
- Pre-check: a cargo `test -p fo3_esm` process (unrelated lineage, NOT in the s2snap-w05 snapshot dir) was running at first check; it had finished by the pre-build re-check — no snapshot-batch conflict, no wait needed.
- Snapshot: `git archive` of named commit 1a4d51c from A:\Project\openfo3-s2-w05 (rev-parse verified == 1a4d51c2decd9508074b68bdf7390e84d8107b60), tar 10,516,480 bytes, extracted to A:\tmp\s2snap-w05; ALL extracted files' mtimes reset to now before building; target dir A:\tmp\s2t-snap-w05; CARGO_BUILD_JOBS=3; cargo = C:\Users\metal\.cargo\bin\cargo.exe. Script: A:\Project\openfo3-re\staging\s2-ca31-build.ps1 (ASCII-only); logs on PC: A:\tmp\s2-ca31-check.log, A:\tmp\s2-ca31-test.log.
- Telemetry BEFORE: RAM 30.3% used, A: 109.8 GB free, C: 33.6 GB free, GPU temp query ~40C. MID-RUN: RAM 30.0%, A: 109.8 GB, C: 33.6 GB, GPU ~40C. AFTER: RAM 30.3%, A: 109.7 GB, C: 33.6 GB, GPU ~40C.
- `cargo check -p fo3_ui`: **PASS, exit 0** (only 2 pre-existing fo3_esm warnings).
- `cargo test -p fo3_ui`: **PASS, exit 0 — 103 passed / 0 failed** (100 unit + 1 golden_formulas + 2 golden_real_data + 0 doc-tests).
- TRIPWIRE: expected 103/0 — observed 103/0, NOT the 101/0 stale-binary signature. PASS.
- Named new tests present and ok in log: `thirty_first_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_thirty_first_block_setting_once_and_lookup_finds_it`.

## Ledger flip (ledger-S026.tsv)
- Pre-edit 合格 count verified = **750** (matches coordinator baseline exactly; no wait needed).
- Flipped exactly lines 753–777 (25 rows) from 関数がない未実装 to 合格.
- Post-flip 合格 count = **775** (delta = 25, this slice only).
- Flip list (VAs, lines 753–777): 0x00cb1b20, 0x00cb1b80, 0x00cb1be0, 0x00cb1c40, 0x00cb1ca0, 0x00cb1d00, 0x00cb1d60, 0x00cb1dc0, 0x00cb1e20, 0x00cb1e80, 0x00cb1ee0, 0x00cb1f40, 0x00cb1fa0, 0x00cb2000, 0x00cb2060, 0x00cb20c0, 0x00cb2120, 0x00cb2180, 0x00cb21e0, 0x00cb2240, 0x00cb22a0, 0x00cb2300, 0x00cb2360, 0x00cb23c0, 0x00cb2420.

- No pushes, no GitHub writes. Lane DONE.
