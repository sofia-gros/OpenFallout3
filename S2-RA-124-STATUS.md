# S2-RA-124 STATUS — VV-115 修正5行の独立再照合 (f3blk_00640000_o2.cpp)

- 開始/完了: 2026-12-08 JST。判定者≠実装者。VV-115 の記録・テスト結果は根拠にしていない。
- 対象: 00642440 / 0064bfd0 / 0065aef0 / 0065b860 / 0065c280。
- 結果: **PASS 4行 / 条件付きPASS 1行 / MISMATCH 0行 / 保留 0行**。詳細は ra-124/verdicts.tsv。

## 自前で取った証拠
- 正典本文を自分で抽出 (ra-124/canon/*.txt): 対象5関数 + NormalizeHeading / InterpolateTurn / LengthSquared=Dot 定義。
- バイナリ逆アセンブルを自分で実行 (ra-124/asm/*_mine.asm、対象は p12-3-scratch/Fallout3.exe、VV-115 の asm は流用していない):
  0x47ca30 (引数 f32x2、商は fstps で f32 へ1回丸め、0xc00690=fstpl+cvttsd2si 切り捨て、fcompl 0xdb7de8 で >=0.5 を +1、fimul+fstps 返し)、
  補助 0xc00690 本体、呼出側 0x642702-0x642846 (各中間値 fstps の f32 格納、ratio だけ fdivr+fsubrp が x87 内部で連続し fstps 1回、divisor==0 は fld QWORD 0xdb7de8、積の符号なし化は f32 定数 0xdb5744、最終変換は制御ワード 0xc00 切り捨て+fistpll、>20 の符号なしクランプのみ)、
  0x65b860 の乱数変換部 (fild+2^32 補正 → fmul QWORD 0xdbb288 → fstps 1回)、
  0x65c280 の閾値参照 (0x65c7c4/0x65c80e/0x65c956/0x65c9a0 で fld QWORD 0xdbe1e8 / 0xdb3e10)。
- 定数の自前バイト読み (PE セクションから VA 変換): 0xdb7de8=f64 0.5、0xdb8c48=f64 1000.0、0xdba730=f64 100.0、0xdc0bc8=f32 100.0、0xdb5744=f32 4294967296.0、0xdbe1e8=f64 30.0、0xdb3e10=f64 60.0、0xdbb288=f64 2^-32 ちょうど。
- 独立計算 (ra-124/calc/trace.py、Fraction 厳密演算、結果転記は calc/RESULTS.txt):
  x87 (仮数64bit) モデルで確定値 90,0→7 / 120,0→2 / 120,25→1 / 120,50→20 / 150,0→20。golden word_count 全40行が x87 モデルと一致し、差替4行 (90,0 / 120,0 / 120,25 / 120,50) は全て正しい。純 f32 モデルは 120,25→2 / 120,50→0 と外れる。
  実装の f64 担い手モデルは golden 全行一致 + 乱数 200,000 件 (count レベル) と 200,000 件 (ratio レベル) で x87 モデルとの差 0 件。
- 0065b860 の同値性主張は証明で検証: 2^-32 倍は f32 丸めと可換で旧形・新形とも round24(u)*2^-32、全 u32 で同値 (非正規数域にも入らない)。

## 行別
- 00642440: PASS。精度形 (中間値 f32、ratio のみ拡張精度→f32 1回丸め) と確定値・golden 差替4行を独立に確認。(B)(C)(D) の host 操作も正典順どおり。
- 0064bfd0: 条件付きPASS。条件は2件とも未証明の明記済み seam: near_fade_limit の値 (CompassStyle doc に未証明明記)、from_refr の半径 (未接続・未証明と型 doc に明記)。bit11 は REFR ヘッダーフラグから実供給化を確認。捏造値なし。
- 0065aef0: PASS。パッド分岐の丸め位置3段が正典形。
- 0065b860: PASS。バイナリ形 (u32 直接拡張精度化 + 2^-32 定数 + f32 化1回) と一致。正典本文の (float) 表記とは食い違うがバイナリ優先。
- 0065c280: PASS。(A)-(F) 全項目を正典 switch 全文と照合。閾値 30/60 は自前バイナリ実測で確定。注記: fo3_viewer 呼出側は新 TickFrame 欄に既定値を供給するのみで set_pick_move_drive の呼出側は未接続 (モデル関数の判定対象外として記録)。

## 命名監査
- VV-115 が触った Rust 5ファイル (hacking.rs / lockpick.rs / fo3_viewer ui/lockpick.rs / hud/state.rs / hud/markers.rs) を grep: FUN_/DAT_/Cls_ は 0 件。
- golden_gen.py の docstring には FUN_ 参照が残るが、c4c11eb の追加行には含まれない既存分 (VV-115 の編集で追加されたものではない) ことを diff で確認。

## テスト
- 判定根拠にしないため自前の cargo テストは実行していない (未実測)。行ったのは上記の逆アセンブル・バイト読み・Python 厳密計算のみ。FULLTEST は実行していない。
- 作業ファイルは ra-124/ 配下のみ。PC 側ツリー・凍結ペイロード・鍵素材には触っていない。
