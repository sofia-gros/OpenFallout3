# S2-RA-246 STATUS (独立再照合: VV-191 修正73行, f3blk_004e0000_o2.cpp Q2, VA 004e7e00..004ebd80)

- 担当: RA-246（判定者≠実装者 VV-191）。実装者の主張は信用せず、正典本文＋プリアンブルとバイナリで自測。
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 ✓（work/p3/Fallout3.exe）
- 結果: **PASS 72 / MISMATCH 1**（004ea0a0、軽微）
- 作業物: ~/workspace/openfallout3/ra-246/（canon_bodies_mine.txt, canon_compact.txt, fixed_fns.txt, logs/, run_tests.sh）。mutant スクラッチと target は削除済み。成果物ツリーは無変更。

## VV-191 の訂正主張3件への判定
1. **004e9520 カウンタは4件（VV-189 の「3回」は誤り）→ 正しい。** バイナリ自測: 0x4e9562/6e/7a/86 に `add dword [0x10f3174/0x10f3258/0x10f3264/0x10f32ac], ecx`（ecx=1 を 0x4e9557 で設定）の4件、vtable 書換も4段（0xdcdbac→0xdcdf0c→0xdcdfec→0xdce474）。正典プリアンブル（f3blk 行18139-18177）も bhkShape/bhkSphereRepShape/bhkConvexShape の各 ctor ++ と bhkSphereShape 本体の ++ で計4段と一致。修正コードは4カウンタとも +1 で一致。
2. **大域文字列 "Idle"/"SpecialIdle"/"Unequip"（下書き仮置き "Open"/"Close" は誤り）→ 正しい。** 自測（PE セクション経由 VA→file offset 変換＋LE 復号）: DAT_00f5aca0（fileoff 0xb58ea0）→ ptr 0x00de249c（fileoff 0x9e0e9c）= "Idle"、DAT_00f5ace8（0xb58ee8）→ 0x00de2fac（0x9e19ac）= "SpecialIdle"、DAT_00f5b024（0xb59224）→ 0x00dc0920（0x9bf320）= "Unequip"。
3. **004e7e00 は形のみの修正で数値弁別不能 → 形はバイナリどおり（数値主張には依拠しない）。** バイナリ自測: 和は 0x4e7e3e `fstp dword [esp+0x10]` で f32 格納後、0x4e7e46 で倍精度 sqrt（call 0xbff9a0）へ渡り、0x4e7e4b で f32 へ格納。正典プリアンブル（行4763-）の Length() も `sqrt(x*x+y*y+z*z)`（float 和を倍精度へ昇格）。修正コード `((dx*dx+dy*dy+dz*dz) as f64).sqrt() as f32` はこの形と一致。

## 特記自測
- **004eacb0 評価順序**: 正典本文（行16010-16011）GetWorldObject() → SetFlag(false)。バイナリも 0x4eacc3 で world（[eax+0x10]）を読んでから 0x4eacc6 `and word [eax+0xc], 0xffbf`（0x40 クリア）。修正コードは world 取得後に 0x40 クリアで一致。
- **定数**: DAT_00dbe7c0（fileoff 0x9bd1c0）= double 0.1428767293691635（004e9520 の scale 乗算・004e90b0 の scale とも一致）。DAT_00db7260（0x9b5c60）= f32 -3.4028234663852886e+38 = -FLT_MAX（004e8790 の -f32::MAX フォールバック、正典 inline CellValue1295 行15236 とも一致）。DAT_00db3438 は先頭バイト 0 の空文字列（004e9a10）。
- **004e9750**: COPY_REF_TYPES = [0x2b,0x37,0x3b,0x51,0x51,0x57,0x3c,0x63] が正典の a4c0 引数列と完全一致。
- **004ea5c0**: forceinline WriteEnabled（6250 呼出→state&4 で 1 バイト書込→真なら a/c 書込）の順序まで修正コードと一致。

## MISMATCH
- **004ea0a0 write_sequences（軽微）**: 正典は各 sequence に `length=(unsigned char)strlen(name)` のバイト値を書く。修正コードは書込イベントのラベルが `name.len()==2` のときだけ "write_len2"、それ以外は値を持たない "write_len" で、長さバイトの値が seam に運ばれていない（テスト t04 は2文字名で "write_len2" を期待しており、実装がテストに合わせた形跡）。呼出順序・件数・戻り値は一致するが、書かれるバイト値そのものは長さ2以外で検証不能。正典根拠: f3blk 内 FUN_004ea0a0 本文（length=static_cast<unsigned char>(strlen(sequence->name)) を FUN_006db460(&length,1) で書込）。

## 行ごと判定（72 PASS / 1 MISMATCH）
PASS: 004e7e00, 004e7e60, 004e7f30, 004e7fa0, 004e8050, 004e80c0, 004e81f0, 004e8250, 004e8270, 004e82e0, 004e8350, 004e8410, 004e8450, 004e84e0, 004e8530, 004e8570, 004e85e0, 004e8650, 004e8670, 004e86c0, 004e8750, 004e8790, 004e8810, 004e8840, 004e8880, 004e88b0, 004e8980, 004e8a70, 004e8ab0, 004e8ad0, 004e8b90, 004e8bc0, 004e8d40, 004e8d80, 004e8db0, 004e8e10, 004e8e80, 004e8eb0, 004e8ef0, 004e8f50, 004e9000, 004e90b0, 004e9260, 004e92b0, 004e9520, 004e9610, 004e9750, 004e9a10, 004e9a40, 004e9b30, 004e9c50, 004ea010, 004ea1a0, 004ea4e0, 004ea5c0, 004ea720, 004ea7f0, 004ea8c0, 004ea9b0, 004eab00, 004eab90, 004eacb0, 004eae00, 004eaeb0, 004eb2e0, 004eb390, 004eb790, 004eb7f0, 004eb8f0, 004eb9f0, 004ebb30, 004ebd80
MISMATCH: 004ea0a0（上記）

各 PASS は、正典本文（プリアンブル含む）との呼出回数・順序・引数・戻り値の使われ方・再読込点（例: 004ebd80 の FUN_004237e0 2回評価、004e9c50/004eaeb0 の Get3D 2回と GetControllers 再評価、004e8e10 の getter 3回）の一致を確認したもの。符号性・定数が絡む行はバイナリ／.rdata 自測で裏付け。

## テスト再実行（実測、自分のログで確認）
flock + CARGO_BUILD_JOBS=2 + 専用 target（終了後削除）で全7ツリー再実行: e0000 1044, e0000a 1048, e0000b 1104, e0000c 1148, e0000d 1106, e0000e 1174, unbucket 1044 — **合計 7,668 passed / 0 failed**。VV-191 の報告値と完全一致。

## mutant 探査（自前、スクラッチコピーのみ、実施後削除）
- read_acb0 の flag クリアを world 呼出の前へ入替 → tacb0 **FAIL**（順序テストは実効）
- pick_filter_8bc0 の type_check 結果を無視 → t8bc0 **FAIL**
- sphere_shape_new の4番目カウンタ増分を落とす → e9520_sphere **FAIL**
いずれも「正典形へ寄せる変異でテストが落ちる」ことを確認。004e7e00 は形の一致で判定（数値 mutant は弁別不能のため実施せず、VV-191 の主張どおり数値テストに依拠しない）。

## 過去レーン記録への訂正
- VV-189 の 004e9520「++ 3回」は誤り（正: 4カウンタ）— VV-191 の訂正を独立に裏付けた。
- それ以外、今回対象範囲で過去記録への追加訂正なし。
