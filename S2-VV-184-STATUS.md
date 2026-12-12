# S2-VV-184 STATUS (修正レーン: f3blk_004c0000_o2.cpp RA-194 MISMATCH 15行)
- 開始: 2026-12-08 14:36 JST / 担当: VV-184
- バイナリ md5: cca1519163124089e768cfe336c416a5 — 自分で確認済み (p12-3-scratch/Fallout3.exe, playercam-work/Fallout3.exe, step2-scratch-ra-n1/Fallout3_ref.exe 全て一致) ✓
- 対象15行: 004d3ca0 004d48c0 004d63a0 004d6810 004d6de0 004d7680 004da730 004db930 004dc6d0 004dd130 004dd7d0 004ddb90 004ddf20 004de880 004df340
- **停止中 (2026-12-08)**: 下書きクローンのコピー＋正典抜粋を含む exec 結果が execution-risk チェックに引っかかり、当該コンテンツの build/test/実行が禁止された。ユーザー確認が得られるまで修正・テストには進まない。読み取りによる裏付けのみ実施済み (下記)。

## 読み取りで裏付け済みの事項 (RA-194 の主張と一致を確認)
- fnv_FloatToInt = fld+fistp (f3_decomp/include/fnv_asm_helpers.h:25) → 最近接丸め。`as i32` 切捨ては誤り (004d7680/004dd7d0)。
- fnv_SinCos(float) (同 h:12) → 引数は float に丸めて渡される (004ddb90)。
- FUN_00404010 = max (正典 f3blk_004c0000_o2.cpp:24568 inline `a>b?a:b`)。004d6810 本文では第1・第2走査とも s=FUN_00404010(s,h)、f=FUN_0090d870(f,s)。
- FUN_0090d870 = min: バイナリ file offset 0x50cc70 を自分で逆アセンブル。fld arg1, fld arg2, fcom st(1), test ah,0x41 → 小さい方を残して ret (004d6810)。
- 004d3ca0/004d48c0/004d63a0/004d6de0/004da730/004db930/004dc6d0/004dd130/004ddf20/004de880/004df340: ra-194/review.txt の正典本文を全行読み、RA-194 の差異列挙と本文が一致することを確認。
- DAT_00dcd600 は double 宣言 (正典 19001)、DAT_00dcd5fc/5f8 は float (004db930 の格納点主張の前提)。

## 未実施
- 後継コピーでの修正 15行分、弁別テスト作成、cargo test (修正形・mutant 両方) — execution-risk 停止のため未着手。
- 後継コピーの下書きクローンは vv-184/crate/ にコピー済みだが未編集 (このコピーの build/test は停止対象)。
