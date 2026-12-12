# S2-REATK-B1-14B-FIN STATUS (B1-14B 統合レーン) — 完了

- 対象: f3blk_00560000 251–500行帯 31 VA (drafted.tsv 確認済み)
- 下書き: ~/workspace/openfallout3/step2-scratch-reatk-b1-560000b/ (test2.log: 31 passed / 0 failed)
- 配置先: ~/workspace/openfallout3/vm-drafts/reatk-b1-560000b (branch reatk-b1-560000b, base HEAD da77641, clean)
- オーナー事前承認: git/ビルド/テスト恒常承認済み。push なし (ローカルコミットのみ)

## 段階
- [x] 入力確認: PLACEMENT.md / MAPPING.md / drafted.tsv (31 VA) / test2.log 読了
- [x] 禁止識別子 grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_): 配置前 0件
- [ ] 配置 (PLACEMENT.md 権威、連続行範囲の逐語抽出、再結合バイト同一を検証)
- [ ] 配置コミット → 調整コミット の順でコミット後にテスト実施
- [ ] テスト (flock, クレート別スコープド check/test)

## 配置方針 (PLACEMENT.md 解釈)
- band_a: 0056af90/00570ad0 → fo3_physics、それ以外 → fo3_gamebryo_core
- band_b: 0056ccd0 → fo3_navigation、00564030 (topic init) → fo3_ui、それ以外 → fo3_gamebryo_core
- band_c: 00560dd0 (race output) / 00566640 (chunk load) → fo3_esm、それ以外 → fo3_gamebryo_core
- band_d: 005700f0/0056a790/0056b0a0 → fo3_physics、00564cd0/005672e0 → fo3_ui、00575a30 → fo3_gamebryo_core
- band_e: 全体 → fo3_gamebryo_core
- 各クレート src/reatk_b1_560000b/ サブディレクトリに配置し lib.rs 登録。テストも同振分で分割 (計31件 = scratch 31件)
- [x] 配置完了: 35ファイル配置 (band_e 全体は cmp バイト同一、その他は連続行範囲抽出で再結合バイト同一を assert 検証 + mod.rs新規5 + lib.rs 5クレート登録)。配置後も禁止識別子 grep 0件。
- [x] 配置コミット: 9b4dab2 (40 files, +1259)
- [x] 調整コミット: 811c24a — テスト16ファイルの先頭に use 行追加のみ: use crate::reatk_b1_560000b::<band>::*; (クレート内テストモジュールのため crate:: 形式、B1-13教訓どおり extern 名は使わない)。ソース本体には crate:: 参照なしのため書き換えなし。新規 mod.rs 5件は配置コミット側 (モジュール宣言のみ)。
- Cargo.lock: クローンに無し → 兄弟 B009 の生成済み Cargo.lock を一時コピー (使用後削除)
- 段階: テスト実行中
- [x] テスト完了 (試行1回、再試行なし): flock REQ 1796576717 → ACQ 1796576887 (待ち 170秒)、全完了 1796577067。check は5クレート全て exit 0 (cargo check --offline --tests -p <crate>)、CARGO_BUILD_JOBS=2、CARGO_TARGET_DIR=クローン内 target_priv_b114b (使用後削除)、一時 Cargo.lock も使用後削除、git status clean。ログ: クローン内 test_b114b_attempt1.log (件数はログ出力行からのみ集計)
  - fo3_gamebryo_core: 1033 passed / 0 failed — 自レーン分 20/20
  - fo3_physics: 48 passed / 0 failed — 自レーン分 5/5
  - fo3_ui: 452 passed / 1 failed (test exit=101) — 自レーン分 3/3。失敗1件は既知 flaky 嫌疑 hk_string_ptr::tests::assign_returns_the_holder_itself (配置前から存在するベースコード、本レーン変更ファイル外) — 記録のみとし修正しない
  - fo3_esm: 397 passed / 0 failed — 自レーン分 2/2
  - fo3_navigation: 9 passed / 0 failed — 自レーン分 1/1
  - 自レーン合計 31 passed / 0 failed = scratch test2.log の 31 passed と一致
- 完了: 配置コミット 9b4dab2 + 調整コミット 811c24a。push なし (ローカルコミットのみ)
