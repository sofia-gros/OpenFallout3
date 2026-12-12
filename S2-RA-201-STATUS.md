# S2-RA-201 独立再照合ステータス (f3blk_004c0000_o2.cpp / 004cd700 / VV-188 修正形)

## 開始 (2026-12-08 15:16 JST)
- 判定者 RA-201: 実装者 VV-188 とも前任再照合者 RA-198 とも別人。前任記録は全て主張として扱う。
- 対象1行: 004cd700。対象成果物: ~/workspace/openfallout3/vv-188/crate (reatk-b1-4c0000c の c04.rs)
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。作業は ~/workspace/openfallout3/ra-201/ 配下。
- [x] バイナリ md5 確認: ~/workspace/openfallout3/work/p3/Fallout3.exe = cca1519163124089e768cfe336c416a5 ✓ (自分で md5sum)
- [x] 正典本文読解 (f3_decomp/src/f3staging/f3blk_004c0000_o2.cpp):
  - 004cd700 プリアンブル (31684-31723行): Color{r,g,b,a}、operator*= は r,g,b,a 全4要素 scale。FUN_004c3830 = result=v; result*=s (全4要素)。FUN_004c37e0 は r,g,b,a 全てに scale 乗算 (a = scale * result.a 含む)。FUN_004c3790 は += 全4要素。
  - 独立プリアンブルも同旨: 7760行 Vec4 operator*= は x,y,z,w 全要素、9383-9389行 FUN_004c37e0 は w 含む全要素。
  - 004cd700 本体 (31759-31783行): fx=fmod(x,128)*0.0078125、fy=fmod(y,128)*0.0078125、c0/c1/c2 = FUN_004cb000(index18, vertex40/44/48)。4ケースの chain は下記要素比較表の通り。
- [x] バイナリ逆アセンブル (自分で objdump):
  - 0x4c3830: 4要素コピー後、[eax] (0x4c384e-)、[eax+4] (0x4c385e fmul)、[eax+8] (0x4c3864/3867)、[eax+0xc] を 0x4c386c `fmul DWORD PTR [eax+0xc]` → 0x4c386f fstp で乗算。全4要素 scale ✓ 正典と一致。
  - 0x4c37e0: 同型で第4要素は 0x4c3818 `fmul DWORD PTR [eax+0xc]` → 0x4c381b fstp。全4要素 scale ✓。
  - 0x4cd700 本体: 0x4cd71c call 0x4cb4f0 (locate)、fmod thunk 0xc0345a ×2 (fx/fy)、0x4cb000 ×3 (色取得)、各ケースで 0x4c3830/0x4c3790/0x4c37e0 の chain 呼出列 — 正典 chain 構造と一致。
- [x] 修正形 c04.rs 要素単位比較 (vv-188/crate/reatk-b1-4c0000c/.../c04.rs):
  - scale_colour (161行): [c0*k, c1*k, c2*k, c3*k] — 全4要素 ✓ (旧形は c[3] 無scale)
  - chain (184-188行): inner = add(scale(a,fa), scale(b,fb)); scaled = inner * g_outer (4要素とも明示乗算 = FUN_004c37e0 相当); out = add(scaled, scale(c,g_c))。
  - alpha 出力式: out.a = (fa*A.a + fb*B.a)*g_outer + g_c*C.a — 正典 ((fa*A.a + fb*B.a)*g_outer + g_c*C.a) と要素単位で完全一致。他3チャネルも同型で一致。
  - 4ケース項順序 (189-194行 vs 正典 31775-31781行): (F,F)=chain(c1,c0,c2,1-fx,fx,1-fy,fy) ✓ / (F,T)=chain(c0,c2,c1,1-fx,fx,fy,1-fy) ✓ / (T,F)=chain(c0,c1,c2,1-fx,fx,1-fy,fy) ✓ / (T,T)=chain(c2,c0,c1,1-fx,fx,fy,1-fy) ✓。fx/fy 定義 (179-180行: pos%128 * 0.0078125) も正典 fmod 形と一致。中間の scale 部・項順序・fx/fy は vv-186 から不変 (下記 diff)。
- [x] diff + 影響範囲 grep (自分で実行):
  - diff -rq vv-186/crate vs vv-188/crate: 変更は2ファイルのみ (reatk-b1-4c0000c の c04.rs + 同クローン tests/reatk_b1_4c0000c_trace_expectations.rs)。他5クローン無変更。
  - c04.rs の diff: scale_colour の1行 ([.., c[3]] → [.., c[3]*k]) + 直上 doc コメント2行の訂正 (alpha untouched → all four channels (alpha included)) のみ。他の行は一切不変。
  - テスト diff: 末尾への vv188_cd700_alpha_is_scaled 追加のみ (既存テスト無変更)。テストの期待値を手計算で検証: scale_colour([1,2,3,4],2)=[2,4,6,8] (旧形なら alpha=4 で失敗)、blend (fx=fy=0.5, (F,F)) の alpha = ((4*0.5+2*0.5)*0.5)+8*0.5 = 5.5 (旧形なら 11.0) — chain 全体でも弁別的。
  - grep scale_colour (vv-188 全クローン): 定義・呼出は reatk-b1-4c0000c の c04.rs のみ (定義161行、呼出は chain 内 185行×2 + 187行×1 = 3箇所) + そのテスト。他の行・他のクローンはこのヘルパを使わない ✓。blend_vertex_colours も同ファイル+テストのみ。
  - mutant は vv-188/scratch/mutant-c 内のみ旧形に戻っており、成果物ツリー (crate/) は修正形であることを grep で確認。
- [x] テスト実行 (自分で実行、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済):
  - 修正形 (vv-188/crate/reatk-b1-4c0000c、cargo test -p fo3_gamebryo_core): **1,032 passed / 0 failed** (lib 1,013 + trace 19 + doc 0)。新規テスト vv188_cd700_alpha_is_scaled は ok。ログ: ~/workspace/openfallout3/ra-201/test-fixed.log。VV-188 の主張値と一致。
  - mutant (ra-201 内に自分のコピーを作り scale_colour を旧形 [.., c[3]] に戻して新規テストのみ実行): **0 passed / 1 failed**、left [2.0,4.0,6.0,4.0] vs right [2.0,4.0,6.0,8.0] — alpha 弁別性を自分でも確認。ログ: ~/workspace/openfallout3/ra-201/test-mutant.log。コピーと target は削除済。
  - 注記: テスト全緑は判定根拠ではない。判定は下記の要素トレースに基づく。

## 判定 (2026-12-08)
- **004cd700: PASS** (VV-188 修正形は正典・バイナリと要素単位で一致)
- 根拠:
  1. 正典 (f3blk_004c0000_o2.cpp 31684-31723行): Color::operator*= は r,g,b,a 全4要素を scale し、FUN_004c3830 はそれを使う。FUN_004c37e0 (31709-31716行) も a を含む全要素 scale。FUN_004c3790 は全要素加算。
  2. バイナリ (md5 cca1519163124089e768cfe336c416a5、自分で確認): 0x4c3830 は 0x4c386c `fmul [eax+0xc]` で第4要素まで乗算、0x4c37e0 も 0x4c3818 `fmul [eax+0xc]`。正典とバイナリは一致 (食い違いなし)。
  3. 修正形 scale_colour は [c0*k, c1*k, c2*k, c3*k] で上記と一致し、chain 全体の alpha 出力は正典の ((fa*A.a + fb*B.a)*g_outer + g_c*C.a) と完全一致。他3チャネル、項順序 (4ケース)、fx/fy、中間の全要素 scale 部も一致し、vv-186 から不変であることを diff で確認。
  4. 変更範囲: c04.rs の1行 + doc コメント訂正 + 弁別テスト1件の追加のみ (diff -rq で全ツリー確認)。scale_colour の影響は 004cd700 の出力に閉じ、他の行・クローンは使わない (grep で確認)。
- 台帳フリップなし。PC 未接触。鍵素材未接触。
