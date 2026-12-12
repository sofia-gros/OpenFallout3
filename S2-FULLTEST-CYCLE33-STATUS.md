# S2-FULLTEST-CYCLE33 STATUS

実行: 2026-12-07 03:31–03:52 JST（FULLTEST 担当レーン、役割固定: ビルド／テスト）
対象: PC ステージング `A:\Project\openfo3-staging26`（branch staging26）。int6 本体・ショートカット先 exe には触れていない。

## 取り込み済み累計

- 開始時累計: 23,398 行
- 今回取り込み: +104 行（指定3クローン +57 ＋ 走査で発見した新規着地1クローン +47）
- **取り込み済み累計: 23,502 行**（ブリーフ見込み 23,455 は指定3クローン分。新規着地 ba0000 の +47 を加えた分だけ上振れ）

## 対象クローンと tip 照合結果（VM 実測 → bundle → PC fetch で再照合、全て一致）

| クローン | tip (VM 実測) | tip (PC fetch 実測) | 行数 | 内容 |
|---|---|---|---|---|
| reatk-b1-780000 | bb28241 (bb28241414efd6c44bfbdc1d081b50d0bfce9376) | bb28241414… 一致 | +38 | f3blk_00780000 第1群 g1a–g1k → fo3_combat |
| reatk-b1-780000b | e8df6e4 (e8df6e49f3a6542fa7f0ff4d8b71d483a4ab296b) | e8df6e49f3… 一致 | +7 | f3blk_00780000 残り g2a–g2d → fo3_combat |
| reatk-b1-780000a | f7fa063 (f7fa0630def742f92135cf36345629c4987cba99) | f7fa0630de… 一致 | +12 | f3blk_00780000 残り a1–a10 → fo3_combat |
| **reatk-b1-ba0000（追加）** | ae72b89 (ae72b890b0a5406b089de47f031e398548e8c74c) | ae72b890b0… 一致 | +47 | f3blk_00ba0000 g1a–g1j 系19ファイル → fo3_gamebryo_core |

走査: vm-drafts/ 全クローンの `git log -1` 日時を走査。指定3クローンより新しい着地は reatk-b1-ba0000（2026-12-06 18:28 UTC、B1-20 FIN）のみ。それ以前の最新は前サイクル取り込み済みの 6c0000b（18:06 UTC）で、ステージング HEAD 2831b95d のコミットメッセージでも取り込み済みを確認した。

### bundle SHA-256（VM 作成値 = PC 照合値、全件一致）

- reatk-b1-780000.bundle: `9cd99c7f8297c54bad88f521fd9872eb21b9b8aa4f26c44bd70cc8b6bba969bd`
- reatk-b1-780000b.bundle: `dba919f16465716ffc264f9b5487ce6ca2cd587b17cfe461d07368cab396ac11`
- reatk-b1-780000a.bundle: `fe7c8980d6ab130b3a09e1dc1774d1c40fa6cef8c5850602a705b527a08abb9d`
- reatk-b1-ba0000.bundle: `2f9f1ca94f0628b212364cc9281660c7f0ea0bcc88b602aa6be1576d99ae6bbb`
- transplant.tgz: `89ec819446db969ccabb2a9c2827cd9a6d1168ced1e7ebc2c110e6287e7b41a2`（VM=PC 一致）

転送は scp オプションを全てインライン・引用符付きで記述（変数展開なし）。

## transplant 内容と衝突処理

方式: サブディレクトリ方式。lib.rs へは登録行のみ追加し、生成 lib.rs 登録行と実ファイルの全件対照で **missing=0 / unregistered=0** を確認済み。

- `crates/fo3_combat/src/reatk_b1_780000/`（g1a–g1k の11ファイル + mod.rs）
- `crates/fo3_combat/src/reatk_b1_780000b/`（g2a–g2d の4ファイル + mod.rs）
- `crates/fo3_combat/src/reatk_b1_780000a/`（a1–a10 の10ファイル + mod.rs）
- `crates/fo3_gamebryo_core/src/reatk_b1_ba0000/`（19ファイル + mod.rs。うち g1j_tests.rs は g1j2.rs の `#[path = "g1j_tests.rs"]` で取り込まれるため mod.rs 未登録が正規）

衝突処理（構造処理として開示。下書き側の正本は変更していない）:

1. **共有シーム型の二重定義回避**: 3クローンがそれぞれクレートルートに `pub type Id = u32;` を定義し、780000a は加えて `V3` / `V4` 構造体も定義していた。ステージングの fo3_combat クレートルートにはこれらが無く、そのまま置くと三重定義になるため、各クローンのシーム型定義はそのクローンのサブディレクトリ mod.rs 内へ分離配置し、参照側は `crate::Id` → `crate::reatk_b1_<name>::Id`（V3/V4 も同様）に書き換えた。
2. **兄弟モジュール参照のスコープ書き換え（クレート単位）**: 780000 の `crate::g1a::Vec3` / `crate::g1d::P3` / `crate::g1g::bit`、ba0000 の `crate::g1d::…` 等の兄弟参照を `crate::reatk_b1_<name>::<兄弟>::…` へ書き換え。書き換え後に未修飾の `crate::g1*` / `crate::Id` / `crate::V*` 残存ゼロを確認済み。クレート境界を跨ぐ置換は行っていない。
3. `mod tests` は各ファイル内包のまま（サブディレクトリ分離により私有モジュール名の重複内包なし）。

ステージングコミット: `e03a53f3`「FULLTEST-CYCLE33: transplant 4 clones (780000,780000b,780000a,ba0000) +104 VA」（50ファイル、+12,027行）。作業ツリー clean。

## ビルド

- `cargo build --offline --all-targets`（PC cargo `C:\Users\metal\.cargo\bin\cargo.exe`、cmd.exe 経由、schtasks セッション0・/IT なし・ウィンドウ非表示）
- **成功**。エラー 0 件（`^error` 行ゼロ）、`Finished dev profile in 2m 09s`。警告のみ。
- 備考: ドライバ cmd の result.txt への exit code 書き込みが空ファイルになった（セッション0 のリダイレクト不調）ため、成否は build.log / test.log の実内容で判定した。

## テスト

- `cargo test --offline --no-fail-fast` 全件実行（最後まで回し切り）
- **通過 12,309 / 失敗 0 / ignored 2**
- 失敗全件リスト: **なし（失敗ゼロ）**
- 新規失敗ゼロのため、ステージング側の修正・申し送り事項はなし。

## 観測項目

1. playercam_probe: 全プローブ ok（probe_megaton_runtime_sim、probe_collision_census_full、probe_megaton_grounding、probe_dc_grounding、probe_megaton_streamer_cycle、probe_texture_census_megaton、probe_skeleton_camera_nodes、probe_gmst_dump / probe_gmst_dump_all、probe_ramp_nif_dump、probe_megaton_refr_census、probe_megaton_volume_classes、probe_megaton_shader_classes、probe_camera_node_world_pos、probe_marker_nif_flags、いずれも `... ok`）
2. hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**
3. fo3_vfs test_dump_dialog_menu: **ok**

## リソース

- ディスク開始: C: 32.72 GB / A: 80.28 GB
- ディスク終了: C: 32.72 GB / A: 80.16 GB（両方とも下限 30 GB 以上。掃除不要だった）
- メモリ使用率最大値: **54.20%**（監視ライン 85% 未満。前サイクル 74.68% より低下）

## 最終状態

- 最終ステージング HEAD: **e03a53f31b516b4c74a932086b1c736d013efe49**（clean）
- schtasks `FULLTEST-CYCLE33`: 実行後に削除済み（再 Query で「ファイルが見つからない」ことを確認）
- fetch 用一時 ref（refs/cycle33/*）: 削除済み
- 作業ファイル: VM `~/workspace/openfallout3/fulltest-cycle33/`（bundles、transplant 生成物、ドライバスクリプト、make_transplant.py）、PC `A:\tmp\cycle33\`（build.log / test.log / mem_max.txt 等）
