# S2-NEXTWAVE-B076-DRAFT STATUS — 完了
- VM only (PC未接続)。対象46行 (ledger-G345.tsv、全て blk_00b40000_o2.cpp)、GEN-CLEAR 0行、HELD 3行 (363/369/384)
- 配置: vm-drafts/b076 (branch nextwave-b076-draft) crates/fo3_gamebryo_core/src/b076_{a_lists,b_maps,c_globals,d_shader}.rs + lib.rs登録
- コミット: c8b5afd (local only)
- テスト: cargo check --tests 通過 (初回E0499はテスト側二重借用→RefCellで修正)。cargo test -p fo3_gamebryo_core b076 = 20 passed / 0 failed (実測、test.log)。触ったファイルの警告0 (残警告は既存ファイル由来)。target dir 削除済み。
- 内訳: 実装 32行 / 部分 14行 / 保留 0行
  - 部分の理由: 外部実体 (シングルトン/割当/テクスチャ/フラスタム等) が未接続のため中核計算着地+名前付きシーム (375,376,377,378,381,382,383,388,393,405,406,5100の一部,54280の一部,363/384は値保持)
  - HELD: 363,384 は値保持として着地 (部分)、369 は通常実装
