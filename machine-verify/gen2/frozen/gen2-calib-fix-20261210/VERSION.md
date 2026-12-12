# 凍結版: gen2-calib-fix-20261210

- 凍結日時: 2026-12-10（校正レーンの再校正用）
- 内容: 生成器ソース一式（gen.py / cpp.py / decl.py / emit.py / cfg.py / defindex.py / demangle.py / extract.py / coverage.py / coverage_inc.py）＋ genharness/src/*.rs。各ファイルの SHA-256 は SHA256SUMS.txt。
- 校正側の使い方: このフォルダの生成器で対象行を生成し、genharness はこのフォルダの env.rs（x87/ptr_add 等の追加を含む）を使うこと。gen2/ 本体の以後の変更はこの凍結版に影響しない。

## 約13:12 スナップショット（前回校正対象）からの変更点

1. FP 評価モデル: f32 算術を x87 レジスタ形式に変更（env.x87_add/sub/mul/div、env.r24）。float→int キャストを _ftol 意味論に統一（env.x87_to_i64）。
2. ポインタ算術: 要素サイズでスケール。NULL の算術・順序比較は env.ptr_add / env.ptr_key 経由（モデルの NULL を正典の 0 として扱う）。
3. 引数再代入: 本体で代入される引数に `mut` を付与（E0384 解消）。
4. 文字列グローバルの char* 値: `Str::Global` のキャストではなくフィクスチャ実体化アドレス（env.obj_base）を返す（E0605 解消）。
5. extract.py: .data 等のゼロ初期化末尾を誤読する欠陥の修正版（gen/extract-fix/extract.py とバイト同一）。
6. その他: ctorinit 宣言のパース修正、FUN_ 名メソッドの所有者改名をまたぐ解決（署名一致時のみ）、static メソッドの自由関数としての extern 解決、名前空間補完。

## 再校正時の注意

- 00ead0d0 型の境界: フィクスチャ内ポインタ値の NULL 表現（ケース初期化側が 0 で書くか PTR_NULL で書くか）の規約確認が必要（レポート §9-2）。
- __CI* 等の CRT 呼出を含む行は生成母集団に含まれない（CRT 本体が正典ソースツリーに無いため）。今回の FP 修正は素の f32 算術の NaN/Inf 伝播と中間精度が対象。
