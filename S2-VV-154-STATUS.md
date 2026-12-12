# VV-154 修正 STATUS (f3blk_00600000_o2.cpp VA 0061f8c0, cursor_update 精度修正)

- 開始: 2026-12-08 10:16 JST
- 対象: 1行 (0061f8c0) の cursor_update のみ。RA-166 が実証した f64 近似 vs x87 80bit の中間精度不一致を、64bit 仮数エミュレーションへ置換して修正する。
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 (一致)
- 後継コピー: ~/workspace/openfallout3/vv-154/crate (vv-153 からコピー、元ツリー無編集)

## バイナリ演算列の自前確認 (objdump, vv-153/disasm_61f8c0.txt と照合)
- speed 第1段: fildl byte → fdivl 20.0 → fmuls g1 → faddp g0 → fstps (狭化1回)
- speed 第2段: fidivrl S=(|y|+|x|) → fadds g3 → fmuls speed → fstps
- high_x/low_x: scale → fsubl 2.0 → fstps
- a: fimull x → fdivl 1280.0 → fmuls speed → fadds v.x → fstps、その後 f32 同士で min(high_x)/max(low_x)
- y書込: tag → fmull (f32(-0.008) の widen と一致する f64 定数) → fstps
- high_z/low_z: scale → faddl 1.0 → fstps
- b: v.z は fstpl で f64 保持 (f32 由来なので厳密) → scale fimull y → fdivl 960.0 → fmuls speed → fsubrl v.z → fstps、f32 で min/max
- display.x: w は fild→fstps (f32化)→fstpl (f64保持、厳密)。fdivrl w/scale → fmuls owner.x、別途 w*0.5 (fmull 0.5) → faddp → fstps
- display.z: h は f32化→ h*0.5 を fstpl 保持 (0.5 倍は厳密、f64 格納も厳密)、h 本体も fstpl。fdivrl h/scale → fmuls owner.z → fsubrl (h*0.5) → fstps
- 途中の fstpl (f64) 格納は全て f32 由来の値で厳密 → 64bit 仮数モデルでそのまま扱える

## 方針
- X87 型 (符号・64bit仮数・指数) を part11.rs 内に実装。各演算は厳密な結果を 64bit 仮数へ ties-to-even 丸め。
  - ロード: f32/f64/整数はいずれも 53bit 以下の仮数か整数なので厳密に表現可能。
  - 乗算: u128 で厳密積 → 丸め (落下ビットは完全既知)。
  - 除算: 仮数を 2^64 倍して u128/u64 除算、剰余で tie/sticky を厳密判定。
  - 加減算: [u64;16] の 1024bit 窓へ指数整列 (厳密) → 丸め。整列差が窓を超える場合は小さい方が ulp の 2^-900 以下で結果は大きい方に丸まる (境界ケース含め証明可能な範囲)。
  - 最終格納点でのみ to_f32() で 24bit 仮数へ ties-to-even 丸め (subnormal/inf 含む)。
- 変更範囲は cursor_update の広幅段の評価方法のみ。ゲート・呼出順序・格納点・min/max (f32 化後) は不変。他の行・他ファイルは無変更を diff で確認する。

## 進捗 (全完了)
- [x] RA-166 記録・disasm・vv-153 実装の読解
- [x] X87 実装と cursor_update 置換
- [x] Python (Fraction, p=64) 独立モデルでの全段探索＋テストベクタ生成
- [x] cargo test (flock 直列化、専用 target、実行後削除)
- [x] 旧形 (vv-153 の part11) に新弁別テストを当てて落ちることを実測
- [x] diff 範囲確認

## 結果
- 実装: part11.rs に X87 型 (符号・正規化 64bit 仮数・指数、inf/NaN/符号付きゼロ付き) を追加し、cursor_update の広幅段全て (speed 2段、high_x/low_x、a、y書込、high_z/low_z、b、display.x/y/z) を「各演算の厳密結果を 64bit 仮数へ ties-to-even 丸め、格納点でのみ f32 化」に置換。乗算は u128 厳密積、除算は 2^64 倍しての厳密除算＋剰余判定、加減算は 1024bit 窓への無損失整列からの丸め。ロード (f32/f64/整数) は仮数 53bit 以下で厳密。途中の f64 格納 (v.z、w、h、h*0.5) は全て f32 由来で厳密なためモデルに影響なし (disasm で確認)。
- 弁別テスト (実測): RA-166 入力 (byte=-49、bits 0x3e2ff028/0x3eacda64) で新形は node.x = 0xbf27c2b0 (バイナリ値)、旧 f64 形の直接計算は 0xbf27c2b1 を出すことを同一テスト内で assert。旧形ツリー (vv-153 の part11 に差し替えたスクラッチコピー) に新テストを当てると tie テストが left 3207054001 (0xbf27c2b1) / right 3207054000 (0xbf27c2b0) で FAILED、ベクタテストも同ケースで FAILED することを実測 (oldform-test.log、スクラッチは削除済み)。
- 独立モデル照合: Python Fraction モデル (p=64、符号付きゼロ追跡付き) で生成した全身ケース 282 件 (ランダム/構造的 260 件＋弁別専用 22 件) の node/display/dirty 全ビット一致を Rust テストで確認。弁別 22 件は全て p=53 モデルと異なるビットを出すケース (speed1×7 (RA-166 件含む)、a×6、b×3、display.x×4、display.z×2)。
- 段別探索 (p=64 vs p=53、最終 f32 の弁別件数): speed1 31/60,000、a 6/180,000、b 3/60,000、display.x 4/60,000、display.z 2/60,000、y 0/60,000 (積が 48bit で厳密なため構造的に弁別不能)、high/low 0/60,000 (同左)、speed2 0/710,000 (ランダム・小仮数・因数5偏向・s=1固定の4戦略合計。弁別が存在しないことの証明ではなく、他の段のような因数打消し機構がないことと整合)。speed2 にも同一の X87 評価を適用済みで、ランダムケース 260 件中 speed2 が有効なケースでも p=64 モデルと全ビット一致。
- テスト実測: 統合テスト 30 passed (VV-153 継承 29＋弁別 1) / ベクタ 1 passed (282 件) / 0 failed。flock 直列化・CARGO_BUILD_JOBS=2・専用 CARGO_TARGET_DIR で VM 実行、ログは vv-154/test.log、target は削除済み。
- 差分範囲: vv-153 との差は Cargo.toml/Cargo.lock のパッケージ名、tests (改名＋弁別テスト追加＋ベクタ新規)、src/part11.rs のみ。他の src ファイルはバイト同一。part11.rs 内の差分は X87 ブロック挿入 (cursor_update 直前) と cursor_update の doc コメント＋演算部のみで、ゲート連鎖・TLS guard・呼出順序・格納点・f32 化後の min/max は不変。
- 台帳フリップなし / PC 未接触 / 鍵素材未接触。
