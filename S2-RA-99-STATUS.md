# S2-RA-99 状態 (独立再照合: VV-89 修正34行 / f3blk_00bc0000_o2) — 完了

開始: 2026-12-07 23:07 JST / 完了: 同日。判定者≠実装者（RA-93・VV-89 の記録は仕様としてのみ使い、全行を自分の要素トレースで再判定）。

## 判定集計
- **PASS 33行 / MISMATCH 1行 / 保留 0行**（対象34行全件、行ごと根拠は `~/workspace/openfallout3/ra-99/verdicts.tsv`）

## MISMATCH 1行: 00bce9e0（VV-89 の修正自体は正しいが、同一行に残存する別要素の不一致を自分の照合で発見）
- u8 切り詰め（ucLength）自体は正典どおりで正しく修正されている。
- しかし正典はディレクトリ・キー生成と検索 FUN_00bc95f0 を ucLength<=1 でも**無条件に**実行するのに対し、実装 `scan_archive_directory`（vv82_e.rs）は `lookup_directory` を `uc_length > 1` のブロック内でのみ呼ぶ。(len mod 256)<=1 の名前（長さ1・256・257 等）では検索が行われず in_archive が常に false になる。
- 修正仕様: truncate だけを条件内に残し、lookup_directory の呼び出しをブロック外へ出して無条件実行にする。

## 自分の手で裏取りした証拠
- バイナリ: `work/p3/Fallout3.exe` md5 = cca1519163124089e768cfe336c416a5（自分で測定、原典同一性を確認）。
- PEセクション経由の実測（`~/workspace/openfallout3/ra-99/binary-measure.log`、スクリプト `measure.py`）:
  0x01069280 u32=65536 / 0x01069160 9値=[65536,65536,10240,65536,10240,10240,10240,10240,10240] /
  0x00db9568 f32 bits=0x7f7fffff (FLT_MAX) / 0x00db8b00 f64=200.0 / 0x00ea869c f32=38.0 /
  0x00dbf098 f64=0.001 / 0x00db85c0="Data\\" / 0x00db3438=空文字列 /
  境界 0x00dbe7b8=15.0, 0x00e08970=-4.0, 0x00dc2340=65.0, 0x00dbe7bc=4.0 /
  テーブルトークン実物: 0x00ea8998 の内容は 0x00bd7da0×2、0x00ea8424 は 0x00bcecc0…、0x00ea8564 は 0x00bd1120… で各行のテーブルであることを実測で裏取り。
  0xbce590 の実バイトでも mov edx,1（FILE_CACHING_IN_PROGRESS=1）を確認。
- 正典本文を自分の目で読んだ行: 00bc05e0、00bc3760、00bc5700、00bc6320（FUN_00c01e8b の位置・条件）、00bc7fc0、00bc9a80、00bc9d80（refill→SetPos(0)→SetReadSize(result) の順序とコピー元）、00bca160（status==1 の break 位置と pos 加算の有無まで）、00bca680、00bcacb0（unk154/unk150 の行番号まで）、00bcbf10、00bcc370、00bcd300、00bcd680（0格納12個を数えた）、00bcdd30、00bce9e0、00bcecc0/00bd1120/00bd7da0、00bd0ef0、00bd1d80、00bd2330/00bd2410（unk24/unk34 の差）、00bd32e0、00bd3440、00bd7dd0、00bd8d50（末尾の入れ子と ratio の型）、00bdcab0、00bdcf90。
- 共有実装の分離: scalar-deleting destroy 3行は入口 a/b/c が各行のトークン（0x00ea8998/0x00ea8424/0x00ea8564）を固定（対応は VV-82 記載順とトークン値・実測テーブルの三重照合）。handle_message_sound は入口 first/second が 0x24/0x34 を固定し record シームへ渡す形で一致。

## テスト結果 (ログ裏付け)
- 自分の手で再実行: `cargo test`（flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/ra-99/target、終了後削除）。
  結果: **185 passed / 0 failed**。ログ: `~/workspace/openfallout3/ra-99/cargo-test.log`（"test result: ok. 185 passed; 0 failed" を実読確認）。VV-89 の件数と一致するが、これは自分の実行による裏付け。
- 判別力の確認: fast_sqrt（正確な sqrt との不一致を assert）、normalize（除算形と丸めが異なるベクトル）、inflate status1（生成40バイト消費）、destroy 3入口のトークン相違、sound record の 0x24/0x34、bootstrap の切り捨て書き換え等の判別テストが実在し通過。
- 判別力の不足を1件記録: 00bc6320 の VV-89 テスト `bit_assign_advance_past_total_panics` は、実際にはループ先頭チェック（offset>=total）側の panic で終了しており、前進チェック位置の panic 単独の判別にはなっていない。ただし前進 panic は正典でも実装でも先頭チェックに遮蔽されて到達不能な防御経路であり、条件・配置の同形性は本文照合で確認済みのため PASS とした（テスト改善は任意: 先頭チェックを迂回できる形は正典構造上存在しない）。

## 残件
- 00bce9e0 の修正仕様1件（上記）を修正レーンへ渡すこと。
