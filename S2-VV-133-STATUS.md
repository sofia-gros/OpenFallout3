# S2-VV-133 状態 — RA-138 MISMATCH 3行 (f3blk_00520000_o2.cpp) の正典どおり修正

- レーン種別: 実装（判定なし）。対象は RA-138 が MISMATCH とした3行のみ。
- 成果物: `vv-133/crate/`（vv-128/crate のコピー＋修正）、`vv-133/changes.diff`（vv-128 との差分）、`vv-133/FIX-NOTES.md`（行ごとの修正内容と正典根拠）、`vv-133/test-log.txt`（テスト実ログ）。
- RA-138 の指摘は主張として扱い、3行とも正典テキストとバイナリ (work/p3/Fallout3.exe v1.7.0.3、objdump) で独立検証した。**3行とも指摘は正しく、現行形を維持した行はない。**

## 行ごとの状態

| VA | 状態 | 内容 |
|---|---|---|
| 0x00538eb0 | 修正済み | `QueueNodeState.done: bool`（独立フラグ）を削除し、導出判定 `is_complete()` = `next.is_none() && item.is_none()`（next 先行評価）に置換。バイナリ 0x645c20 が (next==0 && item==0) の導出判定であること、呼び出しが 0x538f4b / 0x538fe1 であることを確認。`done=true` 事前設定で乖離を隠していた旧テストを廃止し、フィールド状態から判定が導出される正典形入力のテスト3件に置換。 |
| 0x00532550 | 修正済み | notify 経路: axis を `u8` → `i8`（signed char）、notify クロージャを `(i8, f64)` にし値に `as f64` の double 昇格を適用。バイナリ 0x53263d `movsbl`、0x532642 `flds`→0x53264f `fstpl` を確認。apply 経路（unsigned char 相当の `axis as u8` ビット保存、f32）は正典と一致のため不変。テスト2件追加。 |
| 0x0052a230 | 修正済み | `linked_base_actor` の戻り型を `usize` → `Option<usize>` にし、無条件の Some 化を廃止。null の場合は speak を呼ばない。バイナリ 0x52a2c2–0x52a2cd（linked 0x64 → base 0x1c → call 0x4a7c60 → null テスト後にのみ call 0x619b10）を確認。テスト2件追加。 |

## 実測テスト結果（実ログ vv-133/test-log.txt を実際に読んで確認）

- 実行: VM、`flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 `CARGO_TARGET_DIR=~/workspace/openfallout3/vv-133/target`、rustup 1.99.1 の cargo、`cargo test`。
- 結果: **統合テスト 12 passed; 0 failed**（単体 0件、doc-test 0件）。内訳: drain 系3件（置換1＋新規2）、axis 系2件（新規）、speak 系2件（新規）、既存の他行テスト5件。
- テスト後に vv-133/target は削除済み。テストの緑は一致の証拠ではなく、各行の根拠は FIX-NOTES.md のバイナリ検証である。

## その他

- PC には触っていない。鍵素材には触っていない。/tmp は使っていない（作業は全て vv-133/ 内）。
- 台帳（ledger）は変更していない。vv-128 本体は変更していない（修正は vv-133/crate のコピー上のみ）。
