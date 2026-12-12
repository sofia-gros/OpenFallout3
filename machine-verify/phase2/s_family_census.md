# S 形状（静的初期化子）同族センサス — 台帳全件走査結果

作成: 2026-12-10 / 補助レーン（VM テキスト解析のみ）。**公式台帳は変更していない。**
対象: `~/workspace/openfallout3/audit/chunks/ledger-S*.tsv` 全 52 チャンク・全 42,167 行。
成果物 TSV: `s_family_census.tsv`（本センサス該当 3,204 行、列: va, category, type, canon_file, verdict, located, located_unit, located_port_fn, port_location_present, port_location, pilot_executed, chunk）。

## 結論（先に数字）

- 厳密同族（ca 型＋f4 型）は **1,727 行**。
- 試作で実行済みの 18 行（ca 9＋f4 9）は、現在の台帳では全行とも verdict=「関数あるが中身が違う」に既に変わっている（下記注記）。
- **未実行の厳密同族は 1,709 行で、その全行が verdict=合格。すなわち取り消し候補の母数は 1,709 行**（ca 1,296＋f4 413）。
- 曖昧な近縁行（グレー）は別枠で 1,477 行あり、うち合格は 335 行。黙って同族に含めても落としてもいない（§4）。

## 1. 使ったパターン（canon_trace テキストへの部分文字列／正規表現判定のみ。推測分類なし）

台帳の VA 表記は `0x` 付きと無しが混在するため、全行で VA を `0x`＋8 桁小文字に正規化して照合した。

| 型 | 判定パターン（canon_trace に対して） |
|---|---|
| ca | 次の 3 つを全て含む: `Setting::Setting()` ／ `->Register(this)` ／ `atexit(` |
| f4 | 正規表現 `CALL DAT_[0-9a-fA-F]+\.FUN_[0-9a-fA-F]{8}\(&DAT_[0-9a-fA-F]+, DAT_[0-9a-fA-F]+\) ; CALL atexit\(` に一致 |

f4 パターンの根拠: 既知 9 行の実例抽出。8 行は構築子 `FUN_00430ff0`（float 設定、RegisteredBase 系）、1 行（0x00c9da50）は構築子 `FUN_00575370`（float 設定、Setting 系）で、構築子アドレスは単一ではない。共通形は「引数なし初期化子が `DAT_` オブジェクトへ（名前ポインタ, 既定値ポインタ）で構築子を呼び、直後に `atexit(` を呼ぶ」であり、上記正規表現はこの形そのもの。ヒットした 422 行は全行とも difference 列に "named float setting object" の記述があり（機械確認済み）、全行が `src/f3twins/f004_0.cpp` に属する。構築子の内訳: FUN_00430ff0=393、FUN_0043b950=13（ListenerBase 系 float）、FUN_00575370=9（Setting 系 float）、FUN_004913e0=7（NativeSettings Setting 系 float）。

## 2. 厳密同族の集計

### 型別 × verdict 別

| 型 | 合格 | 関数あるが中身が違う | 合計 |
|---|---|---|---|
| ca | 1,296 | 9 | 1,305 |
| f4 | 413 | 9 | 422 |
| 合計 | 1,709 | 18 | 1,727 |

「中身が違う」18 行は試作実行済み 18 行とちょうど一致する（ca 9 行・f4 9 行とも全行）。

### ユニット（canon_file）別

| 型 | ユニット | 件数 |
|---|---|---|
| ca | src/f3staging/f3blk_00ca0000_o2.cpp | 1,305 |
| f4 | src/f3twins/f004_0.cpp | 422 |

厳密同族はこの 2 ユニットにのみ存在する（他ユニットへの広がりはパターン上なし）。

### located / port_location

- located_joined.json（全 275 件）との照合: 厳密同族で located なのは **18 行のみ＝試作実行済み行ちょうど**。未実行の同族行は 1 行も located されていない（＝実行ハーネスの対象にまだ入っていない）。
- 台帳 port_location: 厳密同族 1,727 行は**全行「-」（無し）**。

### 未実行の同族行

| 区分 | 件数 |
|---|---|
| 厳密同族の総数 | 1,727 |
| 試作実行済み（現在は全行「中身が違う」） | 18 |
| **未実行の同族行** | **1,709** |
| **うち verdict=合格（取り消し候補の母数）** | **1,709（ca 1,296＋f4 413）** |

注記: 試作時点で「PASS 19 行に実測差」とされた行のうち、本センサス対象の 18 行（ca 9＋f4 9）は、走査時点の台帳では既に全行「関数あるが中身が違う」になっている。located_joined.json 側の gt は全行 PASS のまま。本報告は台帳の現 verdict をそのまま集計したもので、台帳への書き込みは一切行っていない。残る 1 行（ce 型 0x00ce6ed0）は §4 グレーC に機械的に入る（後述）。

## 3. 参考: 台帳全体の atexit 行

canon_trace に `atexit(` を含む行は台帳全体で 3,996 行（合格 2,642／現代化層 1,284／中身が違う 18／未実装 32／データ差異 17／NOT-YET-READ 3）。本センサスはそのうち S 形状（設定登録型初期化子）に限った抽出であり、atexit 行全部が同族ではない。

## 4. グレー（パターンに部分的にしか合わない行。含めも落としもしていない）

合計 1,477 行（合格 335／現代化層 1,125／データ差異 17）。全行 TSV に category 付きで収録。

### グレーA: Setting 構築＋atexit はあるが、トレース内に Register の記述がない — 1,105 行

- 内訳: 合格 3／現代化層 1,102。ユニット: f3blk_00cc0000_o2.cpp=1,102、f3blk_00ca0000_o2.cpp=3。
- 代表例 0x00ca3930 のトレース末尾に "ctor body of Setting not spelled out in this unit (extern Setting only)" とあり、Register が無いのは形状差ではなく**トレースの省略**である可能性が高い。ただしテキストだけでは断定できないため同族に入れていない。
- 現代化層 1,102 行は cc ブロック側の分類であり、合格の取り消し母数には直接関わらないが、形状としては最も同族に近いグレー。

### グレーB: 構築＋Register(this)＋atexit の形だが、クラスが Setting でない — 7 行（全行 合格）

- RegistrySetting（5 行、例: 0x00ca27f0）、Setting2（2 行、例: 0x00ca5670）。全行 f3blk_00ca0000_o2.cpp。
- ca と同じユニット・同じ形（構築子内で FUN_00403080＋`->Register(this)`、atexit 登録）だが、対象クラスが別。vtable 取り違えが起きる条件は ca と似るため、実行確認の優先度は高いと考える（判断材料として挙げるに留める）。

### グレーC: 型付き設定の登録初期化子だが、引数がリテラル文字列（staging 方式）— 237 行

- 構築子別: FUN_0043b7f0=193（合格 154／現代化層 22／データ差異 17）、FUN_005752c0=36（全行 合格、文字列設定）、FUN_00491570=8（全行 合格、int 設定）。
- トレース形: `CALL ....FUN_0043b7f0("uInterior Cell Buffer:General", 3u) ; CALL atexit(...)` のように名前と型付き既定値をリテラルで渡す。f4 の DAT ポインタ形とは記述方式が違うため別枠にした。
- difference 列には "writes the name and typed default into a live Setting object held by the Setting-manager singleton" と書かれた行が 110 行（全行 合格、f3blk_00c80000_o2.cpp）あり、正典が実行時登録を行う点は f4 と同種。
- **ce 型の既知行 0x00ce6ed0 はこのグレーC（FUN_0043b7f0）に機械的に分類される**（対象は Obj クラスで Setting ではない。試作で「別件」とされた扱いと矛盾しない）。この行は located 済み（located_port_fn: initialize_setting_ini2_i_console_visible_lines_menu）で、本センサス全体で located なのは試作 18 行＋この 1 行の計 19 行。

### グレーD: Setting 構築はあるが atexit がない — 5 行

- Setting＋Register(this) はあるが atexit がない: 0x00cac000（合格）1 行。
- Setting 構築のみで、atexit の代わりに FUN_00c00d1f 経由の登録を使う形: 0x00cad380、0x00cb9df0、0x00cba930（いずれも合格）、0x00cdf090（現代化層）。

### グレーE: SettingT テンプレート初期化子の散文方式トレース — 123 行（全行 合格）

- 全行 f3blk_00ce0000_o2.cpp。トレースが散文形式で、`SettingT<GameSettingCollection>` の静的レコードを vtable 経由 `Register(&...)` で登録し、`atexit(0x00d94b00) via 0x00c00d1f` で破棄登録する形。ca の 3 条件（`Setting::Setting()` 等の記号形）には一致しないため別枠。
- 代表例 0x00ce0170 のトレースには、正典レコードの vtable として **0x00db3a94**（試作で「正典の正しい vtable」とされた値）が明記されている。移植側がこの値を再現しているかはテキストからは判定できない。
- なお `SettingT<` を含む行は他に 4 行あるが、デストラクタ／テンプレート定義／生成エントリであり初期化子ではないため、確認の上で除外した（VA: 0043ba00、00575420、011f94ec、011f9694）。

## 5. 手順の再現性

- 走査は Python（csv モジュール、タブ区切り）で全 52 チャンクを読み、§1 のパターンを canon_trace 列に適用した。分類は排他（1 行＝1 category）。
- TSV の各行には出所チャンク名（chunk 列）を付けた。
- 数字はすべてスクリプト出力に基づく。台帳・located_joined.json への書き込みは行っていない。
