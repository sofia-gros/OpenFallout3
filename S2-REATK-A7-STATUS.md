# S2-REATK-A7 STATUS (VM read-only analysis)
- 2026-12-06 18:43 開始。A4-REPORT / unresolved.tsv / bundle_table.tsv / category_summary.tsv 読了。
- unresolved 697行 = 抽出不能532 (no_static 478 / indirect_only 51 / trace_and_body_missing 2 / trace_missing_body_no_callees 1) + 全解消165。integrated_holds と VA+bundle で全行結合可能を確認。
- 作業中: 532行の理由文パターン棚卸し → ルール分類 → 個別精読で検証。
- 18:5x パターン棚卸し完了（31種）。B135「メソッド呼び出し/ポインタ状態モデル」49行・B122 原記録・B009/B036 集約行（VA空＝行別理由なし）を確認。分類ルール適用中。
- 19:0x 完了。再分類532行: A維持426 / D54（全て波D1管轄、間接51+仮想明示3）/ C42 / B4 / F2 / G2 / 再分類不能2（B009・B036の集約行、VA空）。
- READY: 165行リスト化、注記93行（大域値80・C要素8・B要素7・D要素3・lossy3、重複あり）→ 確定再下書き可能 72行。
- 成果物: step2-scratch-reatk-a7/{A7-REPORT.md, reclass.tsv, READY-REATK.tsv, classify_a7.py, stats_a7.json}
