# S2-BATCH-52 status — PC verification + flip, f3blk_00ca0000 slice 2 (ledger-S026, 25 rows)

- Lane start: 2026-12-05 07:09 JST. Target worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, crate fo3_ui, target dir A:\tmp\s2t-w05, CARGO_BUILD_JOBS=5.
- Audited commit (HEAD gate): 483afe16ef205c14dbc8476ece04212be5c89315.
- Pre-flip ledger check (VM): ledger-S026 合格 count = 25; all 25 flip rows currently 関数がない未実装, none already 合格. ✓
- UNPROVEN-marker gate over S2-RA-F3BLK-CA-2-STATUS.md: only hit is "none unproven" in the flip-ready line — non-blocking, consistent with RA verdict 25/25 PASS flip-ready. ✓
- HEAD gate: PASS — HEAD = 483afe16ef205c14dbc8476ece04212be5c89315, branch port/s2-w05, tree clean.
- Telemetry (pre-run): MEM free 72.6%, GPU 36.65C / 0% util / 1079 of 8188 MiB, C: free 32.4 GB (>=30 ✓), A: free 109 GB (>=30 ✓).
- cargo check -p fo3_ui: PASS (fo3_ui zero warnings; only the 2 pre-existing fo3_esm warnings).
- cargo test -p fo3_ui: **PASS — 45 passed / 0 failed** (42 unit incl. all 9 setting_collection tests + 1 golden_formulas + 2 golden_real_data; baseline 43, +2 new slice-2 tests as expected).
- FLIP DONE: 25 rows set to 合格 in ledger-S026.tsv. Ledger pre-count 25 → post-count **50** (exactly as required). Diff check: only the verdict column of the 25 rows changed; all other columns/rows byte-identical.
- Flip list (25): 0x00ca0990, 0x00ca09f0, 0x00ca0a50, 0x00ca0ab0, 0x00ca0b10, 0x00ca0b70, 0x00ca0bd0, 0x00ca0c30, 0x00ca0c90, 0x00ca0cf0, 0x00ca0d50, 0x00ca0db0, 0x00ca0e10, 0x00ca0e70, 0x00ca0ed0, 0x00ca0f30, 0x00ca0f90, 0x00ca0ff0, 0x00ca1050, 0x00ca10b0, 0x00ca1110, 0x00ca1170, 0x00ca11d0, 0x00ca1230, 0x00ca1290.
- No pushes / no GitHub writes. Worktree untouched (read-only git checks only).
- Lane DONE 2026-12-05 ~07:13 JST.
