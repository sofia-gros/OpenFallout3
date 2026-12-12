# S2-FULLTEST-CYCLE34 STATUS

実行: 2026-12-07（JST）。担当: FULLTEST レーン（ビルド／テスト固定）。
対象: PC ステージング `A:\Project\openfo3-staging26`（branch staging26）。int6 本体・ショートカット先 exe には触れていない。

## 取り込み済み累計
- 開始時累計: 23,502 行
- 今回: 指定4件 +80 行、新規着地追加1件 +33 行 = +113 行
- **取り込み済み累計: 23,615 行**

## 対象クローンと tip 照合（VM 実測 = PC fetch 後実測 = ブリーフ値、全件一致）
| クローン | tip | 行数 | 配置 |
|---|---|---|---|
| reatk-b1-620000 | c9f3055c040ebe600e83d4448b93c14c7b42c6c9 | +47 | fo3_ui |
| reatk-b1-be0000 | 9bf8ce4cdee2837dda3508f2af9f486c1a506b79 | +25 | fo3_ui |
| reatk-b1-be0000b | 74f7ddcb9427ebb5cba8051fae5be05c223f3d2d | +2 | fo3_ui |
| reatk-b1-be0000a | 61f777cca619d1ab5ad50fd87dc5b92e78703aea | +6 | fo3_ui |
| reatk-b1-7a0000（追加） | 9dd18a865eef1fb182ef9f9abf825d8efaebaf4d | +33 | fo3_combat |

追加分: 着手時の vm-drafts/ 全クローン走査（git log -1、日時順）で、指定4件より後に着地した reatk-b1-7a0000（2026-12-06 18:50 UTC、f3blk_007a0000 全33 VA、fo3_combat 配置）を検出し取り込み対象に加えた。それ以前のクローンは全て取り込み済み側。

## bundle / 転送 / SHA-256
VM で各クローンの git bundle を作成し scp（オプションはインライン引用符つき、変数展開なし）で PC `A:\tmp\cycle34\` へ転送、PC 側で SHA-256 照合後に staging へ fetch（refs/cycle34/*）。SHA-256 は VM 側と PC 側で全件一致:
- reatk-b1-620000.bundle: 76d6f577d8719f63ed8ac0215298e66293886bc3d03524cc256a0d259dacdcea
- reatk-b1-be0000.bundle: 28d6fb337a1ae692113514e2547fd1849f67b45afbce03db27a22b4b40c8ebae
- reatk-b1-be0000b.bundle: 0ce5d43a52bada08007c42e267528ae45428df76062852856b04c8c31384cb6d
- reatk-b1-be0000a.bundle: ac1e7ff4e5703c2b799877e637d5e32c4f34c08be0cf719b24e0733b24ae8895
- reatk-b1-7a0000.bundle: dda29e7a363d08ce85306b998f045da2a1a0dfb7b3a79cde2188ca6cb013c2c0

## transplant 内容と衝突処理
- サブディレクトリ方式: 各クローンの新規ファイルを対象クレート配下 `reatk_b1_<name>/` に配置し mod.rs を新設、lib.rs には登録行のみ追加（fo3_ui に4行、fo3_combat に1行、いずれも `// FULLTEST-CYCLE34 transplant registrations` 見出し付き）。
- 同名衝突: 620000 と be0000 が共に g1a〜g1h を、be0000b の g2a/g2b、be0000a の m1〜m5、7a0000 の common/g1a〜g1f を持つが、全てサブディレクトリ分離により衝突なし。
- `crate::` 参照書き換え（クレート単位にスコープ、下書き正本は不変更）: 各ファイル内の `crate::<自クローンのモジュール>` を `crate::reatk_b1_<name>::<モジュール>` へ書き換え。対象は be0000 の g1a.rs（trait_table 参照）、各 tests ファイル（g1*/g2*/m*/common 参照）、7a0000 の g1a〜g1d/g1f（common 参照）。書き換え後に未書き換えの `crate::` 参照が残っていないことを全件確認。
- 私有 `mod tests` 等の重複内包: 新規ファイル全件に `mod tests`／`#[cfg(test)]` の内包なし（確認済み）。tests ファイルは mod.rs 末尾に `#[cfg(test)] mod tests_reatk_b1_<name>;` として登録。
- クレートルート型名の重複定義: 今回は Id/V3/V4/Rec 等のルート型定義を持つクローンはなく、該当処理なし（各型はサブモジュール内に閉じている）。
- 登録対照: ビルド前に lib.rs 登録行と実ファイルを全件対照し **missing=0 / unregistered=0** を確認。
- ステージングコミット: db4fc049（45 files changed, 7965 insertions）。

## ビルド
- `cargo build --offline --all-targets`（PC cargo 直接、schtasks セッション0・/IT なし・ウィンドウ非表示、cmd.exe 経由、CARGO_BUILD_JOBS=6）
- **成功**。build.log に error 0 件、`Finished dev profile` を確認（result.txt の exit code 書き込みは既知のセッション0不調で空のため、成否はログ実内容で判定）。

## テスト
- `cargo test --offline --no-fail-fast` 全件実行（最後まで回し切り）
- **通過 12,481 / 失敗 0 / ignored 2**
- 失敗全件リスト: なし（失敗 0 件）
- ignored 2 件の内訳: `streaming_bench::bench_threading_measurements`（計測ベンチ、明示実行用）、doctest `fo3_render animation::AnimationPlayer (line 779)`
- 新規取り込み分のテスト: tests_reatk_b1_620000 43件、be0000 47件、be0000b 12件、be0000a 21件、7a0000 49件 = 172 件全て ok

## 観測項目
- playercam_probe: 全15件 ok（probe_skeleton_camera_nodes, probe_gmst_dump_all, probe_gmst_dump, probe_ramp_nif_dump, probe_megaton_refr_census, probe_megaton_shader_classes, probe_megaton_volume_classes, probe_marker_nif_flags, probe_camera_node_world_pos, probe_collision_census_full, probe_dc_grounding, probe_megaton_grounding, probe_megaton_runtime_sim, probe_megaton_streamer_cycle, probe_texture_census_megaton）
- hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**
- fo3_vfs test_dump_dialog_menu: **ok**（dump_dialog_menu.rs スイート 7件全 ok）

## 環境観測
- ディスク開始: C: 32.72 GB / A: 80.16 GB（下限30 GB を両方とも上回るため掃除は不要だった）
- ディスク終了: C: 32.72 GB / A: 80.04 GB
- メモリ使用率最大値: **50.05%**（監視ライン 85% 未満）

## その他
- ステージング側の新規失敗: なし。ステージング側修正・下書き正本への申し送り: なし。
- 最終ステージング HEAD: **db4fc049b0e07d100d209a2a2ae6d30a328c4f6f**（working tree clean）
- schtasks タスク FULLTEST34: 実行後に削除済み（削除成功を確認）。
