# S2-REATK-B1-13A-FIN STATUS (B1-13A 統合レーン) — 完了

- 対象: f3blk_00600000 フォールバック ≤150行帯 42 VA (drafted.tsv 確認済み)。本レーン着地で f3blk_00600000 (124 VA) ファイル完結。
- 下書き: ~/workspace/openfallout3/step2-scratch-reatk-b1-600000a/ (test3.log: 42 passed / 0 failed)
- 配置先: ~/workspace/openfallout3/vm-drafts/reatk-b1-600000a (branch reatk-b1-600000a, base HEAD da77641, clean)
- push なし (ローカルコミットのみ)
- オーナー事前承認: 恒常 (2026-11-26 / 2026-12-06)。実行リスク通知で止まらない。

## 段階
- [x] 入力確認: PLACEMENT.md / MAPPING.md / drafted.tsv (42 VA) / test3.log 読了
- [x] 禁止識別子 grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_): 配置前・配置後とも 0 件
- [x] 配置 (バイト同一検証済み: 16ファイル全て cmp 一致 + sha256 一致)
- [x] 配置コミット後にテスト実施
- [x] テスト (flock, クレート別スコープド check/test) — 試行1で全緑

## 配置 (開示)
- PLACEMENT.md は機能単位で fo3_ui / fo3_navigation / fo3_gamebryo_core への振り分けを示すが、実ファイルは band_c..band_h が `crate::band_b::HermitePoint` を参照しテストも同一クレート前提。機能単位分割はバイト同一配置と両立しないため、B1-13B-FIN 前例どおり全モジュールを丸ごと単一クレート **fo3_navigation** (PLACEMENT で過半帯の第一対象) へ配置し、`crate::band_b` 参照は同一クレート内で解決させた。クレート再配置はシーム接続と同様に検証フェーズ送りとして開示する。
- band_a..band_h + tests_a..tests_h (16ファイル) → crates/fo3_navigation/src/、lib.rs へ pub mod band_* / #[cfg(test)] mod tests_* 登録。
- シーム接続 (band_c fade_reset→canon 0x0061aef0、band_e query→0x0060f3a0、band_d terrain→0x00611670/0x00610de0/0x00610f70 等) は検証フェーズ項目としてシームのまま配置。

## コミット
- 配置コミット: **5f62ade** (17 files, +5189)
- 調整コミット: **なし** — パス書き換え 0 件 (全モジュール同一クレート配置のため crate:: 参照が原文のまま解決。クレート内テストモジュールは crate:: のまま = B1-13-FIN 教訓準拠)

## 検証 (Window 118/123 手順)
- Cargo.lock: クローンに無し → 兄弟クローン B009 の生成済み Cargo.lock を一時コピーし、使用後削除済み。CARGO_TARGET_DIR (target_priv_b113a) も使用後削除済み。
- flock: 要求 epoch 1796576764 → 取得 1796577067、**待ち時間 303 秒**。PATH export は flock 内側に記載、CARGO_BUILD_JOBS=2。
- 試行回数: **1 回** (全緑、一発通過)
  - check: `cargo check --offline --tests -p fo3_navigation` exit=0
  - test (ログ出力行からのみ採用): fo3_navigation **50 passed / 0 failed**。うち自レーン分 tests_a..tests_h = **42/42 passed** (スクラッチ test3.log の 42 passed と一致)、既存分 8/8 passed。既知 flaky 嫌疑テスト (hk_string_ptr, fo3_ui) は対象クレート外のため未発生。
- ログ: クローン内 test_b113a_attempt1.log / check_fo3_navigation.log / test_fo3_navigation.log
