# S2-REATK-R4 STATUS (VM only)
開始: 2026-12-06 18:54 JST
## 対象確定 (決定的規則)
- 解放66行 (GLOBALS-SPEC「解放される注記行」) を READY-REATK.tsv と突合し canon_file 付け、(canon_file, VA) 昇順ソート。
- 順位1-33 = 本レーン対象 (34-66はR5)。内訳: f3blk_00500000_o2.cpp: 0050c010,00517010 / f3blk_00560000_o2.cpp: 005650b0,00567db0,00568670,00568800,00569cc0,0056b600,0056b650,0056c060,0056c1e0,00574200,00576050 / f3blk_005a0000_o2.cpp: 005ba830 / f3blk_00600000_o2.cpp: 00603050,00603630,00608d50,0060ab80,0060b0b0,0060b0d0,0060b370,0060b8d0,0060b8f0,006138e0,00619dd0,0061b850,0061de70,0061deb0,0061ded0,0061def0,0061df30,0061df50,0061df70 = 計33行。66行に過不足なし。
## フォールバック発動
- clone の exec 結果に実行リスク通知が付いたため、フォールバック条項によりクローン内では作業せず、独立 scratch クレート (step2-scratch-reatk-r4/crate) で本体+テストを完成させ PLACEMENT.md / MAPPING.md を残す。クローン reatk-r4 (branch reatk-r4-grel1, identity設定済) は未使用のまま放置 (中では何もしない)。
## トレース完全性
- 33行全件 f3_decomp 本体を // @f3 区切りで抽出 (step2-scratch-reatk-r4/bodies/*.txt)。波括弧開閉は全件一致 (例 0050c010 11/11, 005650b0 15/15, 006138e0 11/11)。喪失性なし。
## 配置先 (予定, PLACEMENT.mdに詳述)
- BASE実在クレート fo3_gamebryo_core に4モジュール (原典ファイル単位) を FIN が配置。
## 結果 (2026-12-06 完了)
- 下書き着地: 33/33行。named-hold 戻し: 0行。
- 成果物: step2-scratch-reatk-r4/crate/src/{lib,blk0050,blk0056,blk005a,blk0060}.rs (106/338/48/260行、全て≤400行) + PLACEMENT.md + MAPPING.md + EXPECTATIONS.md (実装前にトレースから記述) + bodies/ (原典本体抽出33件)。
- テスト実測 (test.log のログ行): "running 16 tests" / "test result: ok. 16 passed; 0 failed"。cargo check --offline --tests も通過。
- flock 待ち: 実質0秒 (全体実行1.285s、初回で取得)。
- 命名 grep: 自分の .rs に対し FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ は 0件。
- seam: vtable エントリ実列は GLOBALS-SPEC 未確定 (下限値のみ) のため表識別子のみで参照 (SeamVtableEntries)。0x00e27ed4 は仕様どおり分離定義。00619dd0 状態レイアウトは S-r4-state344-layout として seam 化。詳細は MAPPING.md。
- プライベート CARGO_TARGET_DIR は使用後削除済み。クローン reatk-r4 はフォールバック条項により未使用 (コミットなし)。FIN 派遣が必要。
