# S2-VV-173 STATUS — 00432c00 (normalize) dot 溢れ欠陥の修正

開始: 2026-12-08 13:08 JST。対象は1行のみ。再照合は別 RA レーンが行う (台帳フリップなし)。

## 自分で裏付けた根拠 (RA-179 の主張を鵜呑みにしていない)
- バイナリ md5 = cca1519163124089e768cfe336c416a5 を自分で確認。
- バイナリ自読 (VA 0x432c00, file off 0x32000): fld y / fld x / fld z で二乗和を
  80bit 蓄積し `d9 5c 24 04` fstps で dot を f32 格納 (0x432c1c 相当) → wrapper
  呼出 (sqrt) → len を再格納 → 0xdb88e0 の定数 (LE bd378635 = 0x358637bd =
  1e-6f を自分でデコード) と fcom で比較 → `d9 c0 / d9 e8 / de f1` = fld len /
  fld1 / fdivp で inv = 1/len を **x87 のまま** 計算し fstps で格納 →
  成分ごとに fld 成分 / fld inv / fmul / fstps。
  すなわち dot が fstps で +inf になれば len=+inf、inv = 1/+inf = +0 (x87 の
  除算意味論)、成分 = 成分 × (+0) = 符号付き0。
- 反例 (0x7e9014fb, 0xb8fe818b, 0xe850a567) を Python の厳密有理数で検算:
  二乗和 ≈ 9.17e75 で f32 最大値を超え fstps は +inf。成分×(+0) は
  0x00000000 / 0x80000000 / 0x80000000。RA-179 の期待値と一致。
- 現形の欠陥箇所: vv-164 の `X87::from_f32` は exp==0xff を通常の正規数として
  解釈し inf を 2^128 の有限値にする。さらに mul の零ケースと to_f32 の零
  ケースが符号を落とすため、仮に inv=+0 が得られても負成分が +0 になって
  しまう (符号付き0 の伝播も修正範囲)。

## 到達可能性 (NaN / inf が X87 内に現れる経路)
- クレート内で X87 を使うのは precise.rs の3行のみで、全て非有限入力を
  f32 経路へ振り分けるガード付き。有限 f32 同士の x87 積・和は最大でも
  約 3.5e77 (x87 最大約 1.19e4932 に遠く及ばない)・最小でも subnormal f32 の
  二乗 2^-298 (x87 最小正規数 2^-16382 より大) なので、有限演算から inf/NaN
  は生成されない。除算は normalize の 1/len のみで、len > 1e-6 のガードが
  あり 0 除算・0/0 は到達不能。
- したがって X87 内で特殊値が到達可能なのは次のみ:
  (1) dot 溢れで len=+inf が from_f32 に入る (本欠陥)、
  (2) その inv=+0 (符号付き0) が to_f32→from_f32 を経て成分の積に入る。
  -inf の len は到達不能 (len は二乗和の sqrt で常に +側)。
  NaN が X87 内に現れる経路はこのクレートには存在しない (上記のとおり)。
  ただし共有部品としての X87 には、実機意味論どおりの inf/NaN 伝播を
  一通り実装する (到達不能な分は「実機ならこうなる」の一般意味論として)。

## 作業経過
- vv-173/crate を vv-164/crate からコピー (diff -r で同一を確認)。vv-164 は無編集。

## 修正内容 (src/x87.rs のみ、precise.rs はテスト追加のみでロジック無変更)
- X87 に値クラス (有限 / Inf / NaN) を持たせ、特殊値を有限値として解釈する
  現形を実機意味論に改めた:
  - from_f32 / from_f64: exp 全1 を通常数として読まない。frac=0 → ±inf のまま
    保持、frac≠0 → NaN として符号とペイロード (64bit仮数へ移したもの) を保持。
    ±0 の load は符号を保持する (従来は +0 に潰れていた)。
  - div: 有限 / ±inf = 符号付き0 (本欠陥の 1/+inf = +0)、inf / 有限 = ±inf、
    非零 / ±0 = ±inf、inf/inf・0/0 は NaN。これまで 0 除算は内部で
    パニックし得た形だった点も解消。
  - mul: inf × 0 = NaN、inf × 非零 = ±inf、有限 × 符号付き0 = 符号付き0
    (符号は xor)。従来は零ケースが常に +0 を返し符号が落ちていた。
  - add/sub: inf + (−inf) = NaN、その他の inf を含む和はその inf、
    (−0)+(−0) = −0、それ以外の 0 同士の和は +0 (RNE)。NaN は全演算で伝播。
  - to_f32 / to_f64: inf は inf のまま格納、NaN は符号とペイロード上位を
    保って NaN として格納 (ペイロードが消える場合は quiet ビットを立てる)、
    符号付き0 は符号付きで格納。
  - to_i32_trunc: inf/NaN は実機の整数不定値 0x80000000。
  - 生成 NaN は実機の indefinite QNaN (符号あり・integer/quiet ビット)。
- 有限値経路への影響: なし。有限値の丸め本体 (normalize / round_shift /
  round_limbs / add の桁合わせ / div の剰余による tie 判定 / to_f32 の
  subnormal 直接丸め) は一切変更しておらず、変更はクラス判定と零・特殊値の
  分岐追加、および全リテラルへのクラス項目の付記のみ。VV-164 の実績である
  to_f32 subnormal 域の厳密化はそのまま (既存テスト store_rounds_subnormal_
  directly 等で再確認)。他の12行が使う経路 (conv/grid/land 等は X87 を
  使わず、precise の他の2行は有限経路のみ) にも影響なし。

## テスト実測と弁別確認
- 弁別テストを先に書き、**修正前の形 (vv-164 ロジック + 新テスト)** で実行:
  28 passed / 6 failed (vv-173/test-oldform.log を実読)。
  失敗したのは normalize_dot_overflow_counterexample、
  normalize_dot_overflow_systematic、reciprocal_of_infinity_is_signed_zero、
  signed_zero_is_preserved_and_propagates、
  infinity_arithmetic_follows_hardware、
  invalid_operations_and_nan_produce_nan の6件。
  infinity_round_trips_through_load_and_store の1件は旧形でも偶然一致
  (2^128 として読んだ値を格納時に溢れさせると inf に戻るため) で、
  弁別ではなく往復の健全性テストとして位置付ける。
- 修正後: **34 passed / 0 failed** (vv-173/test-final.log を実読)。
  既存27件 (VV-164 の全テスト) も全て合格し、回帰なし。警告2件は
  vv-164 時点からある既存警告と同一。
- 系統テスト normalize_dot_overflow_systematic は 6 レイアウト × 8 符号
  組合せ = 48 件を数えて全件、len = 0x7f800000・各成分 = 自分の符号の
  符号付き0 を確認 (0 成分を含むレイアウトでは −0 の保持も確認)。
- 実行条件: flock -w 1800 で直列化、CARGO_BUILD_JOBS=2、専用
  CARGO_TARGET_DIR (vv-173/target)、終了後に target を削除済み。
  toolchain は RUSTUP_TOOLCHAIN=1.99.1-x86_64-unknown-linux-gnu。

## 完了
対象行 00432c00 の dot 溢れクラスは実機意味論 (len=+inf、inv=+0、
成分=符号付き0) と一致する形に修正済み。再照合は別 RA レーンの担当。
台帳フリップなし、PC 不接触、鍵素材不接触。
