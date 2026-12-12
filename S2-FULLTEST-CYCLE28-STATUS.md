# S2 FULLTEST CYCLE28 — 下書き込みステージング対象・第3回（全体ビルド＋全体テスト、PC・ウィンドウ非表示）

- 状態: **完了（ビルド成功／テスト全件通過、新規失敗 0 件、衝突による未実行テスト 0 件）**
- 開始: 2026-12-07 01:20 JST 指示受領、01:37 PC 側完走。
- 対象: A:\Project\openfo3-staging26（branch staging26、CYCLE27 終了時 HEAD = e0b89bd から育成）。**int6 本体（HEAD 417d80b、終了時実測で不変）とショートカット先 exe には触っていない**。
- 実行方式: schtasks /IT なし（セッション0・ウィンドウ非表示、実行後タスク削除済み）、cargo は cmd.exe 経由＋C:\Users\metal\.cargo\bin\cargo.exe、CARGO_BUILD_JOBS=6、メモリ85%監視。

## ステージング最新化（新規取り込み）
- vm-drafts 全 git クローン HEAD を走査（220 件＝219 クローン＋BASE。非 git は reatk-b1-e0000b-fin の空ディレクトリのみで対象外）。CYCLE27 取り込み時点（CYCLE26 bundle refs 218 件）との差分は **全件で 3 件のみ**:
  1. **新規クローン reatk-b1-7e0000a**（99e96f3）: 配置 64b407f＋調整 99e96f3。crates/fo3_gamebryo_core の reatk_b1_7e0000a モジュール（m01–m12＋mod.rs、台帳 17 行分）＋lib.rs 登録。
  2. **新規クローン reatk-b1-500000**（d276168）: 配置 0980d86＋調整 d276168。crates/fo3_script の measured_a.rs／measured_b.rs＋tests/measured.rs（台帳 13 行分）＋lib.rs 登録。
  3. **b122 の tip 変更**（9f3e0b1 → daaa546、scroll.rs／b122_trace_expectations.rs のみ）: CYCLE27 で併記マージ＋テスト復帰として **反映済み**を実測確認（ステージング e0b89bd のマージコミット）のため、本サイクルでは再取り込みなし。
- bundle: staging28.bundle（3 refs、SHA-256 80a65763…bbf85、VM==PC 一致）。
- **transplant 結果: 2 クローンとも CLEAN、SEMANTIC-SKIP 0 件、衝突テストファイル 0 件（リネーム取り込み不要、measured.rs は新規で競合なし）**。登録行再生成: fo3_script/src/lib.rs +2（measured_a／measured_b）、fo3_gamebryo_core/src/lib.rs +1（reatk_b1_7e0000a）。ステージング差分 e0b89bd→HEAD は **18 files, +2,300 行**（下書き側 diff 1,845＋454＋登録空白行 1 と一致）。コミット 6c4f73d（500000）／668c567（7e0000a）／774eac8（registrations）。
- **台帳対応: 本サイクル新規取り込み = +30 行分（reatk-b1-7e0000a 17 行＋reatk-b1-500000 13 行）、取り込み済み下書き累計 = 22,656 行（台帳累計 22,656 と一致）。**

## 結果（PC 時計 2026-12-07 01:24:25–01:37:30）
- **ビルド: 成功（BUILD_EXIT=0、01:24:32–01:26:34、cargo build --offline --all-targets、コンパイルエラー 0 件）**（全ファイル mtime リセット後に実行）
- **テスト: 完走（TEST_EXIT=0、–01:37:30、cargo test --offline --no-fail-fast）— 11,256 passed / 0 failed / 2 ignored（総数 11,258、テストバイナリ 240 本）**
  - CYCLE27 の 11,205 passed から **+51 件**が新たに実行され全件通過: reatk_b1_7e0000a ユニットテスト **39 件**＋fo3_script tests/measured.rs **12 件**（新規バイナリ +1 で 239→240 とも一致）。
- 失敗全件リスト: **なし（新規失敗 0 件、既知失敗の再発もなし）**。
- 観測項目:
  - ① `playercam_probe::probe_megaton_runtime_sim`（fo3_viewer）= **ok（passed）**
  - ② `hk_string_ptr::tests::assign_returns_the_holder_itself` = **ok（passed）**（flaky 疑いの単発失敗もなし）
  - ③ fo3_vfs `test_dump_dialog_menu` = **ok（passed）**（PC 実データパスあり、従来どおり）
- メモリ: 観測サンプル最大 **47.5%**（その他サンプル 33.6–36.9% で推移、85% に接近せず、JOBS=6 を全程維持）。※サンプリング間隔が粗いため「観測最大」として記録する。
- ディスク: 開始 **C: 32.72 GB / A: 82.82 GB**（いずれも 30 GB 下限以上のため掃除なし）→ 終了 **C: 32.72 GB / A: 82.49 GB**（下限以上）。
- 後片付け: schtasks MuseStaging28Driver／MuseFulltestC28 は削除済み。ステージング最終 HEAD = **774eac8**、作業ツリー clean。int6 は HEAD 417d80b 不変・未変更（実測確認）。
- ログ類: ~/workspace/openfallout3/fulltest-cycle28/{build.log, test.log, status.txt, staging28-driver.log, staging28-driver.ps1, staging28-runner.ps1, staging28.bundle, clones-heads.txt}
- 統合ツリーへの変更・コミット・push・exe ビルド: なし（ステージングツリー A:\Project\openfo3-staging26 のみ）。
