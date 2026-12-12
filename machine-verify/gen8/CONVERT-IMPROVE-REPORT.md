# convert 段改善レポート（convertimp レーン、2026-12-10）

対象: gen8 全数生成（17,396 行）のうち convert 段失敗 1,774 行。
方針: アダプタ（work/adapter.py）の薄規則追加のみ。gen8 の live ツリーは
未編集。納品は検証済みパッチ `convertimp/patches/adapter_convert_rules.patch`
（467 行、live adapter へ適用可能、PC バンドル版 adapter にも同一パッチが
そのまま当たることを確認済み）。

注意: ここでの「convert を通過」は生成段の一段階を進んだという意味で、
合格ではない。判定はハーネスの仕事であり、本レポートは生成側の実測のみ。

## 実測サマリ

- ベースライン再現（PC、convert 専用ドライバで resolve→locate→convert のみ
  再実行）: 1,774 行中 **1,773 行が失敗理由まで完全一致**。唯一の例外
  00c7d3b0（actor_o2_variant.cpp）は単独実行では未パッチでも convert を
  通過する環境依存行（本番の失敗は実行順序・キャッシュ状態依存とみられる）。
- パッチ適用後（PC 全数再計測）: **1,070 / 1,774 行（60.3%）が convert を
  通過**。上記 1 行はパッチ起因ではないため、パッチの純効果は 1,069 行。
- 全 17,396 行に対する convert 到達: 1,318 行（7.6%）→ **2,388 行（13.7%）**
  （この先は emit 段。emit 失敗への移行であり生成成功＝合格ではない）。
- 回帰チェック: 本番 ok 行から無作為抽出した 150 行で、パッチ版の変換
  タプル（ret/params/stmts/init の repr）がベースラインと **150/150 完全一致**。
  追加規則はいずれもベースラインで Fail になる経路でのみ発火する設計。

## クラス別結果（本番の失敗理由 → パッチ後）

| クラス | 件数 | convert 通過 | 主な残り |
|---|---|---|---|
| function type（関数ポインタ型） | 429 | 416 | delete 5・brace 3・asm 4・binop 1（次の障害） |
| delete expression | 420 | 0 | 全件 delete のまま（モデル判断事項） |
| stmt kind CASE_STMT（重ね case） | 353 | 339 | delete 10・brace 4 |
| transparent wrapper arity | 286 | 238 | 依存型の値初期化 28・delete 9・brace 4・throw 3 他 |
| brace init（集成体初期化） | 124 | 2 | 121 が多要素のまま |
| member no name（依存文脈メンバ） | 39 | 20 | 依存型の値初期化 9・delete 7・brace 2 他 |
| expr kind VAR_DECL（条件宣言） | 31 | 26 | while 条件宣言 4・delete 1 |
| asm statement | 22 | 0 | 全件（モデルなし） |
| binop token（va_arg マクロ内部） | 18 | 0 | 全件（演算子トークン復元不可） |
| expr kind CXX_THROW_EXPR | 18 | 0 | 全件（emit ノードなし） |
| expr kind NAMESPACE_REF | 10 | 9 | TEMPLATE_REF 位置違い 1 |
| expr kind TEMPLATE_REF | 9 | 8 | sizeof 書式 1 |
| sizeof type form | 9 | 9 | ― |
| member pointer type | 2 | 0 | 全件 |
| decl stmt non-var FUNCTION_DECL | 2 | 2 | ― |
| stmt kind DEFAULT_STMT | 1 | 1 | ― |
| unop no tokens | 1 | 0 | 全件 |

## 実装した薄規則（R1〜R13、すべて adapter 側のみ）

- R1 関数型を下流の既存表現 `("func", ret, params)` へ変換。関数型パラメータは
  `("ptr", ("func", ...))` へ decay（cpp.py の関数ポインタ宣言子と同じ形）。
- R2 CASE_STMT / DEFAULT_STMT を cfg の平坦な `("case", e)` / `("default",)`
  マーカー列へ（重ねラベル・ブロック内ラベル対応）。
- R3 子なし UNEXPOSED_EXPR = 値初期化として型のゼロ値へ（ポインタ→null、
  プリミティブ→0、レコード→引数なし ctor 呼出）。
- R4 複数子ラッパー（先頭が呼び先参照、残りが式）= 依存文脈で畳まれた呼出
  として `("call", ...)` へ。
- R5 キャスト経路の名前注釈フィルタに NAMESPACE_REF / TEMPLATE_REF を追加。
- R6 sizeof のトークン fallback を一般化（多語プリミティブ、修飾子、
  ポインタ/参照サフィックス、修飾付き型名）。
- R7 DECL_STMT のスキップ対象に FUNCTION_DECL（前方宣言）を追加。
- R8 if / switch の条件宣言を文の前へ巻き上げ、変数の真値テストに変換
  （while は反復ごとの再初期化を表現できないため対象外）。
- R9 メンバ参照の空 spelling を自ノードのトークン（最後の `->` / `.` の後）
  から復元。名前が取れれば referenced=None でも名前ベース環境に委ねる。
- R10 空 / 単一要素（スカラ・ポインタ）の INIT_LIST を値初期化・要素そのものへ。
- R11 OVERLOADED_DECL_REF（オーバーロード関数の値渡し）を名前 ident へ。
- R12 sizeof の被演算子が修飾付き/テンプレート型名（NAMESPACE_REF /
  TEMPLATE_REF 子）の場合、ノード自身のトークンから型を復元。
- R13 呼出の先頭 TEMPLATE_REF / NAMESPACE_REF 子は呼び先指示子として処理
  （コンストラクタ呼出では読み飛ばし、それ以外は名前 ident を呼び先に）。

## 残件 704 行の内訳（パッチ後の第一障害で集計）と必要なもの

- **delete expression 452 行** — 最大の残件。emit 側に delete のノードと
  デストラクタ＋解放の意味モデルが要る（アダプタ規則では解けない判断事項）。
- **brace init 135 行**（多要素 134＋配列の値初期化 1）— 集成体/配列の
  init-list 表現が cpp.py・emit の双方にない。テキスト側も ParseError で
  同じ壁。表現の追加が前提。
- **依存型の値初期化 37 行** — `T()`（依存型）の表現判断が要る。
- **asm statement 26 行** — インライン asm のモデルなし（CRT/文字列ヘルパ）。
- **throw 21 行** — CXX_THROW_EXPR / throw 文の emit ノードが要る。
- **binop token 20 行** — va_arg マクロ内部ノードで、範囲トークンから演算子が
  復元できない。libclang の Python バインディングに binary_operator 列挙の
  取得手段がなく、親側ソーステキストからの復元か libclang 更新が要る。
- **while 条件宣言 4 行** — 反復ごとの宣言再実行を表す cfg 側の構造変更が要る。
- その他 9 行（member pointer type 2、名前復元不可の member 3、ラッパー形状 1、
  TEMPLATE_REF 位置違い 1、sizeof のテンプレート型テキスト 1、unop 1）
  — 長尾。個別形状の追加規則で拾えるものもあるが件数が小さい。

## 成果物

- パッチ: `convertimp/patches/adapter_convert_rules.patch`
- パッチ済み adapter（VM 版 / PC 版）: `convertimp/work/adapter.py`,
  `convertimp/work/adapter_pc.py`
- 計測データ: `convertimp/data/pc_baseline_out.jsonl`（ベースライン再現）、
  `convertimp/data/pc_patched_final.jsonl`（パッチ後全数）、
  `convertimp/data/regress_out.txt`（回帰 150 行）
- 計測系: `convertimp/driver.py`（convert 専用ドライバ）、`convertimp/analyze.py`
- PC 側コピー: `A:\Project\openfo3-gen8\machine-verify\gen8\convertimp\`
  （driver・両 adapter・run.log・各 out.jsonl）。実行に使ったスケジュール
  タスク openfo3-convertimp は削除済み。
- 本レーンの STATUS は `convertimp/STATUS.md`（gen8/STATUS.md は gen8 レーン
  所有のため上書きしていない）。
