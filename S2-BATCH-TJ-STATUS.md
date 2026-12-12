# S2-BATCH-TJ — Flip 253 THUNK-JMP rows to 合格 — STATUS
Lane: S2-BATCH-TJ | Type: ledger-only (no code, no PC work)
Started: 2026-12-06 08:26 JST (task dispatch) | Completed: 2026-12-06 JST
Proof chain: TJ-IMPL e1aef79 + TJ-FIX 72e8414; RA-TJ-2 PASS 253/253; CK-TJ PASS-equivalent (coordinator arbitration 2026-12-06 08:26 JST, STEP2-STATUS.md).
Row list (binding): ~/workspace/openfallout3/step2-scratch-mech-thunkjmp-prep/thunkjmp_rows.tsv (253 data rows)

## RESULT: DONE — 253 flips landed, all post-checks green.

## Binding checks (before any edit) — PASS
- Recounted field-5 distribution over the 253 listed rows in the actual ledgers: 関数がない未実装 251 + 関数あるが中身が違う 2 — matches required distribution and the rows file's verdict_now column.
- VA verification: field 1 of every target line matches the row's VA numerically — 253/253, 0 mismatches, 0 missing/out-of-range.
- (ledger, line) keys unique: 253.
- UNPROVEN-MARKER GATE: the row list IS the RA-TJ-2 audited set (253/253 PASS); no row outside it.
- Ledger-wide 合格 total before (recounted mechanically over all ledgers in audit/chunks/): 6,123 — matches coordinator.

## Backups
- 43 ledgers backed up as <name>.bak-batch-tj in audit/chunks/ BEFORE editing.

## Flips
- Field 5 of exactly the 253 listed lines set to 合格. Nothing else changed.

## Post-checks — ALL GREEN
- (a) All 253 rows now read 合格; VAs unchanged.
- (b) Per-ledger deltas sum to +253 (each ledger's delta equals its row count).
- (c) Diff vs .bak-batch-tj backups: exactly 253 changed lines, exactly the target set, every change is field-5 only (all other fields byte-identical).
- (d) Ledger-wide 合格 total after (mechanical recount): 6,376 = 6,123 + 253 ✓

## FROM/TO per ledger (合格 count)
| ledger | FROM | TO | delta |
|---|---|---|---|
| ledger-G016.tsv | 22 | 23 | +1 |
| ledger-G018.tsv | 10 | 11 | +1 |
| ledger-G019.tsv | 11 | 12 | +1 |
| ledger-G020.tsv | 18 | 22 | +4 |
| ledger-G025.tsv | 5 | 6 | +1 |
| ledger-G031.tsv | 1 | 4 | +3 |
| ledger-G041.tsv | 2 | 14 | +12 |
| ledger-G042.tsv | 0 | 1 | +1 |
| ledger-G060.tsv | 37 | 57 | +20 |
| ledger-G061.tsv | 96 | 100 | +4 |
| ledger-G062.tsv | 3 | 13 | +10 |
| ledger-G067.tsv | 166 | 177 | +11 |
| ledger-G068.tsv | 54 | 58 | +4 |
| ledger-G072.tsv | 107 | 136 | +29 |
| ledger-G073.tsv | 3 | 5 | +2 |
| ledger-G091.tsv | 0 | 1 | +1 |
| ledger-G141.tsv | 0 | 2 | +2 |
| ledger-G142.tsv | 0 | 1 | +1 |
| ledger-G170.tsv | 0 | 2 | +2 |
| ledger-G192.tsv | 0 | 1 | +1 |
| ledger-G291.tsv | 0 | 1 | +1 |
| ledger-G294.tsv | 48 | 50 | +2 |
| ledger-G344.tsv | 1 | 6 | +5 |
| ledger-G345.tsv | 13 | 27 | +14 |
| ledger-G347.tsv | 2 | 16 | +14 |
| ledger-G348.tsv | 7 | 28 | +21 |
| ledger-G349.tsv | 10 | 17 | +7 |
| ledger-G350.tsv | 18 | 20 | +2 |
| ledger-G351.tsv | 1 | 6 | +5 |
| ledger-S001.tsv | 567 | 568 | +1 |
| ledger-S004.tsv | 34 | 35 | +1 |
| ledger-S005.tsv | 4 | 9 | +5 |
| ledger-S006.tsv | 1 | 21 | +20 |
| ledger-S009.tsv | 19 | 23 | +4 |
| ledger-S010.tsv | 4 | 6 | +2 |
| ledger-S012.tsv | 16 | 18 | +2 |
| ledger-S013.tsv | 16 | 22 | +6 |
| ledger-S015.tsv | 14 | 15 | +1 |
| ledger-S016.tsv | 6 | 7 | +1 |
| ledger-S017.tsv | 14 | 36 | +22 |
| ledger-S019.tsv | 7 | 10 | +3 |
| ledger-S020.tsv | 35 | 37 | +2 |
| ledger-S022.tsv | 1 | 2 | +1 |
| **TOTAL** | **6,123 (all ledgers)** | **6,376 (all ledgers)** | **+253** |

STEP2-STATUS.md NOT edited (per instructions).
