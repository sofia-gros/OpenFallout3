# S2-FULLTEST-CYCLE2 — 全体ビルド＋全体テスト 30分サイクル第2回

- 開始: 2026-12-06 18:06 JST
- 対象ツリー: PC `A:\Project\openfo3-int6`
- 方式: git archive HEAD → A:\tmp\fulltest-cycle2\ 展開、全ファイル mtime リセット、CARGO_TARGET_DIR=A:\tmp\fulltest-cycle2\target、CARGO_BUILD_JOBS=6 初期値
- 実行: PC 側、schtasks（/IT なし＝セッション0・ウィンドウ非表示）経由、cargo は cmd.exe 経由

- 対象コミット: afbe5b27010327178137e31bb8b3329f44219385 (branch port/int-20261205) — 想定 afbe5b2 と一致
- git status: 未コミット変更は追跡ファイルにはなし。未追跡ファイル多数あり（int31/int32/int33/int35 の *.txt ログ類、target-int31/ 等）。これらには触らない。スナップショットは HEAD から git archive で取るため未追跡ファイルは含まれない。
- ディスク開始時: C: 空き 31.1 GB（総 222.1 GB、下限30GBを上回るが僅差）／ A: 空き 40.1 GB（総 1.6 TB）※ fsutil 実測 18:07 JST
- メモリ開始前: 使用率 36.5%、空き 21,257,652 KB / 全体 33,475,028 KB → CARGO_BUILD_JOBS=6 のまま開始

## 節目
- 18:06 JST 開始、HEAD/status・ディスク確認完了
- 18:07 JST スナップショット作成完了: git archive HEAD (exit 0) → A:\tmp\fulltest-cycle2\ 展開 (489ファイル)、全ファイル mtime リセット済み
- ビルド＋テスト: schtasks 経由（/IT なし）で runner2.ps1 起動（build --offline --all-targets → test --offline --no-fail-fast、cmd.exe 経由、set VAR=6&& 形式、メモリ20秒間隔サンプリング）
- 18:07:42 JST schtasks 経由で build 開始
- 18:09:08 JST build 終了 exit 0（約1分26秒）。同刻 test 開始
- 18:20:07 JST test 終了 test_exit=0。schtasks タスク fulltest-cycle2 は実行後に削除済み

## 結果（最終）

- 開始／終了: 2026-12-06 18:06 JST 開始（レーン）／ 18:20:07 JST 全工程終了。実ビルド＋テスト区間は 18:07:42–18:20:07（約12分25秒）。所要時間 約14分
- 対象コミット: afbe5b27010327178137e31bb8b3329f44219385（port/int-20261205、CYCLE1 と同一コミット＝統合ツリー HEAD は CYCLE1 以降不変）
- ビルド: **成功（exit 0）**。`cargo build --offline --all-targets`、エラー 0件、警告 149件、cargo 実測 1m26s（新規スナップショット＋新規 target のコールド実行）
- テスト: **3,028 passed ／ 0 failed ／ 2 ignored（総数 3,030）**、`cargo test --offline --no-fail-fast` を最後まで回し切り test_exit=0。失敗リスト: **なし（新規失敗 0件）**。CYCLE1 と完全一致
- 既知項目の実測結果: fo3_vfs `dump_dialog_menu.rs` は PC では **7件全て passed**（test_dump_dialog_menu／test_dump_tai／test_dump_prefabs／test_check_tai_entries／test_read_tai_content／test_find_cg00_kf／test_find_tai）。VM で NotFound になる環境依存は PC（実ゲームデータパスあり）では発生せず——既知項目として区別して記録
- 確認対象: `hk_string_ptr::tests::assign_returns_the_holder_itself` は統合ツリー側で **passed（ok）**。VM 側で観測された flaky 疑い失敗は PC 統合ツリーでは再現せず
- メモリ: 開始前 36.5%、サンプリング最大 **45.0%**（18:19:27、テスト中）。85% 閾値に届かず CARGO_BUILD_JOBS=6 を全程維持
- ディスク: 開始時 C: 31.1 GB free ／ A: 40.1 GB free → 終了時 C: 31.1 GB free（33,378,156,544 bytes）／ A: 36.0 GB free（38,654,783,488 bytes）。A: の減少約4.1GBは本サイクルの target ディレクトリ（A:\tmp\fulltest-cycle2\target）分。両ドライブとも下限30GBを維持。C: は開始時点で下限割れなし（31.1GB、掃除は実施せず）
- ログ: ~/workspace/openfallout3/fulltest-cycle2/fulltest-cycle2-build.log ／ fulltest-cycle2-test.log ／ fulltest-cycle2-mem.csv ／ fulltest-cycle2-status.txt（PC A:\tmp\ から回収）
- 統合ツリーへの変更・コミット・push: なし。台帳・flip・exe 差し替え: なし
