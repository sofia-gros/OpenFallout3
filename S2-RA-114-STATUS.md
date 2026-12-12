# S2-RA-114 状態 (2026-12-08 作業中)

- 対象: VV-104 修正 (vv-103/clone コミット c4dabe7) の8行 (0058ff50, 005923f0, 00581bf0, 0058ae00, 00591330, 0059a2d0, 0059ace0, 0059f650) の独立再照合。判定者≠実装者。VV-104 の記録は主張として扱い根拠にしない。
- 方法: 正典本文 (f3_decomp/src/f3staging/f3blk_00580000_o2.cpp および ra-111/canon 抽出＝正典本文の抜粋、正典本文と照合済み) で行ごとに自分の要素トレースを作り、c4dabe7 の差分＋現行コードと突き合わせ。if 範囲・switch fallthrough は文単位で機械確認。型は正典の型宣言で裏付け。
- 進捗: 要素トレース 8/8 完了。判定: PASS 8 / MISMATCH 0 / 保留 0。詳細は ~/workspace/openfallout3/ra-114/verdicts.tsv。
- 系統テスト実測 (RA-111 が未実測のまま残した範囲のうち本8行関係分): 自分で flock -w 1800 ~/workspace/.cargo-build.lock 取得後、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/ra-114/target (終了後削除済み) で `cargo test --offline -p fo3_combat` を実行し、ログ (~/workspace/openfallout3/ra-114/test-ra114.log) を実読: **200 passed + 3 passed / 0 failed, exit 0**。8行の判別テスト10件 (mesh_variant_fallback_ends_loop, follower_sort_uses_size_primary_key, extract_calls_slot37_twice, dispose_selective_keeps_map_with_valueless_entries, create_notify_receiver_is_source, tree_collision_height_is_float, tree_collision_fallback_shape, texture_path_carries_over_iterations, face_mesh_branches_and_retention, face_mesh_extra_parts_calls) が全て ok であることをログで確認。なおテストは判定根拠には使っていない (判定は要素トレースのみ)。初回試行は cargo が PATH 外で exit 127 (未起動) となり、rustup toolchain の bin を PATH に加えて再実行したものが上記実測。
- 命名監査: 変更8ファイル＋新規2ファイルに FUN_/DAT_/Cls_ 形式の識別子は無し (コメント中の「原典 0x…」アドレス参照のみ)。ただし生産者名 va_00581aa0_compare は VA を含む命名で、今回 vv103_combat.rs から新規参照された点を verdicts.tsv の 00581bf0 行に指摘として記録。
- 作業完了 (2026-12-08)。
