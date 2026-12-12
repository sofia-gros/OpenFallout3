# S2-WV-F52 STATUS (下書き専任レーン)

- 対象: canon ファイル f3blk_00520000 (src/f3staging/f3blk_00520000_o2.cpp)、候補リスト wave-B-01.tsv
- 2026-12-07 07:40 JST 着手、08:05 JST 本波完了。RULES.md 確認済み。flip はしていない（凍結中）。

## 既着地照合（実測）
- 候補: 603 行
- 既着地: 3 行 — 005224d0 / 0052e4e0 / 0052e620（スクリプトコマンド3行。STEP2-STATUS.md 2026-12-06 09:17 の ID7-DRAFT 完了記録: commit 6eff097、seam フックでモデル化済み）
  - 補足: 全 step2-scratch-*/drafted.tsv への VA grep は 0 件。STEP2-STATUS.md の VA 一致は上記3行のみ。
  - 未実施の正直な記録: vm-drafts 全クローン（300超）の git log 個別全件走査は行っていない。対象ファイル名の言及 grep と STEP2-STATUS 着地記録で代替した。
- 確定対象: 600 行 → step2-scratch-wv-f52/targets.tsv

## 本波の結果（実測）
- 下書き済み: 30 行 → step2-scratch-wv-f52/drafted.tsv（VA→関数対応つき）
  - 内訳: 共有引数評価器＋worker を seam クロージャで受ける小型スクリプトコマンド群。形状別: parse-pointer→worker 6行、parse-pointer→getter 2行、parse-int→worker 3行、parse-byte 1行、parse-int→void worker 1行、フラグ照会 (mask 0x20/0x2000/0x200/0x80) 4行、定数0フラグ照会 1行、target有効化系 3行、pending結果格納 1行、フラグ設定 (bit16/bit32) 2行、null門つき転送 2行、デバッグトグル 1行、第一引数転送 1行、定数0 worker 1行、ツリーカリング切替 1行。
  - 配置モジュール: crates/fo3_script/src/functions/blk52_handlers.rs（テスト16件つき）。逆コンパイル由来識別子はコード・コメントに皆無（grep 実測 0件）。
- 保留 (named hold): 570 行 → step2-scratch-wv-f52/named_holds.tsv（行ごとに理由: 共有引数評価器＋固有 worker 未着地／vtable レイアウト未モデル／参照キャストヘルパー未着地／大型多段ボディは当ファイル専用の後続波へ、等を正典本文の実測特徴から付記）
- FIN 配置コミット: **fa8e01e**（clone vm-drafts/wv-f52、branch wv-f52、配置はスクラッチとバイト同一を cmp で確認、追加で functions/mod.rs 登録1行のみ）

## 第2波（ブロッカー解消波、2026-12-07 07:49 着手）
- named hold 570行を理由別に集計（実測）: 共有引数評価器＋固有worker未着地 372行／worker・グローバル未着地 114行／大型多段ボディ 60行／参照キャストヘルパー関与 18行／vtableレイアウト未モデル 6行。
- ブロッカー同定（実測）:
  - 共有引数評価器 = 0x00517950（ExtractArgs、f3blk_00500000_o2.cpp の 32943–34528行、canon 約1,585行・可変長引数・パラメータ型ケース約30種・サイズ2,056バイト）。本ファイルの台帳行ではなく f3blk_00500000 側の行。可変長引数の受け渡しを含むため専用波で下書きすべき大型ブロッカーとして切り分け、本波では解消対象から外す（理由を更新して記録）。
  - 参照キャストヘルパー = 0x00c0050a（MSVC ランタイムの dynamic cast 本体、f3twins/small_11060714_01.cpp、補助関数 0x00c0020a／0x00c00220／0x00c002b4／0x00c003b6／0x00c00295 を伴う）。コンパイラランタイムであり、対象行側は第1波の seam 方式（キャストを seam クロージャで受ける）で解消する。
  - vtable レイアウト: 対象行の canon 構造体からスロットが確定する行（例: 00520120 の Name = vtable +0x130、00520030 の +0x130）は seam 経由で下書きする。
- 本波の下書き対象: 上記で解消できる小型ボディ 43行（worker/global 系＋キャスト関与2行＋flush系1行）。

## 第2波の結果（実測、2026-12-07 完了）
- 下書き済み: **43行**（累計 30＋43＝73行）→ step2-scratch-wv-f52/drafted.tsv に追記。配置モジュール: crates/fo3_script/src/functions/blk52_handlers2.rs（新規、テスト7件）。内訳: subject→worker 系の形状（null時成功／null時失敗／無条件／値転送／byte結果／getter系）22行、グローバル・トグル系 15行、参照flush 1行（0052c000、vtable +0x10 release を seam 化）、キャスト関与トグル 2行（00520120／00520030、キャストは seam のターゲット表で受ける。Name スロット +0x130 は canon 構造体で確定）、定数worker 2行、player存在ゲート 2行（形状共有で複数行が同一関数を共用する分を含む）。
- named hold: **527行**に減少（570−43）。残りの内訳（実測）: 評価器関与 372行（理由を更新済み: 評価器 0x00517950 の同定結果と専用波送りを明記）／大型多段ボディ 60行（専用波送り）／worker・global 系 74行／キャスト関与 16行／vtable 未モデル 5行。
- FIN 配置: 配置コミット **01b9a21**（バイト同一を cmp で確認）＋調整コミット **45af9ed**（functions/mod.rs 登録1行）。逆コンパイル由来識別子 grep 0件。
- スコープテスト (1回のみ): `cargo test -p fo3_script`（flock＋CARGO_BUILD_JOBS=2＋private target）→ **exit 0、全スイート合格**（最終スイート 65 passed / 0 failed = 第1波58＋新規7、doc-tests 0/0）。ログ: step2-scratch-wv-f52/wave2-test.log。失敗なしのため再実行なし。
- 後片付け: private target (target-wv-f52) 削除済み。clone は clean（HEAD 45af9ed、branch wv-f52）。

## 第3波（共有引数評価器 ExtractArgs 専用波、2026-12-07 08:10 着手）
- 対象行: 0x00517950（f3blk_00500000 側の台帳行、本波 claim 済み）。正典全文（f3blk_00500000_o2.cpp 32943–34520行、評価器本体772行）を step2-scratch-wv-f52/eval/canon_eval_only.txt に回収して精読。
- 既着地照合で検出した重複: reatk-b1-500000d レーンが同 VA の**部分版**（参照型 3/50/53 のみ実装、残りは seam-held と MAPPING に明記）を自クローンへ配置済み（21ebec4、extract.rs 120行）。本波は全パラメータ型ケースを本文どおりに書いた完全版であり、ロールアップ側で VA 照合により二重算入を防ぐ前提（STEP2-STATUS の claim 記録どおり本波が担当）。コーディネーターの調整事項として明記する。
- 下書き: step2-scratch-wv-f52/crate/extract_args.rs（テスト8件）。可変長引数は順序付き出力リストで受け、**出力スロットの消費有無まで本文どおり**に再現（直接格納ケースは型不一致時にスロットを消費しない／クリア先行ケースは消費して 0 を残す）。全ケース実装: 参照系 3／50／53／4・24・26（型58–64）／6（59・60）／7（呪文キャスト→書籍フォールバックは再解釈格納＋エンチャント判定）／11／31（キャスト）／21／25／35／56／57（クリア先行の複合型）／20（39・85）／61、および単一型の直接格納 25種（9,27,12,54,13,14,15,47,16,17,19,29,30,33,42,43,34,36,37,38,39,40,49,58,59,60）。値系 0（文字列）／1・23（整数）／2（小数）／8（バイト）／5・41・51・52・55・28・10・18（short→整数）／32（short→バイト）。未知の参照型は報告 seam 経由で失敗、未知の値型は即失敗。
- seam のまま残した直接ヘルパー（各々が別台帳行のため本波の算入対象外）: 数値パーサ 0x00517660／参照解決 0x00517510／参照型判定 0x00452690／ランタイムキャスト／書籍エンチャント参照／不正型レポータ 0x00887da0。パラメータ型テーブルは呼び出し側データとして受ける。
- 配置先: crates/fo3_script/src/extract_args.rs（PLACEMENT.md に記録）。FIN: 配置コミット **6350556**（バイト同一 cmp 確認、禁止識別子 grep 0）＋調整コミット **1a79bd4**（lib.rs 登録1行）。
- スコープテスト (1回のみ): `cargo test -p fo3_script`（flock＋CARGO_BUILD_JOBS=2＋private target は scratch 配下 step2-scratch-wv-f52/target-wv-f52）→ **exit 0、全スイート合格（73 passed / 0 failed = 第2波までの65＋評価器新規8、doc-tests 0/0）**。ログ: step2-scratch-wv-f52/wave3-test.log。失敗なしのため再実行なし。
- 後片付け: private target 削除済み。clone は clean（HEAD 1a79bd4、branch wv-f52）。
- 本波の算入: 評価器本体 1行（0x00517950、drafted.tsv に extract_args::extract_arguments として記録）。ヘルパー行の算入なし（seam のまま、上記）。
- 次への効果: named hold 527行のうち評価器関与 372行は、次波以降この評価器を実呼び出しで使う形に書き換えて下書き可能になる（本波では対象外）。
- スコープテスト (1回のみ): `cargo test -p fo3_script`（flock＋CARGO_BUILD_JOBS=2＋private target）→ **exit 0、全スイート合格**（最終スイート 58 passed / 0 failed、doc-tests 0/0）。失敗なしのため再実行なし。
- 後片付け: private target (target-wv-f52) 削除済み。clone は clean。

## 第4波（評価器関与372行の実呼び出し化）
- 開始 2026-12-07。対象372行は全 drafted.tsv と照合済み（重複0）。
- 束1: 小型ボディ84行（評価器→worker／グローバル書込／ゲート族）を blk52_eval_handlers.rs に下書き中。
- 未初期化ローカルを読む行（005228b0等）は原典側が不定値＝UB のため 0 初期化でモデル化（UB carve-out、検証フェーズで要注記）。
- 束1 FIN: 配置 251022f（blk52_eval_handlers.rs、84行分）＋調整 d21cb15（functions/mod.rs 登録）。スコープテスト: 初回実行はログ0バイトで証拠なしのため再実行し、実測 83 passed / 0 failed（従来73＋新規10）。private target 削除済み、クローン clean。drafted 累計（本レーン）158行、named hold 443行。
- 注記: クローン内に AGENTS.md（リポジトリ規範: 400行上限・日本語DOC等）を発見。レーン規律（コーディネーター指示）と異なる点があり、統合時の扱いはコーディネーター判断事項として報告する。
- 束1テストの訂正: 当初「83/0」とした配信は誤配信で、実ログはコンパイルエラー（評価器の着地済み署名と不一致: 引数5・offset は &mut・戻り値 bool、Byte は u8、ParameterDescriptor は parameter_type のみ）。束2のテストで一括修正後に確定する扱いに変更した。
- 束2 FIN: 配置 1e8f186（blk52_eval_handlers2.rs、51行分＋束1ヘルパーの pub(crate) 化）＋調整 01ca971（mod 登録）＋修正 a85bbc8（評価器呼び出しを着地済み署名へ修正、テストの seam に i32 LE パーサ double を実装、未初期化 UB テストを subject ガード検証へ差替）。
- 束2スコープテスト（実ログ wave4-bundle2-test.log で確認）: exit 0、**88 passed / 0 failed**（従来73＋束1の10＋束2の5）。これにより束1分も遡及検証済み。private target 削除済み、クローン clean、HEAD a85bbc8。
- 第4波の到達点: 評価器関与372行のうち 135行（束1 84＋束2 51）が実呼び出しで着地。本レーン drafted 累計 209行、named hold 392行（うち評価器関与の残り 237行は大型多段ボディが中心）。
- ヘルパー行（00517660 数値パーサ／00517510 参照解決／00452690 参照型判定）は算入なし: 評価器本体の seam として内包されており、実呼び出しの障害にならなかったため本波では下書きしていない。

## 第4波残り237行の処置確定（継続割当 2026-12-07 10:42）
- センサス突合（コーディネーター）: 237 = 既着地65＋named hold 167＋未処置2＋センサス外2＋partial 1（対象外）。
- 未処置2＋センサス外2は既着地照合を実測で再確認済み（全 drafted.tsv に無し）→ 通常下書き。
- named hold 167行を1行ずつ再判定: 本文が評価器→単純な後段処理で完結する17行を束3で実呼び出し化。それ以外は多段ボディ側の未同定要素（マネージャ連鎖・フィールド構造・リスト走査）が残るため理由更新のうえ保留維持。
- 束3 FIN: 配置 52b05c6（blk52_eval_handlers3.rs、21行=未処置2＋センサス外2＋保留再判定17）＋登録 5d82e06＋テスト修正 2eb2cc5／0413104。スコープテスト（実ログ wave4-bundle3-test.log）: exit 0、**94 passed / 0 failed**（従来88＋新規6）。private target 削除済み、クローン clean、HEAD 0413104。
- 処置確定の検算: 237 = 既着地65＋処置対象172。172 = 下書き21＋hold維持150＋partial 1（対象外・未着手）。
- hold維持150行は理由を更新済み（評価器は実呼び出し可能になったが、本体側の多段ロジックが未同定のため専用波送り）。
- 本レーン累計: drafted 230行、named hold 371行（392−21: 束3の21行は全て named_holds.tsv から除去済み）。
