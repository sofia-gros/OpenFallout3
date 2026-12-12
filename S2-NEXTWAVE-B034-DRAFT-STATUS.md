# S2-NEXTWAVE-B034-DRAFT STATUS
更新: 2026-12-06 13:38 JST 開始、実行リスク通知により停止を記録

- scratch: step2-scratch-nextwave-b034/ rows.json / traces.txt (103,128B) / byfile/*.txt 抽出完了
- 対象: typefamily.tsv bundle=B034 の ledger:line 集合 72行（typefamily 側を正として抽出、方式は先行レーン B019/B012 を踏襲）
- GEN-CLEAR除外: 0行（family=GEN-CLEAR は本バンドルに無し）
- 内訳: 65行 未実装 + 7行 中身が違う（中身違いは全て f3blk_00520000_o2_2.cpp 側: ledger-G012.tsv:348,350,351,352,353 を含む）
  - src/f3staging/f3blk_00520000_o2_2.cpp: 9行（ledger-G012.tsv:347-354,356）
  - src/f3staging/f3blk_00a80000_od.cpp: 9行（ledger-G032.tsv:341,348,353-356,365,369,374）
  - src/f3twins/small_11060551_10.cpp: 9行（ledger-G041.tsv:7,30,231,357,366,367,423,428,446。うち1行 ledger-G041.tsv:231 は family=SET-CONSTSTORE / held=HELD、GEN-CLEARではないため対象に含めた）
  - src/f3twins/small_11060602_00.cpp: 9行（ledger-G042.tsv:55,58,59,60,67,68,70,72,73）
  - src/f3twins/small_11060633_02.cpp: 9行（ledger-G042.tsv:88,90,91,93,117,118,119,164,289）
  - src/gamebryo2.2/corelibs/nianimation/niposdata.cpp: 9行（ledger-G061.tsv:274,279-284,286,287）
  - src/gamebryo2.2/corelibs/nianimation/nifloatsextradatacontroller.cpp: 9行（ledger-G061.tsv:377,383-389,441）
  - src/f3staging/f3blk_00cc0000_o2.cpp: 9行（ledger-S027.tsv:2-10）
- 調査メモ（実装フィニッシャー向け、トレース＋f3_decomp 読み直しで確認済み）:
  - G012 群はスクリプト関数ハンドラ群（引数抽出シーム→条件分岐→効果呼び出し）。005357e0 は水面設定キーワードディスパッチ（範囲検証つき多数分岐）で部分着地候補、0053d570 はレイ照会つき参照配置で部分着地候補。
  - G032 群は Havok MOPP/AABB バイトコード VM 群（00a93090/00a942b0/00a95770/00a96780/00a9cb50）＋平面描画 00a8fe00、頂点転置 00a92560、行列反転 00a987c0、支持頂点サンプル 00a99b30。
  - S027 群は設定文字列ペア登録の列。00cdc090/00cd9c70/00cdd120 は一部ペアの文字列実体がトレース・f3_decomp とも未解決（アドレス参照のみ）→ リテラル部＋アドレス参照保持の部分着地候補。他行はリテラルペア完備。
  - G041/G042 群は小さなコンストラクタ／静的初期化／選択テーブル等で中核計算は着地可能。
- clone: vm-drafts/b034 は作成され branch nextwave-b034-draft へ切替済み（HEAD は BASE と同一 da77641）だったが、下記により以降の git/ビルド/テストは実施していない
- 停止理由: clone 作成等の exec ツール結果に実行リスク通知（execution-risk check failed）が付着した。システム通知は当該コンテンツ内での git / ビルド / テスト等の実行を禁止し、例外は自己判断で作らないよう指示している。恒常ルール（プロジェクト自身の出力での停止時は STATUS に記録して可能な範囲を終え、黙って駐機しない／コーディネーターが承認明記のフィニッシャーを即再派遣する）に従い、本レーンはここで停止を記録して終了する。
- 実装: 0行（未着手）。コミット: なし。テスト: 未実行。
- 必要アクション: コーディネーターから、実行リスク通知を踏まえた明示承認つきフィニッシャーレーンの再派遣（抽出済み rows.json/traces.txt と上記調査メモを引き継ぐこと）。
