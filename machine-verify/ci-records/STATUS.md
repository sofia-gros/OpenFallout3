# CI 実行記録レーン STATUS

開始: 2026-12-11（VM のみ。push・Actions 実行は GitHub 認証の整備後＝本レーン範囲外）
目的: 原典側の実行記録（現在 233 VA 分のみ）を GitHub Actions の Windows ランナーで作れる形に整える準備。

## 完了

- [x] ドライバ一式の棚卸しと再現手順の文書化（→ CI-RECORDS-REPORT.md §1）
  - 正典ユニット compile（VS2005 cl `/MT /O2 /GS /EHsc /Gy`、BOM mirror 前処理）
  - free 行 = gen/calib/pc（gendriver.py が prod/driver2.cpp から単体ドライバ生成、gen_cmds.py が units/drivers/run の .cmd 生成）
  - method 行 = gen8/calib-tl（build_m_tl.py が harness/driver.cpp 系の単体ドライバ生成、gen_cmds_m.py が .cmd 生成）
  - スタブ生成は VM 側 Python（mkstubs2/coffkit2 系）、ケース生成も VM 側 Python（casegen_tl / build_m_tl）
- [x] 可行性の切り分け（→ レポート §2）
  - VS2005 ツールチェーンは Vista SDK ISO（Microsoft 公式 URL、SHA-1 固定）から get_vs2005.py で展開する正規手順があり、**2026-12-11 に URL の生存を実測（HTTP 200）**。CI 内で再現可能。
  - 現代ツールチェーン（VS2022/clang-cl）への置換は不可と判定: 正典ユニットはコード生成のバイト一致が前提（現代 MSVC では崩れる）、ドライバは MSVC x86 専用の `__asm` ブロックを多用（clang-cl は不可）。
  - 残る不明点: cl.exe 14.00 が windows-latest（Server 2022/2025 系）で動くかは実走未確認（所有者 PC の Windows 11 では動作実績あり）。
- [x] 対象 VA リスト初回分 20 件を選定（va_list.txt）: 生成済み・未証明・free 行・スカラー署名のみ、単一ユニット src/f3staging/f3blk_00460000_o2.cpp（校正で compile 実績のあるユニット）に集中。
- [x] ワークフロー作成（build-canon-records.yml）: ci/windows-build ブランチの .github/workflows/ に追加できる形。入力 = canon-records/ 準備パッケージ（VM 側 prep が生成）。
- [x] 記録形式の検証（→ レポート §4）: 既存記録 2 ファイル（free+method）だけを results_dir に置き proofmass の differ_tl.py を実行 → 収録 6 行全てベースライン判定と一致（PASS 4 / EXC-ONLY 2）。CI 産の記録も同一ドライバが同一形式で出すため、そのまま differ に渡せる。

## 範囲外・残件

- push と Actions 実走は GitHub 認証の整備後（ci-build レーンのブロッカーと同一）。→ **2026-12-11 継続レーンで解消**（custom.github コネクタ経由の push が実績化）。
- 初回実走前に VM 側 prep が必要なもの: 対象 20 行分の regen→casegen→casemeta 生成、gen_cmds.py の固定パス（A:\Project\...）のワークスペース相対化、undname 解決 TSV の対象行分。→ **2026-12-11 継続レーンで完了**（下記）。
- gen8/calib-tl/work/ には触れていない（校正の free 行 run 手順の一部は同ツリーにしか残っていない可能性があり、gen/calib/pc 側の同等物で代替した。→ レポート §5 不足資産）。

## 2026-12-11 継続レーン（実走まで）

- [x] **初回 run 48704815382 の失敗切り分け（実測）**: API で run/jobs を取得 → step 3「Fetch f3_decomp」が 0 秒で failure。原因は `F3_DECOMP_REF` の短縮 SHA `f5bac1b`: `git fetch --depth 1 origin f5bac1b` は `fatal: couldn't find remote ref f5bac1b` で落ちることを VM から upstream へ実走して再現確認。完全 SHA `f5bac1b54fc8fde16294c1d6779f27407d0a117b` では fetch 成功も確認。→ ワークフローを完全 SHA に修正。
- [x] **VM 側 prep 完了**（`prep/` に作業一式、`prep/package/canon-records/` が push 用パッケージ）:
  - regen: vmrun バンドルで 20 行全件 ok（モジュール+アダプタ+manifest）。署名は mangled シンボルと全件一致。
  - analysis→casegen: casemeta 20 行・ケース 351 件生成。used_globals を持つのは 6 行（SET プレースホルダ 10 グローバル分）。
  - **undname 問題の解消**: dbghelp ヘルパ undname2.exe のソースは work/ 外に存在しないため、MSVC デマングラ `prep/demangle_synth.py` を新規作成し undname 形式テキストを合成。検証3重: (1) 既存行 00464d70 で校正パイロットの dbghelp 実出力と完全一致、(2) 20 行全件で正典ソース定義・casemeta と署名一致、(3) demangle2 の callee-clean バイト数と全件整合（__cdecl=0、__fastcall 0046c300=4）。
  - gendriver: 20 行全件 buildable（problems=0）でドライバ生成。
  - .cmd 群は gen_cmds.py の本番形をワークスペース相対化して手書き（units/stubs/drivers/run）。SET 解決と gb_tables は実 stubmap が CI 内でしか得られないため、stubs.cmd の末尾で resolve_sets_tl.py を CI 内実行する形に変更（入力契約の読み替えとしてワークフローのコメントに明記）。
  - stubs は2パス: pass1 で undname 必要リストを出し、demangle_synth（型 backref 使用シンボルは保守的に除外）で合成 TSV を作り pass2 で本解決。提供ライブラリ = SDK+VC 全 lib（phase2 本番レシピどおり）。
  - 結果回収: コネクタ API はリダイレクト拒否で artifact を落とせないため、ワークフロー末尾に結果+ログを `ci/canon-records-out` ブランチへコミットバックするステップを追加（permissions は contents: write に変更）。
- [x] **パッケージ push とワークフロー実走（完了）** → 詳細は CI-RECORDS-RUN-REPORT.md。
  - push: commit 6fea7571（パッケージ+ワークフロー修正）→ 57b1abd4（コミットバック改版）→ 7bda692d（mirror 修正）。
  - run 48708312511 / 48708714806: step 7 で失敗。原因 = ミラーに include/ ツリーが無く正典ソースの相対 include（../../include/layout_support.h）が C1083。コミットバック改版（同一ブランチ records-out/ 方式）でログ回収して確定。
  - **run 48709216049: 全ステップ success**。記録生成 = results_canon 1 ファイル（20 ROW / 351 CASE / 351 ENDCASE、49,236 バイト、`retrieved/48709216049/` に回収済み）。SET 解決 287/287、ドライバ compile/link/実行すべて EXIT=0。VS2005 の cache 保存も成立（次回以降 ISO 再取得不要）。
  - **differ 判定確認（verify/）**: 20 行を実際に判定 → PASS 3 / EXC-ONLY 8 / DIFF 9。DIFF の主因は GB 読戻しの欠落 5 行（ドライバ生成時に実 stubmap が無かった測定系制約。次バッチはドライバ生成の2段化で解消見込み）、ポインタ返値行の WR 差分 2 行（ptrmodel の differ 拡張前提に該当）、単一ケースの戻り値差分 2 行。

## 第2バッチ（2026-12-11 完了）
- 対象: 生成済み・未判定の易クラス 681 行 → 6 バッチ × 2 ステージ（実 stubmap 先行確定の2段化）で CI 実行。
- 判定（differ 無改造）: 駆動可能 415 行で PASS 207 / EXC-ONLY 12 / DIFF 106 / UNEXECUTED 90。残り 266 行は method fixture ゲートで記録生成前に除外。
- 2段化の効果: DIFF の GB 系次元はゼロ（第1バッチの GB 読戻し欠落 5 行は再現せず）。
- 詳細: BATCH2-REPORT.md、作業域 batch2/（行別 verdict は batch2/verify/b0*/verdicts_tl.jsonl）。
