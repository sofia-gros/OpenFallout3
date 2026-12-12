# RA-166 独立再照合 STATUS (f3blk_00600000_o2.cpp VA 0061f8c0, VV-153 演算精度修正形)

- 開始: 2026-12-08 10:07 JST / 完了: 同日
- 対象: 1行のみ (0061f8c0)。先行レーン (VV-153/RA-164) の主張は全て未検証の主張として扱い、自前証拠で裏付けた。
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 (一致)
- **判定: MISMATCH** — speed 第1段で、f64 モデルが x87 (80bit) と異なる f32 格納値になる弁別入力を具体的に確定した (下記)。他の全ステップの演算列・定数・格納点は1対1対応を確認したが、100%ルールでは1件の弁別で不一致。

## 判定根拠: 弁別入力 (speed 第1段)

バイナリ列 (自前 objdump): 0x61fa36 fildl (device+0x1b50 の符号付き byte) → 0x61fa3a fdivl qword 20.0 → 0x61fa40 fmuls dword DAT_011795f0 → 0x61fa46 faddp DAT_011795fc → 0x61fa48 fstps [speed] (狭化1回)。
実装: `speed = ((device_speed as f64 / 20.0) * speed_globals.1 as f64 + speed_globals.0 as f64) as f32`。

入力:
- device speed byte = -49 (seam f32 -49.0、厳密)
- DAT_011795fc (speed_globals.0) = f32 bits 0x3e2ff028 (= 1441285/2^23 ≈ 0.17182)
- DAT_011795f0 (speed_globals.1) = f32 bits 0x3eacda64 (= 2832025/2^23 ≈ 0.33760)
- x||y ≠ 0 で第1段が実行されること (第1段の格納時点で既に異なる)

結果:
- 厳密値 (中間丸めなし) = -21988705/2^25 = ちょうど隣接 f32 2値の中点 (tie)。
- x87 80bit 列: 中間値は各段とも 64bit 仮数で厳密にこの tie に一致 (Fraction による p=64 丸めシミュレーションで中間差分ゼロを確認) → fstps は ties-to-even で **0xbf27c2b0** (-0.6553144454956055)。
- f64 列 (実装形): 中間値が tie より 2^-53 だけ下 (-1/9007199254740992 の差) → **0xbf27c2b1** (-0.6553145051002502)。1 ulp 不一致。
- 裏付けは3方法で一致: (1) Fraction 精密シミュレーション (p=64 vs p=53)、(2) 実ハードウェア 80bit 演算 (numpy longdouble、バイト列から Fraction 復元＋f32 へ直接変換で 0xbf27c2b0)、(3) 実装そのものの実行 (下記テストで impl 出力 = 0xbf27c2b1 を実測)。
- 頻度: ランダム探索 (f32 グローバル広域) で speed 第1段は 40,000 試行中 16 件弁別 (他の段は同試行数で 0 件)。/20.0 の 1/5 がグローバル仮数の因数5と打ち消し合い、厳密値が f32 中点に落ちる構造が原因。初期 .data 値のグローバル＋全 byte では弁別なし (確認済み) だが、当該グローバルは実行時に設定される f32 であり、正典・seam の値域内にこの入力は含まれる。

## 一致を確認した部分 (自前証拠)

- 定数 (自前 PE パース、VA→fileoff→LE デコード): 20.0 = 0xdce558/fileoff 0x9ccf58/bits 0x4034000000000000、1280.0 = 0xe03440/0xa01e40、960.0 = 0xe033d8/0xa01dd8、-0.008… = 0xe037e8/0xa021e8/bits 0xbf80624de0000000 (f32(-0.008) の widen と完全一致を自分で確認、実装リテラル -0.008000000379979610443115234375 とも Fraction で完全一致)、2.0 = 0xdb75d0/0x9b5fd0、1.0 = 0xdb38a8/0x9b22a8、0.5 = 0xdb7de8/0x9b67e8。scale フォールバック f32 定数 1280.0 (0xe03448) / 960.0 (0xe03784) も確認。
- 演算列ステップ対応 (自前 objdump の全 FP 命令列挙と実装を対照): speed 初期化 fld1→fstps、speed 第2段 fidivrl (0x61fa77)→fadds→fmuls [speed]→fstps 1回、high_x/low_x fsubl 2.0→fstps、a は fimull x→fdivl 1280.0→fmuls speed→fadds v.x→fstps 1回 (0x61fabc–0x61face)、y書込 fmull -0.008…→fstps、high_z/low_z faddl 1.0→fstps、b は v.z を fstpl で double 保持 (0x61fb40) し fimull y→fdivl 960.0→fmuls speed→fsubrl→fstps 1回、display.x は w を fstps (f32化)→fstpl (double保持) し fdivrl→fmuls pos.x→別途 w*0.5 (fmull)→faddp→fstps 1回、display.z は h*0.5 を fstpl 保持・h 本体も fstpl、fdivrl→fmuls pos.z→fsubrl→fstps 1回。実装の式の結合順序・被演算子順序は全てバイナリと一致。
- scale 関数 4本 (0x61e250/0x61e2a0/0x61f360/0x61f420) を自前 objdump: 全て fstps→flds で終わり ST0 返却値は f32 値そのもの。seam の f32 返却は厳密で、呼出側の widen はバイナリと一致。
- y / display.y の tag×(-0.008…) は f32×f32(widened) の積で仮数 48bit 以内 → f64 でも 80bit でも厳密、弁別不能 (ランダム探索でも 0 件)。high/low の ±2.0/1.0 も scale 値域では厳密。
- device speed seam 注記: バイナリは movsbl (0x61fa2b) で符号付き byte -128..127 を読み fild する。seam が f32 で受けても、その値域の整数は f32→f64 変換が厳密。注記自体は正しい (ただし本件の不一致は変換ではなく f64 中間丸めが原因)。
- 構造差分 (自前 diff): vv-151→vv-153 で異なるのは Cargo.toml/Cargo.lock のパッケージ名、tests のファイル名と弁別テスト追加、src/part11.rs の cursor_update 演算部と注記コメントのみ。他 part・lib.rs はバイト同一。ゲート連鎖・TLS guard・呼出順序・y書込・node update は不変。

## テスト実測 (自分で実行、判定根拠とは別)

- VV-153 既存スイート: flock 直列化・CARGO_BUILD_JOBS=2・専用 CARGO_TARGET_DIR で実行 → 統合テスト 29 passed / 0 failed (単体0・doctest0)。実行後 target 削除済み。
- 自前弁別テスト (ra166/testcrate にコピーし追加、実行後削除): 上記入力で node.x (= speed がそのまま出る形) のビットを assert → **FAILED, left 3207054001 (0xbf27c2b1 = 実装値) / right 3207054000 (0xbf27c2b0 = バイナリ値)**。実装が f64 側の値を出すことを実測で確認。
- 作業ファイル: ~/workspace/openfallout3/ra166/discrim.py (Fraction 精密シミュレーション＋ランダム探索)、search2.py (longdouble 探索)。
- 台帳フリップなし / PC 未接触 / 鍵素材未接触。
