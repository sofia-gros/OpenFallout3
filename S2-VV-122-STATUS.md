# S2-VV-122 STATUS — RA-128 MISMATCH 8 行 (f3blk_00480000_o2.cpp) の修正

- 実施: 2026-12-08 (JST)
- 役割: 実装レーン (判定はしない)。RA-128 の指摘は主張として扱い、正典テキスト (vv-117/canon/*.txt) で再確認してから修正した。8 件とも指摘どおり修正し、現行形を維持した行はない。
- 成果物: ~/workspace/openfallout3/vv-122/impl/ (vv-119/impl のコピー + 修正)、~/workspace/openfallout3/vv-122/FIX-NOTES.md (行ごとの修正内容と正典根拠)、~/workspace/openfallout3/vv-122/diff-vs-vv119.patch、~/workspace/openfallout3/vv-122/test.log

## 8 行全行の状態

| VA | 状態 | 修正内容 (要点) |
|---|---|---|
| 0048bb10 | 修正済み | lip.rs sample_weighted: 5/2 フレーム和と argmax 積を f64 (拡張精度モデル) で評価し f32 格納を最後の 1 回だけに。best は f32 格納変数のまま、積は拡張精度で比較 |
| 0048c130 | 修正済み | lip.rs load_table_from_stream: 解析 bound を復号後の実バイト数から常に hdr.size へ (バッファを hdr.size に切り詰め/0 埋めしてから解析) |
| 00492e70 | 修正済み | splatter.rs splatter_spawn: register_field を第 2 要素 (スケール) からオフセット 0x14 の要素の値 1.0 へ |
| 0049ffc0 | 修正済み | region_load.rs region_data_dispatch (RDAT): ペアスワップを両ワードから第 1 ワードのみへ (0049eb40 の両ワード版は無変更) |
| 0049b240 | 修正済み | misc5.rs build_quad_inner: 法線/色の確保失敗時はそれぞれ無しのまま続行してメッシュを返す。色失敗時はアルファ丸め書き戻しなし。ctor_args は実際に渡る有無を反映 |
| 0049c490 | 修正済み | misc5.rs queue_owner_destroy: 要素なし・次ありノードでも処理を 0 で呼ぶ (記録する)。末尾番兵だけ片付け |
| 0049dec0 | 修正済み | scene.rs detach_recursive: None の子を飛ばさず再帰へ渡して panic (正典クラッシュの再現、バグ種別3) |
| 0049df50 | 修正済み | scene.rs invalidate_recursive: 同上 |

## 実測テスト結果

- 実行方法: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/vv-122/target、`cargo test --offline`。ログ (vv-122/test.log) を実際に読んで確認した。テスト後に target は削除済み。
- 結果: **72 passed / 0 failed** (ユニットテスト 72 件、doc テスト 0 件)。内訳は vv-119 の 65 件 + VV-122 の新規 7 件 (lip 2、region_load 1、misc5 2、scene 2)。splatter は既存テストへ検証を追加。
- テストが緑であることは一致の証拠ではない。一致の根拠は FIX-NOTES.md に行ごとに記した正典テキストと、RA-128 がバイナリで確認した事項である。

## 備考

- 変更ファイルは 5 本のみ (lip.rs, splatter.rs, region_load.rs, misc5.rs, scene.rs)。他の 57 行 (PASS) のコードには触れていない。
- PC には触れていない。鍵素材には触れていない。
