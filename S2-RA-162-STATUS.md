# RA-162 独立再照合 STATUS (f3blk_00600000_o2.cpp 後半 part07–part12, 173行)

- 開始: 2026-12-08 09:36 JST / 完了: 2026-12-08
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 (一致)
- 判定完了: 173/173 — **PASS 143 / MISMATCH 30**
  - part07 (29): PASS 24 / MISMATCH 5
  - part08 (25): PASS 23 / MISMATCH 2
  - part09 (24): PASS 22 / MISMATCH 2
  - part10 (22): PASS 19 / MISMATCH 3
  - part11 (43): PASS 31 / MISMATCH 12 (0061ccb0 はバイナリ逆アセンブルで PASS→MISMATCH に改訂)
  - part12 (30): PASS 24 / MISMATCH 6
- 判定一覧: ~/workspace/openfallout3/S2-RA-162-VERDICTS.tsv (作業コピー ra162/verdicts.tsv)
- バイナリ定数照合 (PE セクションを自前パースし LE デコード、全て一致):
  f64: 0xdb7de8=0.5, 0xdb7de0=2048.0, 0xdb8d70=4096.0, 0xdb38a8=1.0, 0xdb38b0=0.0, 0xe03440=1280.0
  f32: 0xe03784=960.0, 0xf7544c=1.0, 0xdd90a8=640.0, 0xdb38b8=-1.0, 0xe03558=1035.0, 0xe03560=1003.0
  文字列: 0xe02fa4/0xe02f74/0xe02f3c (LOD 書式3種), 0xdd90ac `"%s" (%08x)`, 0xdc0cdc `%i`, 0xdce560 `%.2f`,
  0xe03650 `:LANGUAGE`, 0xe03648 `&true;`, 0xe03640 `&false;`, PCName/PCRace/PCSex/PCSexPronoun/PCSexPossessive,
  ポインタ 0xf6561c→`<NOT BOUND>`, 0xf65610→`pull`, 0xf65604→`push` — 全てバイト列一致
- バイナリ逆アセンブル確認: FUN_00475550 (0x475550) は大小無視の部分文字列検索 (strstr 型) → 0061ccb0 の MISMATCH 根拠
- テスト実測: 自分で実行 (flock 直列化, CARGO_BUILD_JOBS=2, 専用 target=ra162/target, 実行後削除):
  cargo test コンパイル成功 (警告2件), 単体テスト 0 件・doctest 0 件 — コンパイル確認のみで判定根拠にしていない
- 台帳フリップなし / PC 未接触 / 鍵素材未接触
