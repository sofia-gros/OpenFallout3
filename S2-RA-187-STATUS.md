# S2-RA-187 STATUS — 00432c00 (normalize) VV-173 修正の独立再照合

開始: 2026-12-08 13:12 JST。判定のみ (コード編集なし・台帳フリップなし・PC不接触)。

## 済み
- バイナリ md5 = cca1519163124089e768cfe336c416a5 を自分で確認。
- バイナリ自読 (file off 0x32000 = VA 0x432c00): fld y/x/z → 二乗和を80bit蓄積
  (fmulp/faddp/fmul/faddp) → 0x432c1c fstps で dot を f32 格納 → 再 flds →
  call 0xbff9a0 (sqrt wrapper) → fstps len → 定数 0xdb88e0 (file off 0x9b72e0,
  LE bd378635 = 0x358637bd = 1e-6f を自分でデコード) と fcom → len>1e-6 側で
  0x432c4a fld len / 0x432c4c fld1 / 0x432c4e fdivp (inv=1/len, x87のまま) →
  fstps inv → 成分は flds+fmulp (x) / fmuls+fstps (y,z) で格納。
  導出: dot の fstps が溢れれば dot=+inf、sqrt(+inf)=+inf=len、fcom は通過、
  inv = 1/+inf = +0、成分 = 成分×(+0) = 各成分自身の符号の符号付き0。
- diff (vv-164 → vv-173) を自分で確認: precise.rs はテスト追加のみ (ロジック無変更)。
  x87.rs の有限値丸め本体 (normalize/round_shift/round_limbs、add桁合わせ、div tie判定、
  to_f32 subnormal直接丸め) は本文無変更で、変更は値クラス分岐・符号付き0・特殊値伝播と
  リテラルへの cls 付記のみ → RA-179 が PASS とした他12行の有限経路は不変。
- 到達可能性 (grep 全数): X87 を使うのは precise.rs のみ (sum3_x87 / dot_x87 /
  normalize の div・mul)。全経路とも非有限入力は finite3 ガードで f32 経路へ振り分け。
  from_f64 / to_f64 / to_i32_trunc はクレート内に呼出元なし (x87.rs 内定義とテストのみ)。

## 進行中
- 独立厳密有理数モデル (p=64 RNE + 特殊値伝播) を構築し、ハーネス経由で Rust 実装と状態突合。

## 結果: PASS (00432c00 の1行)

## 独立突合の規模と結果 (自分のモデル・自分のハーネス、実装者のモデル/テストは不使用)
- 独立モデル: ra-187/work/model.py (Python 厳密有理数 Fraction、p=64 RNE、特殊値伝播込み)。
  ハーネス: vv-173/crate のコピーに自作ドライバ (bin/drive) を足し release ビルド
  (flock・CARGO_BUILD_JOBS=2・専用 target、使用後削除済み)。
- normalize 突合 6,771 件、不一致 0。内訳: dot が f32 格納で +inf になる溢れクラス
  3,443 件 (RA-179 反例 (0x7e9014fb,0xb8fe818b,0xe850a567) → len=0x7f800000、
  成分 0x00000000/0x80000000/0x80000000 を含む。符号8通り×大きさ配置の系統群、
  2^64 境界 (0x5f7fffff/0x5f800000/0x5f800001)、最大有限値、-0 成分)、
  有限値回帰クラス 3,328 件 (弁別入力・小値/subnormal 域・混合大きさ・零/微小の
  零化経路) も不一致 0 → RA-179 が不一致0としたクラスで回帰なし。
- X87 単体演算 (add/sub/mul/div) 突合 23,716 件: NaN ペイロード差を除き不一致 0。
- 参考 (根拠ではない): クレート自身の cargo test を自分で実行し 34 passed / 0 failed を実読。

## 到達可能性の検証結果 (VV-173 の主張は成立)
- X87 を使うのは precise.rs のみ (sum3_x87 / dot_x87 / normalize の div・mul)。
  全経路とも非有限入力は finite3 ガードで f32 (IEEE) 経路へ振り分けられる。
- 有限 f32 同士の積・和は x87 範囲内 (二乗和でも最大 ~2^258、最小 subnormal 二乗
  2^-298) で inf/NaN を生成しない。dot の fstps 溢れ → len=+inf が from_f32 に
  入る経路と、その inv=+0 が成分の積へ伝播する経路のみが特殊値の到達範囲。
  len は sqrt 由来で常に +側 (-inf 到達不能)、除算は len>1e-6 ガード付き
  (0除算到達不能)、NaN の発生源なし (到達不能)。範囲論証は自分の確認で支持。

## VV-173 の併記主張の確認 (到達可能性と切り分けて記録)
- mul の零ケース符号 (有限×符号付き0 = xor 符号の0): 一致 (単体突合で確認)。
- div の 0 除算: 非零/±0 = ±inf、0/0 = indefinite QNaN となりパニックしない
  (突合 23,716 件に 0 除算を含み実行完走)。ただし対象行では到達不能。
- to_i32_trunc の inf/NaN → 0x80000000: 一致。呼出元はクレート内に無く到達不能。

## 一般伝播 (到達不能範囲) の残差 — 対象行の判定には影響しない
1. SNaN 入力の quiet 化が未実施: SNaN (例 0x7f800001) が演算を経ても quiet ビット
   (0x400000) が立たずに伝播する。実機は load/演算で QNaN 化する。差はこの
   1ビットのみで、600 件全て SNaN 入力起因。NaN 自体が X87 に到達不能なため
   対象行には無関係。
2. to_i32_trunc の有限範囲外が飽和 (正側 0x7fffffff)。実機の fistp 系変換は
   不定値 0x80000000。VV-164 からある形で VV-173 の主張範囲外、呼出元なし。

## 完了
判定は verdicts.tsv (~/workspace/openfallout3/ra-187/verdicts.tsv) に記録。
台帳フリップなし、PC 不接触、鍵素材不接触、/tmp 不使用。専用 target は削除済み。
