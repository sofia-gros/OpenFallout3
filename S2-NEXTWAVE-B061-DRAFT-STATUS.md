# S2-NEXTWAVE-B061-DRAFT STATUS
- 開始: 2026-12-06 15:03 JST / 完了: 2026-12-06 15:30 JST / VMのみ (PC接続なし)
- 対象: typefamily.tsv bundle=B061 直接抽出 61行 (step2-scratch-nextwave-b061/{extract_rows.py,rows.json,traces.txt})
  - G028 f3blk_00960000_od.cpp 21行 / G351 blk_00e00000_o2.cpp 20行 / G352 blk_00e60000_o2.cpp 20行
  - family: HAND 61 / GEN-CLEAR除外: 0行 / HELD: 0行
- 実行リスク通知の記録: 作業クローン作成の exec 結果に実行リスク通知が付いた。そのためクローン内作業(編集・ビルド・git)は行わず、scratchフォールバック条項に従い scratch内の独立クレートで下書き本体+テストまで完走した。統合(配置・登録・コミット)はコーディネーターのフィニッシャーが行う。
  - クローン vm-drafts/b061 (branch nextwave-b061-draft, identity設定済) は未編集・コミットなし。
- 成果物: step2-scratch-nextwave-b061/crate/ (b061_vec_inertia.rs, b061_physics_g028.rs, b061_staging_g351.rs, b061_staging2_g351.rs, b061_index_g352.rs, b061_hull_g352.rs, b061_tests.rs、各400行以下)
  配置先対応表: step2-scratch-nextwave-b061/mapping.md (G028->fo3_physics, G351/G352->fo3_gamebryo_core)
- テスト: scratch内プライベートtarget + flock + CARGO_BUILD_JOBS=2 で cargo test 実行 (実出力確認済) — 15 passed / 0 failed、警告0、終了後target削除済
- 集計: 実装 34行 / 部分 21行 / 保留 6行 (詳細は最終報告の行別表)
- 係数メモ: G028:187 の二乗和係数は原典データ表の double 9.0 (f3_decomp内コメントで確認)。未知のDAT定数 (G352:370倍率, 371ヘルパ, 374ずらし量) は推測せず名前つきシーム化。
