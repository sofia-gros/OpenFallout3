# S2-NEXTWAVE-B126-FIN STATUS

- 開始: 2026-12-06 17:18 JST / VM側のみ（PC全面禁止・ゲーム中）
- 事前承認: プロジェクトのワークツリーでの git／ビルド／テストはオーナー事前承認済み。実行リスク通知が付いても停止せず統合を完遂する。
- 対象: B126-DRAFT scratch（step2-scratch-nextwave-b126/crate/、scratch commit c227cff）の本体54行分。named-hold 319件は対象外。台帳TSV書き換え・flip禁止。
- 配置先（先行バンドル B123–B125 と同形）: crates/fo3_gamebryo_core/src/nw_b126_{pure_fns,getters,lists,wrappers}.rs、テストは crates/fo3_gamebryo_core/tests/nw_b126_traces.rs、lib.rs へ4モジュール登録。
- 作業クローン: vm-drafts/b126（branch nextwave-b126-draft、base da77641）

## 進捗
- [x] 命名grep確認: scratch の src/tests 全体を `FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_` で grep し 0件（ヒットなし）。判定理由記録の対象となる記述的英語名の部分一致もなし。
- [x] 配置＋バイト同一検証: 本体4ファイルは cmp/sha256 でバイト同一を確認（pure_fns af28846d…, getters 9cb9c814…, lists b034783f…, wrappers f9a1d59d…）。調整は全件で次の2種のみ: (1) lib.rs へ pub mod 4行追加、(2) テストファイル先頭の use パス4行を `b126_draft::{pure_fns,getters,lists,wrappers}` → `fo3_gamebryo_core::nw_b126_{...}` へ読み替え（diff で当該4行以外同一を確認）。着地行数: 本体 727行（109+125+184+309）＋テスト 332行。
- [x] 配置コミット: d562848（6 files, 1064 insertions、ローカルのみ）
- [x] flock内 cargo check/test（再取得1回で完遂）

## 完了記録
- 着地行数: 本体 727行（nw_b126_pure_fns 109 / nw_b126_getters 125 / nw_b126_lists 184 / nw_b126_wrappers 309）＋テスト 332行、計 1,064 insertions。対象54行分（PLACEMENT.md の54アドレス）。
- 配置ファイル: crates/fo3_gamebryo_core/src/nw_b126_{pure_fns,getters,lists,wrappers}.rs、crates/fo3_gamebryo_core/tests/nw_b126_traces.rs、lib.rs 登録4行。
- 調整の全件: (1) lib.rs へ pub mod 4行追加、(2) テストの use パス4行のみ読み替え（上記）。本体4ファイルはバイト同一（cmp＋sha256 一致）。
- テスト実測: cargo check --offline --tests -p fo3_gamebryo_core 成功。cargo test --offline -p fo3_gamebryo_core: lib 単体テスト 1013 passed / 0 failed、nw_b126_traces 38 passed / 0 failed（scratch 実測 38/0 と一致を確認）、doc-test 0件。テストが実際に実行されたことを Running 行と test result 行で確認。
- flock 待ち時間: 1回目 865秒（取得後 cargo が PATH 外で未実行）、再取得 1,566秒。実行自体は check 26.85秒＋test コンパイル込みで取得後約68秒。プライベート CARGO_TARGET_DIR（b126-fin-target）は実行後削除済み。
- コミットハッシュ: d562848（branch nextwave-b126-draft、base da77641、ローカルのみ・push なし）。作業ツリー clean。
- 台帳TSV書き換えなし、flip なし、PC アクセスなし。
