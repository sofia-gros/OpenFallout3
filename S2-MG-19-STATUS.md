# S2-MG-19 状態 — マージレーン: src/f3staging/f3blk_00b80000_o2.cpp（台帳 G033、31行）

- レーン: MG-19（手順⑦の②、単独マージレーン）
- 対象ファイル: `src/f3staging/f3blk_00b80000_o2.cpp`（台帳 G033、31行）
- ゲーム内役割: セーブやアーカイブで使うデータ圧縮・伸長（zlib）
- 状態区分: **(a) 部品として検証済み**（後段のビルドレーンが (b) を証明するまでは (a)）
- 検証経緯: VV-12 系譜（VV-12F: RA-24 再監査 17 PASS / 1 MISMATCH）→ VV-12F2 が最終行 00b9e8d0 を修正（commit `fa07362`、clone `~/workspace/openfallout3/vm-drafts/vv-12f2`）→ RA-38 独立再監査 PASS（自身のテスト 48/48、fail-on-old 再検証済み）。他30行はそれ以前に flip-ready。

## ペイロード（vv-12 系譜ベース da77641 → 最終形 fa07362 の差分のうち fo3_bsa 分）

| ファイル | 種別 | SHA-256（blob、`git show fa07362:<path>`） |
|---|---|---|
| `crates/fo3_bsa/src/b069_zlib_blocks.rs` | 新規 653行 | `891dbee4d246ffb00e0e026c174cd27226dbb7e53d1553642734ef3934fbfb11` |
| `crates/fo3_bsa/src/b069_zlib_core.rs` | 新規 450行 | `b1a7811141b985de6e8c4967aeecae4c3b90b01698df11464f75f52acc6b475c` |
| `crates/fo3_bsa/src/b069_zlib_deflate.rs` | 新規 385行 | `f2099e8f675ba51976f6a53c65124090d7437204fae67f501e8f7decdcd9c429` |
| `crates/fo3_bsa/src/b069_zlib_inflate.rs` | 新規 349行 | `3e648375ff7c0350144c8868bff2d57d52d8da4082e5eb227674c4082306285b` |
| `crates/fo3_bsa/src/b069_zlib_inflate_refill_tests.rs` | 新規 53行 | `ccafcdb30838eb416b7b1596465533e9d95c2ae21927aa2f8f79cba06efb8185` |
| `crates/fo3_bsa/src/b069_zlib_state.rs` | 新規 455行 | `3446573d1e478e7e46debd4f82174912dd9d5922f6fdcb4e9a0897ab99c43c06` |
| `crates/fo3_bsa/src/lib.rs` | 7行追加（モジュール宣言6件＋`#[cfg(test)]`） | （再生方式: 末尾に追記、重複なし=各行1件のみ確認） |

ハッシュ規則（INV-02）照合:
- PC 作業ツリーへ scp 転送後の Get-FileHash が blob ハッシュと完全一致（CR 変換なし、新規未追跡ファイルのため）。
- integrate コミット（4a66726）・main コミット（2d5a542）の blob を cmd 経由で抽出（PowerShell の `>` は UTF-16 化するため不使用）して再ハッシュし、両方とも上記ペイロードハッシュと全6ファイル一致を確認。

## PC テスト（integrate 適用後）

- 実行: PC ツリー `A:\Project\openfo3-integrate`、integrate ブランチ上で `cargo test -p fo3_bsa`
- 結果: **test result: ok. 48 passed; 0 failed**（lib）＋ doc/other 0 passed。「test result: ok」行で判定（ssh ラッパーの終了コードではない）。RA-38 の 48/48 と一致。

## コミット

- integrate コミット: **`4a66726`** "integrate f3blk_00b80000_o2.cpp (ledger-G033, 31 rows verified)"（親 d590c43、7 files / 2352 insertions）
- main コミット: **`2d5a542`** "merge to main: src/f3staging/f3blk_00b80000_o2.cpp (ledger-G033, 31 rows verified)"（親 be6b480、per-file payload replay、lib.rs 行は末尾追記・重複排除）
- GitHub へは push していない（本ジョブの範囲外）。push pending = 2 コミット（be6b480 + 2d5a542）。
- PC ツリーは integrate ブランチ（4a66726）に戻し、作業ツリー clean。

## 台帳フリップ＋再集計証明

- 対象: `audit/chunks/ledger-G033.tsv` の同ファイル行のうち 関数がない未実装 だった31行のみ、field 5 → 合格。他行は無変更（同ファイルの現代化層 19行はそのまま）。
- 再集計（全チャンク field 5 == 合格 の生カウント）: **global PASS 7,487 → 7,518（+31 exactly）**。
- 同ファイル census（フリップ後）: 合格 31 / 現代化層 19。
- フリップした VA: 00b9bc10, 00b9bc60, 00b9bd50, 00b9bd70, 00b9d280, 00b9d2b0, 00b9d300, 00b9d7d0, 00b9d850, 00b9d9d0, 00b9daa0, 00b9dbf0, 00b9ddd0, 00b9e140, 00b9e5c0, 00b9e650, 00b9e870, 00b9e8a0, 00b9e8c0, 00b9e8d0, 00b9ed90, 00b9f270, 00b9f3b0, 00b9f650, 00b9f670, 00b9f6e0, 00b9f7b0, 00b9f9d0, 00b9fac0, 00b9ffd0, 00c017c0
- 記録: `~/workspace/openfallout3/step2-verify-coord/ledger-reflect-63/`
  - `reflect_mg19_g033.py` / `reflect_mg19_g033.log`（実行ログ）
  - `change_log_mg19_g033.tsv`（VA・正典シンボル・変更前後）
  - `backup-before/ledger-G033.tsv.mg19-pre`（フリップ前バックアップ）
  - `payload/`（転送したペイロード6ファイルの控え）

## 実行リスク通知について

本ジョブでは scp 初回が host-key 照合で失敗したが、既知の VM 側 known_hosts 解決問題（TOOLS.md 記録済み）であり、`UserKnownHostsFile` を明示して再実行し成功した。execution-risk 通知による停止は発生していない。
