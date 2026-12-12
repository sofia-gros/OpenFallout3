# S2-WV-B36-STATUS (wave-B-36, canon src/f3staging/f3blk_00720000_o2.cpp, ledger-S018)

- (2026-12-07 09:52) レーン開始（WV-B34 から継続、下書き専任）。候補 step2-scratch-recount/wave-B-36.tsv は 118 行＝ヘッダ1＋データ 117 行（VA 行 114＋データ差異 3: S018:656/657/658）。
- (2026-12-07 09:56) 既着地照合を実施中:
  - VA 行 107 件が先行バンドル **NEXTWAVE-B125** の ROWS.md に存在: 実装 69／保留 38。実装 69 は B125-FIN で着地済み（commit 8274280、vm-drafts/b125、nw_b125_* 3 モジュール＋統合テスト 18/0、STEP2-STATUS 2026-12-06 22:46 ロールアップで下書き累計へ +69 算入済み）。
  - データ差異 3 件（S018:656/657/658、ファイルスコープ float 定数 -1.0／10000.0／0.5235988）は **DATALAYOUT-S2-DRAFT** が転記＆diff-clean 済み（commit a2e10e7、binary_scalar_constants.rs、RA-DATALAYOUT-S2 で PASS 50/50 確認済み）。
  - B125 対象外の VA 7 件（00728c30／00731a50／0073ae30／0073ae40／0073ae70／0073af10／0073af70）は全レーンの drafted.tsv／targets.tsv／MAPPING／STATUS に下書き記録なし（00728c30・00731a50 は RA-SHORT4 のバイナリオフセット監査に名前が出るのみで下書きではない）。正典実読済み: 5 件は +0x30 バイトの単一ビット取得、2 件は null チェック付き参照取得——いずれもトレース単純で本レーンの対象として下書きする。
  - B125 保留 38 件は named hold（外部/vtable 呼び出し連鎖・相方/グローバル状態未モデル化）として継承予定（スポット再検証を実施）。
  - landed_va_from_scratch_tsv.tsv は証拠として使用していない。
- (2026-12-07 10:00) B125 保留のスポット再検証: 00739520（vtable slot 139＋グローバル表＋相方 007300a0 依存、実読）、00730130（グローバル表状態依存、実読）→ 保留理由は妥当と確認し named hold 38 件を継承。
- (2026-12-07 10:05) **FIN 配置完了（本レーン下書き 7 件）**: scratch で書き切り → vm-drafts/wv-b36 へ配置（`crates/fo3_gamebryo_core/src/wv_b36.rs` 62 行＋`tests/wv_b36_expectations.rs`、lib.rs に `pub mod wv_b36;` 登録）。scratch とバイト同一を cmp で確認。配置先 AGENTS.md の日本語 doc 規則とは STEP2 配置慣行（B118/B125 の既配置モジュール書式）が優先する恒常裁定に従い英語 doc で統一。禁止識別子 grep（FUN_/DAT_/Cls_ プレースホルダ形含む）0 件。
  - 下書き内訳: +0x30 バイトのビット取得 5 件（0073ae30=bit1／0073ae40=bit4／0073ae70=bit2・u32 戻り／0073af70=bit3／0073af10=bit5）、null チェック付き参照取得 2 件（00728c30=+0x38 先の +0x8 値、00731a50=+0x118 先の +0x2c 値、いずれも null 時 0）。期待値はトレースからのみ算出。
  - スコープテスト 1 回（flock 取得内、CARGO_BUILD_JOBS=2、private CARGO_TARGET_DIR）: `cargo test -p fo3_gamebryo_core --test wv_b36_expectations` **7/0**。lib 警告 1 件は既存 fo3_esm 分と実測確認（自モジュール起因なし）。private target は削除済み。全体テストは回していない。
  - コミット **e871008**（対象 3 ファイルを明示列挙して add）。git status clean を確認。
- 件数検算: 候補 117 ＝ 既着地 72（B125 実装 69＋データ転記 3）＋ 対象 45／対象 45 ＝ 下書き 7 ＋ named hold 38。差異なし（ブリーフ記載の「118 行」はヘッダ込み、データ行は 117）。
- 詳細: step2-scratch-wv-b36/targets.tsv（全 117 行の処置＋証拠欄）。
