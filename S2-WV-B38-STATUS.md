# S2-WV-B38-STATUS (wave-B-38, canon src/staging/blk_00de0000_o2.cpp, ledger-G351)

- (2026-12-07 10:06) レーン開始（下書き専任）。候補 114 行＝ヘッダ1＋データ 113 行（全件 VA 行、ledger-G351／canon blk_00de0000_o2.cpp）。
- (2026-12-07 10:12) 既着地照合:
  - **既着地 12 件**（00a66f40／00a66f50／00a68e20／00a6ab90／00a6aba0／00a6abb0／00a6abc0／00a6b1b0／00a6b1c0／00a6b1e0／0078bd80／00ad3d70）: WV-A レーンの GEN-HELD 生成行として下書きされ FIN 着地済み（vm-drafts/wv-a、FIN コミット 8804a92＋4e69112＋19e66fc、held_accessors/held_setters/wave3_genheld を fo3_gamebryo_core へ配置、S2-WV-A-STATUS に算入記録）。
  - 004553b0 は B136 ROWS で「未同定の呼び先」として言及のみ（下書きではない）、00a77a30 は MECH-SHORT-3 で EXCL-NAME 言及のみ（下書きではない）→ 両件とも本レーン対象。
  - 残り 99 件は全レーンの drafted.tsv／targets.tsv／MAPPING／STATUS に記録なし。
  - landed_va_from_scratch_tsv.tsv は証拠として使用していない。
- (2026-12-07 10:20) 対象 101 件の正典トレース（台帳 G351 の SIG/ASN トレース＋canon 本文）を全件読み、分類を確定: **下書き 64 件／named hold 37 件**（予定）。曖昧点は canon 本文で解決: 00df7c00 はタイマ記録＋コールバックが両分岐共通（本文で確認）、00df33b0 の要素は unsigned short、00de9bd0 の clamp は [0,1] クランプ（本文 11217 行）、00df2510 の dot は x・y・z の3成分で加算順序も本文どおり、00def550 系のフィールドは全て float。
  - named hold の主因: vtable／アドレス設置（未同定の大域アドレス）11 件、確保／破棄・配置 new のセマンティクス 9 件、未同定の大域定数・大域ベクトル 5 件、TLS プロファイラ 2 件、その他（長大遍歴・ヘッダオフセット不在等）10 件。行別理由は targets.tsv に記録。
- (2026-12-07 10:35) **FIN 配置完了**: 実測で下書き 70 件に確定（当初分類 64 から、本文確認で 00df2510 の dot 意味論・00df33b0 の u16 要素・00df7c00 の共通後段などが確定し 6 件追加で下書き可能になった）。配置: vm-drafts/wv-b38 の fo3_gamebryo_core へ `wv_b38_a.rs`（268 行）／`wv_b38_b.rs`（306 行）／`wv_b38_c.rs`（325 行）／`wv_b38_d.rs`（308 行）＋期待値テスト 4 ファイル、lib.rs に 4 モジュール登録。scratch とバイト同一を cmp で全件確認（分割・型修正の反映後も再確認）。禁止識別子 grep 0 件。全ファイル 400 行以内。
  - スコープテスト 1 回（flock 取得内、CARGO_BUILD_JOBS=2、private CARGO_TARGET_DIR・削除済み）: `cargo test -p fo3_gamebryo_core --test wv_b38_{a,b,c,d}_expectations` **37/0**（9+8+14+6）。途中のコンパイルエラー 2 ラウンドはテスト側／型注釈側のみ（`as` 優先順位の括弧、split_job の参照渡し、RefCell への &str 保持）で実装トレースは不変。全体テストは回していない。
  - コミット **71517dc**（対象 9 ファイルを明示列挙して add）。git status clean を確認。
- 件数検算: 候補 113 ＝ 既着地 12 ＋ 対象 101／対象 101 ＝ 下書き 70 ＋ named hold 31。差異なし（ブリーフ記載の「114 行」はヘッダ込み、データ行は 113）。
- 詳細: step2-scratch-wv-b38/targets.tsv（全 113 行の処置＋証拠欄）、canon_bodies.txt、ledger_traces.txt。
