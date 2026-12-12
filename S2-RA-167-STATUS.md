# RA-167 独立再照合 STATUS (f3blk_00600000_o2.cpp VA 0061f8c0, VV-154 X87エミュレーション形)

- 開始: 2026-12-08 10:27 JST
- 対象: 1行のみ (0061f8c0)。先行レーン (VV-154/RA-166等) の主張は全て未検証の主張として扱い、自前証拠で裏付ける。
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 (一致)

## 進捗
- [x] RA-166 / VV-154 記録の読解、vv-154 part11.rs の X87 実装精読
  - 精読所見: 表現は mant*2^exp (64bit正規化)。mul=u128厳密積+ties-to-even、div=2^64倍の厳密除算+剰余判定 (shift 0/1 両ケースを手で検証し正しい)、to_f32 は normal/subnormal/overflow/符号付きゼロを処理。
  - 要実測の疑義: add/sub の整列窓は [u64;16]=1024bit だが打ち切りガードは Δexp>1088。Δexp が 961..1023 で上位ビット欠落、1024..1088 で index panic の可能性。cursor_update の到達可能範囲 (f32由来の被演算子) では Δexp は高々 ~500 程度と見積もるが、実測で境界を確定する。
- [x] バイナリ演算列・定数の自前照合: objdump 全 FP 命令列が実装の演算列・格納点と1対1対応 (speed1 fild/fdivl 20.0/fmuls/faddp/fstps、speed2 fidivrl/fadds/fmuls/fstps、a fimull/fdivl 1280/fmuls/fadds/fstps、b は v.z を fstpl 保持し fimull/fdivl 960/fmuls/fsubrl/fstps、display.x は w を fstps→fstpl し fdivrl/fmuls/faddp/fstps、display.z は h*0.5 と h を fstpl 保持し fdivrl/fmuls/fsubrl/fstps)。定数は自前 PE パースで全て一致: 20.0 (fileoff 0x9ccf58, bits 0x4034000000000000)、1280.0 (0xa01e40)、960.0 (0xa01dd8)、-0.008… (0xa021e8, bits 0xbf80624de0000000 = f32(-0.008) の widen と一致、実装リテラルとも一致)、2.0 (0x9b5fd0)、1.0 (0x9b22a8)、0.5 (0x9b67e8)。正典テキストの本体も同構造。
- [x] X87 単体検証: part11.rs から X87 ブロックを抽出 (可視性変更のみ、diff で確認) し自前ハーネスで実行。Fraction p=64 独立モデルと突合: ロード 15,007 件・演算 61,048 件 (ランダム通常域/f32由来/構造的 tie/特殊値) は to_f32 の exp=-213 ケースを除き全一致。mul/div/add/sub の丸め・符号付きゼロ・inf/NaN は正しい。
- [x] **決定的な欠陥を発見 (MISMATCH 根拠)**: to_f32 の subnormal 分岐で s = -(exp+149) = 64 のとき `self.mant >> s` (part11.rs:1405) が 64bit 型への 64 シフトになる。s>=65 は早期 return で弾くが s==64 が漏れている。具体的に到達可能: speed 第1段で device speed byte=-49、g1 bits=0x00000001 (2^-149)、g0 bits=0x00000003 (3·2^-149) とすると格納直前の X87 状態が (mant=10145709240540253388, exp=-213) となり、バイナリ (fstps) は 0x00000001 を格納するが、実装は debug ビルドで panic (shift right with overflow, 実測)、release ビルドでは node.x = 0xc7c35100 のゴミ値 (実測)。自分の 602 件フル関数ケース中でも他に2件 (case 451/565) が同じ格納点に到達した (451 は release で偶然一致、565 は speed2 に上書きされるが debug では同じく panic)。
- [x] RA-166 弁別入力の実測: 自分のモデルでも 0xbf27c2b0 を独立に再現し、実クレートのテストで node.x = 0xbf27c2b0 を実測 (VV-154 の修正はこの入力では有効)。
- [x] フル関数モデル照合: 自前生成 602 ケース (ランダム 400 + subnormal 偏重 200 + 弁別 2) の期待値を Fraction p=64 モデルで計算し実クレートと比較: release では s=64 ケース (case1) を除き全一致、debug では case1/451/565 の格納点で panic。
- [x] add/sub 窓の観測 (本行の判定根拠ではない): Δexp 961..1023 で上位ビット欠落の誤結果、1024..1088 で index panic (自前 sweep 4,560 件で実測)。ただし cursor_update 内の被演算子は全て f32 由来/定数/i32 で、到達可能な指数差は最悪経路概算でも ~740 程度に留まり 961 に達しないため、この関数内では到達不能と判断。
- [x] 他段の自前弁別ケース: 段別探索 (整数厳密 p=64/p=53 両モデル、Fraction モデルと 177 件×2 精度で交差検証済み) で a 段 4 件 (17,049 試行)、b 段 4 件 (8,929 試行) の弁別入力を自分で構成し、フル関数へ埋め込んで実クレートで実行 → node/display/dirty 全て p=64 モデル (バイナリ値) と一致、p=53 とは異なることを確認。display.x/z は出力レベルでも 8 件中 4 件で p53 と弁別され p64 と一致。display チェーン単体では 2 分布合計 120 万試行で弁別 0 件 (弁別は主に上流 node 値経由で入ることと整合)、チェーン自体は単体演算検証 + 602 件スイープで担保。speed2 は自前探索 400,000 試行でも弁別 0 件 (VV-154 の未検出と整合)、評価形 (div→add→mul、格納点で 1 回だけ f32 化) はバイナリ (fidivrl→fadds→fmuls→fstps) と同形であることを objdump で確認し、speed2 が有効なケースを含む 602 件スイープで p=64 モデルと全一致。

## 判定: MISMATCH
- 根拠は 1 点で十分かつ決定的: to_f32 の subnormal 分岐で s=64 のケースが漏れ、`self.mant >> 64` (part11.rs:1405) により debug では panic、release では誤ったビットになる。到達可能性は seam の正規入力 (device speed byte=-49、speed グローバル bits 0x00000001 / 0x00000003) で実証済みで、バイナリの格納値 0x00000001 と一致しない。100% ルール (計算トレースの完全一致) では不一致。
- それ以外は全て一致を確認: 演算列・格納点・定数 (自前 objdump/PE パース)、X87 の add/sub/mul/div/ロード/to_f32 (exp=-213 を除く全域で自前モデルと状態レベル全一致、ロード 15,007 件・演算 61,048 件・to_f32 20,250 件)、RA-166 弁別入力での 0xbf27c2b0 (実測)、a/b/display の自前弁別ケース、構造・他行の不変 (diff)。
- 修正の方向 (実装者向けメモ): s==64 の場合を正しく処理する (例: s>=64 をビット単位で場合分けし、mant を 2^64 で割る丸めとして扱う。s==64 では dropped=mant 全体、half=2^63、bits は 0 か 1)。修正後は本レーンの弁別ケース (STATUS 記載の入力) で再照合が必要。
- テスト実測まとめ: 自前ハーネス (抽出 X87) debug/release 両ビルドで実行。実クレート (コピー) では自前テスト: RA-166 弁別 ok / s=64 ケース debug=panic・release=node.x 0xc7c35100≠0x00000001 で FAILED / 段別弁別 8 件 ok / 602 件スイープ release では s=64 の case1 のみ不一致 (debug では case1/451/565 の格納点で panic)。VV-154 既存スイートは 30+1 passed (参考実測、判定根拠にせず)。target は削除済み。
- 台帳フリップなし / PC 未接触 / 鍵素材未接触。作業ファイル: ~/workspace/openfallout3/ra167/ (model.py, gen_cursor.py, stage_fast.py, testcrate/, x87harness/, disasm.txt 他)。
- [x] 構造・他行不変の diff: vv-153→vv-154 で src の差は part11.rs のみ (X87 ブロック挿入 + cursor_update の doc/演算部)、他 src ファイルはバイト同一。Cargo.toml はパッケージ名のみ。
- [x] 既存テストスイート実測: VV-154 既存分は統合 30 passed + ベクタ 1 passed (自分で実行)。判定根拠には使わない。
