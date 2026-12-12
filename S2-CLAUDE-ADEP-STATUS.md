# S2-CLAUDE-ADEP STATUS（Claude CLI 下書きレーン・カテゴリA依存行 77行）

開始: 2026-12-06 21:23 JST。事前承認: プロジェクトワークツリーでの git／ビルド／テスト／ファイル配置はオーナー恒常承認済み（2026-11-26＋2026-12-06 11:48）。実行リスク通知が付いても停止せず継続（オーナールール 2026-11-26）。鍵素材は絶対不可触。Claude 実行は PC 側のみ（ssh-pc.sh、窓非表示）、運用・検証は VM 側。

## 対象確定の内訳（機械復元・実測）

### A2 波（40行）— 出所: step2-scratch-hold-cluster/cluster.py の単独明示ブロッカー再計算（integrated_holds.tsv カテゴリA、証拠テキスト中の呼び先トークンがちょうど1件の行）
- 004547d0 単独: 15行 — 005416a0, 005446d0, 00544ff0, 00545380, 00546fa0, 00548420, 0054a080, 0054d290, 0054eb10, 00550ed0, 00551600, 005522c0, 00552920, 00558180, 0055c910
- 00454480 単独: 10行 — 00541540, 00545010, 005459d0, 00549e90, 0054a180, 0054d440, 00551040, 00552070, 00552450, 00552b10
- 004487d0 単独: 8行 — 00546190, 005463d0, 00546920, 00547920, 0054a620, 0055e470, 0055ead0, 0055efa0
- 0054a930 単独: 7行 — 00551130, 00554cd0, 00555180, 005552e0, 00557cd0, 0055f490, 0055f640
- 合計 40行。cluster_a.tsv の rows_where_sole_named_blocker（15/10/8/7）と完全一致。
- **除外**: 00c0050a 単独 7行（00544980, 00545210, 005454e0, 005460c0, 005472a0, 0054e5b0, 005535e0）は A2-FIN の判定どおり seam-only（CRT・現代化層、seam バインドは統合層の作業）であり下書き対象外。ブリーフの「40行」に 00c0050a は含まれない（着地 d4fd99b の explicit_callees.rs に seam は既在）。

### A5 波（24行）— 出所: step2-scratch-reatk-a4/per_row_deps.json で unresolved == {006195d0} ちょうどの行
00617a80, 0050ef00, 0050f530, 0050ff10, 00510490, 005106b0, 00511990, 00511bd0, 00511d40, 00511f00, 00512110, 005122d0, 00512b00, 00513650, 00513df0, 005143b0, 0051e970, 0051ea30, 0051ea40, 0051ea70, 0051ed90, 0051ef60, 0051f450, 0051f4b0（24行、cluster_a2.tsv の 006195d0 sole=24 と一致）

### A6 波（13行）— 出所: per_row_deps.json で unresolved が単独の行
- 00600960 単独 5行: 005eb290, 005eb2f0, 005eb3e0, 005ec100, 006060b0
- 00766020 単独 3行: 006f6fd0, 006f7020, 006f9c70（関与5行のうち 005a6360／005118f0 は他の未解消依存も持つため対象外）
- 006cd570 単独 5行: 006e0670, 006e06d0, 006e0750, 006e0840, 006e18e0
- 合計 13行。A6 MAPPING.md の単独阻害数（5/3/5）と一致。

### 重なり除外
- drafted.tsv 群（maxdepth 3 の全 drafted*.tsv）との重なりチェック完了: **対象77行との一致 0件**（grep 実測、ヒットなし）。census／holds／ledger ファイルへの出現は保留行としての記載であり下書き済みではないため除外理由にならない。
- 着地済み呼び先自体（004547d0 等）は対象に含めない（対象は依存行側のみ）。
- BRIEF 検証: 126行、末尾（End-of-chunk behaviour 節）まで完全であることを確認済み。CANON-BODIES.md は 5,106行・77行分全件マーカー抽出成功（欠落0）。

## 実行計画
- PC: A:\Project\openfo3-claude-adep を openfo3-claude-pilot3 からローカルクローン、ブランチ claude-adep-draft、identity 設定、push なし。
- 正典本文: PC 側に f3_decomp が無いため、VM の f3_decomp から77行分の原典本文を抽出した CANON ファイルを A:\tmp\claude-adep\ へ配置しブリーフから参照させる。
- チャンク: A6（13行）→ A5（24行）→ A2（40行、ファイル群で分割可）の順。各チャンク後にコミット／RESULT-PARTS／命名 grep／スコープドテストを VM 側で検証。
- RAM: 開始時 PC 実測 31.4%（≤85% 条件クリア）。

## 進捗
- [x] 対象確定（77行）
- [x] 重なりチェック完了（0件）
- [x] PC クローン作成: A:\Project\openfo3-claude-adep（openfo3-claude-pilot3 からローカルクローン、ブランチ claude-adep-draft、base d0b2c46、identity 設定済み、push なし）
- [x] CANON 抽出・配置: A:\tmp\claude-adep\CANON-BODIES.md（157,072 bytes）＋ refs 5件（explicit_callees.rs / console_print.rs / element_table_reset.rs / debug_log_forward.rs / forwarded_member_getter.rs）＋ BRIEF.md（7,188 bytes）を scp 配置し PC 側でサイズ一致を確認
- [x] BRIEF 作成・検証（126行・末尾確認済み）
- [x] チャンク A6 完了・検証済み: コミット 7643bc2（12ファイル）。**完全8／部分4／保留1**。
  - 保留: 005eb2f0（resize 経路が live count を超えて読む＋アロケータ／転送先 005c44f0 未着地——理由は RESULT-PARTS に具体記録）。
  - 部分: 006e0670／006e06d0（006d6cd0 seam）、006e0840（0049da00 seam）、006e18e0（006e15f0 seam）。
  - 検証: RESULT-PARTS の行別内訳と突合 OK。変更ファイル限定の命名 grep = **0件**（ツリー全体では基底コード由来の既存ヒットがあるため対象外として記録）。テスト: Claude 実行の fo3_gamebryo_core 全体 1180 passed（うち A6 新規 42）、fo3_esm lib 358 passed。lib.rs.bak 2件（Claude の副産物、未追跡）は削除済み、ツリークリーン。RAM 39.2%。
- [x] チャンク A5 完了・検証済み: コミット 8af9dda（9ファイル、965行）。**完全21／部分3／保留0**。
  - 部分: 005106b0（Predicate vtable slot seam）、00511bd0（0044df30 seam）、00513df0（valid vtable slots seam）。
  - 検証: RESULT-PARTS の A5 節 counts 行（21/3/0）と行別内訳が一致。新規ファイル（adep_a5.rs 293行／adep_a5_report.rs／テスト2件／console_print.rs 配置）の命名 grep = **0件**。fo3_ui lib.rs の差分は登録1行のみ（同ファイルの grep ヒット15件は基底ツリー既存の doc コメントで本チャンクの差分外）。テスト: adep_a5 スコープ 24/0、fo3_script／fo3_ui 全体も通過（Claude 実行・RESULT 記録）。ツリークリーン、.bak なし。
- [x] チャンク A2a 完了・検証済み: コミット 142ed8f（11ファイル）。**完全14／部分9／保留2**。
  - 保留: 005459d0／00552070（未着地の呼び先と原典で確定しないレイアウトが必要——理由は RESULT-PARTS の A2a 節に記録）。
  - 検証: RESULT-PARTS の A2a 節 counts 行（14/9/2）と一致。変更ファイルの命名 grep = **0件**。テスト: fo3_esm 全体 447 passed / 0 failed（Claude 実行・RESULT 記録）。ツリークリーン、.bak なし。

## 最終記録（2026-12-06 22:01、オーナー決定による停止）

オーナー決定（2026-12-06 21:46）: Claude の下書き投入を終了。本レーンは実行中だったチャンク A2a の区切りで停止し、新規チャンク（A2b）は開始しない。

### 到達範囲
- 対象 77行のうち **62行を処理**（A6 波 13行全件、A5 波 24行全件、A2 波 40行のうち A2a 分 25行）。
- 歩留まり合計（Claude 下書き・累計には算入しない）: **完全43／部分16／保留3**（A6: 8/4/1、A5: 21/3/0、A2a: 14/9/2）。

### コミット一覧（PC: A:\Project\openfo3-claude-adep、ブランチ claude-adep-draft、push なし）
- 7643bc2 ADEP A6（13行: 完全8／部分4／保留1）
- 8af9dda ADEP A5（24行: 完全21／部分3／保留0）
- 142ed8f ADEP A2a（25行: 完全14／部分9／保留2）
- 基底: d0b2c46（openfo3-claude-pilot3 の claude-pilot3-b012 からローカルクローン）

### 未着手の残り（15行）
- A2b 分: 004487d0 単独依存 8行（00546190, 005463d0, 00546920, 00547920, 0054a620, 0055e470, 0055ead0, 0055efa0）＋ 0054a930 単独依存 7行（00551130, 00554cd0, 00555180, 005552e0, 00557cd0, 0055f490, 0055f640）。原典本文は A:\tmp\claude-adep\CANON-BODIES.md（VM 側コピー: ~/workspace/openfallout3/claude-adep-work/CANON-BODIES.md）に抽出済みで、自前レーンが引き継ぎ可能。
- 別枠: 00c0050a 単独 7行は seam-only（CRT・現代化層）のため当初から対象外。

### テスト実測（全て Claude が PC で実行し RESULT-PARTS.md に記録、VM 側で counts 行と突合済み）
- A6: fo3_gamebryo_core 全体 1180 passed（A6 新規 42）、fo3_esm lib 358 passed
- A5: fo3_script adep_a5 スコープ 24/0、fo3_script／fo3_ui 全体通過
- A2a: fo3_esm 全体 447 passed / 0 failed

### 命名 grep
- 各チャンクの変更ファイル限定で FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ = **全チャンク 0件**（A5 の fo3_ui lib.rs ヒット15件は基底ツリー既存 doc コメントで差分外と確認済み）。

レーン終了。
