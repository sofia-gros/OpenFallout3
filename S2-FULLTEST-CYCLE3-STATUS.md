# S2 FULLTEST CYCLE3 — 全体ビルド＋全体テスト（PC・ウィンドウ非表示）

- 状態: 開始
- 開始: 2026-12-06 18:22 JST
- 対象: A:\Project\openfo3-int6 branch port/int-20261205 @ afbe5b27010327178137e31bb8b3329f44219385（想定どおり）。作業ツリーに未コミット/未追跡 51件あり（触らず、スナップショットは HEAD から取得）
- 前サイクル掃除: A:\tmp\fulltest-cycle1 / fulltest-cycle2 削除済み
- ディスク開始時: C: 空き 31.09 GB（30GB下限は割っていない）/ A: 空き 43.18 GB
- メモリ開始時: 使用率 37.5%
- スナップショット: A:\tmp\fulltest-cycle3（git archive HEAD、489ファイル、mtime リセット済み）
- 実行: schtasks MuseFulltestC3（セッション0・ウィンドウ非表示）、CARGO_BUILD_JOBS=6、CARGO_TARGET_DIR=スナップショット内 target
- ビルド開始: 18:24 JST 頃
- ビルド: 成功（BUILD_EXIT=0、エラー 0件）
- テスト: 完走（TEST_EXIT=0）— 3,028 passed / 0 failed / 2 ignored（総数 3,030）。CYCLE1／2 と同一結果
- 失敗全件リスト: なし。新規失敗 0件
- 既知項目の確認: fo3_vfs dump_dialog_menu（test_dump_dialog_menu）= ok（PC 実データパスあり、CYCLE1／2 と同じ）。hk_string_ptr::tests::assign_returns_the_holder_itself = ok（VM 側 flaky 疑い1件は今回も再現せず）
- メモリ最大値: 46.1%（テスト実行中観測。開始時 37.5%、85% に接近せず、JOBS 調整なし）
- ディスク終了時: C: 空き 31.07 GB / A: 空き 39.58 GB（開始時 C: 31.09 / A: 43.18。A: の減少は本サイクルの target 約3.6GB）
- 終了: 2026-12-06 18:37 JST（所要約15分）
- 後片付け: schtasks MuseFulltestC3 削除済み。ログは ~/workspace/openfallout3/fulltest-cycle3/{build.log,test.log} に保存
- 状態: 完了
