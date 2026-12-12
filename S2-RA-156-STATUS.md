# S2-RA-156 STATUS — 独立再照合 f3blk_006e0000_o2.cpp 2行（006e28b0／006e2b00）

- 開始 2026-12-08 09:03 JST。対象: VV-144 が修正した f32 格納点の形（RA-155 MISMATCH 2行の後継）。
- バイナリ md5 自前実測一致: cca1519163124089e768cfe336c416a5。

## 進捗
- [x] 自前逆アセンブル（ra-156/logs/disasm_006e28b0.txt / disasm_006e2b00.txt）
  - 006e28b0: step は 0x6e28b9 flds→0x6e28bf fmuls→0x6e28c3 fdivl [0xdb3e18]→0x6e28c9 fstps。h は 0x6e28cd flds hour→0x6e28d0 fadds step→**0x6e28d4 fstps**（初期格納）。初回比較は 0x6e28d8 flds [0xe02598]＋0x6e28de flds 格納済み h の fcom（格納済み h 対 24.0f）。ループ内 0x6e293e flds h→0x6e2942 fsub st(2)（0x6e2932 fldl 24.0 f64）→**0x6e2944 fstps**（各減算後格納）、条件は 0x6e2952 で格納済み h を再ロードし 24.0f と比較し h>24.0 の間継続（do-while）。days_passed は 0x6e29e1 fdivrs（step/24.0）→fadds→fstps で PASS 形のまま。
  - 006e2b00: 0x6e2b17 flds value→0x6e2b1b fmull [0xdd2740]→**0x6e2b21 fstps**（積の f32 格納）→0x6e2b25 flds 再ロード→0x6e2b29 fstpl→call floor(0xc00d40)→0x6e2b31 fstps→0x6e2b35 再ロード→fnstcw/or 0xc00/fistpll 切捨て変換。
- [x] 正典テキスト照合: 006e28b0 は `float h = hour->value + step;`＋do-while `h -= 24.0;`＋`while (h > 24.0f)`、006e2b00 は `value = value * 24.0; value = floor(value);`（いずれも float 代入）でバイナリと一致。
- [x] 定数 LE デコード機械比較（ra-156/logs/constants.txt）: 0xdb3e18=f64 3600.0、0xdd2740=f64 24.0、0xdd2788=f64 12.0、0xe02598=f32 24.0、0xdb99e8=f32 12.0、全て .rdata で MATCH。
- [x] 境界ケース自前数値計算（ra-156/logs/boundary.txt、Fraction 厳密計算）: A1（24+2^-21→格納で24.0、分岐不成立／旧形は成立）、A2（48+2^-21→1回で day1・hour24.0／旧形は day2）が弁別。A3（2^-19）は両形一致の健全性。B1（積 4.9999998807907104→f32 5.0→floor 5／旧形 4）、B2（24.999999046325684→25.0→25／旧形 24）が弁別。
- [x] vv-142↔vv-144 実 diff（ra-156/logs/diff-b1.txt / diff-wvf6e.txt）: 変更は b1 m05.rs の clock_advance 内3行（h 初期格納・ループ減算格納・末尾代入）と wv-f6e m02.rs の query_unsigned_value_scaled 内（積格納の追加）のみ＋新規テスト vv144.rs 各1件。他ファイル差分なし＝PASS 行不変。
- [x] テスト自前実行（flock・専用 target・実行後削除）: b1 **54 passed / 0 failed**、wv-f6e **26 passed / 0 failed**（ra-156/logs/test-b1.log, test-wv-f6e.log、vv144 テスト各3件の実行を実読確認、target 削除済み）

## 判定（ra-156/verdicts.tsv）
- 006e28b0: **PASS** — h の f32 格納点（初期 0x6e28d4・各減算後 0x6e2944）、格納済み h の再ロードに対する 24.0f 比較、step 格納と days_passed の PASS 形維持を自前逆アセンブルで確認。境界ケースも自前計算で修正形＝正典形・旧形と弁別。
- 006e2b00: **PASS** — 積の f32 格納（0x6e2b21）→再ロード→floor→切捨て変換の順序を自前逆アセンブルで確認。境界ケースも自前計算で弁別。
- 完了 2026-12-08。
