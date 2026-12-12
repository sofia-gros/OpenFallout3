# RA-215 独立再照合 STATUS — 最終
対象: f3blk_004e0000_o2.cpp 2行 — 004e5c20 normalize_quat / 004fe240 get_water
対象実装: VV-210 最終形 ~/workspace/openfallout3/vv-210/crate
判定者≠実装者。RA-202/VV-210 記録は全て主張として扱い、正典+バイナリ+独立モデルで裏付けた。

## 判定
- **004e5c20: MISMATCH** — 有限値の計算は完全一致を独立検証済みだが、NaN 成分を含む入力で伝播がバイナリ/正典と乖離する (下記差異1件のみ)。
- **004fe240: PASS** — 全要素一致。

## 基礎確認
- バイナリ md5 自ら確認: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe)
- 正典: 004e5c20 = 行44770-44781 (主張通り)、004fe240 = 行26264-26385。プリアンブル確認 (Quat4e5c20 x0/y4/z8/w12、Self m180 @0x180、Water V134・m4c @0x4c、alloc サイズ 0x50 と整合)。

## バイナリトレース (自ら objdump)
- 004e5c20: 積 x*x (0x4e5c31 fmulp) → y*y (0x4e5c35)、和 ((y²+x²)+z²)+w² は全て拡張レジスタ内、f32 丸めは fstps 0x4e5c43 の1回。len は f32 格納後に再ロードし 0 と fucom 比較 (0x4e5c4b-58; NaN は unordered で sqrt 経路)。sqrt ラッパ 0xbff9a0 の実体は 0xbff9dc の fsqrt (引数は f32 由来で倍精度でも正確)。結果は fstps 0x4e5c61 で f32 化→再ロード→fld1/fdivrp (0x4e5c69/6b) で 1/root→fstps 0x4e5c71。成分乗算は x,y,z,w 順、各 fmul+fstps。len==0 経路は inv=0 を格納し全成分を 0 倍。
- 004fe240: [esi+0x180] 非零→0x4fe34f で m180 そのものを返す。生成: alloc 0x50 (pool 0x1090a78, call 0x86b930)、ctor 0x4a6250、m180 格納後 FUN_004553b0 (0x4fe2c4)、0x4a5e20 を (0x40000000,1),(0x400,1),(8,1),(0x10,1),(0x20,1) の順、sprintf_s (call 0x403230、書式 VA 0xdcf7e0)、vtable+0x134 呼出、[eax+0x4c]=esi、戻り値 eax=m180 (全経路 0x4fe346/34f)。
- 書式文字列: fileoff 0x9CE1E0 の実バイト = "PlaceableAutoWater\0" を自ら確認 ✓

## x87 モデル独立検証 (自分の任意精度有理数モデル, ra-215/model.py)
- Ext::mul 4,020 件 / add_nonneg 6,040 件 / to_f32 4,270 件 / quat_len_squared 3,200 件 (ランダム+境界: 中点タイ、subnormal 域 e=-165..-125 全掃引、指数差 0..220、桁落ち・sticky 構成) — 全件 (mant,exp)/ビット完全一致。有限値ではモデル実装は正確 (過去前例の subnormal 境界バグ類は再現せず)。
- xcheck の期待値 200 件は自分のモデルでも 200/200 再導出一致。
- sqrt 二重丸め: 60,000 件ランダムで direct / 経由64 / 経由53 の f32 結果は全一致 → VV-210 の (len as f64).sqrt() as f32 はバイナリの fsqrt+fstps と一致。
- 逆数二重丸め: ランダム 120,000 + 中点近傍の敵対的 199,024 件で round24(1/r) = round24(round64(1/r)) = round24(round53(1/r)) 全一致 → VV-210 の「f32 除算と一致」の主張は正しい。
- PC 感度 (参考計測): len 累積を仮数53ビットで行う変種と64ビット変種は、ランダム 60,000 + 中点誘導 366,655 件で最終 f32 が全一致。本行の判定は 53/64 の区別に依存しない (24ビット逐次丸めは t210 の 1ulp 弁別件で明確に否定される)。

## テスト再実行 (flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済み)
- VV-210 修正形: 自分の再実行で 7 件全合格 (t210 6 + xcheck 1) — 主張通り。
- 自作 mutant (元下書き reatk-b1-e0000 の形を忠実に再現、スクラッチ側のみ): t210 は 5 失敗/1 合格、xcheck 失敗 — VV-210 の弁別性主張と一致。
- 自作特殊値テスト (バイナリトレース由来の期待値): Inf 単独・微小 subnormal は合格、**NaN 系 3 件が失敗** (下記差異の実証)。

## MISMATCH 差異 (004e5c20、修正レーンがそのまま直せる粒度)
- 差異1 (特殊値・NaN 伝播): Ext::from_f32 (vv-210/crate/src/x87.rs) に指数フィールド 0xff の分岐がなく、NaN 成分が有限値 (指数128の数) として扱われ、quat_len_squared は Inf を返し inv=0 になる。そのため NaN 成分を含む入力で、VV-210 は「NaN 位置だけ NaN、他成分は 0」を返す。バイナリ (および正典の C++ 意味論) は len=NaN → fucom unordered → sqrt 経路 → inv=NaN → **全成分が NaN**。実証: q=[1.0, NaN(0x7fc00000), 3.0, 4.0] で VV-210 は [0, NaN, 0, 0]、バイナリは [NaN, NaN, NaN, NaN]。負の NaN (0xffc00000)、Inf+NaN 混在でも同型に乖離。
  修正指示: quat_len_squared (math.rs) で入力成分のいずれかが NaN なら f32::NAN を返す (あるいは normalize_quat 冒頭で NaN を検出して全成分 NaN を返す)。それにより len!=0 → root=NaN → inv=NaN → 全成分 NaN となりバイナリと一致する。Inf 単独は現行でも一致 (to_f32 の飽和で Inf→inv=0、実証済み) なので変更不要だが、明示ガードを置いても結果は同じ。

## 過去レーン記録への訂正 (判定とは別)
- VV-210 STATUS の「0xbff9a3 fstl で倍精度格納し CRT sqrt を呼ぶラッパ」は不正確: 0xbff9a3 は FST QWORD PTR [esp] (ポップなし) で、倍精度コピーは CRT ヘルパの例外/NaN チェック用。実 sqrt はヘルパ 0xbff9bd 内 0xbff9dc の FSQRT (st0 上で実行)。また「0x4e5c6b fdivp」は FDIVRP (逆除算 1/root) が正しい。いずれも VV-210 の数値モデル自体には影響しない (引数は f32 由来で倍精度でも正確、除算意味論はモデル通り)。
- VV-210 の記録は Inf/NaN 伝播に一切触れていない (上記差異が見落とされた原因)。

## 成果物
- 作業: ~/workspace/openfallout3/ra-215/ (model.py, gen_cases.py, sweep.py, ra_cases.rs, scratch-crate/, mutant-crate/, mutant-test.log, mutant-xcheck.log, dis_4e5c20.txt)
- 台帳フリップなし、PC 未接触、鍵素材未接触。
