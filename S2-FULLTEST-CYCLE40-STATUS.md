# S2 FULLTEST CYCLE40 STATUS

実行: 2026-12-07 05:54–06:12 JST（VM 担当レーン、ビルド／テストは PC ステージングツリー）
事前承認: オーナー指示 2026-11-26 および 2026-12-06 により git／ビルド／テストは事前承認済み。実行中にプロジェクト自身の出力に対する実行リスク通知が複数回表示されたが、オーナー明示指示に従い停止せず完走した。

## 対象クローンと tip 照合（2点照合）

- VM 全クローン走査（git log -1）実施。新規着地は **adep3 のみ**（他は全て取り込み済み累計に含まれる既知 tip、da77641 のままの未着地クローンは BASE のみで対象外）。
- adep3（ブランチ adep3）: 配置 0cf774d ＋ 調整 dfc537d、最終 tip = **dfc537d**（VM 実測 dfc537d1b61575a48c68d2bdff4a61ab73f80bca）。
- bundle: `adep3.bundle`（完全履歴）を作成し SHA-256 を両側照合:
  - VM: b83916f89d460b81401323d70777533cd2eca24827d217495125c3cdd6402657
  - PC: b83916f89d460b81401323d70777533cd2eca24827d217495125c3cdd6402657（**一致**）
  - 転送は scp（オプションはインラインで引用符つき、シェル変数不使用）。
- PC fetch 後 tip 実測: refs/transplant/adep3 = dfc537d1b61575a48c68d2bdff4a61ab73f80bca（**VM と一致、2点照合完了**）。

## Transplant（サブディレクトリ方式）

- 配置先: `crates/fo3_script/src/adep3/`（script_queries.rs 9,152B / containers.rs 4,215B / saveload.rs 2,643B / form_queries.rs 1,758B、いずれも VM 側バイト長と一致）＋ 新規 `mod.rs`（pub mod 4行）。
- lib.rs 登録: cmd のバイナリ追記のみ（Set-Content 不使用）。最終 diff = 登録行のみ 3 行挿入（空行＋コメント＋`pub mod adep3;`、echo 由来の末尾スペース含む）。
- 書き換え: adep3 自身のモジュール内 `crate::` 参照は元々ゼロ件（書き換え不要）。テスト `crates/fo3_script/tests/adep3_trace_tests.rs` の use 行 4 本のみ `fo3_script::<m>` → `fo3_script::adep3::<m>` に書き換え（adep2 前例と同方式、範囲は当該クローンのテストに限定）。
- 私有モジュール名衝突: adep3 の 4 モジュールに `mod tests` なし、クレートルート型名の重複なし（サブディレクトリ分離済み）。
- 登録対照: ディスク上モジュール 4 件 = mod.rs 登録 4 件 → **missing=0 / unregistered=0** を確認してからビルド。
- transplant コミット: **fccf4cd**「FULLTEST cycle40 transplant: adep3 (dfc537d, +47 rows, fo3_script adep3 subdir; test use lines rewritten to fo3_script::adep3:: in adep3_trace_tests only)」（7 files, +868）。

## ビルド

- `cargo build --offline --all-targets`（CARGO_BUILD_JOBS=6、cargo は C:\Users\metal\.cargo\bin\cargo.exe、cmd.exe 経由、schtasks セッション0・ウィンドウ非表示、/IT なし）: **成功**。build.log 末尾 `Finished dev profile in 16.40s`、BUILD_EXIT=0、error 行 0 件。

## テスト

- `cargo test --offline --no-fail-fast` 全件完走、TEST_EXIT=0、253 スイート。
- **通過 12,708 / 失敗 0 / ignored 2**。
- 失敗全件リスト: **なし（0 件）**。新規失敗なし。ステージング側修正なし。
- ignored 2 件（いずれも既知）: streaming_bench::bench_threading_measurements（計測ベンチ）、fo3_render animation doctest。
- adep3_trace_tests: **18 passed / 0 failed**（FIN 側申告の自レーン分 18 と一致）。

## 観測項目（個別結果）

- playercam_probe: 全件 **ok**（probe_skeleton_camera_nodes、probe_collision_census_full、probe_megaton_grounding 等、60 秒超え表示のあった 6 件も全て ok で完走）。連続パス継続。
- hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**（PC 全パス継続）。
- fo3_vfs 環境依存テスト: 全スイート pass（lib 1＋別バイナリ 2、b1_28_singletons 7、dump_dialog_menu 7、全て 0 failed）。
- fo3_esm `environment_reference_census_resolves`: 60 秒超え表示の後 **ok で完走**（直近サイクルに続き完走継続）。

## PC 安全ライン

- ディスク開始: C: 32.70 GB / A: 79.88 GB（下限 30 GB を割っていないため掃除は実施せず）。
- ディスク終了: C: 32.70 GB / A: 79.83 GB。
- メモリ使用率サンプル最大: **41.7%**（監視ライン 85% 未満、サンプル値 34.4 / 41.7 / 33.2）。
- schtasks タスク C40FULLTEST は実行後に削除済み。ウィンドウ非表示で実行。int6 本体とショートカット先 exe には触れていない。

## 最終状態

- 最終ステージング HEAD: **fccf4cd**（ブランチ staging26、ツリー clean）。
- 取り込み済み累計: 23,711 + 47 = **23,758**。
- ログ保全: ~/workspace/openfallout3/fulltest-cycle40/（build.log / test.log / adep3.bundle / c40-driver.cmd）。
