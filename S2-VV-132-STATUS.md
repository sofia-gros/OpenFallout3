# S2-VV-132 状態 — RA-136 MISMATCH 5行 (f3blk_00520000_o2.cpp) の正典どおり修正

- レーン種別: 実装 (判定なし)。RA-136 の指摘は全て主張として扱い、正典テキスト実読とバイナリ機械語 (Fallout3.exe、md5 `cca1519163124089e768cfe336c416a5`、RA-136 と同一個体) で検証してから直した。
- 成果物: `vv-132/crate/` (vv-126/crate のコピーへの修正)、`vv-132/crate-original/` (修正前コピー)、`vv-132/diff.patch`、`vv-132/MEMO.md` (行ごとの修正内容と正典根拠)、`vv-132/test_vv132.log`。

## 5行の状態

| VA | 関数 | 処理結果 |
|---|---|---|
| 00529ae0 | result_from_parent_presence (part09) | **修正済み**: 引数を親有無 bool から親ノード +0x0C フィールド値 Option<u32> へ変更し、代入してから評価 worker を呼ぶ形にした。誤った docstring も修正。正典テキスト 20091-20093行とバイナリ 0x529b0c/0x529b19 で裏付け |
| 0052aae0 | set_npc_barter_gold (part09) | **通常差異のみ修正済み**: 印字値を設定前スナップショットから設定後の金フィールド値 (gold & 0xFFFF) へ変更 (設定 worker 0x44f8e0 の +0x3A への16ビット書込みと本体 0x52ab87 の設定後読みをバイナリで確認)。npc==null 時のクラッシュ経路の回避部分は指示どおり未変更 (バグ修正済み候補として別途 RA が確定判定) |
| 0052b400 | apply_float_to_actor_target (part02) | **指摘は誤り・現行形を維持 (コード変更なし)**: 正典 16163行の括弧対応では印字は actor ブロック内。バイナリ 0x52b457 で actor==null なら印字ブロックを飛ばして return へ直行することを確認。現行の `actor_present && tls_debug` が正典・バイナリ双方と一致 |
| 00534140 | result_from_reaction (part11) | **修正済み**: 抽出がフォーム本体識別子を運ぶ形 (本体, 名前) にし、反応 worker が (対象, フォーム本体) を受け取る形にした。正典 17806-17807行とバイナリ 0x5341aa (フォーム push → worker 0x551350) で裏付け |
| 00536b30 | add_perk_rank_if_below_max (part04) | **修正済み**: 対象本体引数を追加し、抽出は特典本体・最大ランク・名前を運ぶ形に変更。ランク取得 (対象, 特典本体)・追加 (対象, 特典本体, ランク+1 u8) とし、ダミー 0 を廃止。正典 21924行とバイナリ (vtable+0x100/+0x490/+0x488、最大ランクは特典+0x3A) で裏付け |

## 実測テスト結果

- 実行: VM、`flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 `CARGO_TARGET_DIR=~/workspace/openfallout3/vv-132/target`、rustup 1.99.1 の cargo、`cargo test --offline`。ログ `vv-132/test_vv132.log` を実読。
- 結果: **26 passed; 0 failed** (単体26件 = 従来22 + 新規4: parent_field_value_reaches_evaluate_and_log / barter_gold_logs_value_after_set / reaction_receives_form_body / perk_rank_uses_actor_and_perk_bodies、doc-test 0件)、警告 0 件。テスト後 target 削除済み。テストの緑は一致の証拠ではない (回帰確認のみ)。
- 命名監査: crate/src/*.rs に逆コンパイラ由来識別子 0 件 (grep 実測)。
- PC には触っていない。鍵素材には触っていない。/tmp は使っていない。台帳は変更していない。

## STATE: DONE
- 5行全行処理済み: 修正 4行 (00529ae0, 0052aae0, 00534140, 00536b30)、正典側証拠に基づき現行維持 1行 (0052b400)。
