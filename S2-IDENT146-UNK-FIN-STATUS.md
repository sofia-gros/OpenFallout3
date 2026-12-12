# S2-IDENT146-UNK-FIN — STATUS: COMPLETE（配置85行・テスト実測 gamebryo 1079／physics 62・対象分85件全通過）

レーン: VM のみ（PC アクセスなし）。対象: IDENT146 OWNER-UNKNOWN 83行＋FIELD-ONLY 2行＝85行の下書き（scratch 完成済み）をクローンへバイト同一配置。

## 事前検証
- scratch: ~/workspace/openfallout3/step2-scratch-ident146-unk/ モジュール7本・計2,061行、drafted.tsv 85行＋ヘッダ、PLACEMENT/MAPPING/RESIDUE あり。
- クローン vm-drafts/ident146-unk 再利用: HEAD da77641cf698fe9289a6333d83c8ab726a6182ca (=BASE da77641)、branch ident146-unk、git status clean、identity sofia-gros <sofiagros4@gmail.com> 設定済み。
- 配置先: PLACEMENT.md 通り game_a..e (66行分) → fo3_gamebryo_core、havok_a/b (19行分) → fo3_physics。ファイル名衝突なし。
- スタンドイン保持型 doc コメントの「所属未確定」注記: 全7モジュールに存在を確認（配置後も全7ファイルに残存、7件）。
- RESIDUE.md は配置していない（残件台帳は scratch と STEP2-STATUS 側で追跡）。

## 配置（バイト同一・PLACEMENT 読み替えなし）
- fo3_gamebryo_core/src/: ident146_unk_game_a.rs (326行)／game_b.rs (326)／game_c.rs (340)／game_d.rs (365)／game_e.rs (239)
- fo3_physics/src/: ident146_unk_havok_a.rs (239)／havok_b.rs (216)
- cmp: 全7ファイル OK。sha256 一致: game_a 1fa6b3e691ff961780ee39f9a316d186af50ac92b10c5191ce51cd2d085924f1／game_b a10797a248b3910034ee41ee79a25514c75b77237fccc153401b45bd9187f390／game_c de22ab01b666350ff0e872828c138e1767b12f00724f5db1c673f89506e8ae3c／game_d 709bc71dd1400d19c7dc2c2a598cc3b254c0bcb00a7ac233e73fb300c6bb853a／game_e 2f34eaa27a073d32a4b13e3e192543511fe014a38f5da9ad79bae18a1249a21b／havok_a 69f5ee77f4cec5afb79bbe826891234e7531444a53133d99e9f177ef730e749e／havok_b c364c29fd0bc2bce909b4107a8e4e8f1756969acc44b8e043eb6c7e659a788df
- lib.rs 登録: fo3_gamebryo_core に game_a..e の5件、fo3_physics に havok_a/b の2件を pub mod 追加（別コミット不要分＝登録は配置コミットに含む。モジュール本体の読み替えは一切なし）。

## コミット
- 事前コミット（配置→コミット→テストの順）: e054ad5 "Place IDENT146 OWNER-UNKNOWN/FIELD-ONLY drafts (85 rows) into fo3_gamebryo_core and fo3_physics"（9 files, 2058 insertions）。push なし。テスト後も git status clean。

## テスト実測（ログ S2-IDENT146-UNK-FIN-test.log の出力行根拠）
- 単一 flock 取得内で逐次実行（-p 別々、--offline、CARGO_BUILD_JOBS=2、PATH は flock 内側で export、プライベート CARGO_TARGET_DIR は使用後削除済み）。
- flock 待ち分離計測: 要求 2026-12-06T12:25:09+00:00 → 取得 12:26:48+00:00、**待ち 1分39秒**。解放 12:30:33+00:00。
- fo3_gamebryo_core: check exit 0。test result 行: 1079 passed; 0 failed ＋ 0 passed（doctest）→ **計 1079 passed / 0 failed**。うち ident146_unk_game_* は 66件全て ok。
- fo3_physics: check exit 0。test result 行: 59＋1＋2＋0 → **計 62 passed / 0 failed**。うち ident146_unk_havok_* は 19件全て ok。
- 対象85件: 66＋19＝**85 passed / 0 failed**（FAILED 行 0件）。

## 命名 grep
- 配置 .rs に対する FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_ = **0件**。

## 残作業
- なし。合格（flip）判定はしていない（統合配置のみ）。
