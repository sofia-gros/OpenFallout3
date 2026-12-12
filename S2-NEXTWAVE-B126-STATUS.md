# S2-NEXTWAVE-B126 STATUS

- 開始: 2026-12-06 17:04 JST / VM側のみ（PC全面禁止・ゲーム中）
- 対象: typefamily.tsv の B126 バンドル集合から直接抽出 = 373行（全て ledger-S010、原典ファイル src/f3staging/f3blk_00560000_o2.cpp、分類は全件「関数がない未実装」、GEN-CLEAR行なし、内訳 HAND 371 / INIT-STORE 2）
- 抽出ファイル: step2-scratch-nextwave-b126/rows.tsv、sections/ にアドレス別原典セクション 373件を保存
- **scratch-fallback 発動**: ローカルクローン b126 の作成直後、exec 結果に実行リスク通知が付きクローン側作業が止まったため、条項どおり独立 scratch クレート（step2-scratch-nextwave-b126/crate/）で本体＋テストを完成させ、PLACEMENT.md を作成して終了する。クローン内では以後作業しない。
- 進捗: 抽出・分類完了。下書き実装中。

## 完了記録
- 対象行数: 373（全件 HAND 371 / INIT-STORE 2、GEN-CLEAR なし、HELD 指定行なし）
- 内訳: 実装 54 / 保留 319（行ごとの理由は step2-scratch-nextwave-b126/holds.tsv。主な理由: vtable・仮想呼び出しを含む、同定不能な大域参照、未移植の呼び先依存、大規模セクション）
- テスト実測: cargo check --tests 成功、cargo test 38 passed / 0 failed（フィルタなし実行で確認）
- flock 待ち＋実行: 初回 358 秒（うち大半は flock 待ち＋他レーン競合、コンパイルエラー1件を修正）、再実行 14 秒／17 秒
- 命名 grep: crate/src と crate/tests で禁止パターン 0 件を確認
- プライベート CARGO_TARGET_DIR は実行後削除済み
- コミット: scratch リポジトリ c227cffd369957f76283e7165bcceaef6f9ea669（scratch-fallback のため vm-drafts/b126 クローン側ではなく step2-scratch-nextwave-b126/ にコミット）
- 配置対応表: step2-scratch-nextwave-b126/PLACEMENT.md
- シーム記録: 大域定数（0056fd20 の9定数、00577f40 の2定数、00562d60 の区切り2件）、呼び先（ログ・ハッシュ・割当・解放・仮想呼び出し等）は全て名前付き引数として分離し、各関数の doc コメントに明記
