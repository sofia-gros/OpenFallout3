# S2-NEXTWAVE-B086-DRAFT — STATUS (DONE 2026-12-06)

VM-only lane. No PC use. No RA / no self-PASS.

## Setup
- Bundle B086 = typefamily.tsv exact set: **69 rows**, all ledger-G031.tsv, canon `src/f3staging/f3blk_00a20000_o2.cpp`
- Families: HAND 65, INIT-STORE 1, NOOP-RET 3. **GEN-CLEAR rows: none** (exclusion 0).
- HELD excluded (5): G031:37, 57, 84, 97, 99
- Work rows: 64
- scratch: `step2-scratch-nextwave-b086/` (rows.json / traces.txt / extract_rows.py)
- Clone: `vm-drafts/b086`, branch `nextwave-b086-draft`, commit **0d25c1f**
- Modules (fo3_physics, all <400 lines, registered in lib.rs): b086_vec.rs, b086_bits.rs, b086_dispatch.rs, b086_gsk.rs, b086_jobs.rs

## Test (actually executed)
- `cargo check -p fo3_physics --tests` passed (first pass, Window-88 gate).
- `cargo test -p fo3_physics b086`: **31 passed / 0 failed** (after fixing 2 of my own test-literal errors, recomputed from traces). Warnings in b086_* files: 0 (remaining warnings are pre-existing in other files). Private target dir deleted after run.

## Row table (ledger-G031 line: result)
- 実装 (40): 9, 23, 25, 28, 41, 45, 50, 51, 52, 62, 64, 70, 82, 87, 88, 89, 90, 93, 94, 98, 101, 104, 109, 113, 114, 116, 117, 118, 119, 120, 121, 122, 126, 129, 130, 131, 132, 133, 134, 135
  - Notes: 133 はアドレスではなくオフセット値として着地。104/114/121/122 は定数表・主法線等を引数/シームで受け、中核計算を着地。131 は集計判定の中核（軸加算シーム側は要後段確認）。
- 部分 (10, 中核計算＋名前つきシーム): 42, 43 (ディスパッチ走査の中核、種別別ハンドラ本体はシーム), 46 (セクタ要素サイズ走査、訪問関数表はシーム), 69 (複製バイト数計算、確保/名前複製はシーム), 103 (側面マスク＋反転条件、side-tests 本体はシーム), 105 (辺×辺支持、直線最近点はシーム), 107 (点‐辺支持分岐), 125 (5点選択の前半、定数係数の後半分岐は未着地), 127, 128 (最大次元クランプ等の共通部、形状支持頂点取得はシーム)
- 保留 (14, 理由つき): 19, 21, 22, 24, 48, 49, 74, 79, 95, 96, 108, 111, 137, 141
  - 理由: いずれも未モデル化の Havok ジョブキュー／ソルバ／MOPP バイトコード機械／Gsk ケース遷移機械全体への依存が本体で、トレース中核だけでは計算順序を再現できない（偽スタブ禁止のため保留）。95 はトレース約16k字の MOPP 実行機械、24 は約7.9k字の積分ジョブ、137/141 は basis/符号テーブル全体依存。
- HELD 除外 (5): 37, 57, 84, 97, 99（typefamily HELD、GEN レーン/保持解決待ち）

## Caveats for RA
- b086_gsk point_vs_edge/edge_vs_point: weights 第4成分は原典の dot3_3vs3 の第3出力であり、本下書きでは area 二乗長で写している — 要 RA 照合。
- b086_vec edge_edge_support の正規化条件分岐はトレースの閾値式を写したが、setW の扱いを含め要 RA。
- 104 の fallback_ratio/threshold/factor は定数表値が未同定のため引数化した（値を発明していない）。
