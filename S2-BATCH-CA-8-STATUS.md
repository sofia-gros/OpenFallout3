# S2-BATCH-CA-8 status — PC batch build/test + ledger flip, F3BLK-CA-8 (25 rows)

- Lane start: 2026-12-05 ~08:00 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, crate fo3_ui.
- Audited commit: a47733aae1398bec6b46794e77ecd8219424609f (RA 25/25 PASS, CK CHECK-PASS).

## Fold-forward verification (Improvement #17)

- PC HEAD at lane start: **eac3d599a3fe6dbec252a0f074c951748f942782** = "port S026 setting initializers CA-9: ninth block of 25 (0x00ca4b30-0x00ca5430)", the single extra commit on top of a47733a; `git merge-base --is-ancestor a47733a HEAD` = OK; working tree clean (porcelain empty).
- Audited-file diff a47733a → HEAD (crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs): NOT whole-file byte-identical, because CA-9 extends the same two files additively — this is exactly the fold-forward case the brief allows (only extra commit = later slice of the same additive CA chain). Diff content verified line by line:
  - lib.rs: sole change = `NINTH_BLOCK_SETTINGS` inserted into the pub-use list; the CA-8 export `EIGHTH_BLOCK_SETTINGS` is preserved.
  - setting_collection.rs: 290 insertions; the ONLY deleted/changed lines are the 3 aggregate lines CA-9 necessarily extends (header doc "200 件 / 8 ブロック", initializers array `[fn(); 200]`, `registered_count() == 200` assert) — the same pattern CA-8 itself applied to CA-7's file. All CA-8 content (25 statics, EIGHTH_BLOCK_SETTINGS, 25 initializer fns, CA-8 tests) is byte-preserved; no CA-8 line was altered or removed.
- Verdict: fold-forward ACCEPTED; evidence below belongs to HEAD eac3d599a3fe6dbec252a0f074c951748f942782.

## UNPROVEN-MARKER GATE (before flip)

- grep of S2-RA-F3BLK-CA-8-STATUS.md: `unproven` = 0 hits; `modelled|modeled` = 0 hits; `disclosed` = 1 hit, solely the phrase "shared disclosed seams settled in slices 1–7 — verified reused unchanged by diff, none re-litigated" (the four shared seams, each re-verified by RA for these 25 rows with reasons; the 0x53-gate cleanup is binary-proven unreachable for all 25 names). No unproven/modelled items. GATE PASS.

## Telemetry (before build)

- RAM used 28.3%; GPU temp 37 °C, util low, VRAM 1079/8188 MiB; A: free 108.6 GB, C: free 32.4 GB — both ≥ 30 GB floors. No anomaly.

## Build/test (PC, HEAD re-verified immediately before the run)

- HARDENING re-verification immediately before the run: `git rev-parse HEAD` = **eac3d599a3fe6dbec252a0f074c951748f942782**, `git status --porcelain` empty (clean). All evidence below belongs to this HEAD.
- Env: CARGO_TARGET_DIR=A:\tmp\s2t-w05 (private), CARGO_BUILD_JOBS=3, cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh. Run completed in seconds on the warm target dir (no long-running phase; watchdog note above stood for the run window).
- `cargo check -p fo3_ui`: **PASS** (exit 0). Only warnings = the same 2 pre-existing fo3_esm warnings as CK (unused import `Read` in fo3_esm image_space.rs:32; unused `mut` in fo3_esm dial.rs:471); no warnings/errors in fo3_ui.
- `cargo test -p fo3_ui` (full crate suite): **59 passed / 0 failed / 0 ignored** — lib 56 (54 at a47733a + 2 CA-9 tests from the fold-forward descendant, as expected), golden_formulas 1, golden_real_data 2, doc-tests 0. Both CA-8 tests present and ok: `eighth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_eighth_block_setting_once_and_lookup_finds_it`. TEST-EXIT-0.
- **BATCH VERDICT: FULL PASS.**

## Ledger flip (audit/chunks/ledger-S026.tsv ONLY)

- Flipped EXACTLY the 25 RA flip-ready rows (verdict 関数がない未実装 → 合格, field 5 only; all 8 TSV fields preserved per row — asserted 8 fields on every flipped row, and every row's pre-flip verdict asserted = 関数がない未実装 before changing it):
  0x00ca41d0, 0x00ca4230, 0x00ca4290, 0x00ca42f0, 0x00ca4350, 0x00ca43b0, 0x00ca4410, 0x00ca4470, 0x00ca44d0, 0x00ca4530, 0x00ca4590, 0x00ca45f0, 0x00ca4650, 0x00ca46b0, 0x00ca4710, 0x00ca4770, 0x00ca47d0, 0x00ca4830, 0x00ca4890, 0x00ca48f0, 0x00ca4950, 0x00ca49b0, 0x00ca4a10, 0x00ca4a70, 0x00ca4ad0.
- ledger-S026.tsv 合格 count (field 5): **pre 175 → post 200, delta exactly +25** (verified twice: flip script count and independent awk recount; all 25 target VAs confirmed 合格 with 8 fields; file still 1362 lines).
- No source code edited. No other ledger/worktree touched. No pushes / no GitHub writes.

- Lane DONE 2026-12-05 ~08:10 JST.
