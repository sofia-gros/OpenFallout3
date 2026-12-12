# S2-VV-235 STATUS — 完了 (2026-12-08)
対象: VV-195 (f3blk_004e0000_o2.cpp no-draft 行) に対する RA-204 指摘2件の修正
作業ツリー: ~/workspace/openfallout3/vv-235/crate (vv-195 は無編集、ファイル単位で後継を作成)

## 裏付け (実施済み)
- バイナリ md5: cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe, 期待値一致)
- バイナリ 0x004f06c0: call 0x008f7c10 を実行してから +0x0c/+0x10 零化・DAT_010f31d8 加算・DAT_010f3240 加算・pair(+0x14/+0x18) 零化・init(source) 呼出・DAT_010f321c 加算が続くことを objdump で確認
- バイナリ 0x008f7c10: call 0x00825800 の後に +0x08 へ 0 を格納
- バイナリ 0x00825800: +0x04 へ 0 を格納し、大域 0x0108ed80 を引数に InterlockedIncrement (IAT 経由の間接呼出)
- よって基底連鎖の順序は unk04=0 → 大域カウンタ(0x0108ed80)++ → unk08=0 で、本体手順より先
- 正典: 同ファイル内に最基底 { unk04, unk08 } を持つ連鎖があり、別箇所でも最基底の +0x04 零化+同大域カウンタ加算の形が繰り返し現れる
- 結論: RA-204 指摘1は事実と一致し修正した。指摘2は実装正・テスト不足であり、probe の形でテスト追加のみ行った

## 修正内容 (vv-235/crate/src/lib.rs のみ、他21行は無変更を diff で確認)
- 004f06c0: CountedObj に unk04/unk08 フィールド追加、CtorGlobals に base_counter 追加。construct_counted の先頭に基底連鎖 (unk04=0 → base_counter wrapping++ → unk08=0) を追加。オブジェクトの初期値を未初期化ストレージ相当の値にし、各フィールドの零化が対応する手順からのみ来る形にした。以降の順序は無変更
- 004f06c0 テスト: counted_ctor を新フィールド/カウンタ込みに更新し、counted_ctor_base_chain (base_counter の wrapping と unk04/unk08 零化を弁別) を追加
- 004eb950: 本体無変更。テスト scan_list_early_exit_and_assignment を追加 (items=[flagged, clean] で true、[clean, flagged, clean] で true — 早期終了+代入セマンティクスを弁別)

## テスト実測 (flock -w 1800 / CARGO_BUILD_JOBS=2 / 専用 target / 実行後 target 削除、実ログ計数)
- 修正形 (vv-235/test-fixed.log): 20 passed / 0 failed (従来18 + 新規2)
- mutant 基底連鎖除去 (スクラッチのみ, vv-235/test-mutant-chain.log): 18 passed / 2 failed (counted_ctor, counted_ctor_base_chain が失敗)
- mutant scan 早期終了除去 (スクラッチのみ, vv-235/test-mutant-scan.log): 19 passed / 1 failed (新規 scan_list_early_exit_and_assignment のみ失敗、既存 scan_cases は通過)
- 台帳フリップなし / PC 未接触 / 再照合は別 RA レーン担当
