# S2-BATCH-50 status — PC verification + flip, ledger-S026, 25 rows (f3blk_00ca0000 slice 1)

- Lane start: 2026-12-05 06:57 JST. DONE 2026-12-05 ~07:03 JST.
- Target: PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05, expected HEAD b039100244fd9b4ff8fefc31e1a66885c9db55b1 — VERIFIED MATCH, tree clean. Crate fo3_ui, target dir A:\tmp\s2t-w05, CARGO_BUILD_JOBS=5.
- Note: first cargo invocation failed on a cmd `set` trailing-space parsing error for CARGO_BUILD_JOBS (no build ran); re-ran with quoted `set "VAR=value"` — succeeded. Not a code failure.

## Telemetry
- Pre: MEM_USED_PCT=27.5, MEM_FREE_GB=23.13, C_FREE_GB=32.38 (>=30 OK), A_FREE_GB=109.06 (>=30 OK), nvidia-smi csv (temp,util,mem_used,mem_total): 36.68, 0 %, 1079 MiB, 8188 MiB.
- Post (run was ~6 s, no mid-run telemetry needed): MEM_USED_PCT=27.2, MEM_FREE_GB=23.23, C_FREE_GB=32.38, A_FREE_GB=109.05, nvidia-smi csv: 36.68, 0 %, 1079 MiB, 8188 MiB.

## PC verification (ONE scoped run)
- `cargo check -p fo3_ui`: PASS. fo3_ui zero warnings; only 2 pre-existing warnings in untouched dependency fo3_esm (unused import image_space.rs, unused mut dial.rs).
- `cargo test -p fo3_ui` (full crate, establishes fo3_ui baseline): PASS — unit 40 passed / 0 failed, golden_formulas 1/0, golden_real_data 2/0, doc-tests 0/0. Total 43 passed, 0 failed.

## Flip (ledger-S026.tsv only)
- Pre-flip ledger-S026 合格 count: 0 (census: 1360 未実装 / 1 現代化層 / 0 合格, 1361 rows). All 25 listed rows verified NOT already 合格 (all 関数がない未実装).
- Flipped exactly 25 rows to 合格: 0x00ca0030, 0x00ca0090, 0x00ca00f0, 0x00ca0150, 0x00ca01b0, 0x00ca0210, 0x00ca0270, 0x00ca02d0, 0x00ca0330, 0x00ca0390, 0x00ca03f0, 0x00ca0450, 0x00ca04b0, 0x00ca0510, 0x00ca0570, 0x00ca05d0, 0x00ca0630, 0x00ca0690, 0x00ca06f0, 0x00ca0750, 0x00ca07b0, 0x00ca0810, 0x00ca0870, 0x00ca08d0, 0x00ca0930.
- Post-flip ledger-S026 合格 count: 25 (increase EXACTLY +25, 0 -> 25; census now 1335 未実装 / 1 現代化層 / 25 合格, 1361 rows). No cumulative/project total recorded (coordinator recomputes by census).
- The four shared disclosed seams from RA S2-RA-F3BLK-CA-1 were NOT re-litigated (non-blocking per gate note); all 25 flipped per RA 25/25 PASS.
