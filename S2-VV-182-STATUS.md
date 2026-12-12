# S2-VV-182 hold 解決調査ステータス (VV-179 の hold 3行)

## 対象
- 004c9430 (check_item_event), 004da2c0 (check_cell_event), 004d8960 (benchmark_frame)

## 進捗
- [x] バイナリ md5 確認: p12-3-scratch/Fallout3.exe および step2-scratch-ra-n1/Fallout3_ref.exe ともに cca1519163124089e768cfe336c416a5 (brief と一致)
- [x] 被呼出側の所在特定: Check / CheckCellEventDA2 / Stats コンストラクタはすべて同一正典ファイル f3_decomp/src/f3staging/f3blk_004c0000_o2.cpp 内、対象関数の名前空間プリアンブルに存在 (VV-179 の canon 抽出は関数本体のみで、プリアンブルを取りこぼしていた)
  - Check: 同ファイル行 7216 付近 (static __forceinline, f3m_004c9430 名前空間内)
  - CheckCellEventDA2: 行 11656 (static __forceinline)
  - Stats コンストラクタ: 行 21934-21938 付近 `Stats() : a(0x4b0), b(0xc3500), c(0x64), d(0xf), e(0xffffffff), f(8) {}`
- [x] バイナリ逆アセンブルによる独立裏付け (3関数とも完了、dis_*.txt)
- [x] 要素単位比較と最終判定 → **3行とも match** (詳細: vv-182/verdicts.md)

## 最終結果 (2026-12-08)
- 004c9430: **match** — Check (行7215) の kind 6/8/9 木と下書き展開が一致。バイナリ 0x004c9430–0x004c94a8 で裏付け (kind 符号なし比較、0x00454a20 呼出、vtable+0x110)
- 004da2c0: **match** — CheckCellEventDA2 (行11656) の kind 0..5 木と一致。ジャンプテーブル (ファイルオフセット 0xd97a8、LE) で 2/4・3/5 の同節共有まで確認
- 004d8960: **match** — Stats コンストラクタ (行21937) で c=0x64, f=8 を確定。バイナリ即値でも裏付け (c: VA 0x004d8a20 / オフセット 0xd7e20、LE 64 00 00 00; f: VA 0x004d8a38 / オフセット 0xd7e38、LE 08 00 00 00)
- hold 継続 0件、mismatch 0件

台帳フリップなし。実装修正なし。PC 未接触。鍵素材未接触。
