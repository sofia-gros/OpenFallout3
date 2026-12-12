# S2-BATCH-39 — HKPGPMESH-IMPL4 PC build/test batch (STEP 2)

- Lane: S2-BATCH-39-HKPGPMESH-IMPL4 (PC build/test, windowless, overnight safety mode)
- Date: 2026-12-05 (JST)
- Worktree: A:\Project\openfo3-s2-w24 @ ae878d02e6396c9317b5dfafbec4865c399b81f6 (branch port/s2-w24, clean — STATUS_LINES=0, verified in run)
- Crate: fo3_physics. cargo = C:\Users\metal\.cargo\bin\cargo.exe, CARGO_TARGET_DIR=A:\tmp\s2t-w24 (A: only), CARGO_BUILD_JOBS=5.
- Script staged at A:\Project\openfo3-re\staging\batch39.ps1 (ASCII-only; scp options inline and quoted). Local copies: step2-scratch-batch39/batch39.ps1, step2-scratch-batch39/batch39-run.log.
- No pushes, no GitHub writes. No flagged-output incident occurred (the PowerShell NativeCommandError lines in the run log are the standard stderr-through-Tee display artifact; cargo exit codes were captured as 0).

## Records on file
- S2-RA-HKPGPMESH-IMPL4-STATUS.md = 4/4 PASS (00e1a7a0, 00e1aec0, 00e1ce10, 00e24b70; all seams NON-BLOCKING with reasons).
- S2-CK-HKPGPMESH-IMPL4-STATUS.md = CHECK-PASS.

## UNPROVEN-MARKER GATE
Extended-list grep (unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named) over:
- S2-W3-HKPGPMESH-IMPL4-STATUS.md — 3 hits, all on lines 40/43/45:
  - Line 40 "00e15020 (LocalVec::set unproven)" and "00e1d900/00e22de0 (0x01268370-family globals unproven)" — disposition: these are named EXCLUDED rows, not among the 4 flip rows; do not block.
  - Line 43 "00e1de00: ... its result cannot be proven while those callees are unproven" — disposition: excluded row 00e1de00, not flipped; does not block.
  - Line 45 "00e21100: ... the rebuild's core step is unproven" — disposition: excluded row 00e21100, not flipped; does not block.
- S2-RA-HKPGPMESH-IMPL4-STATUS.md — ZERO hits.
Gate PASSED: every hit attaches only to excluded rows; all seams for the 4 flip rows are explicitly judged NON-BLOCKING in the RA record.

## Telemetry (overnight safety)
- before: mem_used_pct=27.5, commit_bytes=12965834752, cpu_pct=1, gpu=38.04 C, 0 %, 1061 MiB, diskA=101.75 GB free, diskC=32.41 GB free (both >= 30 GB floor)
- mid: mem_used_pct=27.6, commit_bytes=12979486720, cpu_pct=3, gpu=38.04 C, 0 %, 1061 MiB, diskA=101.75, diskC=32.41
- end: mem_used_pct=27.8, commit_bytes=13017133056, cpu_pct=2, gpu=38.07 C, 0 %, 1061 MiB, diskA=101.74, diskC=32.41
- No anomaly (no WHEA/driver reset/temp/load excursion).

## Build / test (PC)
- cargo check -p fo3_physics: CHECK_EXIT=0.
- cargo test -p fo3_physics: TEST_EXIT=0 — suites: 3 lib + 1 integration (cell_unload_test) + 0 doc = 4 passed / 0 failed / 0 ignored.
- FULL PASS.

## Flip
- Exactly 4 rows flipped in audit/chunks/ledger-G145.tsv: 00e1a7a0, 00e1aec0, 00e1ce10, 00e24b70. Each row's prior verdict verified as 関数がない未実装 before flipping, now 合格.
- Ledger 合格 count: 93 -> 97 (exactly +4, verified after flip).
- STEP2-STATUS.md totals chain updated with only this delta: "BATCH-39 HKPGPMESH-IMPL4 +4 → 1,113" (live chain head at flip time was BATCH-38 → 1,109). No other totals text touched.
