# S2-BATCH-CA-9 status — PC batch build/test + ledger flip, F3BLK-CA-9 (25 rows)

- Lane: S2-BATCH-CA-9. Worktree PC A:\Project\openfo3-s2-w05, crate fo3_ui.
- WATCHDOG: cargo check+test for fo3_ui starting ~08:1x JST 2026-12-05 on PC (windowless, private target A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3).

## Fold-forward verification
- Audited commit: eac3d599a3fe6dbec252a0f074c951748f942782 (CA-9).
- PC HEAD at dispatch: 7959db21f153b07481996deece8d01f2f1eb4dac ("port S026 setting initializers CA-10: tenth block of 25 (0x00ca5490-0x00ca5d90)") — direct descendant of eac3d59 (git merge-base --is-ancestor = OK), tree clean.
- Diff eac3d59→7959db2: 2 files (lib.rs, setting_collection.rs), 286 insertions / 5 deletions. Line-level Compare-Object of both files at eac3d59 vs HEAD: the ONLY old-only lines are the 5 aggregate lines (header doc 225→250 settings / 9→10 blocks, initializer array [fn(); 225]→[250], registered-count assert 225→250, lib.rs pub-use line extended with TENTH_BLOCK_SETTINGS). CA-9 content (25 statics, NINTH_BLOCK_SETTINGS, 25 initializer fns, CA-9 tests) byte-preserved — 0 CA-9-related old lines missing in HEAD. Fold-forward ACCEPTED per Improvement #17.

## Telemetry (before build)
- RAM used 27.2%; GPU 36.95°C, util 0%, VRAM 1079/8188 MiB; A: free 112.5 GB; C: free 32.4 GB (both ≥30 GB floor). No anomaly.

## Gate grep (RA record)
- grep -i "unproven|modelled|modeled|disclosed|disclosure" on S2-RA-F3BLK-CA-9-STATUS.md: ONE hit — the word "disclosed" in the flip-ready summary referring to the shared seams settled in slices 1–8, each re-judged NON-BLOCKING with reasons in the RA record (incl. 0x53-gate binary-proven never taken for all 25 rows: first name bytes 0x66/0x69 ≠ 0x53). No "unproven"/"modelled" markers. Gate: PASS (record clean per brief).

## Ledger baseline
- ledger-S026.tsv pre-flip 合格 count (this lane's own read): 200 — matches coordinator-measured baseline 200 at dispatch. All rows have exactly 8 TSV fields (1362 rows). Target rows: lines 202–226, VAs 0x00ca4b30–0x00ca5430, all currently 関数がない未実装 in field 5.

## HEAD actually built (hardening)
- Re-verified IMMEDIATELY before the run: HEAD = 7959db21f153b07481996deece8d01f2f1eb4dac, `git status --porcelain` empty (clean). All evidence below belongs to this HEAD.

## Build/test result (PC, windowless, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3)
- `cargo check -p fo3_ui`: PASS (exit 0). Only warnings: the 2 pre-existing fo3_esm warnings (unused import `Read` in image_space.rs:32; unused `mut` in dial.rs:471). No warnings in fo3_ui.
- `cargo test -p fo3_ui`: **61 passed / 0 failed / 0 ignored** — lib unittests 58, golden_formulas 1, golden_real_data 2, doc-tests 0. Exit 0.
  - Baseline at eac3d59 was 59/0 (lib 56 + golden 3); the +2 lib tests are CA-10's tenth-block tests, as expected for the fold-forward descendant. CA-9's own 2 tests both ok: `ninth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_ninth_block_setting_once_and_lookup_finds_it`.

## Ledger flip — DONE
- File: ~/workspace/openfallout3/audit/chunks/ledger-S026.tsv — flipped EXACTLY the 25 RA flip-ready rows (field 5: 関数がない未実装 → 合格), all other 7 fields per row preserved byte-wise; all 1362 rows still have exactly 8 TSV fields.
- Flip list (25 VAs): 0x00ca4b30, 0x00ca4b90, 0x00ca4bf0, 0x00ca4c50, 0x00ca4cb0, 0x00ca4d10, 0x00ca4d70, 0x00ca4dd0, 0x00ca4e30, 0x00ca4e90, 0x00ca4ef0, 0x00ca4f50, 0x00ca4fb0, 0x00ca5010, 0x00ca5070, 0x00ca50d0, 0x00ca5130, 0x00ca5190, 0x00ca51f0, 0x00ca5250, 0x00ca52b0, 0x00ca5310, 0x00ca5370, 0x00ca53d0, 0x00ca5430 (ledger lines 202–226).
- ledger-S026 合格 counts: **pre-flip 200 → post-flip 225** (delta exactly +25; pre matches BOTH the coordinator baseline 200 and this lane's own pre-edit read).
- Per Improvement #13: no cumulative total recorded here — only this flip list + ledger-S026 pre/post counts.
- No source code edited. No other worktrees/ledgers touched. No pushes / no GitHub writes.

**VERDICT: BATCH PASS — check PASS, test 61/0 at HEAD 7959db2 (fold-forward of eac3d59), 25 rows flipped, ledger-S026 200 → 225.**
- Lane DONE 2026-12-05 ~08:2x JST.
