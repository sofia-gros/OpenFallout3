# S2-REPAIR-APPLY — STATUS: COMPLETE (2026-12-06, VM)

Applied coordinator-approved REPAIR-PREP groups A+B+C+D; E verify-only.
Scripts + logs: step2-scratch-repair-apply/ (apply.py, apply2.py,
apply-log.json, apply2-log.json). Backups of ALL 435 ledgers
(pre-edit) in step2-scratch-repair-apply/backup/ + backup-sha256.txt.

## Census (top-level audit/chunks/ledger-*.tsv, FNR>1, from raw records)
| class | before | after | delta |
|---|---|---|---|
| 合格 | 5,779 | 5,779 | 0 ✓ |
| 関数がない未実装 | 23,196 | 23,087 | −109 (= C −110, D +1) ✓ |
| 現代化層 | 51,013 | 51,123 | +110 ✓ |
| 関数あるが中身が違う | 654 | 654 | 0 |
| データ差異 | 286 | 286 | 0 |
| 移植側にのみ存在 | 238 | 238 | 0 |
| SPLIT-FOLDED | 226 | 226 | 0 |
| PASS | 19 | 19 | 0 |
| (no field 5) | 11 | 11 | 0 |
| NOT-YET-READ | 4 | 4 | 0 |
| TOTAL rows | 81,426 | 81,427 | +1 (D row) ✓ |
All expected impacts match EXACTLY. Nothing was flipped to 合格.

## Diff audit (every touched file vs backup)
30 files changed, 783 lines + 1 appended line. Every changed line is
an intended item line (cross-checked per file: S025 638 = C103 +
A10 521 + A11 8 + A11sub 4 + A12 1 + B16 1; S001 58 = A9 21 + A4 24 +
A1/A2/A3/A6×2/A8 6 + A20 7; S052 39; S027 4; S028 3; G072 7 + D
append; all other files 1–4 lines each, all item lines). Exactly 110
lines changed ONLY in field 5 (= group C); no A/B line changed
field 5; no row outside the item list changed in any file.

## Group A — applied 16 items / skipped 3
Applied: A1 (S001:414 SIG int* + note), A2 (S001:527 f8), A3
(S001:786, re-verified: 0x41e760 calls 0x41e540 at 0x41e7a6),
A4 (23 colon-init rows + CALL Base() row 0x41e480; per-row objdump
direct-call check passed for all 24; named examples fully verified),
A6 (S001:257/521 TLS rendering), A8 (S001:36 base 0xf462b4),
A9 (TSV 21 DESYNC annotations), A10 (522 phantom ctor elements
removed: 521 in S025 per classified.json + 522nd at S026:1314 — the
prep attributed the set to S025; spot bodies 0x00c828a0/0x00c82900
verified ctor-free), A11 (8 two-space rows + 4 escape-literal rows:
Data\/Saves\ halved, \" → " in 0x00c86630/0x00c86650; the \r\n
escape in 0x00c86650 left as the trace escape convention),
A12 (S025 0x00c955d0 byte-AL annotation), A13 (G060:97 loop-inside-
block + priority gate), A14 (G060:98 +0xd array-size relabel),
A15 (G060:272 f2/f6 → NiBSplineFloatInterpolator::SaveBinary),
A16 (S026:1314 DAT_00f6269c → DAT_00f621e0), A17 (S018:146),
A18 (G013:266, re-verified first-hand: +0x44/+0x34/+0x24 destroy_
buffer headers in body order), A19 (G072:43/44/45 f3/f6 RTTI
corrections + :11 jmp 0x831b00), A20 (R2 ×5 + R51 ×2, re-verified:
bodies call only lookup/remove/ALLOC/Add, no ctor call).
Skipped: A5 — RE-VERIFICATION FAILED the prep claim: ledger already
renders single backslash-n (bytes 0x5c 0x6e; no double-backslash
pair in the row); exe string holds real 0x0a bytes; stated edit is
a no-op. A7 — prep marks it optional/cosmetic; not applied.

## Group B — applied 12 items / verify-only 3 / no-edit 1
Applied: B1 (G041:18 f8 annotation only, NO re-key, per corrected
disposition), B5 (G060:368 f2/f6), B6 (G073:79 + G072:57 f2/f6),
B9 (TSV 39 S052 MIS-KEYED DUPLICATE annotations), B10 (TSV 5
VA/BODY MISMATCH), B11 (TSV 14 KEYING DEFECT), B12 (G068:463,
G072:484, G347:416 marker annotations), B13 (G348:85), B14
(G072:492), B15 (G016:209 + G061:26 F4 label notes), B16 (S025:844
f1 → 0x00c00d1f). (TSV B total 58 rows: 57 applied in apply2 after
bare-hex key normalisation + G302:49 applied in apply.py.)
Verify-only (annotations already present, confirmed): B3 (G349:174),
B4 (G060:11/12/13), B7 (G061:32 VA-MISMAP already in f8),
B8 (G067:212 VA-MISMAP already in f8 — second-hand item; found
already applied, no edit needed).
No-edit: B2 — G072:66 keeps its key; the ARB VA-MIS-BINDING
annotation and the PASS basis are already recorded in its field 8;
the D1 row was appended per the coordinator task text (no re-key
option taken by this lane).

## Group C — applied 110/110, skipped 0
S025 103 + S027 4 + S028 3, every row verified 関数がない未実装
before the flip to 現代化層. No row was forced.

## Group D — applied 1
New row appended as the last line of ledger-G072.tsv:
0x00aaa050 BSMultiBoundNode::LoadBinary, verdict 関数がない未実装,
fields exactly per prep D1 (f7 = applying-lane port search note:
fo3_nif has a BSMultiBoundNode block struct but no LoadBinary
counterpart). NOTE: key 0x00aaa050 now appears twice in G072 (the
pre-existing :66 row + this new row) because B2's re-key was not
taken — coordinator to resolve if undesired.

## Group E — verify-only, all confirmed present
E5 set: G060:11/12/13/368 ARB annotations ✓, G073:79 ✓, G072:57 ✓,
G349:174 ✓, G072:66 ✓, G060:391 VERIFIED note ✓, G060:272
VA-MIS-TITLE ✓, S025 G-C coordinator notes 103/103 ✓.
TSV E row S028:526 (0x00cffea0): untouched, no classification
change, per its explicit C3 exclusion. E1–E4/E6–E10 are no-action
items by the prep's own disposition; nothing edited for them.

## Notes for coordinator
- A10's 522nd row lives in ledger-S026 (:1314), not S025 as the
  prep's group heading states; its phantom element was removed and
  A16's DAT correction applied to the same line.
- A5's prep claim does not hold against current ledger bytes
  (already single-backslash rendering) — flagged for prep record.
- This lane changed ledger classifications and text only; the
  step-2 PASS total reads 5,779 after the repair, as required.
