# S2-BATCH-F4-M4C STATUS

Lane: PC snapshot-test + ledger-flip for family #4 M4c (commit e9bd36b on port/s2-w80)
Started: 2026-12-06 02:29 JST (dispatch)

## Stage log
- Status file created.
- Pre-flip recount (VM, top-level audit/chunks/ledger-*.tsv, FNR>1, field5==合格): TOTAL 5790. G013=0, S013=14, S024=6. NOTE: brief's expected post-flip per-ledger counts (G013 1, S013 8, S024 1) match only G013 against my measured pre-counts; S013/S024 pre-counts measured here are 14 and 6, so post-flip expected from measurement = 15 and 7. All 3 target lines verified: field5 == 関数がない未実装 (FROM), field1 matches canon VA (005d8c80 / 00613740 / 00bf5510), 8 fields each.
- Snapshot: PC HEAD verified e9bd36b on port/s2-w80; git archive -> A:\Project\snap-f4m4c.tar (15,964,160 B); scp down (inline quoted options); extracted on VM; ALL mtimes reset to NOW. bs_simple_array_dtors.rs blob verified: archive file is CRLF; LF-normalized git-blob SHA-1 == 2548f55a5646184647f4660dc5dd8441b38909c8 ✓ (same post-normalization check as CK).
- VM scoped test: **471 passed / 0 failed** — EXACT expected match; exit 0; genuine-compile evidence in test.log: `Compiling fo3_gamebryo_core v0.1.0 (.../step2-scratch-batch-f4-m4c/tree/crates/fo3_gamebryo_core)`; doc-tests 0/0. Snapshot target dir deleted after run; PC archive A:\Project\snap-f4m4c.tar deleted (verified TAR_GONE).

## Flip result (byte-level, field 5 ONLY, python split/rejoin on \n and \t)
FROM re-verified immediately before edit on all 3 lines (field5 == 関数がない未実装, field1 == canon VA, 8 fields).
- ledger-G013.tsv line 266 (005d8c80): 関数がない未実装 → 合格; count 0 → 1
- ledger-S013.tsv line 341 (00613740): 関数がない未実装 → 合格; count 14 → 15
- ledger-S024.tsv line 339 (00bf5510): 関数がない未実装 → 合格; count 6 → 7
- Line counts and field counts unchanged; each ledger +1 exactly.

## Post-flip recount
- Cumulative total: **5790 → 5793** (+3 exactly) ✓ (pre-total 5790 also equals M4B lane's post-flip total — cross-validated)
- DISCREPANCY NOTE: brief's expected per-ledger post counts were G013 1 / S013 8 / S024 1. Measured pre-counts were G013 0 / S013 14 / S024 6, so measured post-counts are 1 / 15 / 7. G013 matches the brief; S013 and S024 differ from the brief's expectation, but each increased by exactly 1 and the cumulative total by exactly 3, with the pre-total independently matching M4B's post-total. The brief's S013/S024 expected numbers appear stale; the flips themselves are exact.

Status: COMPLETE — snapshot 471/0, 3 flips done, total 5793.
- Ledger flips (3 rows): pending
- Recount + report: pending

## Proven inputs (not re-audited)
- Commit e9bd36b231d5e58f1bc0a0c6eab7f22c981b1bc6, branch port/s2-w80, base 185d1ec
- RA PASS x3 (G013 0x005d8c80, S013 0x00613740, S024 0x00bf5510), CK PASS, blob 2548f55a5646184647f4660dc5dd8441b38909c8 expected for bs_simple_array_dtors.rs
- Implementer PC run: 471/0 (baseline 462/0)

## Flip list
1. audit/chunks/ledger-G013.tsv line 266 — 0x005d8c80 — FROM 関数がない未実装 → TO 合格
2. audit/chunks/ledger-S013.tsv line 341 — 0x00613740 — FROM 関数がない未実装 → TO 合格
3. audit/chunks/ledger-S024.tsv line 339 — 0x00bf5510 — FROM 関数がない未実装 → TO 合格
