# CI 原典記録生産 第2バッチ STATUS

開始: 2026-12-11（継続レーン）。VM + GitHub Actions のみ。オーナー PC 不使用。公式台帳は変更しない。

目的: 生成済み・未判定の易クラス **681 行**（proofjudge の `work/unjudged681.json` で集合確定）分の原典側実行記録を CI で作り、proofmass の differ（無改造）で判定する。

母集団（実測、gen8/rerun/vmrun の results.jsonl と突合）:
- 681 VA（重複3件は def_unit 一致側を採用して一意化）
- kind: free 322 / method 356 / ctor 2 / dtor 1
- def_unit: 165 ユニット

## 進捗

- [x] 母集団確定: `work/rows681.json`
- [x] regen: 681/681 ok（アダプタ全件 ok）
- [x] analysis → casegen（free 322行・114ユニット・3,262ケース）
- [x] screen_m: method 359行 → ok 111 / skip 248（ポインタフィールド読取=fixtureモデル外、screen genfail=テキスト解析不能で保守的除外）
- [x] build_m_tl: method drivable 93行・28ユニット（skip 266: screen genfail 152、dem無し 48、fixture読取ほか）
- [x] casemeta 統合: drivable 415行（free 322 + method 93）
- [x] unit_syms: free 305行にシンボル確定（17行は units.json にシンボル無し→ドライバ無し）。gendriver: buildable 302行（3行は undname テキスト合成不可）
- [x] バッチ分割: b01..b06（各69-70行、18-22ユニット）
- [x] stage1 push（371ファイル、head 03ce7a7f）+ ワークフロー dispatch 化
- [x] stage1 run b01: 48714874139 success（67/70行の記録。欠落: 007f9990=リンク失敗 LEXIT1120、00c29e90/00e60c70=シンボル無し）。SET解決 111/111・globals_none 0
- [ ] stage1 run b02: 48716006163 / b03: 48716022317 / b04: 48716037387 / b05: 48716053799 / b06: 48716069081

## 実測した運用知見

- artifact は API のリダイレクト先（署名付きURL）を捕まえればダウンロード可能（batch1 の「落とせない」はリダイレクト拒否ハンドラの実装差）。ci_ctl.py artifact が主回収路。
- コミットバックの rebase は checkout の refspec では origin/<branch> が更新されず失敗し得る → 明示 refspec fetch に修正済み（副次回収路として維持）。
- ワークフローの artifact に gb_tables.json / cases_resolved / cases_m_resolved / stubmap / resolution / err を追加済み。
- [ ] **ドライバ生成の2段化**: stage1 run で実 stubmap + gb_tables を確定 → VM で patch_gb（method）/ gendriver 再生成（free）→ stage2 run で GB 読戻し入りの記録を生成
- [ ] バッチごとの differ 判定（PASS/EXC-ONLY/DIFF/UNEXECUTED）

## 設計メモ

- ワークフローは workflow_dispatch 化し、入力 `batch` で `canon-records/batches/<batch>/` を job として実行する形に変更する（push トリガは外す）。コミットバックに cases_m_resolved と stubs_m の stubmap を追加し、push は rebase リトライ付きにする。
- stubs は2系統: stubs/（watch-base、free 用）と stubs_m/（plain BSS、method 用）を同一 undname TSV で生成する。
- 判定はバッチごとに verify ディレクトリを組み、differ_tl.py（proofmass と同一バイト）で実行する。
- [x] stage1 run b02: 48716006163 success / b03: 48716022317 success / b04: 48716037387 Build step failure（末尾リンクの ERRORLEVEL がステップ終了コードになる cmd の性質。stubs+解決は完了し artifact から回収）/ b05: 48716053799 は f3blk_00aa0000 の method ドライバが Run で無限ループ → キャンセル（gb_tables 等は artifact に残存）/ b06: 48716069081 は空白入りパスの引用不足で失敗 → 修正後 48716965178 success / b01 再走: 48717297416 success
- [x] stage1 gb_tables 全バッチ回収（解決エントリ: b01 15 / b02 35 / b03 113 / b04（672 SET 解決）/ b05 104 / b06 55。統合: 389 resolved / 15 unresolved）
- [x] **2段化 stage2 準備**: free ドライバを実 gb_tables で gendriver 再生成（302行）、method ドライバを patch_gb で再パッチ（実テーブル入り 8ユニット、残り20はグローバル不使用でダミーが正）
- [x] run.cmd に watchdog（tools/run_guard.ps1、120秒/ドライバ）追加。cmd は全て `exit /b 0` 終端に修正（echo は ERRORLEVEL を消さないため末尾リンク失敗がステップ全体を落としていた）
- [x] stage2 push（376ファイル、head c750d976）
- [ ] stage2 run: b01 48719398540 / b02 48719415188 / b03 48719433249 / b04 48719450479 / b05 48719466751 / b06 48719483720
- Rust 側: 全体 crate（409行）は rustc が SIGKILL（メモリ）→ バッチ別 crate に分割。opt-level=1（overflow-checks=false は維持）で再ビルド中。
- ハーネス compile 除外（excluded_compile.json）: 6行（00d82540/00d81a50 は E0499 多数、006c4eb0/00c67fa0/00c67fae/00df2740 は各1件）→ UNEXECUTED 扱い
- [x] stage2 run 全バッチ success: b01 48719398540 / b02 48719415188 / b03 48719433249 / b04 48719450479 / b05 48719466751 / b06 48719483720（b05 の 00aa0000 method は watchdog 停止）
- [x] artifact 全量回収（retrieved/b0X-s2-art/）
- [x] Rust ハーネス: バッチ別 crate + b01 4分割、全9 crate ビルド完了（全体 crate は rustc SIGKILL のため分割。生成関数 460–588KB 近重複が壁）
- [x] differ 判定完了（proofmass differ 無改造、バッチ別）: **PASS 207 / EXC-ONLY 12 / DIFF 106 / UNEXECUTED 90**（駆動可能 415 行）。母集団 681 行では UNEXECUTED 356（fixture ゲート除外 266 を含む）
- [x] 報告書: machine-verify/ci-records/BATCH2-REPORT.md
- 台帳反映はしていない（指示どおり判定と証跡まで）
