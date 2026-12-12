# S2-VV-83 STATUS — 00556810 (g1k NPC) 分岐R 配置修正

開始: 2026-12-07 22:33 JST。対象スクラッチ: step2-scratch-reatk-b1-540000 のみ。PC 不使用。

## 適用仕様 (出典: S2-RA-89-STATUS.md)
1. 分岐R の呼び出しを dialogue 入口内側 (magic 失敗分岐) から外し、入口条件が偽のときに実行。この経路では item:delete 無し。
2. 入口真 + 非プレイヤー起動 + magic 失敗時は P/Q どちらも実行せず末尾の item:delete のみ。
3. 分岐R 内部: activator package 型==2 では SetProcessTarget(activator,2) のみで短絡。型!=2 の else 側でのみ後続を実行し、target ブロック/face/v-call はいずれも target!=プレイヤー の内側。
4. 既存テスト vv80_npc_dead_branch_q_aim_failure_and_r_object_path の R 部を入口条件偽の条件へ書き換え。

## 正典での自己確認 (仕様を鵜呑みにしない確認)
- 対象: f3_decomp/src/f3staging/f3blk_00540000_o2.cpp の TESNPC::FUN_00556810 (ファイル行 35030–35335)。
- 方法: 文字列/コメントを除去した上で括弧 { } の深さを機械集計し、主要行の本文と突き合わせた。
- 結果 (仕様と一致、正典優先の食い違いなし):
  - dialogue 入口条件 if は行 35128–35132 で開き、行 35263–35264 で閉じる。`delete pDialogueItem` (行 35262) はその内側。
  - その直後の `else` (行 35265) が開くブロック (行 35266–35315) に RemoveItem(true) (行 35272) + take 相当 (行 35273) + return true が入る。すなわち分岐R は入口条件の else 側であり、入口内側の magic 失敗分岐 (行 35227 の else if magic チェック) ではない。
  - 分岐R 内: package 型==2 の if (行 35277–35280) は SetProcessTarget(activator,2) のみ。その else (行 35281–35314) 内に proc-target:activator:1 と、`if (target != プレイヤー)` ブロック (行 35285–35313) があり、target ブロック・face・v-call は全てその内側。
  - よって RA-89 の修正仕様 1–3 は正典本文と一致する。

## 作業経過
- 正典確認完了 → 修正実装完了 → テスト実行完了 (2026-12-07 22:4x JST)。専用 CARGO_TARGET_DIR は終了後削除済み。

## 実装内容 (スクラッチ step2-scratch-reatk-b1-540000/src/g1k.rs)
- activate_npc: npc_branch_r の呼び出しを dialogue_entry 内側の magic 失敗分岐から外し、`else` (入口条件が偽) 側へ移動。この経路では item:delete を実行しない。入口真 + magic 失敗時は P/Q どちらも走らず末尾の item:delete のみ (コメントで明記)。
- npc_branch_r 再構成 (正典行 35265–35315 対応):
  - package 型==2: proc-target:activator:2 のみで短絡し、残りを実行しない。
  - 型!=2 の else 側でのみ proc-target:activator:1 (型!=1 のとき) を実行。
  - target ブロック / face / v-call を全て `!target_is_player` の内側へ移動。target ブロックには正典どおり target != activator 条件も含む (従来の下書きはこの条件が target ブロックに無かったため、正典に合わせて追加)。

## テスト (スクラッチ src/tests3.rs)
- 既存 vv80_npc_dead_branch_q_aim_failure_and_r_object_path の R 部を書き換え: 入口条件偽 (非プレイヤー起動・target 非プレイヤー) で R が走り remove-item:1 + take + return true、item:delete 無しを固定。Q 部は不変。
- 新規判別テスト 3 件:
  - vv83_npc_branch_r_runs_only_when_dialogue_entry_false: 入口偽で R 末尾 (proc-target / target ブロック / face / v-call) が走り、delete・menu:4 が無いこと。
  - vv83_npc_entry_true_magic_failure_deletes_only: 入口真 (target=プレイヤー・package 型0) + magic 失敗 + object cast 失敗でも R は走らず (remove-item:1 / take / proc-target / menu:4 全て無し)、item:delete のみ。
  - vv83_npc_branch_r_package_type2_short_circuits: 入口偽 + package 型2 で proc-target:activator:2 のみ。target ブロック・face・v-call は武装済み条件でも発火しないこと。

## テスト結果 (ログ裏付け)
- 実行: flock -w 1800 ~/workspace/.cargo-build.lock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR (vv-83/target、終了後削除)。cargo は rustup toolchain 1.99.1 の bin を PATH に追加して実行 (このシェルでは cargo が PATH 未登録だったため)。
- ログ: ~/workspace/openfallout3/vv-83/cargo-test.log を実際に読み、確認した結果: **64 passed / 0 failed** (単一テストバイナリ、doc-tests 0 件)。新規 vv83 テスト 3 件と書き換えた vv80 テストはいずれも `ok` をログで確認済み。

## 備考
- vm-drafts 同期なし、PC・凍結ペイロードには一切触れていない。逆コンパイル由来の識別子は移植コード/コメントに含めていない。
