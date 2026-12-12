# S2-RA-159 状態（独立再照合）
対象: f3blk_00600000_o2.cpp 3行 00606fa0 / 0061a9e0 / 0061fef0（VV-147修正形）
正典: f3_decomp/src/f3staging/f3blk_00600000_o2.cpp
バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5（実測一致）
## 進捗
- [x] 開始、資料所在確認
- [ ] 正典・バイナリ独立確認
- [ ] 修正形コード読解・差分範囲
- [ ] 境界計算・テスト実測
- [ ] verdicts.tsv 記録
- [x] 正典・バイナリ独立確認（自前 objdump が VV-147 証跡と一致、IAT スロット→InterlockedDecrement ordinal 552 を PE から自証、定数6件を .rdata オフセット+LE で機械照合）
- [x] 境界計算: cached_ratio 1ulp 件は修正形=正典・旧形と弁別。ただし fidivl の除数（int32 のまま拡張精度へ）が |h|>2^24 で f32 化と乖離する反例を発見（0061a9e0 残差）
- [ ] テスト実測
- [x] テスト実測（自分で実行）: wv-b09 21/21、reatk-d 34/34（ログ ra-159/test-wvb09.log, test-reatkd.log、専用 target は削除済み。判定根拠には不使用）
- [x] verdicts.tsv 記録: 00606fa0 PASS / 0061a9e0 MISMATCH（除数の f32 化が |h|>2^24 で fidivl と乖離、反例数値あり）/ 0061fef0 PASS
- [x] 共有関数所見: 006121c0 の正典自身が同一 InterlockedDecrement であり、修正形は全値域で一致（悪影響なし、VV-147 注記より強い結論）
- [x] 差分範囲: 対象4ファイルのみ（＋生成物 Cargo.lock）
台帳フリップなし、PC 未接触。
