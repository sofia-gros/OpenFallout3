# S2-RA-118 状態（VV-108 修正7行の独立再照合: f3blk_004a0000_o2.cpp）

## 方法
- 正典本文（f3_decomp/src/f3staging/f3blk_004a0000_o2.cpp、読み取り専用）から対象7関数を自分で抽出（ra-118/canon/）し、要素トレースを独立作成。VV-108 の記録・テストは根拠にしていない。
- チャンク case 定数は LE デコードで機械比較。if 範囲は括弧対応で機械確認。DAT_ 名は units.json（f3_decomp/build/units.json）で解決。

## 確認済み事実
- case 集合（機械抽出）: 004a7330 = 004ba1f0 = {EDID, OBND, MODL/MODD/MOSD/MODT, SDOD} のみ。004ada80 = {EDID, OBND, FULL, MODL系, SDOD, SCRI, DEST/DSTD, MNAM}、SNAM 無し。004af7a0/004afbb0 の GLVL 定数 0x474c564c は実装と一致。
- 004b1580 定数: 正典本文インライン double 定義12値（0.009999999776482582, 357913952, 1.100000023841858, 1.2000000476837158, 238609296, 1.2999999523162842, 6.2831854820251465, 1.7000000476837158, 0.30000001192092896, 2.5999999046325684, 0.4000000059604645, 0.6000000238418579）。units.json でも __real@ 64bit パターン／@@3NA（double）で裏付け。
- lower-clamp 定数 DAT_00dc0438: units.json で `__real@bff0000000000000` → 0x00dc0438 と解決。IEEE754 double で -1.0。型は double（@@3NA）。
- 実行時グローバル2件 DAT_01090bac / DAT_01070718: units.json で @@3MA = float 格納。値は実行時値で本文に定義なし → seam 供給、値の一致は未証明。
- 004b1580 到達不能主張: 括弧対応で機械確認。第1分岐は外側 `!(unka8 & 0x48)`（深さ1）の内側深さ5に再判定 `if(!(unka8 & 0x48))` があり、その else に乱数経路（FUN_0086c4b0/zDivMod で target 代入）。素の unka8（オーナー側フィールド）は関数内で一切代入されず（代入されるのは別オブジェクトの p->unka8 のみ）→ else は到達不能。正典通り。
- 命名監査: vv-101/crate/src 全体に FUN_/DAT_/Cls_ 等の逆コンパイル由来識別子なし（grep 実測）。

## 判定
verdicts.tsv 参照: PASS 6行（うち 004abfa0 と 004b1580 は seam 値未証明のため条件付き PASS）、MISMATCH 0、保留 0。

## テスト（判定根拠ではない・参考）
- 自身で実行: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR（ra-118/target、終了後削除済み）、cargo test --offline。ログ `~/workspace/openfallout3/ra-118/test.log` を実読: **158 passed / 0 failed**（exit=0 をプロセス結果で確認）。
- FULLTEST は実行していない。PC 側ツリー・凍結ペイロードには不接触。コミットなし。
