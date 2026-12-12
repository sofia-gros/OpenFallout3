# brace init 改善レポート（braceimp レーン、2026-12-10）

対象: gen8 全数生成の残件「brace init（集成体・配列の初期化リスト）」
135 行（convert 改善レーン申し送り）。方針: init-list のタプル表現を
新設し、adapter（convert）・cpp.py（テキスト側）・emit.py（生成形）
の 3 点に実装。live ツリーは未編集。納品は検証済みパッチ
`braceimp/patches/brace_init.patch`（539 行）。

注意: ここでの「convert を通過」「生成できた」は生成段の前進という
意味で、合格ではない。判定はハーネスの仕事であり、本レポートは
生成側の実測のみ。

## 実測サマリ

- 対象 135 行の同定: convertimp のパッチ後残件から reason ==
  "brace init" の 134 行 ＋ reason == "value init type kind
  TypeKind.CONSTANTARRAY" の 1 行（00a612a0、配列の値初期化）。
- convert 段の再計測（convertimp/driver.py、135 行全数）:
  **130/135 行（96.3%）が convert を通過**。残り 5 行は brace 解消後
  に次の既知障害へ移行したもの（delete expression 4 行、依存型の
  値初期化 1 行）で、brace init 自体は 135 行全てで解消した。
- emit 段の再計測（shadow ツリーで e2e cfg、135 行全数）:
  end-to-end 生成成功 1 行（00724d00）。残りは convert 5 行（上記）
  と emit 129 行で、emit 失敗理由は全て既存の emit 側障害クラス
  （呼出先解決・未解決構造体・メソッド宣言のみ等、emit 改善レーン
  の担当範囲）。**brace 起因の失敗は 0 件**。
  - 注: 初回計測で 25 行が "env" 段の NameError で落ちたが、同一行
    の単独再実行では全行が emit 段まで到達した（長時間ワーカー内
    の単位置キャッシュ汚染による計測アーティファクト。live ツリー
    での対照実行でも env は正常だった）。
- 合成テスト（braceimp/test_emit.py）: cpp パース 5 件・emit
  フィル 8 件すべて PASS（下記「生成形の検証」）。
- 回帰チェック: 本番 ok 標本 150 行で、convertimp パッチ済み
  adapter と本パッチ適用 adapter の変換タプル repr を全行比較:
  **150/150 完全一致（SAME 150、DIFF 0、FAIL 0）**。本変更は
  従来 Fail していた経路でのみ発火する追加変更であることと整合。
  （計測は 2 回に分割: 119 行＋残り 31 行。初回プロセスは VM の
  メモリ逼迫で 119 行時点で終了したため、残りを別プロセスで
  測り直した。regress_out.txt / regress_out2.txt）

## 対象行の分類（実測、braceimp/probe.py・probe2.py）

135 行の関数内にある INIT_LIST_EXPR は全 349 ノード。

- 出現位置: **100% がローカル変数宣言の初期化子**（DECL_STMT 直下
  183、リスト内ネスト 161、UNEXPOSED ラッパ経由 5）。return・
  関数引数・代入右辺での出現は 0 件。
- 型: ELABORATED（typedef 経由の構造体）237 ノード、
  CONSTANTARRAY 112 ノード。基底クラスを持つものは 0 件。
- 構造体の部分初期化: 1/237 のみ（残り 236 は全フィールド指定）。
  配列の部分初期化: 7/112。同レベルでの過剰指定は 0 件。
- 設計子（.field = / [i] =）: **0 件**（実装は防御的に持つ）。
- ネスト: 子リストを持つ親は 10 ノード（大きな多次元表）。
  要素の式は整数/浮動小数リテラル・識別子・メンバ参照・呼出・
  文字列リテラル（const char* 表と文字列フィールド）など、
  既存の adapter が変換できる通常の式のみ。
- 重要な実測: **libclang のカーソルが返す InitListExpr は
  syntactic 形**（合成テストで確認: `Outer{Inner{int,int}, float,
  int[2]}` への `{1, 2, 3.0f, 4, 5}` は波括弧なしの平坦な 5 子で
  返る）。波括弧の省略（brace elision）は機械側で処理する必要が
  あり、emit のフィルは共有ストリーム方式でこれに対応した。
  曖昧な混在形 `{1, {2}}`（配列＋スカラ）の束縛先は clang の
  semantic 形 AST ダンプで確認し、実装の規則（スカラ枠が波括弧
  つき単一要素を自分の値として受け取る）と一致させた。

## 設計と実装

### タプル表現（cpp.py / adapter 共通）

- `("initlist", ty, [elem, ...])`: ty は対象型の型タプル
  （adapter は clang の型を conv_type で正規化、テキスト側は
  文脈が型を与える位置ではその型、式位置の裸リストでは None）。
- 設計子は要素に `("desig", key, elem)` として保持（key は
  フィールド名文字列、または配列添字の式ノード）。

### adapter（work/adapter.py、convertimp パッチ済みに重ねる差分）

- INIT_LIST_EXPR: 空→従来どおり _value_init、単一スカラ→従来
  どおり要素そのもの（R10 の規則を維持）。それ以外は
  `("initlist", conv_type(c.type), [変換済み要素...])` を返す。
  ネストは expr() の再帰で自然に処理される。
- _value_init に CONSTANTARRAY / INCOMPLETEARRAY を追加:
  配列の値初期化は要素ごとの値初期化なので空リスト
  `("initlist", ty, [])` を返す（135 行目の解消）。

### cpp.py（テキスト側パーサ）

- `Parser.parse_init_list()` を新設（末尾カンマ・ネスト・設計子
  対応）。接続点は 4 箇所:
  - 宣言初期化子 `T x = {...}`（従来 ParseError だった箇所）
  - 複合リテラル `(T){...}`（キャスト経路で型を付与）
  - 直接リスト初期化 `T{...}`（後置経路、既知の構造体名のみ）
  - 式位置の裸リスト `{...}`（型は None、文脈が決める）

### emit.py（生成形）

モデル前提: 構造体・配列は fixture バイト列＋u32 オフセットで
表現されるため、集成体初期化は「確保した領域へのメンバ順の
書き込み」として生成するのが正典の計算トレースと一致する形。

- `FnCtx.expr` に "initlist" を追加（式位置）: 一時オブジェクトを
  `env.alloc` で確保しフィルして、そのオフセットを値とする。
  スカラ/ポインタ対象は単一要素への copy 初期化に帰着。
- `_decl` の接続: struct 宣言（従来は ctorinit かコピーのみ）・
  array 宣言（従来は初期化子があると GenFail）・scalar 宣言
  （テキスト側の単一要素リストの正規化）。
- フィル本体 `_fill_agg` / `_fill_struct` / `_fill_array`:
  要素ストリームを宣言順に消費する。集成体フィールドの手前で
  次要素が波括弧リストでなければ、そのフィールドがストリーム
  から直接要素を消費する（elision）。要素が対象集成体そのものの
  型の値なら全体コピーとして扱う（typeof による判別）。
  設計子は対象フィールド/添字へジャンプし、後続はその次から
  位置指定を続ける。過剰な初期化子は GenFail（黙って落とさない）。
- 値初期化（リストで覆われなかった残り）`_value_init_into`:
  スカラ/ポインタはゼロ書き込み、スカラ配列は memset 一括、
  構造体は「ユーザ定義デフォルト ctor があればその呼出のみ、
  なければ全体ゼロフィル＋暗黙デフォルト構築の効果（基底・
  フィールドの ctor 連鎖）」という C++ の値初期化規則どおり。
  宣言順に処理する（ctor メンバ初期化で既に採用されている
  「書き方順ではなく宣言順」の方針と同一）。
- char 配列への文字列リテラル: バイト列＋終端 NUL＋残りを
  ゼロフィル（`_fill_char_array`）。const char* の表は要素が
  ポインタ枠なので通常の変換（strlit→ptr）で処理される。

### 生成形の検証（合成テスト braceimp/test_emit.py、13 件 PASS）

手組みレイアウト（Inner{int,float}、Outer{Inner, int[3],
const char*, int}、WithStr{char[8], int}）に対し、生成された
Rust テキストの書き込み先オフセット・順序・変換形を照合:
elision 平坦リスト（7 要素が正しい枠へ）、波括弧つき部分初期化
（残り全て値初期化）、部分配列（末尾ゼロ）、構造体配列（2 要素目
の部分指定）、文字列→char 配列、式位置の一時オブジェクト、
設計子、過剰初期化子の拒否。cpp 側は宣言・複合リテラル・
Type{...}・末尾カンマ・設計子の 5 形が期待タプルになること。

## 残件・申し送り

- 本 135 行の emit 到達後の障害は emit 改善レーンの既存クラス
  （呼出先解決 16 件、「非スカラフィールドへの代入」7 件、
  method declaration only 等）。brace 側の追加作業は不要。
- ctor メンバ初期化子の波括弧（`field_{1,2,3}`）は今回の対象外:
  adapter の _init_items が要素をトークン列に平坦化する既存方式
  のため、集成体フィールドへの波括弧初期化は emit 段の
  "array member init" 等として残る（convert 段の 135 行には
  含まれない。件数は未計測）。
- 設計子は実データ 0 件のため、実装は合成テストのみで検証。
  並び順違反（宣言順でない設計子）は C++20 の規則として
  ジャンプ＋継続で処理するが、実データでの確認はできていない。
- パッチ適用時の注意: adapter の差分は convertimp の
  adapter_convert_rules.patch を適用した後の adapter に対する
  もの。cpp.py / emit.py の差分基準は 2026-12-10 時点の live
  ファイル（cpp.py 09:14 版、emit.py 10:13 版）で、emit 改善
  レーンの作業と重なった場合は文脈の再確認が要る。

## 成果物

- パッチ: `braceimp/patches/brace_init.patch`（適用検証済み:
  pristine コピーへ当てて作業コピーとバイト一致を確認）
- 作業コピー: `braceimp/work/adapter.py`, `braceimp/work/cpp.py`,
  `braceimp/work/emit.py`
- 計測系: `braceimp/probe.py`, `braceimp/probe2.py`,
  `braceimp/test_emit.py`, `braceimp/regress.py`,
  shadow ツリー `braceimp/shadow/`（e2e 計測用）
- 計測データ: `braceimp/data/brace_rows.jsonl`（対象 135 行）、
  `probe_out.jsonl` / `probe2_out.jsonl`（分類）、
  `convert_out.jsonl`（convert 再計測 130/135）、
  `e2e_merged.jsonl` ＋ `e2e_env_retry.jsonl`（emit 再計測）、
  `regress_out.txt`（回帰、本番 ok 標本 150 行）
- 本レーンの STATUS は `braceimp/STATUS.md`。
