# S2-VV-188 修正ステータス (f3blk_004c0000_o2.cpp / 004cd700 / RA-198 MISMATCH 1行)

## 開始 (2026-12-08 15:13 JST)
- 判定/修正者 VV-188: RA-198 の指摘は主張として扱い、自分で正典・バイナリで裏付けてから修正する。
- 対象1行: 004cd700 (scale_colour が alpha を scale しない、という主張)
- 作業コピー: ~/workspace/openfallout3/vv-188/crate (vv-186/crate から後継コピーを作る。vv-186 と元の下書きツリーは無編集)
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。
- [ ] バイナリ md5 確認
- [ ] 正典 FUN_004c3830 + バイナリ 0x4c3830 / 0x4c37e0 確認
- [ ] scale_colour 影響範囲確認
- [ ] 修正 (c04.rs 1行のみ見立て)
- [ ] テスト (修正形 + mutant、実ログ計数)

## 裏付け (2026-12-08、自分で確認)
- バイナリ md5: ~/workspace/openfallout3/work/p3/Fallout3.exe = cca1519163124089e768cfe336c416a5 ✓ (期待値と一致)
- 正典プリアンブル (f3_decomp/src/f3staging/f3blk_004c0000_o2.cpp):
  - 004cd700 プリアンブル内 (31719行付近): Color::operator*=(s) { r*=s; g*=s; b*=s; a*=s; } 全4要素。FUN_004c3830 は result=v; result*=s; で全4要素 scale。
  - 独立プリアンブル (7757行付近): Vec4 operator*=(s) { x*=s; y*=s; z*=s; w*=s; }、FUN_004c3830 は r=v; r*=s;
  - FUN_004c37e0 (9377行付近および cd700 プリアンブル内): result の x,y,z,w 全てに scale 乗算 (a = scale * result.a を含む)。
  - 004cd700 本体 chain: FUN_004c3830(...).add(FUN_004c3830(...)).FUN_004c37e0(...).add(FUN_004c3830(...)) の4ケース — 現行 Rust chain の項順序・fx/fy と一致 (変更禁止部)。
- バイナリ (objdump、自分で逆アセンブル):
  - 0x4c3830: 0x4c384e- fld/fmul で [eax], [eax+4], [eax+8] を乗算し、0x4c386c `fmul DWORD PTR [eax+0xc]` で第4要素も乗算、0x4c386f fstp [eax+0xc]。
  - 0x4c37e0: 同様に 0x4c3818 `fmul DWORD PTR [eax+0xc]` で第4要素も乗算。
  - → 正典とバイナリは一致し、alpha を含む全4要素 scale が正典形。RA-198 の指摘は正しい。
- 現形: vv-186 c04.rs:161 scale_colour = [c0*k, c1*k, c2*k, c3] (alpha 無scale) — 差異を確認。
- 影響範囲: scale_colour は全6クローン横断 grep で reatk-b1-4c0000c の c04.rs のみに存在し、呼出は同ファイル blend_vertex_colours 内 chain の3箇所 (a 項・b 項・c 項) のみ。他の行・他のクローンはこのヘルパを使わない (b127 の同等ヘルパは別実装で既に全4要素 scale しており無関係・変更対象外)。よって修正の影響は 004cd700 の出力 alpha のみに閉じる。
- [x] バイナリ md5 / [x] 正典+バイナリ確認 / [x] 影響範囲確認

## 修正 (2026-12-08)
- 後継コピー ~/workspace/openfallout3/vv-188/crate を vv-186/crate から作成 (vv-186・下書きツリーは無編集)。
- 変更は2ファイルのみ (diff -rq で全ツリー確認):
  1. reatk-b1-4c0000c/.../c04.rs: scale_colour を [c[0]*k, c[1]*k, c[2]*k, c[3]*k] に修正 (1行) + 直上の doc コメントの誤記 (alpha untouched) を all four channels (alpha included) に訂正。
  2. 同クローン tests/reatk_b1_4c0000c_trace_expectations.rs: 弁別テスト vv188_cd700_alpha_is_scaled を追加。
- chain の項順序・fx/fy・中間の全要素 scale 部は無変更。RA-198 PASS 27行の所在ファイルは無変更。

## テスト実測 (自分で実行、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 修正形 (vv-188/crate/reatk-b1-4c0000c、cargo test -p fo3_gamebryo_core): 1,032 passed / 0 failed (lib 1,013 + trace 19 = 従来18+新規1)。ログ: ~/workspace/openfallout3/vv-188/test-reatk-b1-4c0000c.log
- mutant (scratch/mutant-c コピーでのみ scale_colour を旧形 [.., c[3]] に戻し、新規テストのみ実行): 0 passed / 1 failed — left [2.0,4.0,6.0,4.0] vs right [2.0,4.0,6.0,8.0] で alpha の弁別性を確認。成果物ツリーには mutant 未適用 (diff で修正形を確認済)。ログ: ~/workspace/openfallout3/vv-188/test-mutant.log
- 他5クローンは vv-186 から無変更のため再実行なし (RA-198 が全6クローン 6,327 passed を実測済)。

## 最終結果
- 004cd700: RA-198 の指摘は正典・バイナリで裏付けられ、修正済み (scale_colour の alpha scale、1行)。
- 影響範囲: 004cd700 の出力 alpha のみ。他の行は同じヘルパを使わない。
- 台帳フリップなし。PC 未接触。鍵素材未接触。再照合は別 RA レーン担当。
