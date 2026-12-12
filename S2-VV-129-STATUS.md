# S2-VV-129 状態 — RA-134 MISMATCH 13行（f3blk_00520000_o2.cpp）の正典どおり修正

- レーン種別: 実装（判定なし）。正典: `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp`（読み取り専用）＋バイナリ `work/p3/Fallout3.exe`（objdump 逆アセンブル／.rdata バイト実測）。
- 作業場所: `~/workspace/openfallout3/vv-129/`。対象下書きのコピー上でのみ修正し、本体ツリー（`vm-drafts/`）は無変更。PC には触っていない。鍵素材には触っていない。/tmp は使っていない。
- RA-134 の指摘は全件、正典テキストとバイナリ機械語で再検証した結果 **13件全て指摘どおり**であり、全件修正した（指摘誤りによる現行形維持は 0 件）。
- 詳細メモ: `vv-129/NOTES.md`。差分: `vv-129/diff-b141-*.patch` / `vv-129/diff-f52-blk52_eval_handlers2.patch`。正典ブロック: `vv-129/canon/`。

## 13行の状態

| VA | 所在（修正先コピー） | 処理結果 |
|---|---|---|
| 0x005208f0 | b141-crate `m1_axis.rs::store_result_form` | 修正済み: 格納を form スロット→float スロット `f[0]`、格納先型を u32→f32 に。バイナリ flds/fstps 0x107bb94 で float 格納を実測確認 |
| 0x005238c0 | b141-crate `m4_misc.rs::store_byte_flag` | 修正済み: 非ゼロ判定源を int スロット→form スロットに。バイナリ setne→0x1071b70 格納を確認 |
| 0x00524750 | b141-crate `m5_files.rs::forward_value_a` | 修正済み: 転送先 0x514490・対象=第3引数・フォーム値・結果アドレスを束縛し callee 戻りを返す形に（共有 forward 本体を廃止） |
| 0x005247b0 | 同 `forward_value_b` | 修正済み: 転送先 0x50f630・対象=this・符号なし値（u スロット）・result ポインタを束縛 |
| 0x00524810 | 同 `forward_value_c` | 修正済み: 転送先 0x50f6b0・対象=第3引数・フォーム値・結果アドレスを束縛 |
| 0x00524cb0 | 同 `forward_value_d` | 修正済み: 転送先 0x50faf0・同上形で束縛 |
| 0x005257a0 | 同 `forward_value_player_a` | 修正済み: 転送先 0x510230・対象=プレイヤー大域（0x107a104）・int 値・result ポインタを束縛 |
| 0x00525800 | 同 `forward_value_player_b` | 修正済み: 転送先 0x5102b0・対象=プレイヤー大域・フォーム値・結果アドレスを束縛 |
| 0x005258c0 | 同 `forward_form_player` | 修正済み: 転送先 0x510520・対象=プレイヤー大域・フォーム値・result ポインタを束縛し、記録のみだった (form, 0) を全要素記録に |
| 0x00521370 | b141-crate `m2_modes.rs::call_by_scanned_id_a` | 修正済み: 状態フィールド `scan_result` を廃止し `scan_hex` でテキストを実際に走査。書式 "%x" は .rdata 実測（@0xdd639c、機械語 push 即値と一致） |
| 0x00523910 | b141-crate `m4_misc.rs::print_extracted_value` | 修正済み: 書式 "Value = %0.4f" を定数として埋め込み（.rdata 実測 @0xdd65e4）。テストの "v=%f" も廃止 |
| 0x00524280 | b141-crate `m5_files.rs::set_mode_by_name` | 修正済み: 初期文字列 ""・比較文字列 "ms" を定数として埋め込み（.rdata 実測 @0xdb3438 / @0xdd6930）。状態入力2件を廃止 |
| 0x0052c100 | f52-crate `functions/blk52_eval_handlers2.rs::cmd_0052c100` | 修正済み: `out_form`+`f32::from_bits` を実生産者が Float を出す `out_float` に変更し、格納が実際に起きる形に。バイナリの float 演算・float 大域格納（0xf4cc2c / 0x1067b7c、フラグ 0x106f4f0）を確認 |

## 実測テスト結果

全て VM 上、`flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 CARGO_TARGET_DIR（実行後削除）、rustup ツールチェーン 1.99.1 の cargo を直接使用。ログは `vv-129/test-b141.log` / `vv-129/test-f52.log` を実際に読んで確認した。

| 対象 | 結果 |
|---|---|
| B141 スタンドアロン殻 `cargo test`（reatk_b141 モジュール群＋統合テスト） | 統合テスト **74 passed / 0 failed**（対象行の更新・追加テスト r16/r35×2/r93/r94/r114×2/r122/r123/r175/r178 を含む） |
| F52 スタンドアロン殻 `cargo test`（extract_args＋blk52_eval_handlers＋blk52_eval_handlers2） | lib テスト **25 passed / 0 failed**（新規 gamma テスト2件を含む） |

テストの緑は一致の証拠には使っていない。13行の根拠は全て正典テキストの要素トレースとバイナリ実測（逆アセンブルの call 先・flds/fstps・.rdata 文字列バイト）による。

## 記録のみ（正典側 UB・対象外）

- 0x005208f0: 正典の float ローカルは未初期化（バイナリでも初期化命令なし）。抽出成功時に生産者が書くため、モデル化は F52 と同じ初期値 0.0 とした。
