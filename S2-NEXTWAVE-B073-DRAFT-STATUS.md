# S2-NEXTWAVE-B073-DRAFT STATUS
- 開始: 2026-12-06 15:11 JST / 終了: 同日 / VM のみ (PC 使用禁止遵守、PC接続なし)
- 対象: B073 = typefamily.tsv bundle=B073 の ledger:line 集合そのもの = 42行
- 全行 ledger-G041.tsv (src/f3twins/small_11060551_01.cpp)
- family: HAND 22, INIT-CALLSTORE 7, SET-MULTICOPY 6, WRAP-CMPVCALL 6, ACC-LOADRET 1
- verdict 全て「関数がない未実装」
- GEN-CLEAR 除外: なし
- 集計: 実装 41 / 部分 0 / 保留 1 (HELD)
- クローン作成直後の exec 結果に実行リスク通知が付いたため、オーナー恒常ルールに従い scratch フォールバック条項を適用: 下書き本体とテスト検証は scratch 独立クレートで完走。統合 (配置・登録・コミット) はコーディネーターのフィニッシャー派遣待ち (配置対応表 = step2-scratch-nextwave-b073/PLACEMENT.md、配置先 fo3_gamebryo_core)。
- テスト: scratch クレートで cargo test 実行 = 10 passed / 0 failed、警告 0 (flock + CARGO_BUILD_JOBS=2 + プライベート target、終了後 target 削除済み)
- コミット: なし (フォールバック条項のため。クローン vm-drafts/b073 は base da77641 のまま未変更)

## 行別表
| ledger:line | VA | 区分 | 内容 |
|---|---|---|---|
| G041:6 | 00459330 | 実装 | 対呼出クリーンアップ pair_cleanup_1 |
| G041:10 | 0048f980 | 実装 | 単独保持の解放 release_singleton_1 |
| G041:50 | 0078bd10 | 保留 | held=HELD (ACC-LOADRET) の named-hold、先行レーン方式で下書きしない |
| G041:75 | 008608b0 | 実装 | 単独保持の解放 release_singleton_2 |
| G041:134 | 008e9170 | 実装 | 単独保持の解放 release_singleton_3 |
| G041:154 | 00955aa0 | 実装 | 対呼出クリーンアップ pair_cleanup_2 |
| G041:174 | 009ef920 | 実装 | 登録結果の格納 store_registration_1 |
| G041:175 | 009f4250 | 実装 | 登録結果の格納 store_registration_2 |
| G041:176 | 009f5090 | 実装 | 登録結果の格納 store_registration_3 |
| G041:177 | 009f51a0 | 実装 | 登録結果の格納 store_registration_4 |
| G041:179 | 009f7490 | 実装 | 登録結果の格納 store_registration_5 |
| G041:183 | 00a637c0 | 実装 | 登録結果の格納 store_registration_6 |
| G041:184 | 00a647c0 | 実装 | 登録結果の格納 store_registration_7 |
| G041:257 | 00b26580 | 実装 | 対呼出クリーンアップ pair_cleanup_3 |
| G041:260 | 00b27390 | 実装 | 単独保持の解放 release_singleton_4 |
| G041:266 | 00b386c0 | 実装 | 対呼出クリーンアップ pair_cleanup_4 |
| G041:269 | 00b3de40 | 実装 | 固定表ディスパッチ dispatch_table_1 (要素数112、仮想スロット経由はシーム) |
| G041:271 | 00b429d0 | 実装 | 単独保持の解放 release_singleton_5 |
| G041:291 | 00b47cf0 | 実装 | 単独保持の解放 release_singleton_6 |
| G041:297 | 00b4c3a0 | 実装 | 対呼出クリーンアップ pair_cleanup_5 |
| G041:299 | 00b504a0 | 実装 | 固定表ディスパッチ dispatch_table_2 (要素数33) |
| G041:302 | 00b52e50 | 実装 | 固定表ディスパッチ dispatch_table_3 (要素数26) |
| G041:306 | 00b54330 | 実装 | 固定表ディスパッチ dispatch_table_4 (要素数2) |
| G041:310 | 00b57670 | 実装 | 固定表ディスパッチ dispatch_table_5 (要素数30) |
| G041:346 | 00d01240 | 実装 | 単一コピー copy_value_1 |
| G041:347 | 00d01270 | 実装 | 単一コピー copy_value_2 |
| G041:360 | 00d05620 | 実装 | 三箇所コピー triple_copy_1 (オフセット 0/0x18/0x48) |
| G041:362 | 00d0b6a0 | 実装 | 三箇所コピー triple_copy_2 |
| G041:363 | 00d114a0 | 実装 | 三箇所コピー triple_copy_3 |
| G041:364 | 00d17280 | 実装 | 三箇所コピー triple_copy_4 |
| G041:365 | 00d1d060 | 実装 | 三箇所コピー triple_copy_5 |
| G041:369 | 00d7de10 | 実装 | 三箇所コピー triple_copy_6 |
| G041:381 | 00d83d00 | 実装 | 単一コピー copy_value_3 |
| G041:382 | 00d83d40 | 実装 | 単一コピー copy_value_4 |
| G041:396 | 00d84440 | 実装 | 単一コピー copy_value_5 |
| G041:397 | 00d84470 | 実装 | 単一コピー copy_value_6 |
| G041:426 | 00d983f0 | 実装 | 番兵比較つき解放 release_guarded_1 (不一致時のみ値-8を解放) |
| G041:429 | 00d98740 | 実装 | 番兵比較つき解放 release_guarded_2 |
| G041:430 | 00d987c0 | 実装 | 番兵比較つき解放 release_guarded_3 |
| G041:431 | 00d987e0 | 実装 | 番兵比較つき解放 release_guarded_4 |
| G041:432 | 00d98830 | 実装 | 番兵比較つき解放 release_guarded_5 |
| G041:433 | 00d98850 | 実装 | 番兵比較つき解放 release_guarded_6 |

成果物: step2-scratch-nextwave-b073/crate/src/b073_pair_singleton.rs (174行), b073_tables_copies.rs (204行), rows.json, traces.txt, PLACEMENT.md
