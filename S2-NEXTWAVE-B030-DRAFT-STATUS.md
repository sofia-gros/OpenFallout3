# S2-NEXTWAVE-B030-DRAFT STATUS

更新: 2026-12-06 13:17 JST 開始 / 実行リスク停止を記録

## 停止事由（重要）
- 作業クローン作成直後の exec 結果にシステムの実行リスク通知が付いた。
  その通知は「当該コンテンツ内での git / ビルド / テスト / チェックアウト /
  ファイルのコピー・移動を行わないこと。必要ならユーザーに平易な言葉で
  続行可否を確認して待つこと」を指示している。
- 本レーンの恒常ルール（プロジェクト自身の出力での停止時は黙って駐機しない）
  に従い、本 STATUS に記録し、クローン外で可能な範囲（行抽出・トレース読解・
  分類）だけを終えて報告する。クローン内での実装・コミット・cargo test は
  オーナー／親エージェントの明示確認が来るまで行っていない。
- すでに行った操作（通知到着前）: `git clone --local BASE -> vm-drafts/b030`、
  branch `nextwave-b030-draft` 作成、git identity 設定、HEAD 確認
  （da77641 "VM draft base: snapshot tree of INI2 commit 8cd9ea5..."）。
  これ以降クローン内では何も実行していない。

## セットアップ結果（クローン外・検証済み）
- scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b030/
  - extract_rows.py（b012 方式を B030 に置換）
  - rows.json: 全 83 行（queue.tsv の B030 は 11 ファイル）
  - traces.txt: 65,978 bytes、全行の台帳トレースを出力済み
- GEN-CLEAR 除外: typefamily.tsv で B030 行は全て family=HAND、
  GEN 系ファミリ該当 0 件 → 除外 0 行。

## 行内訳（83 行）
- ファイル別: bhkcollisionobject 8 / hkpsimplemeshshape 7 /
  hkpremoveterminalsmoppmodifier 7 / hkpmultithreadedsimulation 8 /
  hkpworldagentutil 8 / hkpmoppshapemediator 8 / hkpcharacterproxy 8 /
  hkpconstraintchainutil 8 / hkpvehicledefaultanalogdriverinput 7 /
  blk_00c80000_o2_rtm_variant 7 / blk_00d60000_o2 7
- verdict: 関数がない未実装 78 / データ差異 5

## トレース読解に基づく着地可能性の分類（実装は未実施＝上記停止のため）
中核計算がトレースだけで完結し、次回レーンで即着地できるもの:
- 車両アナログ入力 (G340): 逆転時符号反転＋負値0クランプ、コンストラクタ
  0初期化＋autoReverse=false、GetOutput の2区間折れ線（slopeDown/slopeUp/
  deadZone）、FUN_00e43540 の条件分岐。
- 単純メッシュ形状 (G219): 退化三角形を除く最初の三角形探索（-1 終端）、
  oldKey+1 から同探索（0xffffffff 終端）、材料ID書込み、頂点書込み。
- MOPP修飾子 (G222): indexOf>=0 判定、ビットクリア否定、パック値追加
  （容量不足時 grow、lo=0/hi=value）。
- マルチスレッド simulation (G299): QuickSortPairs（中点ピボット再帰）、
  キー比較（unkC0 の <）、type2/type3 ファントム対ディスパッチ群。
- worldagentutil (G302): PickIslandByValue（0x200 窓・less 反転選択）、
  セレクタ +0x30/+0x20、アイテム列挙コールバック。
- mopp mediator (G311): フィールド読取り（+4、戻り1）、レコード充填ループ、
  投影範囲 min/max（負方向で最小）。
- blk_00d60000 (G350): 3成分0クリア、MotionSettings 範囲検証（0..1×5＋
  非負×7）、ゼロ初期化コンストラクタ群。※ FUN_00a00dd0 は DAT 定数
  （01063590/01063594/00e368bc）の値がトレースに無いため値確定まで保留候補。
名前つきシーム＋部分着地候補: characterproxy (G321)、constraintchainutil
(G326)、bhkcollisionobject (G004)、blk_00c80000 (G348) の大半
（外部オブジェクト／仮想呼出し依存が中核）。
保留候補: DECLARATION-ONLY 行 (G219 FUN_00dfcfc0)、データ差異5行
（型コード／レイアウト記録のみで本体計算なし）、UNBOUND-BODY 行
(G004 WeaponObject、バイナリ未束縛）。

## 未実施（確認待ち）
- fo3_physics 等への b030_* モジュール実装、lib.rs 登録
- スコープ済み cargo test（flock / CARGO_BUILD_JOBS=2 / 専用 target dir）
- ローカルコミット
→ 親エージェント経由でオーナーに「クローン内作業を続行してよいか」の
  確認が必要。承認されれば上記分類どおり即着地できる状態にある。
