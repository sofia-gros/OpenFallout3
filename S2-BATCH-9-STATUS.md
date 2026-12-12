# S2-BATCH-9 — PC build/test-only batch — DONE, BARTER PASS, 2 rows flipped

Lane: S2-BATCH-9 (PC build/test only; NO code fixes, no commits, no pushes).
Item: BARTER — worktree A:\Project\openfo3-s2-w05 @ 37e53e8, crate fo3_ui.
Flip records on record before this batch: S2-V-BARTER-RERUN substance
re-audit PASS (items 1–3; item 4 naming FAIL at the old HEAD 42410c3),
S2-W1-BARTER-NAMINGFIX (the 2 golden_gen.py docstrings rewritten at
37e53e8, independently re-verified — naming blocker resolved),
S2-CK-BARTER VM cargo-check PASS at 37e53e8.

## Telemetry (overnight safety mode)

- Before first build: memory used 27.5%, commit 12,846,059,520 /
  35,352,170,496 bytes, GPU temp 38.21 C / util 0% / power [N/A] /
  1061 MiB (nvidia-smi), disk A: 102.92 GB free / C: 32.63 GB free
  (floor 30 GB each — OK).
- Mid-batch (after test): memory used 27.7%, commit 12,851,154,944 /
  35,352,170,496 bytes, GPU temp 38.18 C / util 0% / 1061 MiB,
  disk A: 102.93 GB / C: 32.63 GB.
- No anomaly (no WHEA / driver reset / thermal or load excursion).
  No execution-risk flag interrupted this lane.

## Verification of state

- `git rev-parse HEAD` = 37e53e82d6153916510f06eedaad8f69ec6c433b (expected).
- `git status --porcelain` = empty (clean tree), re-checked after the run.

## Commands (PC, windowless SSH)

cargo = C:\Users\metal\.cargo\bin\cargo.exe, CARGO_TARGET_DIR=A:\tmp\s2t-w05,
CARGO_BUILD_JOBS=5. Logs on PC: A:\Project\openfo3-re\staging\s2-batch9-check.log
and s2-batch9-test.log.

- `cargo check -p fo3_ui` → **exit 0** (only the 2 pre-existing fo3_esm
  warnings: unused import `Read`, unused-mut — none in fo3_ui).
- `cargo test -p fo3_ui` → **exit 0 — 36 passed / 0 failed / 0 ignored**
  (33 unit + golden_formulas_differential 1 + golden_real_data 2 + 0 doc).

## Flip (STEP2-STATUS.md updated: per-file entry + totals 746 → 748 + PC QUEUE STATE line)

Both flip records exist for this exact HEAD: independent re-audit PASS
(S2-V-BARTER-RERUN items 1–3 + naming blocker fixed/re-verified by
S2-W1-BARTER-NAMINGFIX at 37e53e8) AND this batch's PC build/test PASS.

**FLIPPED 2 rows** — exactly the scope the records prove:
- Ledger-S011 row 102 — 00585530 (merchant buy factor), divergent → verified-PASS.
- Ledger-S011 row 103 — 005855b0 (merchant sell factor), divergent → verified-PASS.

Nothing else flipped: the price rows are golden-TSV data rows, not ledger
rows (per S2-V-BARTER-RERUN's note on the brief's row reference); the TSV
regeneration itself was re-audit-verified (98/98 merchant + 243/243 price
rows exact) as evidence for the 2 function rows above.

PC slot released.
