# S2-BATCH-56 — PC batch verification + flip (F3BLK-CA-3/4/5, ledger-S026)

- Started: 2026-12-05 07:33 JST
- Target: PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05, crate fo3_ui, target A:\tmp\s2t-w05, CARGO_BUILD_JOBS=4
- Flip list: 75 rows in ledger-S026.tsv — CA-3 0x00ca12f0–0x00ca1bf0, CA-4 0x00ca1c50–0x00ca2550, CA-5 0x00ca25b0–0x00ca2eb0 (0x60 steps, 25 each). Exact VAs cross-checked against S2-W3-F3BLK-CA-{3,4,5}-STATUS.md tables — match.
- Pre-flip ledger check: 合格 count = 50; all 75 flip rows present, verdict 関数がない未実装, none already 合格. OK.
- UNPROVEN-marker gate: grep over S2-RA-F3BLK-CA-{3,4,5}-STATUS.md — one hit only: CA-3 line 57 "...none re-litigated, none unproven" — benign (asserts none unproven). CA-4/CA-5: no hits. Gate PASS.
- Evidence on record accepted: RA CA-3/4/5 each 25/25 PASS, CK CHECK-PASS each.
- HEAD gate: HEAD=800cc9dfcfc96cd9c4da1b0563b9c5b428c338e0, branch port/s2-w05, tree clean (porcelain empty). HEAD is descendant of ac61b45; ONLY extra commit = 800cc9d "port S026 sixth block: 25 Setting initializers 0x00ca2f10-0x00ca3810" (F3BLK-CA-6 slice). => Fold-forward case 2 applies — PROCEED. CA-6 rows NOT flipped.
- Telemetry (pre-run): MEM used 28.6%, C: free 32.4 GB (>=30 OK), A: free 108.9 GB (>=30 OK), GPU nvidia-smi csv: 36.87, 0 %, 1079 MiB / 8188 MiB.
- cargo check -p fo3_ui: PASS (only 2 pre-existing fo3_esm warnings).
- cargo test -p fo3_ui: PASS — unit 50 passed / 0 failed (incl. third_block, fourth_block, fifth_block setting tests), golden_formulas 1/1, golden_real_data 2/2, doc 0. Total 53 passed / 0 failed.
- FLIP DONE: exactly 75 rows changed to 合格 (verdict column only). Post-flip ledger-S026 合格 count = 125 (pre 50 + 75). CA-6 rows untouched.
- RESULT: BATCH-56 COMPLETE — full PASS, flip applied.
