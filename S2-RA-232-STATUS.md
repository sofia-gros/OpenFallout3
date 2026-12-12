# S2-RA-232 状態

対象: f3blk_004e0000_o2.cpp 行 004ec800 (check_bounds, 正典221行) — VV-216 修正の独立再照合
開始: 2026-12-08 17:01 JST

## 段階
- [x] バイナリ md5 確認: cca1519163124089e768cfe336c416a5 (主張と一致) 2026-12-08
- [x] 正典本文切り出し: f3blk_004e0000_o2.cpp 行27298–27516 namespace 219行 (@f3マーカー行+末尾で221行ウィンドウと一致)。プリアンブル (math.h/layout_support/fnv_asm_helpers) 確認
- [x] ダウンキャストヘルパ 0x00424d50: null→0、GetRTTI (vtable+8) の base 連鎖 (オフセット+4) を辿り対象 RTTI と一致すれば object、否なら 0 を返すことを逆アセンブルで確認
- [x] D1〜D8・分岐骨格のバイナリ裏付け (dis_004ec800.txt): 下記参照
- [x] 最終形 (vv-216/crate) との要素比較: 下記参照
- [x] 定数の扱い判定: 4アドレス全て .data 仮想範囲内・raw 範囲外 = BSS。初期化子なし。初期点は GetVertex の3成分全上書きで死に格納 (バイナリで確認)
- [x] テスト再実行・mutant 弁別: 下記参照
- [x] 判定記録: **PASS**

## テスト再実行 (RA-232 自身, flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR, 終了後 target 削除済)
- 修正形: 9 passed / 0 failed (test-fixed.log) — VV-216 主張と一致
- 自作 mutant 4種 (ra-232/mutant-m1〜m4, スクラッチコピーのみ) は全て弁別失敗:
  - M1 fill_access 呼出削除 → 3 tests FAILED
  - M2 vertex_count をループ前 snapshot → 4 tests FAILED (vertex_count_is_reread_each_condition 含む)
  - M3 *found=true をロック成功後へ移動 → 1 test FAILED (lock_failure_sets_found_no_unlock_no_node)
  - M4 子の false で即終了せず続行 → 1 test FAILED (child_failure_returns_false_immediately)

## 判定: PASS
最終形 (vv-216/crate の check_bounds) は正典・バイナリの要素トレース (呼出位置・回数・引数・短絡、ロック/アンロック対応、found 書込み位置、符号性) と全要素で一致。D1〜D8 の差異主張はいずれも下書き・正典・バイナリで裏付けられ、修正形で全て解消されている。定数の扱い (BSS RTTI の同一性のみ、初期点の死に格納の非再現) も定義済み経路のトレースに影響しない。

## 訂正 (判定とは別)
- VV-189/VV-192 の verdict 文は FUN_00831730 を「snapshot 化されている呼出」の列挙に含めていたが、下書きには対応する呼出・フィールド自体が存在しない (完全欠落)。VV-216 の D4 (完全欠落・列挙を超える新規差異) が正しい。
- 正典行数の数え方: namespace 本体は 219 行 (ファイル行 27298–27516)。「221行」は @f3 マーカー行と末尾空行を含むウィンドウでの数え方と整合する。

## バイナリ裏付け (0x004ec800)
- skip: object null→チェック無しで続行。非null時は vtable+8 (GetRTTI) を呼び 0x107000c とポインタ比較 (cmp/sete)。skip 時は *found (arg3 の byte) を返して即 ret
- geometry cast: push 0x108f4d4, object で 0x424d50 呼出。非null なら *found=1 を書込み (ロック前)
- data = [geometry+0xb8]。FUN_00831680(1) (push 1) が偽→ unlock 無しで false
- FUN_00831730(&access) を頂点ループ前に 1 回呼出 (D4 の正典位置)
- 頂点ループ: 入口で vertexCount ([data+8], u16) を jbe (符号なし) で 0 比較。ループ末尾で data・vertexCount を再読し movzx→ i と jl (符号付き) 比較 = 条件ごとに再読 (D6)
- 点初期値: 0x108ec68/6c/70 から3成分ロード後、GetVertex 相当 (data + i*stride) が3成分全てを上書き = 死に格納
- 変換 FUN_004bbdf0 (this=[geometry+0x68] world)、Contains は bound vtable+0x8c 呼出。!contains && requireAll→ FUN_008316f0 (unlock) して false。!contains && !requireAll→ 続行
- ループ後 unlock、!requireAll→ false
- node cast: push 0x108f200 で 0x424d50。子ループ: 入口で count ([node+0xa8] u16) を jbe、末尾で再読し jb (符号なし) = 条件ごとに再読 (D8)。children=[node+0xa0]。子の false で即 false。最後に *found

## 下書き (vm-drafts/reatk-b1-e0000c の m09.rs, vv-192 コピーで確認)
- D1 exact_skip: bool snapshot、null ガード概念なし ✓ / D2 geometry: Option<GeomInfo> snapshot ✓ / D3 lock_ok: bool snapshot、lock はログ文字列 ✓
- D4 fill (FUN_00831730) に対応する呼出・フィールドが完全欠落 ✓ (VV-189 列挙を超える新規差異という主張は正しい)
- D5 contains: Vec<bool> snapshot (GetVertex/変換/Contains の頂点ごと呼出なし) ✓ / D6 vertexCount 自体が無く Vec 反復 ✓ / D7 unlock は log.push("unlock") ✓ / D8 children: Option<Vec<..>> snapshot、子数再読なし ✓
- 分岐骨格 (skip時 *found、found をロック前に立てる、!requireAll で false、子の false で即終了、ロック失敗時 unlock 無し、!contains&&!requireAll で続行) は下書きでも一致 ✓

## 最終形との要素比較
- seam 呼出の位置・回数・引数・短絡は正典/バイナリと一致: exact_kind は present 時のみ、geometry_cast/node_cast は位置で無条件、lock(1)、fill_access はロック成功後ループ前 1 回、vertex_count は while 条件で毎評価 (入口+各反復 = バイナリの入口読+末尾再読と回数一致)、get_vertex/transform/contains は頂点ごと、unlock は失敗時1回+ループ後1回 (ロック失敗時は無し)、count は while 条件で毎評価、child は反復ごと、再帰の false で即終了
- 符号性: 頂点ループは i:i32 と u16→i32 で符号付き比較 (バイナリ jl、正典 int vs unsigned short の昇格と一致)。子ループは u32 比較 (バイナリ jb、正典 unsigned int vs unsigned short→unsigned int と一致)
- found 書込み位置: geometry cast 成功直後・ロック前 ✓

## 定数の扱い
- RTTI 3件 (0x107000c/0x108f4d4/0x108f200) と初期点 0x0108ec68 は全て .data の raw 範囲 (〜0x106c800) 外・仮想範囲 (〜0x117b79c) 内 = BSS、ファイル内にバイトなし
- 正典に DAT_0108ec68 の初期化子 (定義) は無く extern 宣言のみ → RA-212 "BSX" 型 (初期化子から値が確定) の可能性なし
- 初期点代入は GetVertex の全成分上書きで死に格納 (バイナリで3成分とも上書きを確認) → 再現しなくても定義済み経路のトレースに影響なし。RTTI は同一性 (ポインタ等値/連鎖一致) のみが意味を持つため seam の bool/Option 化で問題なし

