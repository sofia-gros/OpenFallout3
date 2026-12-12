# S2-VV-103 状態 (2026-12-08 完了)

- 対象: 正典 `src/f3staging/f3blk_00580000_o2.cpp` の「下書きなし」60行 (vv-99/classification.tsv から実測確定、リストは vv-103/target60.txt)。
- 実装先系統: B118 下書き系統 (vm-drafts/b118, branch nextwave-b118-draft) が最も整合 (同ブロック・同クレート fo3_combat・「名前つきシームで分離」流儀が近傍行と同一)。reatk 系は m01..m06 の粒度が本60行 (FaceGen/キャッシュ系中心) と合わないため不採用。行群ごとの系統選択理由は vv-103/implemented.tsv の note 列に記録 (全行 B118 系統)。
- 作業ツリー: `git clone --local --branch nextwave-b118-draft` で vv-103/clone を作成 (ネットワーク clone なし)。コミット 9c078e2 "VV-103 draft: implement 60 previously-missing functions from f3blk_00580000 block" (push はしていない)。
- 実装結果: **60行すべて実装済み (保留 0)**。内訳は vv103_combat.rs 5行 / vv103_facegen.rs 9行 / vv103_paths.rs 7行 / vv103_cache.rs 12行 / vv103_lifecycle.rs 14行 / vv103_objects.rs 8行 / vv103_build.rs 3行 / vv103_apply.rs 2行。各ファイル 400行以下 (リポジトリ規範)。行別一覧は vv-103/implemented.tsv。
- シーム方針: 正典が呼び出し先の結果を返す箇所はシームの戻りをそのまま返し、定数捏造なし。文字列グローバル (書式・接尾辞・接頭辞) は呼び出し側シームとして明示。定数の確定例: 0x00584210 の除数 10.0 / 10000.0 は units.json の実数シンボルから確定。
- 共通化した同型行: 0058d340/0058d480 (準備呼出先だけが違う)、00594ff0/00595c60 (読み込み関数の向かう先だけが違う)、破棄系 0058ef20/0059b5f0/00597b50、生成系 00585b40/00593380/005978a0。
- 注意点 (検証段への申し送り): 0058ff50 の形状名設定はイベント表記で実名は 0058aa70 シーム側が持つ。005923f0 は一部サブステップをイベント集約した。00581bf0 のエントリ構築と qsort 比較関数はシーム側。0058c660 の '_' 探索は本文の探索関数を末尾方向として再現した (検証時に機械語で再確認推奨)。
- テスト: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (clone/target-vv103、終了後削除済み) で `cargo test --offline -p fo3_combat` を実行。最終 run: exit=0、193 passed + 3 passed、失敗 0 (vv103 の判別テスト 37 件を含む)。ログは vv-103/test-final.log。FULLTEST は実行していない (停止指示中)。
- PC 側ツリー・凍結ペイロードには触れていない。鍵素材には触れていない。
