# deleteimp レーン STATUS（2026-12-10 開始）

担当: gen8 全数生成の残件「delete expression」452 行の解消。
convert レーン申し送り（CONVERT-IMPROVE-REPORT.md）: delete はアダプタ薄規則では
解けず、emit 側に delete ノード＋デストラクタ呼出／解放の意味モデルが要る。

## 方針（設計の前提、実測・既存モデル確認済み）
- adapter の CXX_DELETE_EXPR は現状 `Fail("delete expression")`。
  `("new", ty, placement, args, count)` と対になるノード形を新設する。
- 解放側の先例: gen8 emit の `operator delete` 呼出モデルは「引数を評価して
  () を返す」＝ env の bump アロケータでは解放は観測不能で no-op。
  delete の解放部分もこれに倣う。
- 観測可能な部分はデストラクタ呼出のみ。デストラクタはメソッド名
  `"~"+ClassName`（kind "dtor"）として既存の `_find_method` /
  `_virtual_call` / `_ctor_call_on` の機構で扱える。
- C++ 意味論: delete は null チェック付き（null なら何もしない）。
  仮想デストラクタなら vtable 経由で動的型のデストラクタを呼ぶ。
- delete[] は要素数クッキーが要るが、env の new[] モデルはクッキーを
  書かない。デストラクタ持ち型の delete[] は分類で件数を確定してから扱いを決める。
- live ツリー（emit.py は emit 改善レーンが編集中）は触らない。
  作業コピーで実装し、検証済みパッチとして納品する（convert レーン方式）。

## 進捗
- 2026-12-10 開始。申し送り・パイプライン構造・既存モデルを確認。
- 対象 452 行を convertimp/data/pc_patched_final.jsonl から抽出
  → data/delete_rows.jsonl（全件 stage=convert / reason="delete expression"）。
  ユニット内訳: f3staging 394 / staging 23 / gamebryo2.2 19 / havok 10 /
  f3twins 4 / bsshader 2。
- 全 452 行の delete 使用実態の分類を実行中（classify_delete.py、
  data/classify_out.jsonl）。89 ユニット中 23 完了時点で継続中。
- 計測用パッケージコピーを構築: work/pkg/（gen8 の *.py スナップショット
  ＋ convert パッチ済み adapter）。base ハッシュ:
  emit.py（live スナップショット）md5 90892abdf88a26d8f7dbd8b2ca8f1d21 /
  adapter.py（convertimp パッチ済み）md5 316c346ac7db482a8b04e01b33d1113e。
- 実装済み（作業コピー上）:
  - adapter: CXX_DELETE_EXPR → `("delete", operand, is_array)`。
    is_array は演算子トークン（delete の直後の `[`）で判定。
  - emit: expr ディスパッチに "delete" を追加し `_delete` を実装。
    null チェック → デストラクタ呼出（仮想なら _virtual_call、
    非仮想なら _find_method＋_call_args、基底所有者は _base_offset で調整）
    → 解放は operator delete モデルと同じく no-op。
    デストラクタ持ち型の delete[] は要素数クッキー不在のため
    専用理由で GenFail（推測で埋めない）。
  - 両ファイルとも py_compile 通過。
- スモークテスト（gamebryo/havok 8 行）完了: **全 8 行が convert を通過**
  し emit 段へ進行。emit の失敗理由は全て delete 以外の既存ブロッカー
  （method declaration only ×3、unmodeled call ×2、unknown identifier、
  unexpected token、deref assign non-scalar）。delete 由来の新規失敗理由
  （delete[] 要素数・dtor declaration only 等）は 0 件。
- 分類は VM メモリ逼迫（空き約 360MB）でワーカーが落ち 34/452 行で停止。
  優先順位を入れ替え、全数 e2e 計測を先行する（失敗理由の内訳が
  そのまま分類の要点になる）。分類は計測後に標本縮小版で再開する。
- 452 行全数の e2e 計測を実行中（パッチ版 pkg、cfg モード、
  data/e2e_patched_out.jsonl）。序盤 21 行時点: 全行 emit 段到達、
  convert 失敗 0、delete 由来の失敗 0。失敗理由は既存クラス
  （method declaration only、unresolved struct、extern struct conflict、
  unmodeled call 等）。例外 1 件（ValueError '0x'）は delete 経路の
  コードではないが、ベースラインとの回帰比較で同行を確認する。
- 分類の先行分（34 行／delete 43 件）: scalar（デストラクタなし）42、
  record-virtual-dtor 1。配列形は 13 件あるが全て scalar 型で
  no-op モデルの範囲内。被演算子は UNEXPOSED ラッパーが大半。
  ※先行分は小ユニット先行の偏りあり。全数分類は e2e 完了後に
  2 ワーカーで再開する。
- e2e 全数計測 v1（451/452 行、最後の havok MOPP 行は計測継続中）:
  ok 12 / emit 段へ進行 437 / convert 失敗 2（delete 以外の
  typeid・依存型値初期化が次の障害として表面化したもの）。
  delete 起因の失敗は 5 件のみ:
  delete[] 要素数クッキー 3 件（BoolKeyS / Entry / FUN_00619130）、
  非ポインタ被演算子 2 件。
- 非ポインタ 2 件を調査: どちらも `T*&`（ポインタへの参照）ローカルに
  対する delete で、C++ では参照経由でポインタ値が読まれるのが正しい
  意味論。emit の _delete に ref 剥がしを追加（lvalue→rvalue 変換）。
  修正後 2 行とも delete を通過し、下流の既存ブロッカーへ移行した
  ことを確認（00bef620 → assign to non-scalar field、
  00634870 → member access on ref 型）。
- e2e 全数計測 v2（修正版、452/452 完了）: ok 12 / emit 438 /
  convert 2。**delete を通過した行は 447/452（98.9%）**。
  delete 起因の残件は delete[] 要素数クッキーの 3 行のみ
  （00a2ccd0 BoolKeyS、0049eed0 Entry、0063fdf0 FUN_00619130）。
  convert 失敗 2 行は delete 以外の構文（依存型値初期化・typeid）が
  先に失敗する行で、delete 自体の成否はその解消後に確定する。
  v1 で未完だった havok MOPP 行（00dd4cb0）も v2 で計測完了
  （delete 通過、emit の unresolved struct で停止）。
- 生成コードの形状確認: 仮想デストラクタ delete の実例 3 件で
  「被演算子を一時変数へ評価 → null ガード → vdisp 経由の
  デストラクタ呼出」が意図どおり出力されることを実測。
  別の 1 件（Explosion）は env 側にデストラクタが見えず no-op に
  縮退した（env 対応付けの隙間。行自体は後段ブロッカーで失敗する
  ため誤 ok にはなっていないが、モデル上の注意点として報告に明記）。
- 009c97a0 の ValueError '0x' は delete 無関係の既存弱さ
  （_num が不正な hex リテラル '0x' を解析）と特定（トレースバック確認済み）。
- パッチ生成済み: patches/adapter_delete_node.patch（25 行、
  convert パッチ済み VM/PC 両 adapter と live adapter の全てに適用可）、
  patches/emit_delete_model.patch（85 行、現在の live emit.py に適用可。
  emit レーンの同時期編集 `_delete` 呼出モデルとは非競合）。
- 回帰比較完了: 本番 ok 候補 204 行で convert 段 204/204、
  e2e 全段（段階・理由・生成モジュール SHA）204/204 が完全一致。回帰ゼロ。
- 分類の全数完了（型正規化済み、452 行／delete 式 833 件）:
  デストラクタ持ち（非仮想）368・同（仮想）329・デストラクタなし 101・
  スカラ 34・ポインタへのポインタ 1。配列形は計 75 件、うち
  デストラクタ持ち型は 18 件／16 行（第一障害として表面化は 3 行）。
  ※序盤の分類（scalar 大半）は型の ELABORATED を解決しない欠陥があり、
  正規化して再計測した数字が正。
- 最終レポート: ../DELETE-IMPROVE-REPORT.md。レーン作業は完了。
  live ツリーは未編集。公式台帳は変更していない。
