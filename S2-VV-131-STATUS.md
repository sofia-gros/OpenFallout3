# S2-VV-131 状態 — RA-137 MISMATCH 9行 (f3blk_00520000_o2.cpp) の修正

- レーン種別: 実装 (判定なし)。作業場所: ~/workspace/openfallout3/vv-131/ (vv-127/crate のコピーに修正)。
- 正典: f3_decomp/src/f3staging/f3blk_00520000_o2.cpp (読み取り専用) + バイナリ work/p3/Fallout3.exe (objdump / LE デコード)。
- RA-137 の指摘は全件、正典テキストとバイナリの両方で検証した上で修正した。指摘が誤りで現行形を維持した行はない。
- 成果物: vv-131/crate (修正済みクレート)、vv-131/NOTES.md (9行それぞれの修正内容・正典根拠)、vv-131/diff.patch (vv-127 との差分)、vv-131/test-log.txt (テスト実ログ)。

## 9行の状態 (全行: 修正済み)

| VA | 関数 | 修正内容 |
|---|---|---|
| 0x00531180 | toggle_wireframe_flag | 代入元を反転後フラグの否定から旧フィールド自身の否定へ |
| 0x005383d0 | apply_actor_collision_flags | 抽出先 int 3つの初期値を 1,1,1 → 0,0,0 |
| 0x0053b9f0 | show_form_on_message_stack | 加算を f32 から double 化 (float→f64 + 3.0 → i32) へ |
| 0x0052df90 | apply_codex_mode | 条件評価順を 抽出→actor→valid 呼出→object 確認 へ (valid を object 確認より先に) |
| 0x0052e860 | apply_eligible_setting | 抽出処理と bool 戻り値を追加 (抽出失敗→false、値初期値 0) |
| 0x005234a0 | add_form_state_to_actor | フォーム null 経路でも状態呼出を実行 (null 相当 0 を渡す)。当該経路は正典側で直後に null 参照で落ちる経路 = 正典クラッシュとして記録 (NOTES.md #6) |
| 0x00523970 | toggle_person_view_models | 三人称モデル取得を条件判定と設定で別々に2回呼ぶよう変更 (キャッシュ廃止) |
| 0x0053e880 | set_ini_setting_from_text | str::parse を C 意味論パース (parse_c_int / parse_c_double) へ置換 |
| 0x0053f1a0 | set_game_setting_from_text | 同上 (種別5=double パース→float、種別3=int パース) |

## 実測テスト結果 (自前実行・実ログ確認)

- 実行: VM 上で `flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 `CARGO_TARGET_DIR=~/workspace/openfallout3/vv-131/target`、rustup ツールチェーン 1.99.1 の cargo で `cargo test` (vv-131/crate)。
- 結果: **26 passed; 0 failed** (単体テスト26件、doc-test 0件)。従来の17件に、9行の修正に対応する新規テスト9件を追加し全て通過。
- テスト後の target は削除済み。テストの緑は一致の証拠としては使っていない (根拠は NOTES.md の正典・バイナリ確認)。

## その他

- PC には触っていない。鍵素材には触っていない。/tmp は使っていない。
- 台帳 (ledger) は変更していない。判定はしていない (再照合は別レーンの担当)。
