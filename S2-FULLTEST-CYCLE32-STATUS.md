# S2-FULLTEST-CYCLE32 STATUS

- 担当: FULLTEST 担当レーン（ビルド／テスト固定）
- 対象: PC ステージング `A:\Project\openfo3-staging26`（branch staging26）
- 開始時 HEAD: 29e1f06a（clean を実測確認）
- 開始時ディスク: C: 32.72 GB / A: 80.42 GB（下限 30 GB に対して両方クリア）
- 取り込み前累計: 23,323 行

## 対象クローンと tip 照合（VM 側 git log -1 実測）

| クローン | brief tip | 実測 tip | 行数 | 配置 |
|---|---|---|---|---|
| reatk-b1-5a0000c | 66368ce | 66368ce ✓ | +12 | fo3_gamebryo_core |
| reatk-b1-6c0000 | 1d9dd04 | 1d9dd04 ✓ | +53 | fo3_save |
| reatk-b1-6c0000b | 7488edb | 7488edb ✓ | +10 | fo3_save |

合計 +75 → 取り込み済み累計見込み 23,398。

## vm-drafts 走査（新規着地の追加確認）

- ディレクトリ一覧＋更新順で確認。最新3件が上記の対象クローン。
- 次点の reatk-b1-9c0000 / 9c0000a / 940000 系はステージング HEAD 29e1f06a のコミットメッセージ（CYCLE31 で 7 クローン取り込み済み）により取り込み済みと確認。上記以外に未取り込みの新規着地はなし。

## バンドルと SHA-256（VM 側で作成）

- reatk-b1-5a0000c.bundle: 2850e3953ee2f69eccd6c579d11ea16c40b3079d446b497f0e19eefc41b5e789
- reatk-b1-6c0000.bundle: efab858e5a562c8c624329ac672123e62dcc52d25863277656e8a8b2dae49055
- reatk-b1-6c0000b.bundle: e74610e27331ba318089231ad3d69f5d4f5b2ed26f3d0c5e73f9e845477900ba

（PC 側照合・fetch 結果は以下に追記）

- PC 側 Get-FileHash: 3 件とも VM 側 SHA-256 と完全一致 ✓
- PC ステージングへ fetch 済み: refs/c32/reatk-b1-5a0000c=66368ce4 / reatk-b1-6c0000=1d9dd047 / reatk-b1-6c0000b=7488edb5（brief tip と一致 ✓）
- 注記: 最初の照合試行は scp 転送完了前に実行したためファイルロックで失敗したが、転送完了（scp exit 0）後に再実行して正常に照合・fetch できた。実害なし。

## Transplant 内容と衝突処理

配置方式: 既存ステージングの慣例（例 reatk_b1_5a0000a/）に倣い、クローンごとにクレート内サブディレクトリへ配置し、lib.rs には `pub mod reatk_b1_<name>;` のみ追加。内部参照はクレート単位にスコープして書き換え。

1. reatk-b1-5a0000c → `crates/fo3_gamebryo_core/src/reatk_b1_5a0000c/`（sel_a/sel_b/load_a/load_b/validate/decal_a/decal_b/decal_c/tests_a/tests_b/tests_c + mod.rs）
   - 衝突: クローンはクレート直下に tests_a/b/c を置く設計だが、ステージングの fo3_gamebryo_core 直下には同名ファイルが既存 → サブディレクトリ配置で回避（リネーム不要）。
   - 書き換え: `crate::{sel_a,sel_b,load_a,load_b,validate,decal_a,decal_b,decal_c}::` → `crate::reatk_b1_5a0000c::<同>::`（このクレート内のみ）。
2. reatk-b1-6c0000 → `crates/fo3_save/src/reatk_b1_6c0000/`（measured_a〜f3 11件 + tests_a〜f + mod.rs）
   - 書き換え: `crate::Rec` → `crate::reatk_b1_6c0000::Rec`、`crate::measured_*::` → `crate::reatk_b1_6c0000::measured_*::`。
   - Rec はクローンの lib.rs 定義を mod.rs へ移設（下記申し送り参照）。
3. reatk-b1-6c0000b → `crates/fo3_save/src/reatk_b1_6c0000b/`（holds_a〜g + tests_1〜3 + mod.rs）
   - 書き換え: `crate::Rec` → `crate::reatk_b1_6c0000b::Rec`、`crate::holds_*::` → `crate::reatk_b1_6c0000b::holds_*::`。
   - 衝突回避の要点: 6c0000 と 6c0000b は両方とも fo3_save の lib.rs に同一の `pub struct Rec` を定義する設計で、そのまま両方取り込むと Rec が二重定義になる。各サブディレクトリの mod.rs に Rec を1つずつ持たせることで二重定義を回避した（定義内容は両クローンで同一）。

- 私有モジュール名衝突チェック: 移植ファイル内に `mod tests {` 形式の内包テストモジュールは 0 件（E0428 リスクなし）。
- ビルド前全件対照（PC 側 check_regs.ps1）: 3ディレクトリとも登録行と実ファイルが完全一致、missing=0 / unregistered=0。
  - reatk_b1_5a0000c: mods=11 files=11 / reatk_b1_6c0000: mods=17 files=17 / reatk_b1_6c0000b: mods=10 files=10
- 注記: 最初の lib.rs 追記はシェル引用符の事故で壊れたため、git checkout で lib.rs を復元し、スニペットファイルを scp 転送して `type >>` で追記し直した（最終状態は tail で目視確認済み）。
- ステージングコミット: 2831b95d "FULLTEST-CYCLE32: transplant 3 clones (5a0000c,6c0000,6c0000b) +75 VA"（43 files, 7620 insertions）

## ビルド／テスト結果

- 実行方式: schtasks `fulltest-c32`（/IT なし＝セッション0・ウィンドウ非表示）→ driver.cmd（cmd.exe 経由で cargo 起動）。
- ビルド: `cargo build --offline --all-targets` **成功**（Finished in 1m 55s、エラー0件。警告は既存の fo3_testbed 未使用依存警告のみ）。1件で止めず完走。
- テスト: `cargo test --offline --no-fail-fast` 全件実行。
  - **通過 12,207 / 失敗 0 / ignored 2**（ignored は doc-test 2件: fo3_render animation 等）
  - 失敗リスト: **なし（全件リスト＝空）**。failures セクション自体が存在しない。
  - 今回移植した新規モジュールのテスト 114 件が実行され全件 ok。
- 注記: ドライバの BUILD_EXIT/TEST_EXIT 追記行はログ末尾に残らなかったが、ビルドは Finished 行、テストは全スイート完走＋集計で成否を確認済み。

## 観測項目（3件とも ok）

1. playercam_probe: 関連テスト全件 ok（probe_skeleton_camera_nodes / probe_gmst_dump / probe_gmst_dump_all / probe_ramp_nif_dump / probe_megaton_refr_census / probe_megaton_shader_classes / probe_megaton_volume_classes / probe_camera_node_world_pos / probe_marker_nif_flags / probe_megaton_grounding / probe_dc_grounding / probe_megaton_streamer_cycle / probe_megaton_runtime_sim / probe_collision_census_full / probe_texture_census_megaton。うち8件は60秒超の長時間実行後に ok）
2. hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**
3. fo3_vfs test_dump_dialog_menu: **ok**

## ディスク／メモリ

- ディスク開始: C: 32.72 GB / A: 80.42 GB
- ディスク終了: C: 32.72 GB / A: 80.28 GB（両方とも下限 30 GB クリア。掃除は不要だった）
- メモリ使用率最大値: **74.68%**（監視ライン 85% 未満。`% Committed Bytes In Use` を10秒間隔でサンプリング）

## 最終状態

- 最終ステージング HEAD: **2831b95d**（clean）
- 取り込み済み累計: 23,323 + 75 = **23,398**（台帳と一致）
- schtasks `fulltest-c32`: 実行後に削除済み（削除後の Query は「ファイルが見つからない」＝削除確認）
- int6 本体とショートカット先 exe には触れていない。

## 下書き側への申し送り（ステージング側の最小変更の開示）

ステージング側で新規失敗は出なかったため、修正は行っていない。移植に伴う構造変更のみ（内容の計算トレースは不変）:

1. 3クローンとも、クローン側ではクレート直下配置＋ lib.rs 登録の設計だったものを、ステージング慣例のサブディレクトリ（`reatk_b1_<name>/` + mod.rs）配置に変更し、内部の `crate::` 参照を `crate::reatk_b1_<name>::` へ書き換えた。
2. reatk-b1-6c0000 / reatk-b1-6c0000b: 両クローンが fo3_save の lib.rs に同一の `pub struct Rec` を置く設計だったため、そのままでは二重定義になる。各サブディレクトリの mod.rs に Rec を1つずつ配置した（定義は両者同一）。正本側でも、将来この2クローンを同一クレート直下へ統合する場合は Rec の一本化が必要。


