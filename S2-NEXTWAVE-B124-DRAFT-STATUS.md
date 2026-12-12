# S2-NEXTWAVE-B124-DRAFT — STATUS（最終）

- レーン: S2-NEXTWAVE-B124-DRAFT（STEP2 下書き最大化、VM のみ、PC 接続なし／ビルド・テスト全面禁止を遵守）
- 開始: 2026-12-06 16:59 JST / 完了: 2026-12-06 17:2x JST
- 抽出: typefamily.tsv の bundle=B124 を直接抽出 = 358 行（全て ledger-G011.tsv、canon `src/f3staging/f3blk_00460000_o2.cpp`）
  - family: HAND 357 / INIT-STORE 1
  - HELD: 0 行 / GEN-CLEAR: 0 行（除外対象なし）
  - verdict: 「関数がない未実装」356 / 「関数あるが中身が違う」2（VA 0047ca30＝実装済み側、0047d610＝保留側）
  - scratch: `step2-scratch-nextwave-b124/`（rows.json＝358行に canon_symbol＋canon_trace 結合、traces.txt、row_status.json＝行別表）
- **scratch フォールバックで完走**: 作業クローン作成（git clone --local BASE→vm-drafts/b124、ブランチ nextwave-b124-draft、git identity 設定）直後の exec 結果に実行リスク通知が付いたため、条項どおりクローン内では以後編集・ビルド・git を一切行っていない。**コミットハッシュなし（フォールバック）**。統合はコーディネーターのフィニッシャー管轄で、配置対応表は scratch の PLACEMENT.md。

## 行別内訳（358 行）

- **実装: 74 行** — 幾何・比較・正規化・行列逆行列・球/平面・角度・文字列検証・コード表・リスト走査・グループ検索など、トレースが自己完結するか名前つきシーム（述語クロージャ／月日数表／対象値）で忠実に分離できるもの。配置: scratch `crate/src/` の geom.rs（398行）／mat.rs（203行）／text.rs（157行）／walk.rs（235行）、全て 400 行以下。
- **保留（named-hold）: 284 行** — 行別理由は row_status.json。内訳:
  - 全域オブジェクト＋未モデル化 callee 連鎖が本体を占める: 91 行
  - 未モデル化 callee 連鎖が本体を占める: 84 行
  - 残り 109 行: 大規模本体（トレース 3000 字超）／割当て＋vtable・コンストラクタ連鎖／未特定の全域参照／複合走査・再帰など、シームのみの合成が偽スタブになるもの
- 部分実装として切り分けた行はなし（行単位で実装か保留かの二値）。

## テスト実測

- 期待値はトレースだけから先に書き（tests/trace_expectations.rs、23 テスト）、実装はその後に書いた。
- 実行系: cargo は 1.99.1 ツールチェーン、CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR（実行後削除済み）。
- flock: 単一取得内で check→test を連続実行。初回取得は他レーンと競合し取得＋check（コンパイルエラー 18 件＝テスト側の名前衝突・型注釈不足、いずれもテスト側を修正）まで 653 秒。以後の取得は 13〜63 秒で、最終回は check_exit=0 → test_exit=0 を同一取得内で連続確認（15 秒）。
- 最終結果: **cargo check --tests 成功 / cargo test 23 件実行・23 件通過・0 件失敗**（0 件実行ではないことを出力で確認済み）。
- 期待値側の誤りの開示（トレース再読で訂正、いずれも実装はトレース通り）:
  1. 整数文字列 "-" は RET 0（次文字 0 かつ先頭 '-' の分岐）。
  2. 通日計算は月が 0 始まり前提で先行月を加算し、日の丸めは同添字 dim[m]-1（当初期待値が 2 件誤り）。
  3. any_high のテスト入力の組み立て誤り（先頭項目の欠落は即打ち切り）。

## 命名規則チェック

- 自分の .rs（src＋tests）を逆コンパイル由来識別子パターン（FUN_／DAT_／Cls_／GlobalObjectO2／fun_／dat_）で grep し **0 件** を確認済み。

## その他

- 台帳 TSV の書き換え・flip はしていない。RA は呼んでいない。PASS 自己認証はしていない（下書きのみ）。
- PC への接続は一切していない。
