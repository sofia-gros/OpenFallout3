# S2-WV-M47 STATUS — 小ファイル束ね波 (src/staging)
- Lane WV-M47 drafting only, flip frozen. Started 2026-12-07 07:57 JST.
- Candidates: wave-M-47.tsv 1116 rows (1105 missing + 11 data-diff, 16 no-VA)
- Step1 landed reconciliation: in progress
## 既着地照合 (実測 2026-12-07)
- 候補 1116 / 既着地 58 (全 step2-scratch-*/drafted.tsv VA照合; 内訳は step2-scratch-wv-a 等)
- vm-drafts 全クローン git log --all --oneline の VA grep: 追加 0件
- STEP2-STATUS.md の VA言及12件は flip/保留文脈の言及で着地記録ではないため除外根拠にせず (drafted.tsv に無いものは対象に残す)
- 確定対象 1058 -> step2-scratch-wv-m47/targets.tsv (うち VA無し16件はデータ差異等)
## 下書き (2026-12-07)
- 確定対象 1058行のうち 187行を下書き (step2-scratch-wv-m47/drafted.tsv、モジュール m01_scalar/m02_pixels/m03_strings/m04_init/m05_blocks)
- named hold 871行 (step2-scratch-wv-m47/named_holds.tsv、行ごとに理由: 未着地callee 586超/グローバル依存/vtable/割当+ctor/大型ボディ等)
- 逆コンパイル由来識別子 grep: コード内 0件
- 正典本文で照合した行: 00e32d90 (台帳トレースの分岐省略を本文で補正)
- スクラッチテスト: flock 待ち/実行中 (結果は追記)
## FIN配置・スコープテスト (完了 2026-12-07)
- 配置: vm-drafts/wv-m47 (branch wv-m47) crates/fo3_gamebryo_core/src/wv_m47/ へ5モジュールをバイト同一コピー (cmp確認) + mod.rs + lib.rs登録1行
- 配置コミット: 32f8de1 (1件のみ、調整コミットなし)
- スコープテスト (flock, CARGO_BUILD_JOBS=2, private target): cargo test -p fo3_gamebryo_core -> exit 0、1021 passed / 0 failed (lib) + doc 0。ログ step2-scratch-wv-m47/fin-test.log
- スクラッチテスト: 8 passed / 0 failed (初回4件の失敗は全てテスト側期待値誤りで一括修正、実装はトレースどおり)
- 後片付け: 配置先 private target (target-wv-m47) とスクラッチ target を削除済み。クローン clean、HEAD 32f8de1
## 件数サマリ (実測)
- 候補 1116 / 既着地 58 / 対象 1058 / 下書き着地 187 / named hold 871
- flip なし (凍結中)。FULLTEST は回していない
