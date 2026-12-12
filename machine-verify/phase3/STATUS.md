# チェッカー v2 試作レーン（分類 C）STATUS

状態: **完了**（2026-12-10）。最終報告は CHECKER-V2-REPORT.md。

## 経緯

- 2026-12-10 開始。Phase 1 レポート・checker.py・engine.py・calibrate.py・相談 Q3 を確認済み。
- 設計: v2 検査器は v1 と同じ入力（台帳 canon_trace × located した Rust 関数本文）で動かす。
  これにより v1＋トレースdiff との和集合を同一母集団（269 行）で測れる。
  変異体は「検査器が実際に読む正典側表現」＝ canon_trace に対して生成する
  （f3_decomp ソースを書き換えても検査器の入力は変わらないため）。
- 過程で発見・修正した欠陥: Rust トークナイザの空白トークン混入／経路列挙の指数爆発（006969b0 で 189 秒→集合化＋予算で解消）／直列化で SIG が落ちる問題（BASE_SER 対照で検出）。

## 結果（要点）

- 校正セット（269 件採点）: C1（CFG 正規化）が単体で検出 125/149（84%）・精度 77%。和集合は 48% → 85%（トレースdiff＋v1＋C1、精度 67%）。
- 変異体校正（合格 120 組から 284 件）: 全ファミリとも増分感度 0〜3%。信号は表現の差で飽和しており意味の変異に反応しない。→ v2 は判定器として不成立、トリアージ専用。
- C2（型・幅の連鎖、テキストレベル）は文体依存で不成立。C4（副作用順序）は識別力不足。

## ファイル

- CHECKER-V2-REPORT.md — 最終報告
- common.py / expr.py — 共通木表現・式木
- checker_v2.py / checker_v2_results.tsv / checker_v2_run.log
- mutants.py / mutants.tsv / mutants_run.log
- distances.py / distances.tsv / mutant_distances.tsv

## 実行時間の目安

- checker_v2.py: 母集団 270 件 約 17 秒
- mutants.py: 524 レコード 約 21 秒
- distances.py: 約 21 秒
