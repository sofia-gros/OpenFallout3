# S2-FULLTEST-CYCLE35 STATUS

- 実行日時: 2026-12-07 04:09 JST 開始（JST）
- 対象ステージング: PC A:\Project\openfo3-staging26（branch staging26）
- 開始 HEAD: db4fc049b0e07d100d209a2a2ae6d30a328c4f6f（clean、ブリーフ値と一致）

## 対象クローンと tip 照合

- vm-drafts 全クローン走査（257 クローン、git log -1）を実施。
- 新規着地はブリーフ指定の **reatk-b1-540000** のみが下書きコミットを持つ新規分として確認された。
  - tip 照合（3点一致）: ブリーフ値 00195b5 ／ VM 実測 00195b5d24266ae95366df431c453ad51d5b0502 ／ PC fetch 後実測 00195b5d24266ae95366df431c453ad51d5b0502
  - 内容: +22 VA、配置クレート fo3_gamebryo_core（common.rs, g1a.rs–g1k.rs, tests_reatk_b1_540000.rs, tests2_reatk_b1_540000.rs）
- 走査で追加検出: **reatk-b1-4a0000**（mtime が最新級だったため精査）— tip = da77641（VM draft base のみ、下書きコミットなし、+0行）のため取り込み対象外とした。
- bundle: reatk-b1-540000.bundle、SHA-256 = f1df631a9841bda5decd62541525dc8a0a8bcb8ab85ebda6f5d68eeaf25468cb（VM/PC 両側一致を確認してから転送）

## transplant

- 方式: サブディレクトリ方式。`crates/fo3_gamebryo_core/src/reatk_b1_540000/` に mod.rs + 14 ファイルを配置し、lib.rs には登録行 `pub mod reatk_b1_540000;` のみ追加。
- `crate::` 書き換えは当該クローン自身のモジュール内に限定（crate::common / crate::g1a–g1k → crate::reatk_b1_540000:: 配下）。未スコープの crate:: 参照は残存 0 件を確認。
- `mod tests` の重複なし（テストは tests_reatk_b1_540000 / tests2_reatk_b1_540000 として分離済み）。共有ルート型名の衝突なし（サブディレクトリ分離で完結）。
- 登録対照: mod.rs の宣言 14 件 ＝ 実ファイル 14 件、missing=0 / unregistered=0（新規サブディレクトリ分）。
- transplant コミット: **658521df9e24a2642c931c47d3dfde7bdd31967c**「FULLTEST-CYCLE35: transplant reatk-b1-540000 (+22 VA, cumulative 23637)」16 files changed, 3148 insertions。
- 取り込み済み累計: 23,615 + 22 = **23,637 行**。
- 開示（ステージング側取り込み起因の事故と最小修正）: 登録行追加の際、PowerShell の Set-Content -Encoding Ascii による lib.rs 再書き込みで日本語コメントが文字化けする事故が発生。直ちに `git checkout --` で lib.rs を復元し、登録行は cmd の `type >>`（バイナリ追記）で再追加した。最終 git diff は登録 2 行のみであることを確認済み。コミット内容に文字化けは含まれていない。

## ビルド

- `cargo build --offline --all-targets`（schtasks・セッション0・ウィンドウ非表示、cmd.exe 経由、CARGO_BUILD_JOBS=6、cargo は C:\Users\metal\.cargo\bin\cargo.exe）
- 結果: **成功**（BUILD_DONE 0、エラー 0 件、Finished in 2m 01s）

## テスト

- 本実行 `cargo test --offline --no-fail-fast`（全ワークスペース）:
  - 完走した 17 スイートで **passed=1,141 / failed=0 / ignored=0**。
  - ただし fo3_esm の `real_environment_test` スイート途中で実行が打ち切られた（下記「新規失敗・異常」参照）。cargo 終了コード 1。以後のクレート（fo3_gamebryo_core ほか）は本実行では未実行。
- 補完実行（本実行で未達だった 11 クレート: fo3_gamebryo_core, fo3_navigation, fo3_nif, fo3_physics, fo3_render, fo3_save, fo3_script, fo3_testbed, fo3_ui, fo3_vfs, fo3_viewer）:
  - **passed=11,300 / failed=0 / ignored=0**（213 スイート、TEST2_DONE 0）
- 合計（記録済みスイート結果）: **passed=12,441 / failed=0 / ignored=0**
- 新規クローン reatk_b1_540000 のテスト: 30 件全て ok。

## 新規失敗・異常（全件）

1. **fo3_esm `real_environment_test::environment_reference_census_resolves`（本実行での異常終了）**
   - クレート: fo3_esm（tests/real_environment_test.rs）
   - 詳細: 本実行では同スイートの他 4 件（region_membership_and_population_facts, weather_water_vegetation_population_facts, environment_record_totals_match_census, climate_weather_selection_matches_weights）が ok の後、`environment_reference_census_resolves` について「has been running for over 60 seconds」の通知行を最後にログが途絶し、cargo が終了コード 1 で終了した。失敗行（FAILED / failures:）は記録されていない。
   - 単独再実行結果: 同テストは **ok（203.22s で通過）**。出力: `LTMP refs: 14747 (null 14333), LTMP without LNAM: 0, LNAM without LTMP: 0`。
   - 判定: テスト自体の失敗ではなく、非常に時間のかかる環境依存テスト（実データ census）が本実行で完走しなかった異常として記録する。ステージング側では修正しない（切り分けは下書き側／本体側の担当）。
   - なお fo3_esm の他スイートは本実行で全て ok（fo3_esm lib 420 件ほか）。

## 観測項目

- playercam_probe: `probe_skeleton_camera_nodes` ok / `probe_gmst_dump_all` ok（連続パス継続）。
- hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**（PC で全パス継続）。
- fo3_vfs の環境依存テスト: lib `manager::tests::test_vfs_loose_override` ok、tests/dump_dialog_menu.rs 7 件全て ok。失敗なし。

## PC 安全ライン・リソース

- ディスク開始: C: 32.72 GB / A: 80.04 GB（下限 30 GB を割っていないため掃除は実施せず）
- ディスク終了: C: 32.72 GB / A: 79.96 GB
- メモリ使用率サンプル: 開始 33.9% / 実行中最大 **46%**（監視ライン 85% 未満）/ 終了時 37.5%
- 実行方式: schtasks（/IT なし、セッション0・ウィンドウ非表示）で実行し、タスク C35FULLTEST / C35ENV / C35FULL2 は実行後に全て削除済み。
- int6 本体とショートカット先 exe には触れていない。

## 最終ステージング HEAD

- **658521df9e24a2642c931c47d3dfde7bdd31967c**（clean、transplant コミットが最終）
