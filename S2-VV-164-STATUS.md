# S2-VV-164 STATUS (f3blk_00420000_o2.cpp 精度系 MISMATCH 13行の修正)

- Started 2026-12-08 12:53 JST. 対象13行のみ修正。再照合は別 RA レーン（判定者≠実装者）。台帳フリップなし。
- バイナリ: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 — 自分で確認済（課題値と一致）。
- 最終形: ~/workspace/openfallout3/vv-164/crate/（新規クレート vv164fix）。既存下書きツリーは無編集。

## 裏付け（正典＋バイナリで自分で確認したもの。VV-163 の記述は主張として扱い未採用のまま検証）

### fnv_FloatToInt（10行共通）
- 正典ヘッダ f3_decomp/include/fnv_asm_helpers.h:25-33: `fld fValue / fistp iValue`（int 宛、現在の丸めモード）。
- バイナリ: 全使用箇所で FISTP m32（AT&T 表記 fistpl, DB /3）を確認:
  00435870→0x435884/0x435897、00435950→0x435964/0x435977、00435a50→0x435a63/0x435a76、
  00435b30→0x435b43/0x435b56、00435c00→0x435c15/0x435c28、00433c10→0x433c54/0x433c7e、
  004399f0→0x439ab7/0x439ac6、0043a040→0x43a2c9/0x43a2e2、0043be50→0x43be81/0x43be90、
  0043def0→0x43e1ae/0x43e1c4。fldcw による丸めモード変更は各関数内に無し → 既定の最近接偶数 (RNE)。
- fistp 意味論: RNE で整数化。結果が i32 範囲外／NaN の場合は integer indefinite = 0x80000000 を格納。
  → Rust では `round_ties_even()` 後に範囲検査し、範囲外・NaN は i32::MIN を返す形で再現する。
  単なる `.round()` は tie が away-from-zero で不一致、単なる `as i32` は飽和（+側は i32::MAX）で不一致。

### 純 f32 逐次丸め（3行）
- 00424020: バイナリ 0x424020-…: 各成分とも flds/fmuls/faddp で 80bit 蓄積し fstps 1回のみ
  （例 d[0]: 0x424024-0x42403c、d[1]: 0x42406e-0x424083）。積は f32 同士で厳密（仮数48bit）、
  加算は x87 の64bit仮数へ毎回 RNE 丸め、格納で f32 へ単一丸め。
- 00432bd0: バイナリ 0x432bd0-0x432bfb: 積和 ((y*y + x*x) + z*z) を x87 で計算し 0x432be9 で
  fstps（f32 化）、再 flds して wrapper 0xbff9a0 を呼ぶ。wrapper は fstl で double 化し CRT sqrt(double)
  を呼ぶ → len = (double)(float)dot の sqrt を double で計算し fstps で f32 化。
- 00432c00: バイナリ 0x432c00-…: dot は 00432bd0 と同一列（0x432c1c で fstps）、sqrt wrapper 経由で
  len を fstps（0x432c29）。定数 0xdb88e0 = 0x358637bd = 1e-6f（.rdata 実読）。len > 1e-6 なら
  inv = fld1/fdivp（x87）→ fstps（0x432c50）、成分は inv との積を x87 で計算し成分ごとに fstps。
  零化分岐は fldz を fsts で3成分へ（0x432c73-）。
- 中間精度の判断: f64 近似は不採用。積は f64 でも厳密だが、加算では指数差により厳密和が
  53bit 仮数を超え、f64 の中間丸め→f32 の二重丸めが x87（64bit仮数→f32）と食い違う入力が
  構成可能（実際、弁別探索で旧 f32 形だけでなく f64 経由でも差が出る領域があることと同種の
  中点着地が起こりうる）。よって vv-161 の x87.rs と同型の64bit仮数厳密モデルを自分の
  クレートに実装し直して使う（流用にあたり to_f32 の subnormal 域フォールバックを厳密化:
  vv-161 版は範囲外を f64 経由にしており subnormal 格納で二重丸めの余地があったため、
  64bit仮数から直接 subnormal へ丸める実装に置換。add/mul/div は自分の対象＝f32 同士の
  積・和・1/len の商に限定して到達可能性を再検討済み: 積は厳密、和は sticky 付き厳密窓で
  硬件と同一、商は剰余比較で tie を厳密判定）。
  sqrt は二重丸め無害定理（中間53bit ≥ 2*24+2）の範囲ではなく、正典バイナリ自体が
  double sqrt を使うため (dot as f64).sqrt() as f32 でバイナリの列そのものを再現する。
  inv の商も f32 除算（直接丸め）と x87 経由（64bit→f32）が無害定理で一致するが、
  トレース忠実性のため X87 div + to_f32 で実装する。

### 行別の正典確認（変換以外）
- 00435950/00435a50/00435b30: 正典本文（f3blk 行 34447-34457 / 34409-34419 / 38273-38283）:
  fnv_FloatToInt 後 `%4096==0 && pos < (double)cell` で減算、FUN_00434810(cellX>>12, cellY>>12)、
  状態 2..=6 ゲート。下書きの (f64) 比較と一致。差異は変換のみ。
- 00435870: 正典（行 34578-34604）: 比較は `pos.x < (float)ix`（f32 比較、下書きと一致）、
  outZ 既定→セル取得→type 2..=6 で query。型2,3,4 の到達不能 false は cell 非null で break に
  落ちるため下書きの単一 query 分岐と等価。差異は変換のみ。
- 00435c00: 正典（行 38313-38337）: blockX の二重比較は正典にも同一に存在、blockY は保存のみ。
  差異は変換のみ。
- 00433c10: 正典（行 45277-45307）: キャッシュ先行、flags24&1 で中心、pos 有りで
  cellXY + (half - (fnv_FloatToInt(pos)>>12))、dist は dx>dy の符号付き比較で選択。差異は変換のみ。
- 004399f0: 正典（行 45109-45259）: 変換は x,y（45129-30）と末尾 gridX/gridY（45248-49）の4箇所。
  中心 (gridX+0.5)*4096 はバイナリでは double 演算（0x439d54 fildl / 0x439d57 fldl 0.5 /
  0x439d63 fldl 4096.0 / fstps）だが、到達可能な gridX は fistp 結果 >>12 のため |gridX| ≤ 2^19 で、
  f32 演算でも (g+0.5)・*4096 ともに厳密となり結果は同一 → 下書きの f32 形を維持（判断理由として記録）。
  unk80/84 = range - abs(dx) はバイナリ fisubl（x87 で厳密な整数値）→ fstps で、f32 減算と同一。
- 0043a040: 正典（行 46109-46258）: 変換は gridX/gridY = fnv_FloatToInt(position[0/1]) >> 12
  （46182-83）のみ。他要素は下書きと対応（VV-163 の詳細一致主張を自分の spot 照合でも確認）。
- 0043be50: 正典（行 37767-37781）: 変換に加え生成呼出に差異あり。FUN_007c9d80(form, 0, 0, 0,
  *position, angle->z, angle->x, 0, 0, 0, 0, 0.0f, 0.0f, cell) — 下書き create は第1引数が
  cell で 0 群が脱落し angle 順も不定だったため、シームを正典の全引数形に修正する。
- 0043def0: 正典（行 38574-38693）: 変換（world 経路の x,y）に加え2件の差異を確認:
  (1) 光源キャスト FUN_00c0050a(form, 0, 型トークンA, 型トークンB, 0) と末尾アクターキャスト
      FUN_00c0050a(result, 0, 型トークンC, 型トークンD, 0) が下書きでは引数の落ちた
      Option シームに畳まれていた → 5引数形シーム（トークンは値入力）に戻す。
  (2) typeID 0x51/0x33 の早期 return は FUN_0043bf10/FUN_0043be50(form, pos, angle, cell, world)
      の5引数呼出 — 下書きは form.id のみ → 全引数形に修正する。
  他（セル/ワールド正規化、ref 再利用、extra 処理、formID>=0xff000000 で v18(0)、
  target 不在時 v115(0,true)+FUN_00501fe0 等）は正典と対応。

## 実装（vv-164/crate, クレート名 vv164fix）

- src/x87.rs: 64bit仮数厳密モデル（vv-161 版を土台に再検討し、to_f32 の subnormal
  域を64bit仮数からの直接単一丸めに厳密化。add は sticky 付き厳密窓、mul は
  128bit 中間、div は剰余で tie 判定）。非有限入力は各関数の入口で IEEE f32
  演算へ分岐（実機の inf/NaN 伝播と同一）。
- src/conv.rs: float_to_int = round_ties_even 後、[-2^31, 2^31) 内なら整数化、
  範囲外・NaN は i32::MIN（fistp の indefinite 格納値）。
- src/precise.rs: 00424020 matrix_multiply（成分ごとに sum3_x87）、
  00432bd0 vec3_length（dot_x87 → f32 格納 → f64 sqrt → f32、正典バイナリの
  double sqrt 列そのまま）、00432c00 normalize（dot 同上、inv は X87 div、
  成分積は X87 mul→fstps）。
- src/land.rs: cell_coords 共通化のうえ 00435950 land_query / 00435a50
  land_query2 / 00435b30 land_data / 00435c00 cached_land_data の変換を
  float_to_int へ。00435870 land_height は f32 比較のまま変換のみ差替。
  00433c10 lod_level の pos 換算を float_to_int へ。
- src/grid.rs: 004399f0（下書き d08 のコピー、f2i の中身を float_to_int に
  差し替えたのみ。他要素は正典 44689-45259 行と照合済み）。
- src/interior.rs: 0043a040（下書き d11 のコピー、grid 代入の変換のみ差替）。
- src/spawn.rs: 0043be50（変換差替＋生成呼出を正典の14引数形
  (form,0,0,0,pos,angle.z,angle.x,0,0,0,0,0.0,0.0,cell) に修正）。
- src/place.rs: 0043def0（変換差替＋光源/アクターの型キャストを
  (対象,0,元トークン,先トークン,0) の5引数シームに復元＋特殊配置
  0x51/0x33 を (form,pos,angle,cell,world) 全引数呼出に修正）。

## 行ごとの修正内容と根拠

| VA | 修正 | 正典 | バイナリ |
|---|---|---|---|
| 00424020 | f32逐次→x87蓄積（積・和は64bit仮数、格納単一丸め） | f3blk 行8547-8575 | 0x424020- 各成分 fstps 1回 |
| 00432bd0 | dot を x87 蓄積→fstps、sqrt は double 経由 | 行6075-6089 | 0x432be9 fstps、0x432bef で double sqrt wrapper 0xbff9a0 呼出 |
| 00432c00 | dot 同上、inv は x87 除算、成分積は x87 | 行7880-7910 | 0x432c1c fstps、0x432c50 inv fstps、定数 0xdb88e0=1e-6f 実読 |
| 00435870 | `as i32`→float_to_int（比較は f32 のまま） | 行34558-34604 | fistpl 0x435884/0x435897 |
| 00435950 | cell_coords の変換→float_to_int | 行34422-34457 | fistpl 0x435964/0x435977 |
| 00435a50 | 同上 | 行34383-34419 | fistpl 0x435a63/0x435a76 |
| 00435b30 | 同上 | 行38247-38283 | fistpl 0x435b43/0x435b56 |
| 00435c00 | 同上（block 座標にも効く） | 行38286-38337 | fistpl 0x435c15/0x435c28 |
| 00433c10 | pos 換算→float_to_int | 行45260-45307 | fistpl 0x433c54/0x433c7e |
| 0043be50 | 変換＋生成呼出の全引数化 | 行37759-37781 | fistpl 0x43be81/0x43be90 |
| 004399f0 | f2i を float_to_int へ（4箇所） | 行45129-30, 45248-49 | fistpl 0x439ab7/0x439ac6 |
| 0043a040 | grid 代入の変換（2箇所） | 行46182-83 | fistpl 0x43a2c9/0x43a2e2 |
| 0043def0 | 変換＋キャスト5引数化＋特殊配置全引数化 | 行38574-38693 | fistpl 0x43e1ae/0x43e1c4 |

## 弁別テストと実測

- 弁別入力は厳密シミュレーション (Python, Fraction) で探索:
  - dot: (x,y,z) = (0x3d670bbe, 0x37224555, 0x42f4e1a5) で dot が旧形
    0x466a3eec / 正典形 0x466a3eed と 1ulp 差。長さは 0x42f4e1a6 vs 0x42f4e1a7。
  - 行列 d[0]: 弁別6値で旧形 0x532f5f19 / 正典形 0x532f5f18 と 1ulp 差。
  - FloatToInt: tie 群 (1.5→2, 2.5→2, -1.5→-2, -2.5→-2)、負数 -0.6→-1、
    範囲外 3e9→i32::MIN (飽和形は i32::MAX で弁別)、NaN→i32::MIN。
  - セル系: 範囲内では境界調整により最終セルが fistp 形/切捨て形とも
    floor(v/4096) に一致することを 403,993 点の厳密照合で確認 (差 0)。
    観測可能な弁別は (a) 範囲外入力 (3e9 → セル -524288 vs 524287)、
    (b) 00435c00 の block 座標 (127.6 → block 128 vs 0)。テストはこの2形で構成。
    変換値そのもの (例 100.6 → 101 vs 100) は中間トレース要素として異なる。
- 修正形クレート: `cargo test` 実測 27 passed / 0 failed (test-final.log)。
- 旧形スクラッチ (scratch/oldform: 変換を切捨てへ、演算を f32 逐次へ、
  生成/特殊/キャストの引数を旧形へ戻したコピー): 18 tests FAILED /
  9 passed (oldform-test.log)。弁別テスト18件すべてが旧形で失敗し
  修正形で合格することを確認した。残り9件は非弁別の健全性テスト。
- テストは flock 直列化・CARGO_BUILD_JOBS=2・専用 CARGO_TARGET_DIR で実行し、
  終了後に target を削除済み。ログは vv-164/test-final.log と
  vv-164/scratch/oldform-test.log に実読・保存。

## 進捗
- [x] 裏付け（バイナリ md5、正典本文、fistp/fstps の命令列）
- [x] クレート実装（13行すべて、hold なし）
- [x] 弁別テスト＋旧形スクラッチでの失敗確認（18件）
- [x] テスト実測・最終記録

完了 (2026-12-08)。再照合は別 RA レーンが担当する。
