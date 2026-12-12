# VV-153 修正レーン STATUS (f3blk_00600000_o2.cpp VA 0061f8c0, RA-164 演算精度 MISMATCH 修正)

- 開始: 2026-12-08 10:00 JST
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 (一致)
- 作業コピー: ~/workspace/openfallout3/vv-153/crate/ (vv-151 クレートの後継コピー。元ツリー未編集)
- 対象: 1行のみ (0061f8c0, part11)。構造は RA-164 PASS 済みで変更しない。差分は当該関数の演算部分のみ。

## 自前 objdump 演算列 (0x61f8c0 本体, x87)

定数は自前 PE パースで機械照合 (imagebase 0x400000, 全て .rdata):
- 0xdce558 f64 = 20.0 (fileoff 0x9ccf58, bits 0x4034000000000000)
- 0xe03440 f64 = 1280.0 (fileoff 0xa01e40)
- 0xe033d8 f64 = 960.0 (fileoff 0xa01dd8)
- 0xe037e8 f64 = -0.00800000037997961 (fileoff 0xa021e8, bits 0xbf80624de0000000) — widened f32(-0.008) と完全一致を自分で確認 (RA-164 の「f32 と同値」を裏付け)
- 0xdb75d0 f64 = 2.0 (fileoff 0x9b5fd0) / 0xdb38a8 f64 = 1.0 (fileoff 0x9b22a8) / 0xdb7de8 f64 = 0.5 (fileoff 0x9b67e8)

ステップ表 (命令アドレス・幅・格納点):
1. speed 初期化: 0x61fa0e fld1 → 0x61fa10 fstps [speed] (f32 格納)
2. speed 第1段 (g_fc>0 時): 0x61fa36 fildl (device+0x1b50 の符号付き byte を int→double) → 0x61fa3a fdivl qword 20.0 → 0x61fa40 fmuls dword g_f0 → 0x61fa46 faddp g_fc → 0x61fa48 fstps [speed] (狭化は最後の1回のみ)
3. speed 第2段 (g_08>0 時): 0x61fa77 fidivrl (|y|+|x| int / g_08, double) → 0x61fa7b fadds dword g_14 → 0x61fa81 fmuls dword [speed] → 0x61fa85 fstps [speed] (狭化1回)
4. high_x: call f360 → 0x61faad fsubl qword 2.0 → 0x61fab3 fstps (f32 化1回)。low_x も同様 (0x61faf2 fsubl 2.0 → fstps)
5. a: call e250 → 0x61fabc fimull x(int) → 0x61fac0 fdivl qword 1280.0 → 0x61fac6 fmuls dword [speed] → 0x61faca fadds dword v.x → 0x61face fstps (狭化1回)。Min/Max は f32 同士の fcom 選択
6. y 書込: call get_tag(0xfad) → 0x61fb23 fmull qword -0.008… → 0x61fb29 fstps (狭化1回)
7. high_z: call f420 → 0x61fb32 faddl qword 1.0 → fstps。low_z も同様 (0x61fb7f faddl 1.0)
8. b: 0x61fb3c flds v.z → 0x61fb40 fstpl (v.z を double 保持) / call e2a0 → 0x61fb49 fimull y(int) → 0x61fb4d fdivl qword 960.0 → 0x61fb53 fmuls dword [speed] → 0x61fb57 fsubrl qword [v.z double] → 0x61fb5b fstps (狭化1回)
9. display.x: 0x61fbf5 fildl w(int) → fstps (w を f32 化) → flds → 0x61fc03 fstpl (double 保持) / call e250 → 0x61fc0c fdivrl qword [w double] → 0x61fc18 fmuls dword pos.x → 別途 w*0.5 (0x61fc1f fmull qword 0.5) → 0x61fc25 faddp → 0x61fc27 fstps (狭化1回)
10. display.y: 0x61fc2f fmull qword -0.008… → fstps (手順6と同形)
11. display.z: fildl h → fstps (h を f32 化) → h*0.5 を 0x61fc4e fstpl で double 保持、h 本体も 0x61fc52 fstpl / call e2a0 → 0x61fc5b fdivrl qword [h double] → 0x61fc5f fmuls dword pos.z → 0x61fc62 fsubrl qword [h*0.5 double] → 0x61fc66 fstps (狭化1回)

注: x87 内部は 80bit だが、本プロジェクトの既存 PASS 行 (0061ea70/0061f420 等) と同じく f64 をモデルとし、格納点 (fstps/fstpl) を完全一致させる。

## 進捗ログ
- 10:00 開始。RA-164/VV-151 記録確認、md5 一致、後継コピー作成 (Cargo.toml パッケージ名 vv151→vv153 のみ変更)。
- objdump で対象関数の全浮動小数点演算を列挙し上表を作成。定数7件を PE パースで機械照合 (全一致)。
- 弁別入力を Python で探索: 新形 (広幅→1回狭化) と旧形 (f32 逐次丸め) で node.x が 1 ulp、node.z が 4 ulp、display.x が 1 ulp 分かれる入力を確定。
- 実装修正完了: cursor_update の speed 2段・high/low_x/z・a・b・y 書込・display 3成分を全て f64 演算→格納点1回狭化に変更。構造 (ゲート連鎖・呼出順序・seam) は不変。
- 差分範囲を自前 diff で確認: part01–06・part07–10・part12・lib.rs はバイト同一、part11 は cursor_update の演算部分のみ、Cargo.toml はパッケージ名のみ、tests は crate 名追随 (vv151→vv153) ＋弁別テスト1件追加。
- テスト実測 (flock 直列化、CARGO_BUILD_JOBS=2、専用 target、実行後削除): 統合テスト 29 passed / 0 failed (既存28＋新規弁別1)。ログ: ~/workspace/openfallout3/vv-153/test.log。警告は vv-148 由来の既存分のみ。
- 弁別確認: 同じ新規テストを旧形 (vv-151 の part11.rs) に当てると node_pos.0 のビットで失敗 (left 0x43d5c024=旧形 / right 0x43d5c025=新形) することを実測。旧形チェック用コピーは削除済み。
- 注記: バイナリでは device speed は device+0x1b50 の符号付き byte を fild で読む。実装 seam は f32 で受け取るため、整数値が渡る限り (バイナリの実値域) 変換は厳密でトレース一致。
- 台帳フリップなし / PC 未接触 / 鍵素材未接触。完了。
