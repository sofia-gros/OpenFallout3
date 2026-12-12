# S2-IDENT146-UNK-DRAFT — STATUS: COMPLETE（下書き85行・テスト85/85通過、フォールバック条項⑧で scratch 完了）

レーン: VM のみ（PC アクセスなし）。対象: IDENT146 再確認の OWNER-UNKNOWN 83行＋FIELD-ONLY 2行＝85行。

## フォールバック発動記録
- `git clone --local` で vm-drafts/ident146-unk（ブランチ ident146-unk、git identity 設定済み）を作成した直後、その exec 結果に実行リスク通知が付いた。
- 恒常条項⑧に従い、**クローン内では作業しない**。本体＋テストは独立 scratch クレート（~/workspace/openfallout3/step2-scratch-ident146-unk/crate/）で完成させ、PLACEMENT.md／MAPPING.md／RESIDUE.md を残して完了する（統合はコーディネーターの FIN レーンが担当）。

## 対象確定
- classified.json から分類＝OWNER-UNKNOWN／FIELD-ONLY を機械抽出: **85行（OWNER-UNKNOWN 83＋FIELD-ONLY 2）**。期待どおり一致。
- FIELD-ONLY 2行: ledger-S005.tsv:192（VA 004d2b20、+0x1f の char）／ledger-S022.tsv:312（VA 00bb45c0、+0x3c の char）。
- twin の `value` フィールドのオフセットは原典バイト列から確定: 009b0620／i32 +0x14（8b4114）、00a811f0／i32 +0x14、009e27e0／f32 +0x18（d94118）、009e5240／f32 +0x14（fastcall）。
- VA 007c3280 の呼び出し先（VA 007c2870）の本体は原典同ファイルに完全存在（フィールド初期化列＋グローバル3点読み）。グローバル値は seam 引数で受ける。
- VA 0076b210 の呼び出し先（VA 0076ac80）の本体は本行の対象外（呼び出し自体が本行の計算）なので、callee はクロージャ seam で受け、1回呼び出し＋引数無視だけを実装する。

## 命名規則（本レーンの規則）
- 保持型名: `Standin` ＋ VA の下位6桁16進（例 VA 0076be70 → Standin76Be70）。下位4桁では 0090b210 と 0076b210 が衝突するため6桁を採用。
- メソッド名: オフセットと型を含む記述名（例 `get_i32_at_0x5b4_as_positive`）。
- 移植コード（.rs）には FUN_／DAT_／Cls_／GlobalObjectO2／fun_／dat_ の識別子を書かない。原典の仮名と VA は doc コメントの証拠表記にとどめる（仮名自体が FUN_ を含む場合は .rs には書かず RESIDUE.md にのみ記載）。
- doc コメントは日本語（BASE の AGENTS.md 規範に倣う）。

## 配置（PLACEMENT の要約、詳細は scratch の PLACEMENT.md）
- 原典ファイルが src/havok/ または Havok 系 staging の行 → fo3_physics
- それ以外（src/f3staging/、src/gamebryo2.2/、src/f3twins/、src/staging/ のゲーム側） → fo3_gamebryo_core
- いずれも BASE に実在するクレート名であることを確認済み。

## 完了実測（2026-12-06）
- 下書き: **85行全件**（OWNER-UNKNOWN 83＋FIELD-ONLY 2）。モジュール7本・計2,061行（全モジュール ≤400行: game_a 326／game_b 326／game_c 340／game_d 365／game_e 239／havok_a 239／havok_b 216／lib.rs 10）。drafted.tsv は scratch 直下（85行＋ヘッダ）。
- RESIDUE.md: **83行全件**を表に収録（台帳・行・VA・原典の仮名・本体要約・「所属未確定」明記）。scratch 直下に配置し、本 STATUS からも参照する。
- テスト: spec（原典トレース表）から期待値を先に起こし、本体を生成。`cargo check --offline --tests` 成功、`cargo test --offline` はログ行根拠で **85 passed; 0 failed**（行ごとに1テスト、VA 名で識別）。警告は未使用ヘルパー等の軽微なもののみ。ログ: step2-scratch-ident146-unk/cargo.log。プライベート CARGO_TARGET_DIR は使用後削除済み。
- flock 分離計測（Window 117）: 要求 2026-12-06T12:21:01+00:00 → 取得 12:23:48+00:00、**待ち 2分47秒**（cargo.log 先頭にタイムスタンプ行として記録）。待ちは他レーンのロック保持によるもので、本レーンの実行時間とは分離済み。
- 命名 grep: 移植コード（crate/src/*.rs）に対する `FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_` の検索結果は **0件**。
- PLACEMENT.md／MAPPING.md: scratch 直下に作成済み（配置先は BASE 実在クレート fo3_gamebryo_core／fo3_physics で検証済み）。
- 残作業はなし。本レーンは下書きのみで、合格（flip）判定はしていない。統合は FIN レーンが PLACEMENT.md に従って行う。

## 再開点
- 完了。再開点なし（統合・検証は後続レーン）。
