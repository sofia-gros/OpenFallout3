# S2-RA-148 STATUS — 独立再照合 f3blk_006e0000_o2.cpp VV-136 match 後半250行 (251-500)
開始: 2026-12-08 08:10 JST / 完了: 2026-12-08
バイナリ md5: cca1519163124089e768cfe336c416a5 (申告一致を実測)
正典実在: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp (89564行) ※申告パス f3_decomp/ 直下には無く staging 配下
判定済み: 250/250 (PASS 219, MISMATCH 31) — verdicts.tsv から機械再集計した確定値
成果物: ~/workspace/openfallout3/ra-148/verdicts.tsv (250行: VA/判定/根拠)
テスト実測 (flock直列化・CARGO_BUILD_JOBS=2・専用CARGO_TARGET_DIR・実行後削除):
- reatk-b1-6e0000 系 9クレート + nextwave-b140: cargo test 全緑、合計 270 件 passed / 0 failed (ログ: ra-148/testlogs/*.log)
- mech-short4-draft: クレート形でないため short_rows_4.rs.bak を rustc --test で直接実行し 142 件 passed (ログ: ra-148/testlogs/mech-short4-run.log)。ただし同梱テスト t_short4_006fa6a0 は誤読したラッチ挙動を前提にしており、バイナリ実測と矛盾する点は判定側で MISMATCH とした
定数検証: 保留分は全てバイナリ .rdata/.data を LE デコードして機械比較済み (0xdbe7c0 double=0.1428767293691635、DAT_00f5e2f0=5.0f、DAT_00f63264=2.0f、DAT_00f60cfc=-25.0f、DAT_00f5e89c=2000.0f、DAT_00f4fab4=72、DAT_00e010d8=0.75f 他)
