# S2-RA-143 状態 — VV-129 修正13行（f3blk_00520000_o2.cpp）の独立再照合

- レーン種別: 独立再照合（判定のみ、実装なし）。正典: `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp`（読み取り専用）＋バイナリ `work/p3/Fallout3.exe`（objdump 逆アセンブル／.rdata バイト LE 実測）を自ら確認。VV-129 の NOTES と RA-134 の指摘は全て主張として扱い、根拠は正典テキストとバイナリ実測から独立に取った。
- 作業場所: `~/workspace/openfallout3/ra-143/`（verdicts.tsv、test-b141.log、test-f52.log）。台帳フリップはしていない。PC には触っていない。鍵素材には触っていない。/tmp は使っていない（テスト target は ra-143/ 配下に置き実行後に削除）。

## 結果: PASS 13行 / MISMATCH 0行

| VA | 判定 | 要点（独立実測） |
|---|---|---|
| 0x005208f0 | PASS | バイナリで flds/fstps 0x107bb94 の float 格納を確認。下書きは f[0]→f32 格納に修正済み。未初期化ローカルは正典側 UB＝対象外、0.0 モデルは定義済み経路で観測されず妥当（verdicts.tsv に明記） |
| 0x005238c0 | PASS | バイナリで movl $0 初期化・cmpl $0/setne/0x1071b70 格納を確認。判定源は form スロットに修正済み |
| 0x00524750 | PASS | call 先 0x514490・(a3, フォーム値, 0, a7)・戻り伝播をバイナリで確認。CallA に型付き束縛済み |
| 0x005247b0 | PASS | call 先 0x50f630・対象 thisObj・符号なし値（u スロット）を確認。CallB 束縛済み |
| 0x00524810 | PASS | call 先 0x50f6b0・フォーム値・a7 を確認。CallC 束縛済み |
| 0x00524cb0 | PASS | call 先 0x50faf0・同形を確認。CallD 束縛済み |
| 0x005257a0 | PASS | call 先 0x510230・対象=大域 0x107a104 読込・int 値を確認。CallPlayerA 束縛済み |
| 0x00525800 | PASS | call 先 0x5102b0・プレイヤー対象・フォーム値を確認。CallPlayerB 束縛済み |
| 0x005258c0 | PASS | call 先 0x510520・プレイヤー対象・フォーム値・a7 を確認。CallPlayerForm 束縛済み |
| 0x00521370 | PASS | .rdata @0xdd639c = "%x" を LE 実測、sscanf 呼出 0xc04515・id=0 初期化・親取得 (-1) の2回評価・登録→0x5e9ad0→0x5e5520 の順序をバイナリで確認。下書きは PASS 済み行36と共通の実生産者 scan_hex で実走査 |
| 0x00523910 | PASS | .rdata @0xdd65e4 = "Value = %0.4f" を LE 実測、fldz 初期化と flds→fstpl 昇格も確認。書式定数が埋め込まれた |
| 0x00524280 | PASS | .rdata @0xdb3438 = ""・@0xdd6930 = "ms" を LE 実測、strcpy ループ・管理大域 0x10799fc ゲート・_stricmp (0xc009eb)・0x6d5230 への 1/0 渡しを確認。両定数が埋め込まれた |
| 0x0052c100 | PASS | fldz 初期化・fucomp/fcomp の条件順・fsts 0xf4cc2c→movb $1 0x106f4f0→fstps 0x1067b7c の格納順をバイナリで確認。実生産者は型2で Float を出し out_float で格納が実際に起きる |

## 転送系7行の共通確認事項

- バイナリでは7行とも callee の第4引数はハンドラ第7引数（a7）の通過そのもの。下書きの ForwardResult::Value / Address の区別は正典シグネチャ表記（double* result と void* a7）由来の命名差であり、渡る値・計算トレースは同一。
- プレイヤー系3行はバイナリでは大域読込が抽出呼出の後だが、下書きの parse seam は ForwardState を変更できないため順序差はモデル内で観測不能（subject 系はバイナリでも抽出前に読込）。

## 差分範囲の確認（範囲外変更なし）

- originals との実 diff で確認: B141 は m1_axis.rs / m2_modes.rs / m4_misc.rs / m5_files.rs とテストのみ変更。support.rs / mod.rs / m3_values.rs は無変更。F52 は blk52_eval_handlers2.rs のみ変更（コメント差替＋out_float 化＋gamma テスト2件追加）。blk52_eval_handlers.rs / extract_args.rs は無変更。VV-129 の patch ファイル群はこの実 diff と一致。

## スコープテスト実測（自分で実行、実ログ確認）

VM 上、`flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 CARGO_TARGET_DIR（ra-143/target-*、実行後削除）、rustup ツールチェーン 1.99.1 の cargo を直接使用。ログは `ra-143/test-b141.log` / `ra-143/test-f52.log` を実際に読んで確認した。

| 対象 | 結果 |
|---|---|
| B141 スタンドアロン殻 `cargo test` | 統合テスト **74 passed / 0 failed**（r16/r35×2/r93/r94/r114×2/r122/r123/r175/r178 を含む） |
| F52 スタンドアロン殻 `cargo test` | lib テスト **25 passed / 0 failed**（gamma_float_updates_globals / gamma_zero_value_stores_nothing を含む） |

VV-129 の申告（74 / 25）と一致。テストの緑は判定根拠には使っていない（根拠は全て要素トレースとバイナリ実測）。
