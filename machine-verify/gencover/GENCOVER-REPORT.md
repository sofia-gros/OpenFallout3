# GENCOVER-REPORT — 生成機の被覆解消レーン最終報告

実施: 2026-12-11。根拠: 外部AI相談 CONSULT-20261211-1354 の確定方向「生成側の最大投資は生成機の被覆解消」。優先順位は相談で提示された基準「1修正あたりの解消行数」降順。

## 結果サマリ（全て実測）

| 修正 | 対象クラスタ（凍結全数実行での行数） | 測定結果 |
|---|---|---|
| 1. `_num` 16進リテラル接尾辞バグ | EXC ValueError int('0x') 154行 | 例外 **154/154 消滅**、生成成功 **+17行**、残り137行は次段ブロッカーへ前進 |
| 2. ライブラリモデル追加（free／strcat_s／_strnicmp 新規、_memmove／_stricmp／acos／asin 別名統合） | unmodeled call 名前付き 133行 | 生成成功 **+28行**（timeout 16＝前進後に45秒キャップ超過、locate 14＝liveツリー乖離、emit 75＝次段理由） |
| 3. `_struct_sig` のソートキー堅牢化 | EXC TypeError '<' NoneType 39行 | 例外 **39/39 消滅**、生成成功 **+2行**、残り37行は次段へ前進 |
| 4. 関数ポインタスロット経由の間接呼出（`*(Fn**)slot` 形） | call of non-function expression 247行 | 生成成功 **+32行**、同理由は 247→**40行**に減少 |
| **合計** | | **新規に生成成功 +79行**（各クラスタは互いに素） |

回帰確認: 凍結実行で生成成功だった60行を全修正後に再測定し **59行維持**。1行（00cbb850）は live ツリーで locate 段失敗 — emit 前段であり、本レーンの修正とは無関係な凍結版との乖離（単独再現でも locate 失敗を確認）。

## 修正の詳細

### 修正1: `_num`（gen8/emit.py）
- 根本原因: 数値リテラルの接尾辞剥がしが `[uUlLfF]` を無差別に剥がし、16進数 `0xffff` の桁 `f` まで剥がして `int('0x', 16)` 例外になっていた。オラクル実験が StrArr::SetAt で発見したバグと同一。
- 副次的な実害: `0x1fu` が例外にならず `0x1` と**無言で誤読**されていた（値の化け）。修正後は 31u と正しく読む。
- 修正: 16進リテラルは正規表現 `(0[xX][0-9a-fA-F]+)([uUlL]*)` で桁部と接尾辞を分離してから解釈する。

### 修正2: ライブラリモデル（gen8/emit.py `_intrinsic`）
既存モデルの流儀（NiFree／strcpy_s／memcmp 等）に倣って追加:
- `free`: アリーナモデルでは解放は no-op（NiFree／operator delete と同じ扱い）。26行が対象。
- `strcat_s`: strcpy_s 型の境界付き追記モデル（errno_t 0 を返す）。
- `_strnicmp`: fold 付き境界付き比較モデル。
- 別名統合: `_memmove`→memmove、`_stricmp`→NiStricmp（fold 有効化）、`acos`／`asin`（+f形）→CRT 数学モデル群。

### 修正3: `_struct_sig`（gen8/emit.py）
- 根本原因: 構造体レイアウト署名の `sorted()` が、フィールド名 None（無名メンバ）を含むタプルを比較して `None < str` の TypeError になっていた。発生箇所は settrace 診断で特定（`_struct_sig` ← `_merged_info`）。
- 修正: None を含んでも全順序になるソートキーに変更。None が無い入力では従来のタプル順序と一致するため、署名の等価判定の意味は不変。
- 境界注記: この関数は extern レイアウト統合の一部だが、本修正は衝突の仲裁判断には一切触れていない（クラッシュの除去のみ）。extern struct conflict 本体（2,566行）は第2層レーンの担当として未接触。

### 修正4: 関数ポインタスロット経由の呼出（gen8/emit.py `FnCtx._call`）
- 診断: 対象行2件を診断し、被呼出式が `*(Fn**)(base + 0x128)` 形（vtable 様スロットのロード）で共通していた。既存の間接呼出ディスパッチは被呼出式の型が `ptr→func` の形しか認識せず、`ptr→ptr→func`（スロット参照）を落としていた。
- 修正: オペランド型が `ptr→(ptr→func)` の場合に、スロット内容（`_un` が u32 トークンとして読む）を被呼出トークンとしてディスパッチする分岐を追加。

## 測定方法と注意

- 測定は live gen8 ツリーを直接実行（work/run_subset.py、e2e cfg モード、2ワーカー、行キャップ45秒＝凍結全数実行と同条件）。対象行は凍結全数実行（vmrun results.jsonl）の理由クラスタから抽出（work/cluster.py、clusters.json）。
- **測定基盤の事故（正直な記録）**: runner の親プロセスが exec セッションの「完了」報告後も生存し、複数世代が同一出力ファイルへ並行書き込みする事故があった。各修正の数字は、runner と集計を同一 exec 内で実行した際の stdout（単一セッションで整合した集計）を正本として採用した。ディスク上の out_*.jsonl は世代混在の残骸であり、数字の根拠には使っていない。
- timeout 行は「対象ブロッカーを通過した後に45秒キャップへ到達」した行を含む（他レーンとの CPU 競合下の測定であり、凍結実行の単独環境より不利）。生成成功への換算には入れていない。
- locate 段の失敗（各測定で14行前後）は live ツリーと凍結スナップショットの乖離で、本レーンの修正前から存在する（修正対象は全て emit 段以降）。

## 未着手・境界（申し送り）

| 項目 | 行数 | 判定 |
|---|---|---|
| `__rdtsc` | 55 | 正確なモデルにはハーネス側 Env メソッド（単調カウンタ）が必要。生成機内では完結しないため境界として残す |
| NiSprintf／_NiSprintf（variadic） | 27 | 書式文字列エンジンのモデルが必要（CRT レーン寄り）。`_print_call` の拡張で着手可能 |
| `sprintf_s` | 6 | variadic 扱いの確認から |
| FUN_* extern の unmodeled call | 約950 | 呼出先解決＝対応付け側。生成機のモデル不足ではない |
| call of non-function expression の残り | 40 | 別形状の被呼出式。形状診断から再開可能 |
| parse_expected（decl テキストパーサ） | 205 | `expected '{' got ''` 47／`expected ';' got …` 群など複数パターンの混在。パターン別診断が必要 |
| struct_construction | 339 | ctor 解決に触れる部分が大きく、第2層との境界判定が必要 |
| member_on_scalar／conversion_fail／array_model／unknown_identifier 他 | 各40〜220 | 未診断の長尾。emit_other 1,230行と合わせて次レーンの対象 |
| convert 段（DEPENDENT 40／asm 26／throw 21／binop 20） | 107 | adapter 側の被覆。asm／throw は意味モデルの判断案件 |

## 変更ファイル

- `machine-verify/gen8/emit.py`（修正1〜4、全てこのファイル）
- 本レーンの成果物: `machine-verify/gencover/`（STATUS.md、本書、work/cluster.py、work/run_subset.py、work/diag.py、work/diag2.py、work/clusters.json、対象行リスト rows_*.jsonl）

公式台帳は変更していない。証明済み・手書き済みの行には触れていない（生成機のコードのみ変更）。PC は使用していない。gen8/calib-tl/work/ には触れていない。
