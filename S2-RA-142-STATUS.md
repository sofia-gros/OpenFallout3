# S2-RA-142 状態 — VV-133 修正3行 (f3blk_00520000_o2.cpp) の独立再照合

- レーン種別: 独立再照合（判定のみ、実装なし）。RA-138 の指摘・VV-133 の修正メモは全て主張として扱い、正典テキスト (f3_decomp/src/f3staging/f3blk_00520000_o2.cpp) とバイナリ (work/p3/Fallout3.exe v1.7.0.3 を objdump で自ら逆アセンブル) から独立に検証した。
- 成果物: `ra-142/verdicts.tsv`（3行全行）、`ra-142/test-log.txt`（自ら実行したテスト実ログ）。
- 台帳フリップはしていない。

## 判定結果: PASS 3行 / MISMATCH 0行

| VA | 判定 | 要点 |
|---|---|---|
| 0x00538eb0 | PASS | バイナリ 0x645c20 は cmpl 0,4(%ecx)（next）先行→cmpl 0,(%ecx)（item）の導出判定で、呼出は 0x538f4b / 0x538fe1（毎反復再計算）。実装は `done` フィールド削除済み（残存なし）、`is_complete()` = `next.is_none() && item.is_none()`（next 先行の短絡順序一致）を while 条件で毎回導出。継ぎ替え本体・0x80000000 もバイナリで再確認し不変・一致。 |
| 0x00532550 | PASS | バイナリ notify 経路 0x53263d movsbl（符号拡張）＋ 0x532642 flds→0x53264f fstpl（double 昇格）、定数 0x1009。実装は axis i8、notify (i8, f64) で `value as f64` が昇格位置一致。apply 経路 0x53266a flds→fstps（float のまま）に対し `axis as u8`（バイト保存）＋ f32 で不変・一致。 |
| 0x0052a230 | PASS | バイナリ 0x52a2c2 linked(+0x64)→0x52a2c5 base(+0x1c)→call 0x4a7c60→0x52a2cd test/je で null 時 speak (0x619b10) を飛ばす。実装は linked_base_actor が Option を返し無条件 Some 化が消え、`if let Some` が正典 `if (actor)` と一致。 |

## スコープ確認

- `vv-133/changes.diff` は3ファイルのみ（src/part01.rs, src/part02.rs, tests/smoke.rs）。対象3行以外の関数への変更なし。他行への影響なし。

## 実測テスト結果（自ら実行し実ログ ra-142/test-log.txt を読んで確認）

- 実行: VM、`flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 `CARGO_TARGET_DIR=~/workspace/openfallout3/ra-142/target`、rustup 1.99.1 ツールチェーンの cargo（PATH 追加）で `cargo test`。
- 結果: **統合テスト 12 passed; 0 failed**（単体 0件、doc-test 0件）。内訳には drain 系3件・axis 系2件・speak 系2件を含む。VV-133 の申告 (12 passed) と一致。
- テスト後に `ra-142/target` は削除済み。テストの緑は判定根拠ではなく、各行の根拠は上記の正典＋バイナリ要素トレースである。

## その他

- PC には触っていない。鍵素材には触っていない。/tmp は使っていない（作業は全て ra-142/ 内）。
