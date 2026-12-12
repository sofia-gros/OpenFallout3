# S2-FULLTEST-CYCLE1 — 全体ビルド＋全体テスト 30分サイクル初回

- 開始: 2026-12-06 17:34 JST
- 対象ツリー: PC `A:\Project\openfo3-int6`
- 対象コミット: afbe5b27010327178137e31bb8b3329f44219385 (branch port/int-20261205) — 想定 afbe5b2 と一致
- git status: 未コミット変更は追跡ファイルにはなし。未追跡ファイル多数あり（int31/int32/int33/int35 の *.txt ログ類、target-int31/ 等のディレクトリ）。これらには触らない。スナップショットは HEAD から git archive で取るため未追跡ファイルは含まれない。
- 方式: git archive HEAD → A:\tmp\fulltest-cycle1\ 展開、全ファイル mtime リセット、CARGO_TARGET_DIR=A:\tmp\fulltest-cycle1\target、CARGO_BUILD_JOBS=6 初期値
- 実行: PC 側、SSH 経由、ウィンドウ非表示

## 節目
- 17:34 JST 開始、HEAD/status 確認完了
- 17:35 JST スナップショット作成完了: git archive HEAD (exit 0) → A:\tmp\fulltest-cycle1\ 展開 (489ファイル)、全ファイル mtime を現在時刻にリセット済み
- メモリ開始前: 使用率 32.7%、空き 22,526,680 KB / 全体 33,475,028 KB → CARGO_BUILD_JOBS=6 のまま開始
- ビルド＋テスト: runner.ps1 をウィンドウ非表示で起動（build --offline --all-targets → test --offline --no-fail-fast、CARGO_TARGET_DIR=A:\tmp\fulltest-cycle1\target、メモリを20秒間隔でサンプリング）
- 17:35 の初回起動 (PID 15996) はステータスファイルを残さず終了（SSHセッション終了と競合した可能性）。17:40:14 に再起動したが、PowerShell 5.1 の NativeCommandError（cargo の stderr リダイレクト）で cargo が即死し runner が停止（build.err.log に記録、status は build のまま進行せず）。該当 runner (PID 16476) を終了し、cargo 呼び出しを cmd.exe 経由に変更した runner2 に切替
- runner2 初回は cmd の `set VAR=6 &&` の末尾スペースで値が "6 " になり cargo が exit 101（即時失敗、ログに明記）。`set VAR=6&&` 形式に修正して再起動
- 17:45:23 JST runner2 で build フェーズ開始したが、SSH の Start-Process 由来のプロセスツリーが数分で消滅（cargo/rustc/runner/sampler 全て消失、status は build のまま）。SSHセッションのジョブオブジェクト終了に巻き込まれたと判断
- 対策: Task Scheduler 経由に切替（schtasks /Create /Run、/IT なし＝セッション0・ウィンドウ非表示。タスク名 fulltest-cycle1、実行後に削除予定）。runner2 に CARGO_HOME/RUSTUP_HOME 明示を追加
- 17:51:45 JST schtasks 経由で build フェーズ再開（本実行）。途中まで進んだ target はそのまま再利用（スナップショット内 target のため安全）
- 17:53:14 JST build 終了（下記結果）。同刻 test フェーズ開始
- 18:04:05 JST test 終了。schtasks タスク fulltest-cycle1 は実行後に削除済み（/Query で不在を確認）

## 結果（最終）

- 開始／終了: 2026-12-06 17:34 JST 開始（レーン）／ 18:04:05 JST 全工程終了。実ビルド＋テスト区間は 17:51:45–18:04:05（約12分）。前段の差は起動方式の試行錯誤（Start-Process 方式の消滅→schtasks 切替、cmd の set 末尾スペース修正）で、STATUS 節目に全件記録済み
- 対象コミット: afbe5b27010327178137e31bb8b3329f44219385（port/int-20261205、想定どおり）
- ビルド: **成功（exit 0）**。`cargo build --offline --all-targets`、エラー 0件、警告 149件、cargo 実測 1m28s。注記: target は同一スナップショットに対する中断した先行試行（17:40／17:45、同一ソース・同一 target）で部分的に温まっていたため高速。ただし最終実行は全ターゲットに対して cargo が成功を返した完全な build コマンドである
- テスト: **3,028 passed ／ 0 failed ／ 2 ignored（総数 3,030）**、`cargo test --offline --no-fail-fast` を最後まで回し切り test_exit=0。失敗リスト: **なし（新規失敗 0件）**
- 既知項目の実測結果: fo3_vfs `dump_dialog_menu.rs` は PC では **7件全て passed**（test_dump_dialog_menu／test_dump_tai／test_dump_prefabs／test_check_tai_entries／test_read_tai_content／test_find_cg00_kf／test_find_tai）。VM で NotFound になる環境依存は PC（実ゲームデータパスあり）では発生しなかった——想定どおりの環境差として区別して記録
- メモリ: 開始前 32.7%、サンプリング最大 **52.0%**（18:00:29、テスト中）。85% 閾値に届かず CARGO_BUILD_JOBS=6 を全程維持
- ログ: ~/workspace/openfallout3/fulltest-cycle1/fulltest-cycle1-build.log ／ fulltest-cycle1-test.log ／ fulltest-cycle1-mem.csv（PC A:\tmp\ から回収）
- 統合ツリーへの変更・コミット・push: なし。台帳・flip・exe 差し替え: なし
