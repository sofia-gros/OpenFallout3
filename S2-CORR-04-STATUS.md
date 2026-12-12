# S2-CORR-04 STATUS — ledger reclassification of the NiSprintf overflow class to 「バグ修正済み」 (手順⑦の②)

Lane: CORR-04 (ledger reflect only — no port code modified, nothing pushed).
Date: 2026-12-07 (JST). Reflect dir: step2-verify-coord/ledger-reflect-71/
(script reflect_corr04.py, log reflect_corr04.log, change_log_corr04.tsv).
Owner pre-authorization noted (2026-11-26 standing; reaffirmed 2026-12-07
14:57/18:35/18:39). No execution-risk stop occurred.

## Assignment history (both versions on record)
- Original brief: revert F1/F2/F4 from 合格 to 中身が違う (false passes per
  CORR-03), un-completing nimatrix3.cpp / niobjectnet.cpp.
- COORDINATOR REDIRECT 2026-12-07 18:57 (owner ruling, same timestamp):
  the NiSprintf overflow-termination class is handled as the special
  classification 「バグ修正済み」 (canon-origin proven by INV-09; reproducing
  it in Rust would require forced memory operations). The abort()-modelling
  ruling is replaced. Executed per the redirect, NOT the original brief.

## What was done
Field 5 (verdict) of 6 rows set to the new distinct value 「バグ修正済み」;
a CORR-04 note citing the basis was appended to each row's field 8 (notes).
Fields 6 (canon trace) and 7 preserved verbatim for every row (verified by
backup diff: exactly 6 rows changed, only fields 5 and 8 differ).

| row | chunk | canon file | before | after | basis |
|---|---|---|---|---|---|
| 00823bc0 (F1) | ledger-G071 | nimain/console/nimatrix3.cpp | 合格 | バグ修正済み | CORR-03 NOT REPRODUCED |
| 00824920 (F2) | ledger-G068 | nimain/niobjectnet.cpp | 合格 | バグ修正済み | CORR-03 NOT REPRODUCED |
| 0084fdb0 (F4) | ledger-G069 | nimain/niskinpartition.cpp | 合格 | バグ修正済み | CORR-03 NOT REPRODUCED (formal/extreme witness) |
| 0083f960 | ledger-G067 | nimain/nicolor.cpp | 関数がない未実装 | バグ修正済み | RA-51 MISMATCH on NiSprintf bound element only |
| 0083f9c0 | ledger-G067 | nimain/nicolor.cpp | 関数がない未実装 | バグ修正済み | RA-51 MISMATCH on NiSprintf bound element only |
| 00833040 | ledger-G068 | nimain/niplane.cpp | 関数がない未実装 | バグ修正済み | RA-56 MISMATCH on overflow element only |

change_log citations: INV-09 proof, CORR-03 verdicts, RA-51/RA-56 verdicts,
owner ruling 2026-12-07 18:57.

## Discrepancies vs the redirect text (recorded, not silently absorbed)
1. PASS baseline: the redirect expected 7,571 → 7,568. The live pre-reflect
   census was **7,572** (ledger-reflect-70 / MG-26's +1 flip had already
   landed). The required movement is exact: **PASS dropped by exactly 3,
   7,572 → 7,569**. Final PASS is 7,569, not 7,568 — the −1 difference is
   the brief's stale baseline, not a reflect error.
2. Added rows' before-values: the redirect described the nicolor/niplane
   rows as moving "from 中身が違う". Their actual ledger verdicts were
   **関数がない未実装** (the RA-51/RA-56 MISMATCH verdicts had never been
   reflected into the ledger). The reflect asserted and recorded the actual
   values; the target state （バグ修正済み） is as directed.

## Recount (fresh census over audit/chunks/ledger-*.tsv, verdict = field 5)
- PASS （合格）: 7,572 → **7,569** (delta exactly −3)
- バグ修正済み： 0 → **6** (exactly 6, as required)
- 関数がない未実装： 21,388 → 21,385 (−3, the three added rows)
- All other verdict values unchanged （現代化層 51,106 / 関数あるが中身が違う
  577 / データ差異 286 / 移植側にのみ存在 238 / SPLIT-FOLDED 226 / PASS 19 /
  NOT-YET-READ 4 / header 'verdict' 435); total rows 81,851 → 81,851.

Per-file census after:
- nimatrix3.cpp: 合格 14 + バグ修正済み 1 (15 rows)
- niobjectnet.cpp: 合格 17 + バグ修正済み 1 + 現代化層 5
- niskinpartition.cpp: 合格 31 + バグ修正済み 1 + 現代化層 2 + 未実装 1
- nicolor.cpp: バグ修正済み 2 + 未実装 1 (0083fb40, RA-51 PASS, flip path separate)
- niplane.cpp: バグ修正済み 1 + 未実装 2 + PASS 1

## F3 and untouched confirmation
- F3 008f9fc0 NOT touched （合格 stands, BOUND INERT per CORR-03).
  ledger-G051.tsv sha256 identical before/after:
  dc3eaaeefd2cf8e53e0ee0115fd55031ced196632ac85776a5bf8d94764a4514.
- Backup diff proves only the 6 named rows changed anywhere; all other
  chunks were never opened for writing.

## Backups
step2-verify-coord/ledger-reflect-71/backup-before/ —
ledger-G067.tsv.corr04-pre, ledger-G068.tsv.corr04-pre,
ledger-G069.tsv.corr04-pre, ledger-G071.tsv.corr04-pre (pre-edit copies).

## Completed-file records (per redirect §4)
- nimatrix3.cpp: REMAINS completed — now rests on 14 合格 rows + 1 special
  （バグ修正済み） row. (Supersedes the original brief's "58 → 56" removal:
  completed count basis stays 58, (b) stays 8 — no file leaves the list.)
- niobjectnet.cpp: REMAINS completed (state-(b)) — 17 合格 + 1 special row
  (+5 現代化層）.
- nicolor.cpp: NOT completed by this reflect; its merge follows the normal
  path with the 2 special rows marked.
- niskinpartition.cpp: was not completed; completion status unaffected.
- Annotation for the coordinator: STEP2-STATUS.md's completed lists should
  carry the note "contains 1 バグ修正済み special-classification row" for
  nimatrix3.cpp and niobjectnet.cpp. This lane did not edit STEP2-STATUS.md
  (coordinator-owned, actively appended); the annotation text is recorded
  here and in change_log_corr04.tsv for the coordinator to fold in.

## Port code / push
No port code modified in any tree. Nothing pushed. The VV-55/56/57 fix lanes
from the original brief are superseded by the owner ruling (no abort()
modelling is now required for this class).
