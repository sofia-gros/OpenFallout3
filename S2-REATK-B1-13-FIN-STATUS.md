# S2-REATK-B1-13-FIN STATUS (B1-13 統合レーン) — 完了

- 対象: f3blk_00600000 親・第1群 22 VA (drafted.tsv 確認済み)
- 下書き: ~/workspace/openfallout3/step2-scratch-reatk-b1-600000/ (test.log: 17 passed / 0 failed)
- 配置先: ~/workspace/openfallout3/vm-drafts/reatk-b1-600000 (branch reatk-b1-600000, base HEAD da77641)
- push なし (ローカルコミットのみ)

## 段階
- [x] 入力確認: PLACEMENT.md / MAPPING.md / drafted.tsv (22 VA) / test.log 読了
- [x] 禁止識別子 grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_): 配置前・配置後とも 0件
- [x] 配置 (バイト同一検証済み)
- [x] 配置コミット → 調整コミット → 修正コミット の順でコミット後にテスト実施
- [x] テスト (flock, クレート別スコープド check/test)

## 配置 (PLACEMENT.md 権威)
- measured_a.rs → crates/fo3_ui/src/measured_a.rs (sha256 f22362de… 一致, cmp 同一) + tests_a.rs → fo3_ui
- measured_b.rs → crates/fo3_navigation/src/measured_b.rs (sha256 9794f40d… 一致, cmp 同一) + tests_b.rs → fo3_navigation
- measured_c.rs 関数単位分割 (各断片は原文の逐語切り出し):
  - StateCopy/copy_state_00601080 + CellCheck/cell_flag_00600de0 → crates/fo3_gamebryo_core/src/measured_c.rs
  - LodTask/lod_task_new_006117e0 → crates/fo3_navigation/src/measured_c.rs
  - tests_c.rs: copy_state_cases + cell_flag_cases → fo3_gamebryo_core tests_c.rs; lod_task_cases → fo3_navigation tests_c.rs
- 各クレート lib.rs へ pub mod / #[cfg(test)] mod 登録

## コミット
- 配置コミット: 751931f (11 files, +546)
- 調整コミット: 23886a2 — パス書き換え4件を配置と分離して全開示:
  crate::measured_a::* → fo3_ui::measured_a::* / crate::measured_b::* → fo3_navigation::measured_b::* /
  crate::measured_c::* → fo3_navigation::measured_c::* / crate::measured_c::* → fo3_gamebryo_core::measured_c::* (いずれもテストファイルの use 行のみ)
- 修正コミット: 024f5b1 — 試行1の失敗を受け書き換えを差し戻し (下記)。テストファイルは結果としてスクラッチ原文とバイト同一。
  ※ 途中、`git add -A` が target_priv_b113 を巻き込んだ不良コミット (0a3f4f4) を作成したが、即座に reset --soft で取り消し、4ファイルのみの 024f5b1 として作り直した (履歴に不良コミットは残っていない)。

## 検証 (Window 118/123 手順)
- Cargo.lock: クローンに無し → 兄弟クローン B009 の生成済み Cargo.lock を一時コピーし、使用後削除済み。
- flock: 要求=取得 (待ち時間 0 秒, 両試行とも即時取得)。PATH export は flock 内側に記載、CARGO_BUILD_JOBS=2、CARGO_TARGET_DIR=クローン内 target_priv_b113。
- 試行回数: 2 回
  - 試行1 (2026-12-06 16:52 UTC): 全3クレート check/test 失敗。理由 = 調整コミットの fo3_*:: 書き換えがクレート内テストモジュール (lib.rs の mod tests_*) では E0433 (自クレートを extern 名で参照不可) となり、連鎖して E0422/E0425 合計 fo3_ui 44件 / fo3_navigation 49件 / fo3_gamebryo_core 10件。→ 修正コミット 024f5b1 で crate:: 形式 (原文) へ差し戻し。
  - 試行2 (2026-12-06 16:54 UTC): check は3クレート全て exit=0。test 結果 (ログ出力行からのみ採用):
    - fo3_ui: 456 passed / 1 failed (総数 457)。自レーン分 tests_a 7/7 passed。失敗1件は配置前から存在するベースコード hk_string_ptr::tests::assign_returns_the_holder_itself (hk_string_ptr.rs:108 のポインタアドレス assert、本レーンの変更ファイルに含まれない) — ベース由来の既存失敗として記録し、本レーンでは修正しない。
    - fo3_navigation: 16 passed / 0 failed。自レーン分 8/8 passed (tests_b 7 + tests_c lod 1)。
    - fo3_gamebryo_core: 1015 passed / 0 failed。自レーン分 tests_c 2/2 passed。
    - 自レーン分合計 17/17 passed (スクラッチ test.log の 17 passed と一致)。
- ログ: クローン内 test_b113_attempt1.log / test_b113_attempt2.log / test_<crate>.log / check_<crate>.log (check ログは削除済み、test ログは保持)
