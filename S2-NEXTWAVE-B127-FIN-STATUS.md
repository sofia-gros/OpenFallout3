# S2-NEXTWAVE-B127 FIN STATUS

- 開始: 2026-12-06 17:14 JST / VM側のみ（PC全面禁止・ゲーム中）
- 事前承認: プロジェクトワークツリーでの git／ビルド／テストはオーナー事前承認済み。実行リスク通知が付いても停止しない。
- モード: 下書き最大化（flip なし、台帳 TSV 書き換えなし）
- 対象: B127-DRAFT scratch の実装 91行分（pure/flagged/state/wrappers の4モジュール＋期待値テスト3件）。named-hold 288行は対象外。
- 作業クローン: ~/workspace/openfallout3/vm-drafts/b127（branch nextwave-b127-draft、base da77641 無変更を確認済み）
- 配置方針: PLACEMENT.md は配置先候補（主として fo3_gamebryo_core／fo3_esm、書式系は fo3_ui 候補）とし最終判断は統合側。行分割による意味変更リスクを避けるため、4モジュール一括で fo3_gamebryo_core へ `b127_pure.rs` / `b127_flagged.rs` / `b127_state.rs` / `b127_wrappers.rs` として配置し lib.rs に登録する。テストは crates/fo3_gamebryo_core/tests/b127_expectations.rs へ移植。
- 禁止パターン grep: scratch の src/tests 全体を `FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_` で grep し **0件**（grep exit=1）を確認。判定保留なし。
- 配置完了: 4モジュールを fo3_gamebryo_core/src/ へ b127_*.rs としてコピーし **cmp＋sha256 でバイト同一を検証**（pure f14cd00f… / flagged cc475a1f… / state 3243c326… / wrappers 05339b6d…）。lib.rs 末尾に pub mod 4件を登録。
- 意味を変えない調整（全件開示）: ①ファイル名に b127_ 接頭辞を付与（内容不変）。②テストファイル tests/b127_expectations.rs の use パス3行のみ読み替え: `b127_draft::{flagged,pure,state}` → `fo3_gamebryo_core::b127_{flagged,pure,state}`。それ以外の変更なし。
- 進捗: 配置を先にローカルコミットする。
- **配置コミット完了: 7615b1a**（base da77641 の上、6 files changed, 1031 insertions）。push なし（ローカルのみ）。
- テスト実行（単一 flock 取得内で check→test 連続実行、CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR は実行後削除済み、--offline 必須遵守）:
  - 1回目: flock 待ち 40秒。取得後に cargo が PATH 未設定で command not found（環境問題、check 失敗ではない）。scratch の run_tests.sh と同じ toolchain PATH を追加して再実行。
  - 2回目: **flock 待ち 128秒**（START 1796544970 → ACQUIRED 1796545098）。`cargo check --offline --tests` **成功（CHECK_RC=0）**。`cargo test --offline` 実行（TEST_RC=101、下記失敗のため）。
  - **B127 期待値テスト: 3 passed / 0 failed**（flagged_traces / dist_and_vec_traces / state_traces、tests/b127_expectations.rs が実際に走ったことを出力で確認。scratch 実測 3/0 と一致）。
  - ワークスペース全体: **2490 passed / 3 failed**。失敗3件は全て fo3_vfs の tests/dump_dialog_menu.rs（test_find_tai / test_read_tai_content / test_check_tai_entries）で、Windows PC の実ゲームデータパス `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data` を直接読むため VM では NotFound になる**既存の環境依存失敗**。B127 の変更範囲（fo3_gamebryo_core のみ）とは無関係。
- **着地行数: 実装 91行分**（pure 16＋flagged 約37＋state 約17＋wrappers 約21、ROWS.md 内訳どおり）。
- 完了: 2026-12-06 17:2x JST。台帳 TSV 書き換えなし、flip なし、PC アクセスなし。
