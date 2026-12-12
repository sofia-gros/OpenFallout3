# S2-BATCH-CA-11 status — PC batch build/test + ledger flip, F3BLK-CA-11 (25 rows) — DONE, FULL PASS + FLIPPED

- Lane: S2-BATCH-CA-11. Worktree: PC A:\Project\openfo3-s2-w05, crate fo3_ui. No source code edited; no other worktrees/ledgers touched; no pushes.
- Audited commit: 5094afb1c6c0c29f9934c82e29153ab326f57509. **HEAD actually built: 81238ee50cb93005709349b121558bf6726da867** (CA-12 descendant of 5094afb) — fold-forward path (Improvement #17).
- Fold-forward diff verification (5094afb..81238ee; full diff saved at step2-scratch-batch-ca-11/diff_ca11_ca12.txt): 2 files changed, 288 insertions / 5 deletions. The 5 deleted lines are ONLY aggregate extensions: lib.rs pub-use line (adds TWELFTH_BLOCK_SETTINGS; ELEVENTH_BLOCK_SETTINGS retained), header doc 275→300 settings / 11→12 blocks, initializer array `[fn(); 275]`→`[300]`, registered-count assert 275→300. NO CA-11 row content (25 statics, ELEVENTH_BLOCK_SETTINGS entries, 25 initializer fns, CA-11 tests) deleted or modified — CA-11 block byte-preserved ✓.
- HEAD-stability (hardening): HEAD = 81238ee + clean tree verified immediately before the run, mid-run, and post-run — unchanged throughout. Evidence below belongs to 81238ee.
- Telemetry (pre-build): RAM used 28.5%, GPU temp ~37 °C, A: free 112.2 GB, C: free 32.4 GB (both ≥ 30 GB floors ✓). No anomalies.
- Build/test run: `cargo check -p fo3_ui` PASS (===CHECK_OK===), then `cargo test -p fo3_ui`, private target dir A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, windowless via ssh-pc.sh. Full log: step2-scratch-batch-ca-11/build_test.log. Exit 0.
  - lib unit tests: **62 passed / 0 failed** (60 at 5094afb baseline + 2 CA-12 tests from the fold-forward descendant; CA-11's two tests `eleventh_block_settings_carry_measured_names_and_value_bits` and `register_inserts_each_eleventh_block_setting_once_and_lookup_finds_it` both ok)
  - tests/golden_formulas.rs: 1 passed / 0 failed
  - tests/golden_real_data.rs: 2 passed / 0 failed
  - Doc-tests: 0
  - **Total: 65 passed / 0 failed**
  - Warnings: only the 2 pre-existing fo3_esm warnings (unused import `Read`; unneeded `mut`) — none in fo3_ui.
- UNPROVEN-MARKER GATE: `grep -niE 'unproven|modelled|modeled|disclos'` on S2-RA-F3BLK-CA-11-STATUS.md → single hit: the flip-ready line's "shared disclosed seams settled in slices 1–10" — standing disclosed seams re-judged NON-BLOCKING by RA with reasons (0x53-gate binary-proven never-taken for all 25 names). No unproven/modelled markers. GATE PASS.
- Ledger flip (~/workspace/openfallout3/audit/chunks/ledger-S026.tsv): exactly the 25 RA flip-ready rows flipped 関数がない未実装 → 合格, all 8 TSV fields preserved per row (field-count verified). Flip list (VAs): 0x00ca5df0, 0x00ca5e50, 0x00ca5eb0, 0x00ca5f10, 0x00ca5f70, 0x00ca5fd0, 0x00ca6030, 0x00ca6090, 0x00ca60f0, 0x00ca6150, 0x00ca61b0, 0x00ca6210, 0x00ca6270, 0x00ca62d0, 0x00ca6330, 0x00ca6390, 0x00ca63f0, 0x00ca6450, 0x00ca64b0, 0x00ca6510, 0x00ca6570, 0x00ca65d0, 0x00ca6630, 0x00ca6690, 0x00ca66f0.
- ledger-S026 合格 counts: **pre-flip 250 → post-flip 275** (delta exactly +25; pre-flip matches BOTH the coordinator-measured baseline of 250 and this lane's own pre-edit read; post-flip independently re-verified by awk count = 275). Per Improvement #13, no cumulative total recorded.
- Lane DONE 2026-12-05 ~08:4x JST.
