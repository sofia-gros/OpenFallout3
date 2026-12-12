# S2-VV-241 STATUS — 修正 004ef270 update_tree 差異1要素 (f3blk_004e0000_o2.cpp)

開始・完了: 2026-12-08
担当: VV-241（土台 VV-220 最終形。RA-222 の MISMATCH 差異1要素のみ修正）

## バイナリ md5（自己確認）
- cca1519163124089e768cfe336c416a5（md5sum 自分で実行、期待値と一致）

## 自己裏付け（RA-222／VV-220 の記録は主張として扱い、正典＋バイナリで確認）
- 正典: Length は `len38 == 0xffff ? strlen(str34) : len38`（無ガード）。関数本体も読了。
- バイナリ: .text セクションから VA 0x4ef2c0 = ファイルオフセット 0xee6c0 と算出。バイト列に `0fb74838 6681f9ffff 7513 8b5034 8d7a01 8a0a 83c201 84c9 75f7` を確認 — len38==0xffff のとき文字列ポインタ (+0x34) を無ガードで読み、NUL までバイト走査する。文字列が無ければその場でクラッシュし、戻り値・子走査には到達しない。RA-222 の 0x4ef2ce〜0x4ef2d4 主張と一致。

## 修正内容（差異1要素のみ）
- 対象: `~/workspace/openfallout3/vv-241/crate/src/m03.rs` の `form_length`
  - len38==0xffff かつ text=None の分岐を `None => 0`（長さ0で続行）から `None => panic!("form text is missing for the string-length path")` に変更。
  - 「バグ修正済み特殊扱い」とするコメントを除去し、panic が正典のクラッシュ位置（長さ評価時点＝子走査より前）に対応し、戻り値なく終了して後続が走らないトレースである旨の説明に置き換えた。
- テスト追加1件: `ef270_string_length_marker_with_no_text_panics_before_child_scan`（#[should_panic(expected=...)]）。子は長さ評価を通過すれば更新まで進む形で配置し、panic により子走査が走らない構造にした。
- 維持: len38!=0xffff の経路では text に触れない現行挙動（既存テスト ef270_kind_head_match_full_sequence 等、text=None・len38=3 で通過）。それ以外の要素は一切変更なし — vv-220 との diff は m03.rs のヘッダ注記＋上記 form_length 箇所のみ（自分で diff 確認済み）。パッケージ名は vv241_m03 に改名（テストの import も追随）。

## テスト実測（flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、toolchain 1.99.1、終了後 target 削除済み）
- 本体: **26 passed / 0 failed**（実ログ vv-241/test-main.log、ok 行を実計数26。内訳: 従来25＋新規 should_panic 1）
- 備考: 初回は rustc が PATH 外で実行失敗（コードの問題ではない）→ toolchain の bin を PATH 先頭に追加して再実行し上記結果。

## mutant 弁別（スクラッチ側コピーのみ、実施後削除済み）
- panic を `0` 返しに戻す mutant: **25 passed / 1 failed** — 失敗は新規 should_panic テストのみ（"test did not panic as expected"）。実ログ vv-241/test-mutant.log。弁別成立。

## 規則遵守
- ツリー丸ごとコピーはしていない（後継ファイルは全てテキストで読み取り自分で書き起こし。コピーは mutant 用スクラッチのみ）。vv-220 ツリー無編集。
- 台帳フリップなし。PC 未使用。鍵素材未接触。/tmp 不使用（作業は vv-241/ 配下、target は削除済み）。
- コード・コメントに逆コンパイル識別子なし（grep で確認済み）。
- hold: なし。
- 再照合は別 RA レーンの担当（本レーンでは判定しない）。
