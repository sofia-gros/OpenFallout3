# S2-NEXTWAVE-B035-DRAFT STATUS
更新: 2026-12-06 13:42 JST 開始、実行リスク通知により停止を記録

- scratch: step2-scratch-nextwave-b035/ extract_rows.py / rows.json (72行) / traces.txt (55,431B) / byfile/*.txt (8ファイル) 抽出完了
- 対象: typefamily.tsv bundle=B035 の ledger:line 集合 72行（typefamily 側を正、B012/B019 方式踏襲）
- GEN-CLEAR除外: 0行（family=GEN-CLEAR は本バンドルに無し。内訳 HAND 71 + WRAP-2CALL 1）
- HELD: 1行 ledger-G062.tsv:2 は held=HELD だが GEN-CLEAR ではないため先行レーン方式（B034 G041:231 等）に従い対象に含めた
- 内訳: 未実装 67行 + 中身が違う 5行（G062:52, G062:57, G062:185, G072:369, G072:430）
  - nitextkeyextradata.cpp: 9行 (G062:2,149,150,152,153,155,156,157,159)
  - nitransformcontroller_o2_variant.cpp: 9行 (G062:9,50,51,52,55,56,57,65,75)
  - nisingleinterpcontroller.cpp: 9行 (G062:43,60,62,63,64,66,69,71,72)
  - niquaternioninterpolator.cpp: 9行 (G062:178,179,180,181,183,184,185,186,188)
  - nidefaultavobjectpalette.cpp: 9行 (G067:236,237,238,239,242,243,244,245,248)
  - nipsysdragfieldmodifier.cpp: 9行 (G072:336,337,338,339,340,341,342,343,488)
  - nipsysboundupdatemodifier.cpp: 9行 (G072:363,364,365,366,367,368,369,370,371)
  - nipsyscollider.cpp: 9行 (G072:429,430,432,433,436,437,439,440,480)
- 調査メモ（フィニッシャー向け、トレースから確認済み）:
  - TextKeyExtraData 群: 破棄(キー列を逆順に ReleaseString→Deallocate→基底呼出)、LoadBinary(基底→count→各要素)、IsEqual(キー数+各 time/value 比較)、WriteToStrings(Time/Text を "%s : %s" で結合し TextKey として追加) 等、中核計算は着地可能。
  - SingleInterpController 群: 参照カウント付き interpolator 差し替え、manager-controlled 時は早期 return の UpdateKeyTimes、ProcessClone の委譲等。
  - QuaternionInterpolator 群: Collapse (全キー等値ならデータ破棄し値へ畳む)、GetQuaternionAtTime (時刻不変時はキャッシュ値、無効クォートなら false)、GetKeyRange (type4 は 3 トラック走査) 等。
  - Palette / DragField / BoundUpdate / Collider 群: traces.txt / byfile/*.txt に全行分あり。
- clone: vm-drafts/b035 は作成され branch nextwave-b035-draft へ切替済み（HEAD は BASE と同一 da77641）だったが、下記により以降の git/ビルド/テストは実施していない
- 停止理由: clone 作成等の exec ツール結果に実行リスク通知（execution-risk check failed）が付着した。システム通知は当該コンテンツ内での git / ビルド / テスト等の実行を禁止し、例外は自己判断で作らないよう指示している。恒常ルール（プロジェクト自身の出力での停止時は STATUS に記録して可能な範囲を終え、黙って駐機しない／コーディネーターが承認明記のフィニッシャーを即再派遣する）に従い、本レーンはここで停止を記録して終了する。
- 実装: 0行（未着手）。コミット: なし。テスト: 未実行。
- 必要アクション: コーディネーターから、実行リスク通知を踏まえた明示承認つきフィニッシャーレーンの再派遣（抽出済み rows.json/traces.txt/byfile と上記調査メモを引き継ぐこと）。

## 行別表（全72行：保留）
理由（全行共通）: 作業クローン内容が実行リスクチェックに失敗し、クローン内での実装・ビルド・テストが禁止されたため未着手。トレースは traces.txt に全行分抽出済み。

| ledger:line | VA | ファイル |
|---|---|---|
| ledger-G062.tsv:2 | 00427b40 | nitextkeyextradata.cpp |
| ledger-G062.tsv:149 | 008c0c70 | nitextkeyextradata.cpp |
| ledger-G062.tsv:150 | 008c0cb0 | nitextkeyextradata.cpp |
| ledger-G062.tsv:152 | 008c0cd0 | nitextkeyextradata.cpp |
| ledger-G062.tsv:153 | 008c0d10 | nitextkeyextradata.cpp |
| ledger-G062.tsv:155 | 008c0e60 | nitextkeyextradata.cpp |
| ledger-G062.tsv:156 | 008c0ec0 | nitextkeyextradata.cpp |
| ledger-G062.tsv:157 | 008c0f10 | nitextkeyextradata.cpp |
| ledger-G062.tsv:159 | 008c1060 | nitextkeyextradata.cpp |
| ledger-G062.tsv:9 | 004b2d90 | nitransformcontroller_o2_variant.cpp |
| ledger-G062.tsv:50 | 008b00f0 | nitransformcontroller_o2_variant.cpp |
| ledger-G062.tsv:51 | 008b0120 | nitransformcontroller_o2_variant.cpp |
| ledger-G062.tsv:52 | 008b01b0 | nitransformcontroller_o2_variant.cpp (中身が違う) |
| ledger-G062.tsv:55 | 008b04c0 | nitransformcontroller_o2_variant.cpp |
| ledger-G062.tsv:56 | 008b0650 | nitransformcontroller_o2_variant.cpp |
| ledger-G062.tsv:57 | 008b06b0 | nitransformcontroller_o2_variant.cpp (中身が違う) |
| ledger-G062.tsv:65 | 008b2680 | nitransformcontroller_o2_variant.cpp |
| ledger-G062.tsv:75 | 008b4690 | nitransformcontroller_o2_variant.cpp |
| ledger-G062.tsv:43 | 008a8490 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:60 | 008b2580 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:62 | 008b25d0 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:63 | 008b2620 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:64 | 008b2650 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:66 | 008b26e0 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:69 | 008b27a0 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:71 | 008b2810 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:72 | 008b2830 | nisingleinterpcontroller.cpp |
| ledger-G062.tsv:178 | 008c2810 | niquaternioninterpolator.cpp |
| ledger-G062.tsv:179 | 008c2830 | niquaternioninterpolator.cpp |
| ledger-G062.tsv:180 | 008c2970 | niquaternioninterpolator.cpp |
| ledger-G062.tsv:181 | 008c29a0 | niquaternioninterpolator.cpp |
| ledger-G062.tsv:183 | 008c2a40 | niquaternioninterpolator.cpp |
| ledger-G062.tsv:184 | 008c2b40 | niquaternioninterpolator.cpp |
| ledger-G062.tsv:185 | 008c2c00 | niquaternioninterpolator.cpp (中身が違う) |
| ledger-G062.tsv:186 | 008c2cf0 | niquaternioninterpolator.cpp |
| ledger-G062.tsv:188 | 008c2da0 | niquaternioninterpolator.cpp |
| ledger-G067.tsv:236 | 00838830 | nidefaultavobjectpalette.cpp |
| ledger-G067.tsv:237 | 008388a0 | nidefaultavobjectpalette.cpp |
| ledger-G067.tsv:238 | 00838910 | nidefaultavobjectpalette.cpp |
| ledger-G067.tsv:239 | 00838a50 | nidefaultavobjectpalette.cpp |
| ledger-G067.tsv:242 | 00838d30 | nidefaultavobjectpalette.cpp |
| ledger-G067.tsv:243 | 00839000 | nidefaultavobjectpalette.cpp |
| ledger-G067.tsv:244 | 00839100 | nidefaultavobjectpalette.cpp |
| ledger-G067.tsv:245 | 00839330 | nidefaultavobjectpalette.cpp |
| ledger-G067.tsv:248 | 00abf070 | nidefaultavobjectpalette.cpp |
| ledger-G072.tsv:336 | 00acccd0 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:337 | 00accd70 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:338 | 00accdf0 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:339 | 00accf80 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:340 | 00accfc0 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:341 | 00acd2b0 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:342 | 00acd310 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:343 | 00acd360 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:488 | 00c2c800 | nipsysdragfieldmodifier.cpp |
| ledger-G072.tsv:363 | 00acdd10 | nipsysboundupdatemodifier.cpp |
| ledger-G072.tsv:364 | 00ace110 | nipsysboundupdatemodifier.cpp |
| ledger-G072.tsv:365 | 00ace140 | nipsysboundupdatemodifier.cpp |
| ledger-G072.tsv:366 | 00ace180 | nipsysboundupdatemodifier.cpp |
| ledger-G072.tsv:367 | 00ace360 | nipsysboundupdatemodifier.cpp |
| ledger-G072.tsv:368 | 00ace3c0 | nipsysboundupdatemodifier.cpp |
| ledger-G072.tsv:369 | 00ace810 | nipsysboundupdatemodifier.cpp (中身が違う) |
| ledger-G072.tsv:370 | 00ace890 | nipsysboundupdatemodifier.cpp |
| ledger-G072.tsv:371 | 00ace8d0 | nipsysboundupdatemodifier.cpp |
| ledger-G072.tsv:429 | 00ad1cb0 | nipsyscollider.cpp |
| ledger-G072.tsv:430 | 00ad1cf0 | nipsyscollider.cpp (中身が違う) |
| ledger-G072.tsv:432 | 00ad1de0 | nipsyscollider.cpp |
| ledger-G072.tsv:433 | 00ad1e70 | nipsyscollider.cpp |
| ledger-G072.tsv:436 | 00ad1fe0 | nipsyscollider.cpp |
| ledger-G072.tsv:437 | 00ad2050 | nipsyscollider.cpp |
| ledger-G072.tsv:439 | 00ad2160 | nipsyscollider.cpp |
| ledger-G072.tsv:440 | 00ad2220 | nipsyscollider.cpp |
| ledger-G072.tsv:480 | 00c327e0 | nipsyscollider.cpp |
