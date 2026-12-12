# S2-RA-134 状態 — VV-125「一致」257行（f3blk_00520000_o2.cpp）の独立再照合

- レーン種別: 独立再照合（判定のみ。実装なし・台帳フリップなし）
- 正典: `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp`（読み取り専用）＋バイナリ `work/p3/Fallout3.exe`（objdump / .rdata・関数テーブル実測）
- 対象: VV-125 classification.tsv で「一致」とされた 257 行全行（wv-f52 207 / reatk-b141 47 / ID7 3）
- 成果物: `ra-134/verdicts.tsv`（257行全行: VA / PASS or MISMATCH / 根拠）。作業ファイル: `ra-134/targets.tsv`, `extract.py`, `extract2.py`, テストログ3件
- PC には触っていない。鍵素材には触っていない。/tmp は使っていない（作業は全て `ra-134/` 内、target は削除済み）。

## 判定集計

| 判定 | 件数 |
|---|---|
| PASS | 244 |
| MISMATCH | 13 |
| 合計 | 257 |

### MISMATCH 内訳（13件）

1. **指定所在のスロット/型違い（F52 側に正しい重複があるが指定所在が誤り）: 2件**
   - 0x005208f0: 指定所在 B141 `store_result_form` は float 抽出値を form スロット (u32) から読む。バイナリで `flds`/`fstps 0x107bb94` の float 格納を実測。F52 `cmd_005208f0` は正しく一致するが本行の指定所在ではない。VV-125 は所在欄に B141 を挙げながら F52 版で一致判定しており、VA↔下書き対応が不整合。
   - 0x005238c0: 同型。指定所在 B141 `store_byte_flag` はポインタ抽出値を int スロットから読む。F52 `cmd_005238c0` は out_form で一致するが指定所在ではない。
2. **forward 系の共有本体（VA 固有要素がコード内に無い）: 6件**
   - 0x00524750 / 0x005247b0 / 0x00524810 / 0x00524cb0 / 0x005257a0 / 0x00525800: 全て共有 `forward()` 本体そのもの。転送先 callee・対象（subject / player 大域）がコード内に束縛されず（コメントと実在しない MAPPING.md への言及のみ）、記録される呼出は (値, 0) のみ、戻り値は状態フィールド `seam_result`。うち 0x00524750 / 0x00524810 / 0x00524cb0 / 0x00525800 はフォーム値を int スロットから読む型違いも併せ持つ。
   - 0x005258c0: 専用本体 `forward_form_player` は form スロット読取は正しいが、対象 (player)・callee FUN_00510520・result がコード内に無く同種の欠落。
3. **走査計算の欠落: 1件**
   - 0x00521370: 正典は sscanf(text, DAT_00dd639c, &id)。DAT_00dd639c はバイナリ .rdata から "%x" と実測。下書き A はテキストを走査せず状態フィールド `scan_result` を使う（B 版 0x00521460 は scan_hex を実装し PASS）。
4. **定数リテラルの外部化: 2件**
   - 0x00523910: 唯一の効果である印字の書式 DAT_00dd65e4 はバイナリから "Value = %0.4f" と実測できるが、下書きは「未同定」として状態入力に委ね、自前テストでも別の "v=%f" を流している。
   - 0x00524280: 比較文字列 DAT_00dd6930 = "ms"、初期バッファ DAT_00db3438 = ""（いずれも .rdata 実測）。下書きは両定数を状態入力に委ね、テストでは "Hardcore" / "x" を使用。
5. **出力アクセサの型違い: 1件**
   - 0x0052c100 (SetGamma, opcode 0x183): ParamInfo (0xf517cc) のパラメータ型は 2 = float で、実生産者 extract_arguments は ExtractedValue::Float を出す。バイナリでも float 演算・float 大域格納を確認。下書き `cmd_0052c100` は out_form + f32::from_bits で読むため Float 出力では常に 0.0 となり、格納条件が永遠に成立しない。

### PASS 側の主な検証方法

- 全行で正典本文と下書き本体を要素トレース比較（条件評価と順序、反復、代入・計算・呼出の順序、副作用、定数、丸め位置）。
- 共有ヘルパーは実装まで遡って確認: wv-f52 の `evaluate`/`out_*`（実生産者 `extract_arguments` を呼ぶ）、`int_worker_result`, `int_worker_addr`, `uint_worker_addr(_initial)`, `form_worker_addr/result/guarded`, `gate_int/gate_uint/gate_form`, `control_flags`, `int_success_worker`, `int_default_worker`, `uint_store_global_u16`, `player_method_bool`, `form_method_guarded/args_guarded`, `AiToggleTarget::toggle`。
- 精度が争点の行はバイナリ/型で裏付け: 0x0052ff60 / 0x00530100 は double 演算→f32 化の丸め位置が正典と同位置であることを確認し PASS。0x00526920 の (float)fabs は float→double→abs→float が全て厳密なため f32 abs と等価で PASS。
- 書式文字列はバイナリ .rdata から実測して照合: 0x00521820 の書式群、0x0053d9c0 の FormatStage/FormatItem ("Stage %d: %d " / "Item %d: %d"、正典ブロック内 inline 定義）はいずれも下書きと一致し PASS。
- パラメータ化された汎用下書き（mask / bit / constant を型付き引数で受けるもの: 0x00527070, 0x005271b0, 0x00527330, 0x00527470, 0x00527670, 0x00529680, 0x00529760, 0x0052a1f0, 0x0052a210）は、分類が記録するインスタンス化定数が正典定数と一致することを確認し PASS とした。forward 系との違いは、定数・対象・callee が関数の型（引数）に現れているか否か。
- ID7 の3行（0x005224d0 / 0x0052e4e0 / 0x0052e620）はハンドラ本体が「callee を1回呼んで true」のみで下書きと一致。callee は別 VA であり自前の台帳行で判定される対象のため PASS。

### 注記（PASS だが記録する）

- 0x00520e40 / 0x00522ed0: 正典 unsigned に対し下書きは i スロットから読むが、本体の演算（!=0 比較、値の素通し）に符号依存が無く、実生産者の ExtractedValue に符号なしバリアントが存在しない（Integer(i32) 統一）ためビット列・計算トレースは同一と判定。
- 0x00520e90: 正典は mode==4 で manager check を短絡するが、下書きは引数を checked_with に記録する。適用値 arg は全 mode で一致するため PASS。
- 0x00521160: セル走査で下書きは lookup に無い座標をスキップする（正典は全座標で callee を呼ぶ）。世界モデル seam の範囲として PASS としたが、統合時に lookup の完全性が前提になる。
- 正典側の未定義動作（対象外・記録のみ）: 0x005208f0 の未初期化 float ローカル、0x00523bd0 の null 解参照経路（fadeIn==0 時の flags 書込、報告 else 節の scriptObj->refID 読取）。

## スコープテスト（自ら実行し実ログで確認）

全て VM 上、`flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 CARGO_TARGET_DIR（`ra-134/target-*`、実行後削除）、rustup ツールチェーン 1.99.1 の cargo を直接使用。テストの緑は一致判定の根拠には使っていない（判定は全て要素トレースによる）。

| 対象 | コマンド | 実測結果 |
|---|---|---|
| wv-f52 `fo3_script` | `cargo test -p fo3_script` | lib 94 passed / 0 failed（`ra-134/test-wvf52.log`） |
| reatk-b141 `fo3_script` | `cargo test -p fo3_script` | lib 42 passed + 統合テスト (reatk_b141_tests) 71 passed / 0 failed（`ra-134/test-b141.log`） |
| ID7 work `fo3_ui` | `cargo test -p fo3_ui` | lib 454 passed + golden_formulas 1 + golden_real_data 2 / 0 failed（`ra-134/test-id7.log`） |

- BASE 系の下書きは本257行の対象に含まれない（対象は wv-f52 207 + reatk-b141 47 + ID7 3 で閉合）ため、BASE のテストは未実測（対象外）。
