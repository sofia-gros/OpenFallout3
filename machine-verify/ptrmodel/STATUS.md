# ptrmodel STATUS

最終更新: 2026-12-11（レーン完了）

- [x] 材料確認（CALIB-TL-REPORT / TRIAGE-REPORT / typedb・toolunify 報告）
- [x] 検証の仕組みの特定（calib-tl: casemeta/cases + differ_tl.py、268行）
- [x] differ の解剖＋全数集計（stub 9件全DIFF、CALL 行 PASS 実績 0、img 6件全DIFF、NULL 由来素値の分類不能）
- [x] ベースライン再現（268行、verdict/diff_dims 完全一致）
- [x] 代表関数 18 行選定（H1 9 / H2 4 / H3 3 / 値アドレス混同 1 / 一時オブジェクト 1）
- [x] POLICY.md（P1〜P9）
- [x] 手書き 16 行（00c1c2f0 は正典本文と機械語の矛盾で見送り、009d5050 は原典結果が無く測定不能）
- [x] ビルド・実行・再判定（flock 適用、CARGO_BUILD_JOBS=2）
- [x] POINTER-MODEL-REPORT.md
- [x] target 削除

## 最終結果（実測）
- 268行全体: PASS 141→142、EXC-ONLY 39→40、DIFF 43→41。選定外の変化ゼロ。
- 選定17行（測定可能分）: 実差ケース 68→29。残り29の内訳 = 測定系の限界 28（イベント経路11、vtable/img/stub 配置・分類 15、NULL分類 2）＋原典記録の異常 1（0079ec70_25 の QNaN）。実装起因の残差 0。
- 完全到達: 008e9380 DIFF→PASS（18/18）、0081a060 DIFF→EXC-ONLY（比較可能 8/8）。
- 推奨: ポリシーは採用可。量産前に物差し側の拡張（stub対応規則、CALLイベント経路、VAキー付け、ctorドライバ）を先行させる。
