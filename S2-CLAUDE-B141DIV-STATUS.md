# S2-CLAUDE-B141DIV — B141 rule-3 divergent 保留行 再挑戦（PC Claude CLI 運用レーン）

開始: 2026-12-06 21:23 JST 割当。実行は PC Claude CLI（Haiku / claude-haiku-5-5）のみ、運用・検証は VM 側。
事前承認: ワークツリーでの git／ビルド／テスト／ファイル配置はオーナー恒常承認済み（2026-11-26＋2026-12-06 11:48）。鍵素材は絶対不可触。

## 対象確定（機械確認済み）
- 台帳 divergent（関数あるが中身が違う） verdict = **220行**（rows.json 全件パース）。
- その全220行が B141 記録（RESULT-PARTS.md）で HOLD。うち保留理由テキストに divergent と明記 = **219行**。
- 残り1行 = ledger 102（VA 00523bd0）は divergent verdict だが保留理由が 00517950 依存であり、自家 B141 再挑戦（step2-scratch-reatk-b141）が既に着地済み → 本レーン対象から除外。
- **本レーン対象 = 219行**。自家再挑戦の50行リストと機械照合し、重なり = **0件（disjoint 確認済み）**。
- ⚠ ブリーフ記載の「約279行」は記録基準の実数（219行）と一致しない。根拠のある 219行を対象とする（279 の内訳は記録に見当たらない）。
- chunk06 行322/323（VA 00529f90／00529fe0、fo3_script state.rs にカウンターパート実在・未着手保留）は対象219行に含まれ、優先確認する。

## PC 作業ツリー状態（開始時検証）
- A:\Project\openfo3-claude-b141 / branch claude-b141-draft / HEAD fbd8d4f（B141 最終命名修正）／ツリー clean。
- 開始時 Claude プロセスなし、メモリ committed 41.0%。

## 進捗
- VM 側予備調査: vm-drafts／scratch の .rs 全件に VA 直書きのカウンターパート証拠は 0件 → 再判定はコマンド名・意味検索が本筋。
- パッケージ転送済み（A:\tmp\claude-b141div\、tar SHA-256 034ba6cc…／BRIEF.md SHA-256 001fe97e… が PC 側で一致、BRIEF 末尾確認済み）。証拠として A1 着地 parse_parameters.rs と自家再挑戦の MAPPING／ParseFn support を同梱。
- **Chunk 01（50行）: 0 FULL／0 PARTIAL／50 HOLD**、コミット 21544ed（記録のみ、ツリー clean、RESULT-PARTS 50行を実測）。
  - 新知見: アクター値系の行（00521ab0 等）には fo3_script stats.rs の setav/modav 等の arm が実在するが、移植側は vm.locals 文字列マップ方式で正典の情報テーブルフラグ（IsScriptLocked 等）も SetActorValue 経路も無く、モデルを発明せずに差異を埋められない。
  - ParseParameters は PC ツリーの crates/ には未着地（証拠ファイルのみ）で ParseFn/ParamBag が無い点も保留理由として具体化された。
  - フォワーダ系の大半は転送先 callee（0050xxxx 等）がツリーに無く、本文からコマンド名も同定不能。
- Chunk 02（50行）: **0 FULL／0 PARTIAL／50 HOLD**、コミット ef3b183（実測: 記録101行・ツリー clean・RAM 53.4%）。
  - 新知見: lock/unlock（00527e70／00527fb0）は state.rs の arm が実在するが引数なしの簡易実装で、正典のロックレベル＋所有者フラグ解析と署名が違う。setenemy/setally・startconversation も同様に別モデル／スタブで、カウンターパートは「存在するが差異を埋めるには共有 arm の署名変更＝設計判断が要る」ものが複数確認された。
- Chunk 03（50行）: **0 FULL／2 PARTIAL／48 HOLD**、コミット 81ba013（実測: 記録151行＝見出し＋200行分、ツリー clean、RAM 49.0%）。
  - **行322/323 が PARTIAL で着地**: state.rs の getdefaultopen（定数 0.0 を返していた → vm.default_open_objects 集合を読む形へ）／setdefaultopen（フラグ解析＋集合への挿入・削除、引数欠落時は InvalidArguments）を実地修正。未接続分（door-state callee 00512320 は集合読みで seam 化、extra-data 更新・changed-flag 0x400000 分岐・通知・デバッグ行は未接続と記録）。
  - スコープドテスト: fo3_script 43 passed／0 failed（Claude 実行・報告値）。
  - 命名 grep: 本チャンクの追加行（+行）に対する違反 = **0件**（diff 全体の1件は既存コードの opcode コメント `FUN_GetDefaultOpen` で本チャンクの追加ではない）。
  - 他の48行にも候補 arm（isridinghorse／isessential／isactor／getdestroyed 等、別データ源・スタブ）が複数あるが、未同定 callee への置換は設計判断として保留に記録。
- Chunk 04（50行）: **0 FULL／0 PARTIAL／50 HOLD**、コミット 1a904c7（実測: ツリー clean、RAM 49.9%）。候補 isturning（movement.rs、別データ源）のみ・0052dc00 は rule 4（else 節で null の quest を参照）で保留。
- Chunk 05（最終・19行）: **0 FULL／2 PARTIAL／17 HOLD**、コミット cbb0893。
  - **行599（removespell）／行672（addspell）が PARTIAL で着地**: magic.rs の両 arm を実地修正（引数欠落時は InvalidArguments、成功時の戻り値 1.0 を正典どおりに）。スコープドテスト magic 2 passed（新規 test_b141_chunk05_spell_result_trace 含む、Claude 実行値）。
  - SetScale／AddPerk／EquipItem／UnequipItem／AddItem／ShowMessage／Say 系は arm 実在だが簡易スタブで、新規エンジンモデルが必要として保留（設計判断待ちとして記録）。

## 最終結果（全チャンク完了・VM 側で独立検証済み）
- **対象219行の歩留まり: FULL 0／PARTIAL 4／HOLD 215**。着地した4行はいずれも「カウンターパート arm が実在し、その場修正で差異の一部を閉じた」行: 322 getdefaultopen／323 setdefaultopen（state.rs）、599 removespell／672 addspell（magic.rs）。
- コミット一覧（claude-b141-draft、ローカルのみ・未プッシュ）: 21544ed（c01・記録のみ）／ef3b183（c02・記録のみ）／81ba013（c03・state.rs＋vm.rs）／1a904c7（c04・記録のみ）／cbb0893（c05・magic.rs）。ツリー clean を最終確認。
- 記録の突き合わせ: PC RESULT-PARTS.md の ledger 行 = **219件**（VM へコピー済み: claude-b141div-scratch/RESULT-PARTS.md、PARTIAL 4件を grep 実測）。
- テスト実測（VM 運用側で独立再実行）: fo3_script の新規テスト2件（test_default_open_trace／test_b141_chunk05_spell_result_trace）とも **passed**。Claude 申告値: chunk03 時点 fo3_script 43 passed、chunk05 magic 2 passed。
- 命名 grep: コード変更チャンク（c03／c05）の追加行に対する FUN_/DAT_/Cls_/GlobalObjectO2 違反 = **両方とも 0件**（c03 diff 全体の1件は既存 opcode コメントで追加行ではない）。
- RAM: 全チャンクを通じて committed 41–60%（上限85%を一度も超過せず）。Claude は常時1プロセス、フォアグラウンド実行のみ。

## カウンターパート再判定で新たに分かったこと
1. **ParseParameters（00517950）は PC ツリー A:\Project\openfo3-claude-b141 の crates/ には未着地**（A1 の着地は vm-drafts／scratch 側のみ）。このツリー基準では ParseFn seam が存在せず、00517950 依存の divergent 行はこのツリーでは下書き不能——統合ツリー側への A1 統合が前提条件。
2. divergent 行の多くは「カウンターパート arm は fo3_script に実在するが別モデル／スタブ」が実態（setav 系＝vm.locals 文字列マップ vs 正典の情報テーブル、lock/unlock＝引数なし vs 正典のレベル解析、setenemy/setally・startconversation・isturning 等）。差異を閉じるには共有 arm の署名・状態モデルの変更＝設計判断が要り、Haiku の一存では進めなかった行が大半。
3. 転送先 callee（0050xxxx／00514xxx／0055c6xx 群）はツリーに皆無で、本文からコマンド名も同定できないフォワーダ行が多数残る。
4. rule 4 の新規確認: chunk04 の 0052dc00（else 節で null の quest を参照）。
