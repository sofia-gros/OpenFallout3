# S2-MG-18 状態 — マージレーン: src/bsshader/boltshader.cpp（台帳 G007、3行）

- レーン: MG-18（手順⑦の②、単独マージレーン）
- 対象ファイル: `src/bsshader/boltshader.cpp`（台帳 G007、3行: 00b43510 / 00b43640 / 00b43980）
- ゲーム内役割: 稲妻エフェクトの共有メッシュの準備・装着・解放
- 状態区分: **(a) 部品として検証済み**（後段のビルドレーンが (b) を証明するまでは (a)）
- 検証経緯: VV-33 実装（全3行）→ RA-30 再監査 2 PASS / 1 MISMATCH → VV-33F が 00b43510 を修正（commit `1803b1a`、clone `~/workspace/openfallout3/vm-drafts/vv-33f`）→ RA-39 独立再監査 PASS、テスト 6/6

## ペイロード（vv-33 系譜ベース da77641 → 最終形 1803b1a の差分）

| ファイル | 種別 | SHA-256（blob、`git show 1803b1a:<path>`） |
|---|---|---|
| `crates/fo3_gamebryo_core/src/bolt_shader.rs` | 新規 396行 | `48ba99e60c5311d73d87e4894f3fe05ff7704690937eb218a44b3b0ce6961a65` |
| `crates/fo3_gamebryo_core/src/bolt_shader/tests.rs` | 新規 151行 | `d1c970c94eab3592cf8c74a7b0e31c132fc4fb81fe34da7e599850e98ce9960e` |
| `crates/fo3_gamebryo_core/src/lib.rs` | `pub mod bolt_shader;` 1行追加 | （再生方式: 末尾に追記、重複なし=1件のみ確認） |

ハッシュ規則（INV-02）照合:
- PC 作業ツリーへ scp 転送後の Get-FileHash が blob ハッシュと完全一致（CR 変換なし、新規未追跡ファイルのため）。
- integrate コミット・main コミットの blob を抽出して再ハッシュし、両方とも上記ペイロードハッシュと一致を確認。

## PC テスト（integrate 適用後）

- 実行: PC ツリー `A:\Project\openfo3-integrate`、integrate ブランチ上で `cargo test -p fo3_gamebryo_core bolt_shader`
- 結果: **test result: ok. 6 passed; 0 failed**（1116 filtered out）。「test result: ok」行で判定（ssh ラッパーの終了コードではない）。

## コミット

- integrate コミット: **`d590c43`** "integrate boltshader.cpp (ledger-G007, 3 rows verified)"（親 030ecf0、3 files / 548 insertions）
- main コミット: **`be6b480`** "merge to main: src/bsshader/boltshader.cpp (ledger-G007, 3 rows verified)"（親 1f3723b、per-file payload replay、lib.rs 行は末尾追記・重複排除）
- GitHub へは push していない（本ジョブの範囲外）。push pending = 1 コミット（be6b480）。
- PC ツリーは integrate ブランチ（d590c43）に戻し、作業ツリー clean。

## 台帳フリップ＋再集計証明

- 対象: `audit/chunks/ledger-G007.tsv` の 3行（00b43510 / 00b43640 / 00b43980）、field 5: 関数がない未実装 → 合格 のみ。他行は無変更（同ファイルの現代化層 6行はそのまま）。
- 再集計（全チャンク field 5 == 合格 の生カウント）: **global PASS 7,484 → 7,487（+3 exactly）**。
- 同ファイル census（フリップ後）: 合格 3 / 現代化層 6。
- 記録: `~/workspace/openfallout3/step2-verify-coord/ledger-reflect-62/`
  - `reflect_mg18_g007.py` / `reflect_mg18_g007.log`（実行ログ）
  - `change_log_mg18_g007.tsv`（VA・正典シンボル・変更前後）
  - `backup-before/ledger-G007.tsv.mg18-pre`（フリップ前バックアップ）
  - `payload/`（転送したペイロード2ファイルの控え）

## 実行リスク通知について

本ジョブの exec 結果に execution-risk 通知は付かなかった（付いた場合はオーナー事前承認 2026-12-07 14:57 に基づき記録の上で継続する旨を申し送り済み）。
