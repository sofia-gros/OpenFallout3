# S2-MG-01-STATUS — マージレーン MG-01（固定役割・常駐）

役割: ビルドレーン通過済みファイルを main へ1件ずつマージし、flip＋台帳記録を行う。ビルド/テストは行わない（BL-01担当）、照合は行わない（検証レーン担当）。
作業場所: PC `A:\Project\openfo3-integrate`（SSH session 0、バックグラウンド/ウィンドウレスのみ）。

## 状態の区別（2026-12-07 16:22 オーナー指示）
- (a) 部品として検証済み（main に蓄積済み）だけの状態 ← MG-01 のマージで成立するのはこちら
- (b) 実行ツリーへ差し替え＋ビルド確認まで済んで exe として動く状態 ← ビルドレーンの差し替え+ビルド記録でのみ成立

## catch-up マージ（2026-12-07 16:0x–16:3x JST）— 全7件完了、全件 状態(a)

`integrate` ブランチ（tip e061b3b、無変更）から、検証統合済み7ファイルを main（pc-origin-main = 1b00ef32 から新規作成）へ payload 再生でマージ。lib.rs は各コミットの追加行を main 側 lib.rs 末尾へ append（確立済み方式）。非 lib.rs ファイルは integrate tip の最終検証形をそのまま採用（main との diff ゼロを実測確認済み）。

| # | 正典ファイル | 台帳 | 行数 | integrate コミット | main コミット | 状態 |
|---|---|---|---|---|---|---|
| 1 | src/fallout/misc/main.cpp | G049 | 4 | 36d9f17 | 3b9d9b2 | (a) |
| 2 | src/f3staging/f3blk_005c0000_o2_2.cpp | G013 | 6 | 525fdd7 | b5313a7 | (a) |
| 3 | src/f3staging/f3blk_009a0000_o2.cpp | G029 | 52 | 02fe5ca + 46fa35e | b90498d | (a) |
| 4 | src/f3staging/f3blk_00a20000_od.cpp | G031 | 17 | a6e33fc | f9ed495 | (a) |
| 5 | src/f3staging/f3blk_00a80000_od.cpp | G032 | 9 | beb0352 | 8d58709 | (a) |
| 6 | src/f3staging/f3blk_00840000_o2.cpp | G022 | 19 | 61b9188 | d20ea44 | (a) |
| 7 | src/f3staging/f3blk_00780000_o2_2.cpp | G020 | 8 | e061b3b | 3088410 | (a) |

- main tip: **3088410cd5e06ff97bd33fe6e3a5ecdf4c974e8e**（1b00ef32 の上に merge コミット7件、作業ツリー clean を実測）
- integrate ブランチ: e061b3b のまま無変更（実測）
- 備考: gamebryo lib.rs は main 本家側が snapshot 側より末尾の dtor モジュール宣言数行分短い（本家側の既存差異）。今回 append した宣言は全て反映済み。physics / navigation の lib.rs は integrate と diff ゼロ。

## push 結果 — 未送信（push pending）
- 試行1 `git push origin main`（SSH session 0）: Git Credential Manager が応答せず13分超ハング → 中断。
- 試行2 gh 資格情報ヘルパー（実体パス `C:/Users/metal/AppData/Local/mise/installs/gh/2.103.3/bin/gh.exe` を scoped 確認の上で使用）: "failed to execute prompt script" — SSH session 0 では資格情報にアクセス不可（デスクトップセッション限定の既知制約）→ 中断。
- **push pending: main の7コミット（tip 3088410cd5e06ff97bd33fe6e3a5ecdf4c974e8e）**。ウィンドウを開く方法は使わない方針のため、送信はデスクトップセッション側の機会待ち。

## 検証済み総数への影響
なし（本7件は既に flip＋台帳反映済み。合格 7,169 / 残り 22,738 / 完了ファイル 38/1,267 は不変）。今回の変更は記録形式 (a)/(b) の明示のみ。

## マージジョブ #2: hkmatrix4.cpp（G091・16行）— 2026-12-07 16:4x–16:5x JST 完了
- **何の部品か: 4x4行列の演算（座標変換の基礎計算）。**
- 最終形: vv-25 clone @ d944c5f。payload = `crates/fo3_physics/src/b052_matrix4.rs`（SHA-256 7e29818f…46d95、PC 側でも一致を実測）+ `b052_matrix4_tests.rs`（f81e9670…1a39、同）+ physics lib.rs へ `pub mod b052_matrix4;` / `#[cfg(test)] mod b052_matrix4_tests;` append。
- MG-03 との二重マージ防止ガード: 着手前に main tip（3088410 不変）・G091 field-5（16行全て未実装のまま）・全チャンク recount（7,169）を実測し、未マージを確認してから実施。
- PC スコープテスト（integrate 上）: `cargo test -p fo3_physics b052` → **6 passed / 0 failed**。
- integrate コミット: **16b50e7c8832b96562ff1b1cb786f44b9852c03b**
- 台帳 flip: ledger-G091 の hkmatrix4.cpp 正確一致16行のみ field-5 → 合格（hkmatrix3/4/6 等の合算行は対象外で無変更）。全チャンク recount **7,169 → 7,185**、diff は16行・field-5 のみを証明。backup: `step2-verify-coord/ledger-reflect-49/backup-before/ledger-G091.tsv.mg01-pre`、change_log: `change_log_mg01_g091.tsv`、script/log: `reflect_mg01_g091.py` / `.log`。
- main コミット: **57148fde29355b890c4f2d5888e80f72b9465547**（payload は integrate と diff ゼロ、作業ツリー clean）
- 状態: **(a)**（(b) 判定はビルドレーンの差し替え+ビルド確認待ち）
- 総数: 合格 **7,185** / 残り 22,722 / 完了ファイル **39/1,267**
- push: 未送信分は main 8コミット（今回分を含む、tip 57148fd）

## 次の仕事待ち
コーディネーターからのマージジョブ（正典ファイル＋ビルドレーンのコミット）受領次第、同方式で main へマージ→flip 記録を行う。
