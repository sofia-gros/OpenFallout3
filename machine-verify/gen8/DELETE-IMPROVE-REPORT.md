# delete 式改善レポート（deleteimp レーン、2026-12-10）

対象: gen8 全数生成の残件のうち「delete expression」452 行
（convert レーン最終報告で残件 704 行中の最大クラスとされたもの）。
方針: convert レーンと同じく live ツリーは未編集。作業コピーで実装し、
検証済みパッチとして納品する。

注意: ここでの「delete を通過」は生成段の一段階を進んだという意味で、
合格ではない。判定はハーネスの仕事であり、本レポートは生成側の実測のみ。

## 実測サマリ

- 対象 452 行の全数 e2e 再計測（パッチ適用済み作業コピー、cfg モード）:
  **447 / 452 行（98.9%）が delete 構文を通過**した。
  内訳: 生成完了（ok）12 行、emit 段の既存ブロッカーへ移行 435 行、
  delete 起因の残件 3 行、delete 以外の convert 構文が先に失敗する行 2 行。
- delete 起因の残件は **delete[]＋デストラクタ持ち型の要素数クッキー
  問題 3 行**のみ（00a2ccd0 / 0049eed0 / 0063fdf0）。ただし同問題を
  内包する行は分類上 16 行あり、残り 13 行は前段の別ブロッカーで
  止まっているため未表面化（下記「残件」参照）。
- 回帰: 本番 ok 候補 204 行でベースライン（convert パッチ済み adapter＋
  live emit スナップショット）とパッチ版を比較し、**convert 段 204/204、
  e2e 全段（段階・失敗理由・生成モジュール本文 SHA）204/204 が完全一致**。
  回帰ゼロ。

## 1. 分類（全 452 行・delete 式 833 件、clang AST 実測）

| クラス | 件数 | うち delete[] | モデルの扱い |
|---|---|---|---|
| デストラクタ持ち（非仮想） | 368 | 16 | 静的デストラクタ呼出 |
| デストラクタ持ち（仮想） | 329 | 2 | vtable 経由の仮想呼出 |
| デストラクタなし（クラス型） | 101 | 23 | 評価のみ（no-op） |
| スカラ型（プリミティブ） | 34 | 33 | 評価のみ（no-op） |
| ポインタへのポインタ | 1 | 1 | 評価のみ（no-op） |

- delete 式のある行は 452 行中、デストラクタ持ち型の delete を含む行が
  386 行。**delete の主経路はデストラクタ呼出**であり、単なる解放ではない。
- 被演算子の形状: UNEXPOSED ラッパー 799、呼出結果 12、`this` 9、
  キャスト経由 12、その他 1。`::delete`（グローバル形）は 0 件。
- カスタムアロケータ経由の delete は独立した形状としては現れない
  （正典側は素の delete 式で書かれており、operator delete 等の明示呼出は
  呼出モデル側の既存対象）。
- 分類の注意: 型の同一性はユニット局所名ベースであり、分類側（clang）と
  env 側（decl）で食い違う場合がある（例: 0049eed0 の `Entry` は
  env 側ではデストラクタ持ち、分類側では無しと判定された）。

## 2. 設計（意味モデル）

gen5 の意味モデル資産に delete 式自体のモデルは無かったため新規に設計した。
再利用した既存資産は次のとおり。

- **解放 = no-op**: gen8 emit の `operator delete` 呼出モデル（引数を
  評価して `()` を返す）を先例とした。env の bump アロケータはメモリを
  再利用しないため、解放は観測不能であり、これと一致させる。
- **デストラクタ呼出**: メソッド名 `"~"+ClassName`（kind "dtor"）として
  既存の `_find_method` / `_virtual_call` / `_call_args` /
  `_base_offset` の機構をそのまま使う（`_ctor_call_on` が対の前例）。
- **new[] はクッキーを書かない**: env の配列 new モデルは要素数を
  保存しないため、デストラクタ持ち型の delete[] は要素数が復元できない。
  推測で埋めず、専用理由の GenFail として残件化した（§4）。

`_delete` の動作（C++ 意味論どおり）:

1. 被演算子を一度だけ評価する。ポインタへの参照（`T*&`）は
   lvalue→rvalue 変換でポインタ値として扱う。
2. スカラ型・デストラクタなし型は評価のみで終了（解放は no-op）。
3. デストラクタ持ち型は一時変数に束縛し、`!= PTR_NULL` のガード内で
   デストラクタを呼ぶ。仮想なら `_virtual_call`（vtable の
   deleting-destructor スロットが行う呼出と観測等価）、非仮想なら
   基底所有者へのオフセット調整つきで静的呼出。

生成コードの形状は実例 3 件で実測確認した（いずれも `delete this`）:

```rust
let __t1: u32 = this_;
if __t1 != PTR_NULL {
    g009c97a0_vdisp_1(env, __t1);
    ...
}
```

## 3. 実装（パッチ 2 本）

- `deleteimp/patches/adapter_delete_node.patch`（25 行）:
  adapter の CXX_DELETE_EXPR を `("delete", operand, is_array)` ノードへ
  変換する。is_array は演算子トークン（最初の `delete` の直後の `[`）で
  判定する。convert パッチ済み adapter（VM 版・PC 版）と live adapter の
  全てにそのまま適用できることを dry-run で確認済み。
- `deleteimp/patches/emit_delete_model.patch`（85 行）:
  emit の expr ディスパッチに `"delete"` を追加し `_delete` を実装する。
  ベースは live emit.py のスナップショット（md5
  90892abdf88a26d8f7dbd8b2ca8f1d21）。現在の live emit.py（emit レーンが
  `_delete` 呼出モデルを追加した版）にも適用可能なことを確認済みで、
  その編集とは領域が重ならない。

適用順序: convert レーンのパッチ（adapter_convert_rules.patch）の後。
adapter 側は順序に依存しないが、emit 側は convert 側が先に無いと
delete ノードが届かない。

計測時の落とし穴として、計測序盤に見つけた 2 行の失敗
（00bef620 / 00634870、「delete of non-pointer operand」）は
`T*&` ローカルへの delete であり、§2-1 の ref 剥がしで解消した。
修正後、両行とも delete を通過し下流の既存ブロッカーへ移行した。

## 4. 残件

- **delete[] 要素数クッキー: 最大 16 行**（delete 式 18 件）。
  うち 3 行（00a2ccd0 BoolKeyS、0049eed0 Entry、0063fdf0 FUN_00619130）は
  第一障害として表面化済み。残り 13 行（005696d0 / 0059da90 / 005c3ca0 /
  008b5450 / 00a28f50 / 00a2a390 / 00a2ac30 / 00a2c1b0 / 00a2c890 /
  00a2d000 / 00a2d6c0 / 00a30160 / 00a32330）は前段ブロッカーの解消後に
  表面化する。解消には env の配列 new モデルへのクッキー追加
  （new 側の変更を伴う）が要り、本レーンの範囲外。
- **env にデストラクタが見えない型の delete は no-op に縮退する**。
  実例 1 件を確認（007bbd40 の `Explosion`: clang 側では仮想デストラクタ
  持ちだが、その行の env では `_find_method` がデストラクタを見つけ
  られなかった）。正典ではデストラクタが走るため、生成が通っても
  振る舞いが欠ける可能性がある。これは env 対応付けの隙間であり、
  ハーネス校正で検出されるべきものとして明記する（生成成功＝合格では
  ない）。件数の全数把握は env 側索引の改善が前提で本レーンでは
  未計測。
- convert で delete 以外が先に失敗する 2 行（00608e00 依存型の値初期化、
  0063ce90 typeid）は、それぞれのクラス解消後に delete の成否が確定する。

## 5. 次のブロッカー（delete 通過後の移行先、上位）

method declaration only 95、assign to non-scalar field 61、
struct construction 16、extern struct conflict（Tile 16 / Node 8 /
Player 7 / Owner 6 / Entry 6 / TESForm 5）、unmodeled variadic call、
not an lvalue 等。いずれも emit レーンの担当クラスであり、本レーンでは
手を付けていない。

## 成果物

- パッチ: `deleteimp/patches/adapter_delete_node.patch`,
  `deleteimp/patches/emit_delete_model.patch`
- 計測データ: `deleteimp/data/e2e_patched2_out.jsonl`（452 行全数）、
  `deleteimp/data/classify_out2.jsonl`（分類、型正規化済み）、
  `deleteimp/data/regress_*`（回帰比較一式）
- 計測系: `deleteimp/classify_delete.py`（分類）、
  `deleteimp/work/run_e2e_dump.py`（モジュール本文ハッシュつき e2e）
- 作業コピー: `deleteimp/work/pkg/`（パッチ適用済み）、
  `deleteimp/work/pkg_base/`（ベースライン）
- 本レーンの STATUS は `deleteimp/STATUS.md`。
