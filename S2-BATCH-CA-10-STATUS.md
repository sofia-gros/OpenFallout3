# S2-BATCH-CA-10 status — PC batch build/test + ledger flip (F3BLK-CA-10, 25 rows)

- Lane: S2-BATCH-CA-10. Worktree: PC A:\Project\openfo3-s2-w05, crate fo3_ui.
- Audited commit: 7959db21f153b07481996deece8d01f2f1eb4dac. Actual HEAD at dispatch: **5094afb1c6c0c29f9934c82e29153ab326f57509** (CA-11 slice on top of 7959db2) — fold-forward path taken.
- Fold-forward diff verification (git diff 7959db2..5094afb): 2 files, 288 ins / 5 del. Deleted lines ONLY: lib.rs pub-use line (extended), header doc 250→275 settings / 10→11 blocks, initializer array [fn(); 250]→[275], registered-count assert 250→275 — the established aggregate-extension pattern. NO CA-10 row content deleted. HEAD tree check: TENTH_BLOCK_SETTINGS present; 275 initialize_setting_* fns; 275 setting statics (+2 machinery statics); all 25 CA-10 VA doc comments (0x00ca5490–0x00ca5d90) present, 0 missing; CA-10 tenth_block tests present. **CA-10 block byte-preserved in the descendant. ✓**
- Telemetry before build: RAM 28.6% used; GPU 36.87 °C, util 0%; A: free 112.5 GB, C: free 32.4 GB (both ≥30 GB floor ✓). No anomaly.
- UNPROVEN-MARKER GATE: grep of S2-RA-F3BLK-CA-10-STATUS.md for unproven|modelled|modeled|disclosed → only hit is "disclosed seams" in the flip-ready line (the settled slices 1–9 shared seams, re-judged NON-BLOCKING with reasons; 0x53-gate binary-proven never taken for all 25 names). No unproven/modelled markers. Gate PASS.
- Ledger-S026 pre-flip 合格 count (own read): **225** — matches coordinator-measured baseline 225. ✓

## Build/test run
- HEAD re-verified IMMEDIATELY before the run: **5094afb1c6c0c29f9934c82e29153ab326f57509, tree CLEAN** — this is the HEAD the evidence below belongs to.
- cargo check -p fo3_ui: **PASS** (exit 0). Only warnings: the 2 pre-existing fo3_esm warnings (unused import `Read` in image_space.rs:32; unused mut in dial.rs:471) — none in fo3_ui.
- cargo test -p fo3_ui (full crate suite): **PASS — 63 passed / 0 failed / 0 ignored** (lib 60 = 58 baseline at 7959db2 + CA-11's 2 fold-forward tests; golden_formulas 1; golden_real_data 2; doc 0). CA-10's own tests both ok: `tenth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_tenth_block_setting_once_and_lookup_finds_it`.

## Ledger flip (audit/chunks/ledger-S026.tsv)
- Flipped EXACTLY the 25 RA flip-ready rows to 合格 (verdict field only; all 8 TSV fields preserved per row — verified: all 1361 data rows still have NF=8).
- Flip list (25): 0x00ca5490, 0x00ca54f0, 0x00ca5550, 0x00ca55b0, 0x00ca5610, 0x00ca5670, 0x00ca56d0, 0x00ca5730, 0x00ca5790, 0x00ca57f0, 0x00ca5850, 0x00ca58b0, 0x00ca5910, 0x00ca5970, 0x00ca59d0, 0x00ca5a30, 0x00ca5a90, 0x00ca5af0, 0x00ca5b50, 0x00ca5bb0, 0x00ca5c10, 0x00ca5c70, 0x00ca5cd0, 0x00ca5d30, 0x00ca5d90.
- ledger-S026 合格 counts: **pre = 225 → post = 250** (delta exactly +25; pre matches BOTH the coordinator baseline and this lane's own pre-edit read). Per Improvement #13, no cumulative total recorded.
- No source code edited; no other worktrees/ledgers touched; no pushes.
- Lane DONE 2026-12-05 ~08:3x JST. Result: **BATCH PASS, flip complete.**
