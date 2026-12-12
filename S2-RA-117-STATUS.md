# RA-117 状態 (独立再照合: f3blk_004a0000_o2 records系7行, VV-107修正 c08b756)

- 開始: 2026-12-08 03:05 JST / 完了: 同日
- 結果: **7行全て PASS** (MISMATCH 0、保留 0)。詳細は ra-117/verdicts.tsv
- 判定方法の実績:
  - 正典本文 (f3_decomp/src/f3staging/f3blk_004a0000_o2.cpp) を行ごとに自分で読み要素トレースを作成 (ra-117/canon/ に抽出)
  - タグ定数: 正典 case 定数を自作スクリプト (ra-117/census.py) で LE デコードし、移植 tag() 集合と機械比較 — 7関数全て集合一致。tag() は u32::from_le_bytes で tag(b"MODS")=0x53444f4d=正典 case 0x53444f4d を確認
  - 括弧スコープ機械確認: LVLI/LVLC の endian if 内に level/form/count 全交換があり格納はブロック後 / LIGH は全6ワード反転が endian if 内、抽出(+16 falloff, +20 fov)とゼロ判定 (fov→前提定数、falloff→1.0 の順) が DATA if 内・endian if 外で交換後 / CONT の CNTO は両 u32 反転が if 内で抽出は if 後 — 全て正典順序と一致
  - LIGH DATA 読取は固定 24 バイト (正典 sizeof(LightData)=6ワード) で chunk_size 非依存を確認
  - AMMO の DATA endian は生ブロック+data_swapped フラグ表現 (正典 Endian() は speed ワードのみ交換、値は抽出対象でないため CSTY 行と同型のシーム表現として受理) — verdicts.tsv に明記
  - 命名監査: 対象7ファイル+load_body.rs に FUN_/DAT_/Cls_ 等の逆コンパイル由来識別子なし
- テスト (判定根拠ではない、参考実測): flock + CARGO_BUILD_JOBS=2 + 専用 target (終了後削除) で cargo test --offline -p fo3_esm --lib を実行し、ログ (ra-117/test.log) を実読 — 389 passed / 0 failed、対象7関数の load_body テスト14件全て ok を確認
- 成果物: ~/workspace/openfallout3/ra-117/verdicts.tsv, census.py, canon/, test.log
