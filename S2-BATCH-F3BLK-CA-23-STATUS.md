# S2-BATCH-F3BLK-CA-23 status — PC snapshot batch + ledger flip, CA-23 (25 rows)

- Lane: S2-BATCH-F3BLK-CA-23, PC snapshot build/test + ledger flip
- Audited commit: 139738da748f44c8f528fa4c55dc4cb30c8428f8 on PC worktree A:\Project\openfo3-s2-w05
- Evidence: RA = S2-RA-F3BLK-CA-23-STATUS.md (25/25 PASS); CK = S2-CK-F3BLK-CA-23-STATUS.md (CHECK-PASS, fo3_ui 87/0)

## Stages
- [x] STARTED 2026-12-05 09:55 JST — status file created early (Improvement #22)
- [x] Ledger baseline verified: coordinator baseline 550 合格, own pre-edit read 550 合格 — MATCH (ledger-S026.tsv, 1362 lines incl header)
- [x] UNPROVEN-MARKER GATE: grep RA+CK+W3 for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named — 2 hits, both in RA: "No element was left unproven or merely modelled beyond those disclosed settled seams" and "shared disclosed seams settled in slices 1–22 — verified reused unchanged by diff, re-judged above". These are the standing seams explicitly judged NON-BLOCKING in RA Standing seams section (6 seams re-judged for these 25 rows with reasons). No other hits. GATE PASS — no row blocked.
- [x] Telemetry pre-run: RAM 28.8% used, GPU 37.70°C / 0% / 1079 MiB, A: 110.4 GB free, C: 32.6 GB free — all within limits (RAM ≤85%, drives ≥30 GB). PC HEAD = 139738da748f44c8f528fa4c55dc4cb30c8428f8, tree clean.
- [x] Other cargo on PC: PID 13540 `cargo test -p fo3_esm` (NOT in A:\tmp\s2snap-w05 — different crate/dir, snapshot serialization rule not triggered); noted, proceeding with separate snapshot target dir A:\tmp\s2t-snap-w05.
- [x] Snapshot: PC `git archive 139738d` tar SHA-256 = B8EF3659C74CD26131D9583185DB5CBC2A856CEEBACF05E42623E5E98511D114 (== RA/CK recorded hash; size 10,403,840 == RA/CK). Extracted fresh into A:\tmp\s2snap-w05 (377 files); ALL extracted files' LastWriteTime reset to now (mtime hardening). TWENTY_THIRD_BLOCK_SETTINGS refs: 9 across setting_collection.rs+lib.rs, both twenty-third-block test fns present in source; TWENTY_FOURTH refs: 0 — snapshot is exactly 139738d.
- [x] Build/test DONE 2026-12-05 ~10:01 JST: driver A:\tmp\s2-batch-ca23-run.cmd (quoted `set "CARGO_BUILD_JOBS=3"`, `set "CARGO_TARGET_DIR=A:\tmp\s2t-snap-w05"`, cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless SSH session). `cargo check -p fo3_ui` PASS (CHECK_EXIT=0, only the 2 pre-existing fo3_esm warnings; log shows Checking fo3_ui from A:\tmp\s2snap-w05). `cargo test -p fo3_ui` PASS (TEST_EXIT=0): lib 84 + golden_formulas 1 + golden_real_data 2 + doc 0 = **87 passed / 0 failed** — exact expected count (not stale 85), BOTH twenty-third-block tests present and ok in log (twenty_third_block_settings_carry_measured_names_and_value_bits, register_inserts_each_twenty_third_block_setting_once_and_lookup_finds_it); fo3_ui recompiled from the snapshot (Compiling fo3_ui line present). Logs: A:\tmp\s2-batch-ca23-check.log / -test.log.
- [x] Telemetry mid/post-run: RAM 28.1% used, GPU 37.73°C / 0% / 1079 MiB, A: 110.3 GB free, C: 32.6 GB free.
- [x] Flip DONE: pre-edit read verified exactly 550 合格 (matches coordinator baseline). Flipped ONLY CA-23's 25 RA-PASS rows, verdict field (field 5) only (関数がない未実装 → 合格), all 8 fields preserved per row. Post-flip count verified from disk: ledger-S026 = **575 合格** (550 → 575 exactly).

## Flip list (25, VA order)
0x00cad020, 0x00cad080, 0x00cad0e0, 0x00cad140, 0x00cad1a0, 0x00cad200, 0x00cad260, 0x00cad2c0, 0x00cad320, 0x00cad380, 0x00cad3e0, 0x00cad440, 0x00cad4a0, 0x00cad500, 0x00cad560, 0x00cad5c0, 0x00cad620, 0x00cad680, 0x00cad6e0, 0x00cad740, 0x00cad7a0, 0x00cad800, 0x00cad860, 0x00cad8c0, 0x00cad920

## Counts
- Pre-flip ledger-S026 合格: 550 (verified, matches coordinator baseline)
- Post-flip ledger-S026 合格: 575 (verified from disk)
- Lane DONE 2026-12-05 ~10:02 JST.
