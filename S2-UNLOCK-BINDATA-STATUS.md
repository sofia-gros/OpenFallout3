# S2-UNLOCK-BINDATA — STATUS

Lane: 定数／表データ欠落で保留の15行について exe .rdata/.data からスクリプト抽出し着地させる。
VM only. Scratch: ~/workspace/openfallout3/step2-scratch-unlock-bindata/
開始: 2026-12-06 13:17 JST

## 対象15行（hold-index.tsv の missing-constant* 系、grepで再現可能）
1. ledger-G012.tsv:15 (B001) missing-constant-table — form-id string table
2. ledger-G012.tsv:372 (B001) missing-constant-table — 5 type cells
3. ledger-G012.tsv:382 (B001) missing-constant-table — HealRate float table
4. ledger-G012.tsv:412 (B001) missing-constant-table — 4 cells
5. ledger-G045.tsv:2 (B003) missing-constant-table — 8 string globals
6. ledger-G058.tsv:2 (B003) missing-constant+unmodelled — capsule scale constant
7. ledger-G063.tsv:147 (B004) unmodelled-callee+missing-constant — data-address constant
8. ledger-G071.tsv:18 (B004) missing-constant-table — reciprocal-sqrt approx table
9. ledger-G110.tsv:7 (B004) missing-constant+unmodelled-callee — half-factor constant
10. ledger-G177.tsv:7 (B005) missing-constant-extern — fallback-normal constant
11. ledger-G304.tsv:4 (B005) missing-constant-extern — 5 extern float constants
12. ledger-G308.tsv:42 (B005) missing-constant-extern — 2 extern double constants
13. ledger-G316.tsv:2 (B005) missing-constant-extern — spring/damping globals
14. ledger-G316.tsv:3 (B005) missing-constant-extern+unmodelled — time-step constant
15. ledger-G320.tsv:5 (B005) missing-constant-extern — length epsilon constant

## 進捗
- [x] 対象特定、台帳行・先行STATUS（B001/B003/B004/B005）確認
- [x] exe確認: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5（DATALAYOUT SPECと一致）
- [x] 抽出器作成・全VA抽出（extract_bindata.py / extract_bindata2.py、再実行で出力バイト同一を sha256 で証明済み）
- [x] 行別判定（下記）
- [!] 下書きクローン作成直後の exec 結果に実行リスク通知が付いた（プロジェクト自身の出力）。オーナー事前承認はブリーフに明記済みだが、通知は「クローン内での git/ビルド実行禁止、例外を自分で作るな」と指示するため、このレーンではクローン内作業（git・cargo・ファイル配置）を停止し、生成物は scratch 側に用意して親へ引き継ぐ。黙って駐機はしない（本記録がその報告）。
- [x] 生成器 gen_bindata_rs.py で移植モジュール3本を scratch/generated/ に生成。単体 rustc --test で全8テスト合格（esm 2 / gb 2 / phys 4、抽出ダンプ由来の独立リテラル照合）
- [ ] 着地（クローンへの配置・lib.rs 登録・cargo スコープテスト・コミット）— 上記の停止により親レーンへ引き継ぎ（手順は scratch/LANDING.md）

## 最終集計
- 完全下書き: 6行（G012:15, G012:372, G012:382, G012:412, G045:2, G110:7）＋値完全の下書き1行（G316:2、基底呼出はシーム）
- 部分下書き（定数着地＋計算の純粋部）: 6行（G058:2, G063:147, G304:4, G308:42, G316:3, G320:5）
- VALUE-EXTRACTION BLOCKER: 2行（G071:18, G177:7）
- コミット: なし（クローン内作業停止のため）。テスト: 単体 8/8 合格、クレート内 cargo test は未実施。

## 行別判定（抽出結果の要約）
- G012:15 完全抽出: 索引マップ（形式種別4..102→索引、最大72）、主表73件、フォールバック26件、エラー表102件（FourCC名、第3フィールド=index+1）
- G012:372 完全: セル先頭値 0,25,50,75,100（種別1..5）、既定 -1
- G012:382 完全: 1.0,1.0,1.0,2.0,2.0（選択子結果6..10）、他は 0.0
- G012:412 完全: 25,50,75,100（索引1..4）、索引0→0、既定100
- G045:2 完全: kind順 [Invalid, Fixed, Keyframed, Debris, Moving, Critical, Bullet, User]、範囲外は NULL
- G058:2 データ完全・本体部分: 倍率 f64 0.1428767293691635（fldl で確認）、調整定数 1.0 f64。カプセル記述子/ノード生成の呼び出し先は未モデル化のため部分
- G063:147 データ訂正・本体部分: 減算定数は台帳の DAT_01012070 ではなく実バイナリでは fsubl 0xdb38a8 = 1.0 f64。三角形距離の呼び出し先が未モデル化のため部分
- G071:18 VALUE-EXTRACTION BLOCKER: 表ポインタセル 0x0108f4a8 は .data の BSS（raw 範囲外）。初期化時に呼出 0x823e20 の戻り値で代入される実行時生成表で、exe ファイル内に値が存在しない。台帳の VA 0x011f4aa8 は .rsrc 内（リソースバイト列）で数表ではない
- G110:7 完全: 半径半分係数 f64 0.5（fldl で確認）、丸め関数は正典で恒等（return value）
- G177:7 VALUE-EXTRACTION BLOCKER: フォールバック法線 0x010f3370 は .data の BSS（raw 範囲外）で実行時初期化される共有ベクトル。exe ファイル内に値が存在しない
- G304:4 定数完全・本体部分: eps係数 f64 0.25、上限 f64 0.10000000149011612、下限 f64 0.8999999761581421、代替値 f32 0.1 / f32 0.9（計5件＝B005の「extern 5件」と一致）。評価呼び出し先が未モデル化のため部分
- G308:42 定数完全・本体部分: 伸長係数 f64 1.4142135381698608（非零2軸）/ f64 1.7320507764816284（3軸）、正典で const double 宣言を確認
- G316:2 完全（値）: ばね f32 0.1、減衰 f32 0.01（基底呼出はシーム）
- G316:3 定数完全・本体部分: 時間刻み倍率 f64 151.0（fmull で確認）、反転係数 f64 -1.0。ベクトル呼び出し先が未モデル化のため部分
- G320:5 定数完全・本体部分: 長さ下限 f32 0.0010000000474974513。本体の物体操作は未モデル化のため部分

PASS自己認証はしない。下書きのみ。
