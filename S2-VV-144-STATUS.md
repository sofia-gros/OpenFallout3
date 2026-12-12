# S2-VV-144 STATUS — f3blk_006e0000_o2.cpp MISMATCH 2行修正（006e28b0／006e2b00）

- 開始 2026-12-08 08:58 JST。対象: RA-155 判定 MISMATCH 2行（いずれも f32 格納点の欠落）。後継コピー元: vv-142 の該当クレート（b1＝006e28b0 clock_advance、wv-f6e＝006e2b00 query_unsigned_value_scaled）。

## 自前裏付け（正典＋バイナリ、2026-12-08 実施）
- バイナリ md5 実測一致: cca1519163124089e768cfe336c416a5。
- 正典 f3blk_006e0000_o2.cpp:
  - 006e28b0（42719行〜）: `float h = hour->value + step;`、`do { h -= 24.0; ... } while (h > 24.0f);` — h は float 変数＝初期加算・各減算で f32 格納。
  - 006e2b00（24758行〜）: `float value = ...; value = value * 24.0; value = floor(value);` — 積は float 代入で f32 格納されてから floor。
- 自前逆アセンブル（vv-144/logs/disasm_006e28b0.txt / disasm_006e2b00.txt、objdump）:
  - 006e28b0: step は 0x6e28b9 flds→0x6e28bf fmuls delta→0x6e28c3 fdivl [0xdb3e18]→0x6e28c9 fstps（f32格納、PASS形と一致）。h は 0x6e28cd flds hour→0x6e28d0 fadds step→**0x6e28d4 fstps**（初期加算後の f32 格納）、分岐比較は 0x6e28d8 flds [0xe02598] と格納済み h の fcom。ループ内は 0x6e293e flds h→0x6e2942 fsub st(2)（0x6e2932 fldl [0xdd2740]=24.0 f64）→**0x6e2944 fstps**（各減算後の f32 格納）、条件は格納済み h を再ロードして 24.0f と比較。days_passed は 0x6e29e1 fdivrs step（step/24.0）→fadds→fstps で PASS 形と一致（不変更）。
  - 006e2b00: 0x6e2b17 flds value→0x6e2b1b fmull [0xdd2740]→**0x6e2b21 fstps**（積の f32 格納）→0x6e2b25 flds 再ロード→0x6e2b29 fstpl→0x6e2b2c call floor→0x6e2b31 fstps→切捨て変換（fnstcw/or 0xc00/fistpll）。
  - 定数 LE デコード（自前）: 0xdb3e18=f64 3600.0、0xdd2740=f64 24.0、0xdd2788=f64 12.0、0xe02598=f32 24.0、0xdb99e8=f32 12.0。
- 結論: RA-155 の MISMATCH 2件は両方とも実在を確認。修正形は「h は各格納点で f32 に丸めて保持」「積は f32 格納してから floor」。

## 境界ケース（数値確定済み）
- 006e28b0-A1: hour=24.0、step=2^-21（delta=3600×2^-21、f32厳密）→ 真値 24+2^-21 は 24.0 と次の f32 の間。f32 格納で h=24.0 となり分岐不成立（counter 0・day 不変）。旧形（f64保持）は分岐成立。
- 006e28b0-A2: hour=48.0、step=2^-21 → 初期格納で h=48.0、ループ1回で h=24.0 ちょうど→終了（day+1）。旧形は剰余 24+2^-21 で2回回る（day+2）。
- 006e28b0-A3（健全性）: hour=24.0、step=2^-19（次の f32 ちょうど）→ 両形とも分岐成立、h=2^-19・day+1。
- 006e2b00-B1: value=f32 0x3e555555（0.2083333283662796）→ 積（f64）=4.9999998807907104、f32 格納で 5.0 → floor 5（旧形は 4）。
- 006e2b00-B2: value=f32 0x3f855555（1.0416666269302368）→ 積=24.999999046325684、f32 格納で 25.0 → 25（旧形は 24）。

## 作業
- [x] 正典・バイナリ裏付け
- [x] vv-144/ へ b1・wv-f6e コピー、修正適用
- [x] 境界テスト追加（tests/vv144.rs）
- [x] VM 実測（flock 直列化・専用 CARGO_TARGET_DIR・実行後削除）

## 修正内容（vv-144/、vv-142 との diff は対象2関数＋新規テストファイルのみ）
- 006e28b0（b1/crate/src/m05.rs clock_advance）: h を f32 で保持。初期加算 `(state.hour as f64 + step as f64) as f32`（格納点 0x6e28d4）、ループ内減算 `h = (h as f64 - 24.0) as f32`（格納点 0x6e2944）、末尾 `state.hour = h`。step・days_passed の形は不変更（PASS 確定形）。
- 006e2b00（wv-f6e/crate/src/m02.rs query_unsigned_value_scaled）: `let product = (value as f64 * 24.0) as f32;`（格納点 0x6e2b21）→ `let value = (product as f64).floor();` → `(value as f32) as u32`（従来の末尾は不変更）。

## 実測テスト結果（VM、flock -w 1800 直列化、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、実行後 target 削除済み）
- b1: **54 passed / 0 failed**（trace_expectations 50＋vv142 1＋vv144 3）。ログ: vv-144/logs/test-b1.log
- wv-f6e: **26 passed / 0 failed**（10＋13＋vv144 3）。ログ: vv-144/logs/test-wv-f6e.log
- 弁別確認: 同じ vv144 テストを VV-142 旧形ソースに対して実行すると境界テストだけが落ちる（b1: 2 failed／健全性1 passed、wv-f6e: 2 failed／通常値1 passed）。ログ: vv-144/logs/oldcheck-b1-vv144.log、oldcheck-wvf6e-vv144.log（確認用コピーは削除済み）。
- 注: テスト全緑は一致の証拠ではなく、上記の正典・バイナリ照合が判定根拠。
