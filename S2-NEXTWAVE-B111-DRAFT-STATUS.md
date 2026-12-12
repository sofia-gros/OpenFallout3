# S2-NEXTWAVE-B111-DRAFT — STATUS: DRAFT COMPLETE (scratch fallback, VM-only)
- Lane: S2-NEXTWAVE-B111-DRAFT → 継続レーン S2-NEXTWAVE-B111-CONT が引き継いで完走 (2026-12-06)
- PC use: none (owner gaming ban 2026-12-06). VM only. No PC connection.
- FALLBACK: scratch fallback のまま完走。vm-drafts/b111 クローンは未使用。統合・コミットはフィニッシャー管轄 (PLACEMENT.md 参照)。本レーンではコミットしない。
- 対象: typefamily.tsv bundle=B111 直接集合 237行 (全 ledger-G015、canon src/f3staging/f3blk_00640000_o2.cpp、HAND 236 + WRAP-2CALL 1、HELD 0、GEN-CLEAR 0)。台帳 verdict: 未実装 227 / 中身が違う 10。
- 抽出物: step2-scratch-nextwave-b111/{rows.json, traces.txt, ledger_traces.txt, classification.json, ROW-TABLE.md}

## 最終行別内訳 (237行全件確定)
- 実装: 49行 (先行 38 + CONT追加 11: 00641c90, 00644490, 00644790, 00645660, 006457b0, 00645840, 00645920, 00645a70, 006482c0, 006483d0, 00653590 を nw_b111_extra.rs に本実装)
- 部分: 188行 (nw_b111_partial_01..08、未モデル化状態・callee を名前つきシームへ分離した部分着地。各関数の doc に「本体は未モデル化の状態・呼び出し先に依存し計算順序の確定は後段」という理由を明記。偽の本体は書いていない)
- 保留 (named-hold): 0行
- 行別表: scratch/ROW-TABLE.md (ledger行・VA・family・分類の全237行)

## テスト実測 (VM, flock 単一取得内で check→test 連続実行)
- 実行系: cargo 1.99.1 toolchain、CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR (実行後削除済み: target-cont / target)
- run1: flock 待ち 1430.8 秒 (WAIT_START 1796543302.272 → LOCK_ACQUIRED 1796544733.065)。CHECK_EXIT 0 / TEST_EXIT 0
- run2 (再確認): flock 待ち 134.6 秒。CHECK_EXIT 0 / TEST_EXIT 0
- テスト実行件数: 9件実行・9件通過・0件失敗 (doc-tests 0件)。0件実行ではないことを出力で確認済み。ログ: scratch/test_run_cont.log, test_run_cont2.log (先行分 test_run1.log/test_run2.log は 8件通過)
- 期待値はトレースだけから先に作成 (TEST-EXPECTATIONS.md、先行分 + CONT追加分)

## 規則確認
- 命名規則: 自分の .rs 全体を grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_) → 0件 (grep exit 1) を最終確認済み
- モジュール行数: 全モジュール 400行以下 (最大 nw_b111_core.rs 247行)
- 台帳 TSV の書き換え・flip: なし。RA は呼んでいない。PASS 自己認証なし (下書きレーン)。
