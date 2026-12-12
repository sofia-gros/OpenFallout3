# RA-164 独立再照合 STATUS (f3blk_00600000_o2.cpp 対象30行, VV-151 修正形)

- 開始: 2026-12-08 09:53 JST
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 (一致)
- 対象: RA-162 MISMATCH 30行 (part07:5, part08:2, part09:2, part10:3, part11:12, part12:6)
- 判定完了: 30/30 — **PASS 29 / MISMATCH 1 (0061f8c0: 演算精度)**
- 判定一覧: ~/workspace/openfallout3/S2-RA-164-VERDICTS.tsv (作業コピー ~/workspace/openfallout3/ra164/)
- テスト実測: 自分で実行 (flock 直列化, CARGO_BUILD_JOBS=2, 専用 target=ra164/target, 実行後削除): 統合テスト 28 passed / 0 failed、単体 0・doctest 0、警告は vv-148 由来の既存分。コンパイル+テスト通過は判定根拠にしていない
- 台帳フリップなし / PC 未接触 / 鍵素材未接触

## 進捗ログ
- 09:53 開始。RA-162 判定一覧・VV-151 記録を確認。バイナリ md5 一致確認。
- 正典↔実装ペア30件を抽出し全件読解。暫定: PASS 28 / MISMATCH 1 (0061f8c0 精度) / 保留 1 (0061cef0 は PASS 方向で最終確認中)。
- 定数を自前 PE パースで機械照合 (全一致): f64 0xdb8d70=4096.0, 0xe03440=1280.0, 0xdce558=20.0, 0xe033d8=960.0, 0xe037e8=-0.00800000037997961; f32 0xe03558=1035.0, 0xe03560=1003.0, 0xe03784=960.0; 文字列 0xe02fa4/0xe02f74/0xe02f3c (LOD書式3種), 0xdc0cdc "%i", 0xe03650 ":LANGUAGE", 0xe03648 "&true;", 0xe03640 "&false;"; ポインタ 0xf6561c→"<NOT BOUND>", 0xf65610→"pull", 0xf65604→"push"。
- バイナリ逆アセンブル自前確認: 0x616010 (fildl+符号なし補正 fadds 0xdb5744=4294967296.0f → fmull qword 4096.0 → call 0x615ea0 実呼出)、0x475550 (両辺 strlen＋ネストループ＋両辺 tolower call 0xc00b52 の大小無視部分文字列検索)、0x61d8e3 flds / 0x61d8e8 fstpl (f分岐 double 化)、0x61eab3 fdivs (float 除算)、0x403080 初期化呼出は 0x61d7df に存在。
- 0061f8c0 バイナリ精査: speed は fdivl qword 20.0 (0x61fa3a)、クランプ a は fimull→fdivl qword 1280.0 (0x61fac0)→fmuls→fadds→fstps 1回のみ、b は fdivl qword 960.0 (0x61fb4d)＋v.z を fstpl で double 保持。実装は全演算 f32 逐次丸めで、丸め点が一致しない → MISMATCH。
- 差分範囲を自前 diff で確認: part01–06・lib.rs はバイト同一、Cargo.toml はパッケージ名のみ。part07–12 は対象30行ブロック以外すべてバイト同一 (ブロック単位機械照合で非対象差分ゼロ)。
