# braceimp レーン STATUS（2026-12-10 開始）

担当: gen8 全数生成の残件「brace init（集成体・配列の初期化リスト）」135 行の解消。
convert 改善レーンの申し送りを引き継ぐ独立レーン。live ツリー（gen8/ 直下）は
編集しない。納品は検証済みパッチ＋ BRACE-IMPROVE-REPORT.md（gen8 直下）。
公式台帳は変更しない。生成成功は合格ではない（判定はハーネス）。

## 申し送りの要点（実測、convert レーン最終報告より）
- パッチ後残件 704 行のうち brace init 135 行（多要素 134＋配列の値初期化 1）。
- 失敗箇所: adapter の INIT_LIST_EXPR（expr 位置・DECL_STMT 初期化子）で
  Fail("brace init")。R10 で空/単一要素（スカラ・ポインタ）は通過済み。
- init-list 表現が cpp.py・emit.py の双方にない。テキスト側 cpp.py も
  `T x = {...}` で ParseError("brace init unsupported")。
- ctor メンバ初期化子の `{...}` は adapter _init_items がトークン列化して
  処理済み（対象外のはずだが分類で確認する）。

## 対象行
- convertimp/data/pc_patched_final.jsonl の reason == "brace init" 134 行を
  braceimp/data/brace_rows.jsonl に抽出済み（残り 1 行＝配列の値初期化は
  別 reason のため後で同定する）。

## 分類結果（実測、probe.py / probe2.py、data/probe_out.jsonl）
- 対象 135 行すべて同定（134 行 reason="brace init" ＋ 1 行
  00a612a0 reason="value init type kind TypeKind.CONSTANTARRAY"＝
  配列の値初期化）。
- INIT_LIST_EXPR は全 349 ノード。出現位置は 100% が VAR_DECL
  初期化子（DECL_STMT 直下 183、リスト内ネスト 161、UNEXPOSED
  ラッパ経由 5）。return／引数／代入位置は 0 件。
- 型: ELABORATED（typedef 経由の構造体）237、CONSTANTARRAY 112。
- 設計子つき: 0 件（実装は防御的に持つが実データには無い）。
- 配列: 部分初期化 7/112、同レベル過剰 0。要素型は USHORT 49・
  ポインタ（const char* 表）18・INT 11・構造体 8・2 次元 6 他。
- ネスト: 子リストを持つ親は 10 ノード（大きな多次元表）。
- libclang のカーソルは syntactic 形（省略波括弧は展開されない:
  合成テストで実測）。よって emit 側で brace elision を処理する
  設計が必須だった。

## 作業ステップ
1. [完了] パターン分類（上記）。
2. [完了] 実装（作業コピー braceimp/work/）:
   - adapter: INIT_LIST_EXPR → ("initlist", ty, elems)（多要素・
     集成体）。_value_init に CONSTANTARRAY の空リスト追加。
   - cpp.py: parse_init_list 新設。宣言初期化子・複合リテラル
     (T){...}・Type{...}・式位置の裸リストを同じタプルへ。
     設計子は ("desig", key, elem)。
   - emit.py: ("initlist", ...) の実体化（一時オブジェクト）と
     _fill_agg（宣言順フィル＋ elision 対応の共有ストリーム＋
     残りの値初期化）。_decl の struct/array/scalar 各分岐に接続。
3. [完了] 対象クラス行での再計測:
   - convert 段（driver、135 行）: **130/135 が convert を通過**。
     残り 5 行は brace 解消後に次の既知障害へ移行（delete expression
     4 行、依存型の値初期化 1 行）＝ brace init 自体は全行で解消。
   - emit 段（shadow ツリーで e2e cfg、135 行）: end-to-end 生成
     成功 1 行。残りは convert 5 行＋ emit 129 行で、理由は全て
     既存の emit 側障害クラス。**brace 起因の失敗は 0 件**。
     （初回の env 段 NameError 25 行は計測アーティファクトで、
     単独再実行で全行 emit 段到達を確認済み。）
   - 合成テスト（braceimp/test_emit.py）: cpp パース 5 件＋ emit
     フィル 8 件すべて PASS（elision・部分初期化・構造体配列・
     文字列→char 配列・一時オブジェクト・設計子・過剰初期化子の
     拒否）。生成コードのオフセット・順序・ゼロフィルを目視確認。
   - 回帰チェック（本番 ok 標本 150 行）: **150/150 変換タプル
     完全一致**（119＋31 の 2 回に分割計測）。
4. [完了] パッチ: patches/brace_init.patch（539 行、adapter は
   convertimp パッチ済みに重ねる形、cpp.py/emit.py は live 基準）。
   適用検証済み（pristine コピーへ当てて作業コピーとバイト一致）。
   最終報告は ../BRACE-IMPROVE-REPORT.md。レーン作業は完了。
