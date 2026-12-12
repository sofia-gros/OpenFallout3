# S2-NEXTWAVE-B095-DRAFT STATUS

- 開始: 2026-12-06 15:56 JST / VM のみ（PC 接続なし）
- 抽出根拠: typefamily.tsv bundle=B095 直接抽出 = 106 行（全て ledger-G023.tsv、canon src/f3staging/f3blk_008c0000_o2.cpp、family=HAND、HELD なし、GEN-CLEAR なし）。rows.json / traces.txt は step2-scratch-nextwave-b095/ に保存。
- フォールバック発動: クローン作成直後の exec 結果に実行リスク通知が付いたため、条項どおりクローン内作業は行わず、scratch 内の独立クレートで本体作成＋テストまで完走する。配置対応表は scratch/PLACEMENT.md。
- 進捗: 抽出完了、台帳トレース全106件を traces.txt に回収済み。実装中。

## 命名規則是正（ルールガード検出への対応、2026-12-06）
- grep 結果: scratch クレート b095_draft/src の .rs で FUN_／DAT_／Cls_／GlobalObjectO2 は 1 件のみ（timestep.rs:20 コメント内の FUN_0090d870）。
- 除去: 当該コメントを「剰余時刻の補正を行う外部関数の seam」へ書き換え。追加で小文字変種 fun_008ffac0（world.rs の戻り値ラベル 3 箇所）も記述名 "alt_transform" へ改名。
- 是正後 grep: scratch クレート .rs は大文字・小文字変種とも 0 件。
- 作業クローン vm-drafts/b095 の .rs: 同パターン 360 件／32 ファイルにヒットするが、全て BASE スナップショットの既存内容（本レーンはフォールバック条項によりクローン内を一切編集していない）であり、本レーンの下書き由来ではないため改名対象外として記録のみ。統合時に coordinator 側で扱われたい。
- 証拠ファイル（rows.json／traces.txt）は原典引用のため対象外（指示どおり）。

## 最終結果（2026-12-06）
- 対象: 106 行（typefamily.tsv bundle=B095 直接抽出、全て ledger-G023.tsv / f3blk_008c0000_o2.cpp、HAND、HELD 0 件、GEN-CLEAR 0 件）。保留 (named-hold) は 0 件。
- 内訳: 実装 86 行 / 部分着地 20 行（台帳トレースが decomp 冒頭・末尾で切捨てられている行と、未モデル化 callee を seam 化した行。転写済み部分はトレース順どおり実装）。行別表は step2-scratch-nextwave-b095/row_table.md。
- 配置: フォールバックのため scratch 独立クレート b095_draft（モジュール 10 本、全て 400 行以下）。配置対応表は step2-scratch-nextwave-b095/PLACEMENT.md（fo3_physics 8 本、fo3_gamebryo_core 2 本）。
- テスト実測: 同一 flock 取得内で cargo check --tests と cargo test を連続実行し、出力で実行を確認。最終 run: running 65 tests / 65 passed / 0 failed、警告 0 件。プライベート CARGO_TARGET_DIR は実行後削除済み。
- コミット: フォールバック条項のためクローン内コミットなし（クローンは未編集）。統合は coordinator の finisher 派遣待ち。
- seam 注記: アドレス束縛の定数・表（型バイト表、ハンドル表、制限値、変換定数 DAT 相当）は名前つき引数として分離。値が判明している定数 (6.999040126800537、0.1428767293691635、166.66667f、0.008333334f、0x2ee0 等) はリテラルで実装。
- 解釈注記: VA 008c63f0 の SetField(GetField(6,1),6,1) は mask=6/pos=1 と解釈（台帳の括弧表記どおり）。VA 008dfb90 の lengthInverse3 は 3 成分長で実装。
