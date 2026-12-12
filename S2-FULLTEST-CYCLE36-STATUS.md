# S2-FULLTEST-CYCLE36 STATUS

実行: 2026-12-07 04:30–04:52 JST（FULLTEST 担当レーン）
対象: PC ステージングツリー A:\Project\openfo3-staging26（ブランチ staging26）。int6 本体・ショートカット先 exe には触れていない。

## 対象クローンと tip 照合（VM実測 / PC fetch後実測 / ブリーフ値の3点一致）

| クローン | tip | 行数 | 配置クレート |
|---|---|---|---|
| reatk-b1-4a0000 | 2ae3c0abd36fcd609ca39aad7b285214f48b4166 | +13 VA | fo3_esm |
| reatk-b1-bc0000 | 2c375a4a074f3a21a5344fc627df15683d410f4a | +8 VA | fo3_gamebryo_core |

- vm-drafts 全クローン走査済み: reatk-b1 系の最新着地は上記2件のみ（4a0000 = 2026-12-06 19:11 UTC、bc0000 = 19:22 UTC が最終2件）。追加取り込みなし。
- bundle SHA-256（VM / PC 両側一致）:
  - reatk-b1-4a0000.bundle: e241afb49021f04958f78f532032049a5e48936c72624ead24e6c44232c74ce4
  - reatk-b1-bc0000.bundle: 457096dda684e72c00422450fc7a4452a63190ef7e357b6e62135b687c116dd0
- 転送ファイル SHA-256 は VM 準備コピーと PC 配置実ファイルで全24ファイル一致。

## Transplant

- 方式: サブディレクトリ方式。fo3_esm/src/reatk_b1_4a0000/（common, g1a–g1g, reatk_b1_4a0000_tests{,2} + mod.rs）、fo3_gamebryo_core/src/reatk_b1_bc0000/（clone_buffer, common, manager_update, msg_dispatch{,2,3}, msg_dispatch_tests, position_update, prepare_buffer, stream_update, target_update, wave_load + mod.rs）。
- `crate::` 書き換えは各クローン自身のモジュール内に限定（crate::common:: / crate::g1*:: / crate::msg_dispatch*:: → crate::reatk_b1_<name>::…）。両クローンとも `common` を持つためサブディレクトリ分離で衝突回避。`mod tests` は各ファイル内部に閉じており衝突なし。
- lib.rs 登録は cmd バイナリ追記（type >>）で実施、Set-Content 不使用。最終 diff は登録行のみ（各クレート +2行: 空行 + `pub mod reatk_b1_…;`）。日本語コメント文字化けなし。
- 登録対照: fo3_esm 側 files=10/decl=10、fo3_gamebryo_core 側 files=12/decl=12、missing=0 / unregistered=0。
- transplant コミット: **b6c814efa0ae5a87694120e7e1ba194d7440b642**「FULLTEST-CYCLE36: transplant reatk-b1-4a0000 (+13 VA, fo3_esm) and reatk-b1-bc0000 (+8 VA, fo3_gamebryo_core), cumulative 23658」（26 files, +4371）
- 取り込み済み累計: 23,637 + 13 + 8 = **23,658行**（ブリーフ見込み通り）
- ステージング側の取り込み起因の最小修正: なし（衝突・登録ミスなし）。

## ビルド

- `cargo build --offline --all-targets`（schtasks /ITなし・セッション0・cmd.exe経由・cargo.exe 直接指定）: **成功**。Finished in 2m 12s、error 行 0件。
- 既知クイック再発: ドライバの BUILD_EXIT エコー行は build.log に残らなかった（セッション0のリダイレクト不調、ブリーフ既知事項）。成否はログ実内容で判定。

## テスト

- `cargo test --offline --no-fail-fast`: **全件完走**（done.txt 生成、最終クレート fo3_viewer および Doc-tests まで到達）。
- 合計（248スイート）: **通過 12,609 / 失敗 0 / ignored 2**
- 失敗全件リスト: なし（失敗 0件）
- ignored 2件（いずれも従来型）:
  - streaming_bench::bench_threading_measurements（measurement bench: run explicitly with --ignored）
  - fo3_render doctest: animation::AnimationPlayer (line 779)
- TEST_EXIT エコー行も test.log に残らなかった（同上の既知クイック）。成否は全スイートの result 行と done.txt で判定。

## 観測項目

- **census テスト完走可否（前サイクル異常の再発確認）**: fo3_esm `environment_reference_census_resolves` は「has been running for over 60 seconds」通知行が出たが、そのまま **ok**（real_environment_test スイート 5/5、200.53s）。前サイクルの「通知行でログ途絶・以後未実行」は**再発しなかった**。実行は最後まで完走した。
- **playercam_probe**: 全件 ok（probe_megaton_runtime_sim、probe_skeleton_camera_nodes、probe_gmst_dump、probe_gmst_dump_all、probe_ramp_nif_dump、probe_megaton_shader_classes、probe_megaton_refr_census 等）。
- **hk_string_ptr::tests::assign_returns_the_holder_itself**: ok（全パス継続）。
- **fo3_vfs 環境依存テスト**: 全件 ok（lib: test_vfs_loose_override、dump_dialog_menu 7件すべて ok）。
- 新規取り込み分のテストも実行・通過を確認（reatk_b1_4a0000::reatk_b1_4a0000_tests{,2}、reatk_b1_bc0000::*::tests）。

## PC 安全ライン・リソース

- ディスク開始: C: 32.72 GB / A: 79.96 GB（両方とも下限30GB以上につき事前掃除不要・未実施）
- ディスク終了: C: 32.71 GB / A: 79.87 GB
- メモリ使用率: 開始 33.8%、観測最大 **47%**（監視ライン85%未満）、終了時 33.8%
- ウィンドウ非表示（schtasks セッション0）で実行、タスク FT36CYCLE は実行後削除済み。

## 最終ステージング HEAD

**b6c814efa0ae5a87694120e7e1ba194d7440b642**（clean、ブランチ staging26）

## 新規失敗

なし。ステージング側で直したものもなし。
