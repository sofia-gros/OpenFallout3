# RA-168 独立再照合 STATUS (f3blk_00600000_o2.cpp VA 0061f8c0, VV-155 to_f32 修正形)

- 開始: 2026-12-08 10:57 JST
- 対象: 1行のみ (0061f8c0)。先行レーン (VV-151〜155, RA-164/166/167) の主張は全て未検証の主張として扱い、自前証拠で裏付ける。
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 (一致)

## 進捗
- [x] RA-167 / VV-155 記録の読解
- [x] diff 範囲の自前確認 (第1報): vv-154→vv-155 の src 差分は part11.rs のみ、その中も to_f32 subnormal 分岐 (u128 一様形への書き換え) + cfg(test) テストモジュール追加のみ。他 src ファイルは差分なし (diff -rq / diff -u で実測)。
- [x] to_f32 全文・cursor_update 精読、正典テキスト照合: 正典 FUN_0061f8c0 本体 (f3_decomp/src/f3staging/f3blk_00600000_o2.cpp:10276-) を自分で読み、演算列・格納点・定数・分岐構造が実装と同形であることを確認。
- [x] バイナリ演算列・定数の自前照合: 自分で objdump (0x61f8c0-0x61fc80) → speed1 fild/fdivl 20.0/fmuls/faddp/fstps、speed2 fidivrl/fadds/fmuls/fstps、a fimull/fdivl 1280/fmuls/fadds/fstps、b v.z を fstpl 保持し fimull/fdivl 960/fmuls/fsubrl/fstps、display.x w を fstps→fstpl し fdivrl/fmuls/fmull 0.5/faddp/fstps、display.z h*0.5 と h を fstpl 保持し fdivrl/fmuls/fsubrl/fstps、という実装と1対1の列を確認。自前 PE パース + LE 読みで定数全一致: 20.0 (fileoff 0x9ccf58, bits 0x4034000000000000)、1280.0 (0xa01e40)、960.0 (0xa01dd8)、2.0 (0x9b5fd0)、1.0 (0x9b22a8)、0.5 (0x9b67e8)、-0.008… (0xa021e8, bits 0xbf80624de0000000 = f32(-0.008) の widen、実装リテラルとも一致)。
- [x] 自前厳密モデル (ra168/model.py、Fraction による p=64 丸め + f32 格納丸め) の健全性: 到達入力で中間状態 (mant=10145709240540253388, exp=-213) と格納値 0x00000001 を独立に再現。RA-166 弁別入力でも p64 モデル 0xbf27c2b0 / p53 モデル 0xbf27c2b1 を独立に再現。
- [x] to_f32 分岐表の自前生成: 12,090 状態 (s=30..78 の構造パターン: 正確な tie (kept 偶/奇)・tie+sticky・tie 直下・全1・最小正規化仮数・両符号、通常分岐 top=-128..131 の tie 系、ランダム 4,000、s=64 到達状態近傍) を自前モデルで生成済み (ra168/table.rs)。クレート突合はテスト実行で実施。
- [x] to_f32 分岐表のクレート突合: 自前生成 12,090 状態 (s=30..78 の tie 系構造パターン×両符号、通常分岐 top=-128..131、ランダム 4,000、s=64 到達状態近傍、ゼロ) を実クレートの to_f32 と突合 → debug/release とも全一致 (自前テスト ra168_to_f32_table、lib 単体 3 passed に含む)。実装者の 21,137/1,137 テーブルは不使用。
- [x] RA-167 到達入力の実測: フル関数ケースとして自前スイープの先頭に含め、debug/release とも panic なし、node.x = 0x00000001 を実測 (モデルでも中間状態 mant=10145709240540253388/exp=-213 と格納値を独立再現)。
- [x] RA-166 弁別入力の実測: 同ケースで node.x = 0xbf27c2b0 (モデル p64) を実測、p53 モデルは 0xbf27c2b1 で弁別成立。
- [x] フル関数自前スイープ: 自前生成 702 件中、非有限中間値 (inf 格納) を含み有理数モデルの範囲外の 146 件を除外した 556 件で、node/owner/display/dirty 全出力を自前 p64 モデルと突合 → debug/release とも全一致。
- [x] 段別弁別探索 (自前、p64 vs p53 両モデル): a 段は 1,804 試行で 4 件の弁別入力を自分で構成し実クレートで p64 値と一致 (node.x + 下流 display.x で弁別)。b 段 60,000 試行・display チェーン 60,000 試行・speed2 段 120,000 試行では弁別 0 件 (RA-167 の speed2/display 単体 0 件と整合)。b/display/speed2 のトレース一致は、自分の objdump による演算列の1対1対応 + 556 件スイープ (ランダムな y/e2a0/v.z/speed/screen で node.z・display 全出力が p64 モデルと全一致) で担保。
- [x] 差分範囲の自前確認: vv-154→vv-155 の差分は src では part11.rs のみ、その中も to_f32 subnormal 分岐 (u128 一様形) + cfg(test) テストモジュール追加のみ。Cargo.toml/Cargo.lock はパッケージ名のみ、tests はファイル名 + s64 回帰テスト追加のみ。他の PASS 確定行・他 src ファイルは不変。
- [x] テスト実測 (flock 直列化、専用 CARGO_TARGET_DIR、CARGO_BUILD_JOBS=2、実行後 target 削除済み): 自前コピー (vv-155 クレート + 自前テストのみ追加、src 差分は自前テストモジュール追加だけであることを diff で確認) で debug/release とも全緑 — lib 3 (VV-155 既存 2 + 自前テーブル 1)、自前統合 2 (スイープ 556 + 弁別 4)、既存統合 31、ベクタ 1。テスト全緑は判定根拠にせず、根拠は自前モデル突合とバイナリ照合に置く。
- 途中の自前モデルの不備 1 件を記録: 当初モデルが符号付きゼロ (-0.0) を落とし到達ケースの node.y でモデル側が不一致になったため、符号を保持する形にモデルを修正して再生成した (実装側の不備ではない)。

## 判定: PASS
- 根拠: (1) to_f32 分岐表全体が自前厳密モデル生成の 12,090 状態と全一致し、RA-167 が指摘した s=64 境界は u128 一様形で正しく処理される (到達入力で 0x00000001 格納・panic なし、debug/release 実測)。(2) RA-166 弁別入力で 0xbf27c2b0 を維持。(3) 演算列・格納点・定数が自分の objdump + PE パース LE 照合でバイナリと1対1対応。(4) フル関数 556 件スイープ + a 段弁別 4 件が自前 p64 モデルと全一致。(5) VV-155 の変更範囲は to_f32 subnormal 分岐 + テストに閉じ、他行不変。
- 台帳フリップなし / PC 未接触 / 鍵素材未接触。作業ファイル: ~/workspace/openfallout3/ra168/ (model.py, gen.py, search.py, pe_consts.py, table.rs, full.rs, disc.rs, disasm.txt, crate/)。
