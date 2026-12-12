# S2-RA-179 STATUS (f3blk_00420000_o2.cpp 精度系13行 独立再照合) — 完了 2026-12-08

判定のみ実施（コード編集なし、台帳フリップなし、PC不接触）。判定は verdicts.tsv (~/workspace/openfallout3/ra-179/verdicts.tsv)。

## 結果: PASS 12行 / MISMATCH 1行 (00432c00) / HOLD 0行

## 独立検証の方法と規模
- バイナリ md5 = cca1519163124089e768cfe336c416a5 を自分で確認。
- 独立モデル: Python の厳密有理数 (Fraction) で x87 状態 (p=64 仮数, RNE) を構築し、各演算後の
  状態 (符号・64bit仮数・指数) レベルで Rust 実装と突合。実装者のモデルは流用していない。
  突合総数 23,406 件: X87 add/mul/div 状態突合 約13,000件、LEN/NRM 6,000件、行列 800件、
  FloatToInt 約3,400件 (tie 群・負数・subnormal・範囲境界 ±2^31・NaN・±inf を含む)。
  不一致は 00432c00 の dot 溢れクラス 1,273 件のみ (詳細は verdicts.tsv)。
- バイナリ自読: 全10行の fistpl (db 5c 24) 使用箇所を確認、対象関数内に fldcw なし (RNE 前提成立)。
  00432bd0/00432c00 の dot→fstps→wrapper 0xbff9a0 (fstl で double 化→CRT sqrt) の列を確認し、
  (dot as f64).sqrt() as f32 の再現主張を支持。004399f0 の中心は double 演算 (0x439d54 fildl 等) を自読。
- 定数再デコード: 0xdb88e0 は .rdata オフセット 0x9b72e0、LE bd378635 = 0x358637bd = 1e-6f (主張一致)。
- VV-164 の弁別入力を自分のモデルで再検証: dot=0x466a3eed / len=0x42f4e1a7 (主張一致)。
- 004399f0 の到達可能性主張は独立に支持: |grid|<=2^19 は位置ではなく i32>>12 の型構造から成立し、
  (g+0.5)*4096 は f32 でも厳密 → double 形と等価。
- 0043be50 の14引数生成呼出、0043def0 のキャスト5引数×2・特殊配置 0x51/0x33 全引数化は
  正典本文と要素単位で一致。
- セル系は最終セルではなく変換値レベルで fistp との一致を確認した。
- 参考: クレート自身の cargo test を自分で実行し 27 passed / 0 failed を実読 (flock・専用 target・使用後削除)。
  ただし判定根拠は上記の独立モデル突合であり、テスト全緑は根拠にしていない。
- 作業物: ra-179/work/model.py (独立モデル), drive.py, harness/ (突合ハーネス)。専用 target は削除済み。

## MISMATCH の要点 (00432c00)
有限入力で dot が f32 格納時に溢れる場合、実機は len=+inf・inv=+0・成分は符号付き0 になるが、
VV-164 は X87::from_f32 が inf を 2^128 の有限値として扱うため inv=2^-128 となり成分が非零になる。
反例: (0x7e9014fb, 0xb8fe818b, 0xe850a567) → 実機成分 0x00000000/0x80000000/0x80000000 に対し
実装は 0x3e9014fb/0x800000ff/0xa850a567。
