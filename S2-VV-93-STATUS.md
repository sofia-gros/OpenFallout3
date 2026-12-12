# S2-VV-93 STATUS — 行 00bce9e0 残存要素修正 (wv-b03)

- 開始: 2026-12-07 23:13 JST
- 対象: `step2-scratch-wv-b03/crate/src/vv82_e.rs` の `scan_archive_directory`

## 適用仕様 (RA-99 verdicts.tsv 行 00bce9e0)
- u8 切り詰め自体は VV-89 で正典どおり (触らない)。
- 残存不一致: 正典はディレクトリ検索を ucLength<=1 でも無条件実行するが、実装は lookup_directory を uc_length>1 ブロック内でのみ呼ぶため、(len mod 256)<=1 の名前では検索が行われず in_archive が常に false。
- 修正: truncate だけを条件内に残し、lookup_directory 呼び出しをブロック外へ出して無条件実行にする。

## 正典での自己確認 (仕様を鵜呑みにしない確認)
- 正典本文 `f3_decomp/src/f3staging/f3blk_00bc0000_o2.cpp` 行 4843–4850 (関数 0x00bce9e0 本体) を直接確認:
  - `unsigned char ucLength = (unsigned char)strlen(acDirName);`
  - `if (ucLength > 1) acDirName[ucLength - 1] = 0;` — 条件が守るのは切り詰め代入のみ (単文 if)。
  - 続くキー生成と検索呼び出しは if の外にあり無条件: キー生成 → `bool bInArchive = false; if (検索(...)) bInArchive = true;`
- 結論: 仕様と正典は一致。食い違いなし。正典優先の発動なし。仕様どおり適用する。
- スクラッチ内 bodies/00bce9e0.cpp も同一内容であることを併せて確認。

## 変更一覧 (スクラッチ、git 管理外のためコミットなし)
- `step2-scratch-wv-b03/crate/src/vv82_e.rs` — `scan_archive_directory`:
  - `if uc_length > 1 { dir_name.truncate(uc_length - 1); }` のみに条件を縮小し、`lookup_directory(&dir_name)` 呼び出し (in_archive / dir_index の設定) をブロック外へ移動して無条件実行にした。u8 切り詰め (VV-89) には触っていない。
  - 無条件実行である旨の英語コメントを追加。
  - 判別テスト2件を追加 (下記)。移植コード・コメント内に逆コンパイル由来識別子は 0 件 (grep 確認)。

## テスト (ログ裏付け: ~/workspace/openfallout3/vv-93/cargo-test.log)
- 実行方式: `flock -w 1800 ~/workspace/.cargo-build.lock` + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR (~/workspace/openfallout3/vv-93/target、終了後削除済み)。
- 対象モジュール vv82_e: **10 passed / 0 failed** (ログ実読)。
- クレート全体: **187 passed / 0 failed** (ログ実読。修正前 185 件 + 新規2件 = 187 で整合)。
- 新規判別テスト:
  - `scan_lookup_runs_for_single_character_directory`: 長さ1の名前 "a" でも検索が実行され (照会引数 "a" を記録 assert)、in_archive=true で新しいファイルが数えられる (count==1)。
  - `scan_lookup_runs_for_wrapped_lengths`: 長さ256 (uc=0) / 257 (uc=1) でも検索がフルネームで実行され count==1。
- 判別力の実測: 修正を旧形へ一時的に戻して同テストを実行 → **2件とも FAILED** (ログ末尾に記録)。その後修正形へ復元し、復元後のブロック内容を grep で確認済み。
- 警告7件は着手前から存在するものと同数 (新規警告なし)。

## 状態
- 完了: 2026-12-07。PC 側ツリー / 凍結ペイロード / vm-drafts には未接触。実行リスク確認での停止なし。
