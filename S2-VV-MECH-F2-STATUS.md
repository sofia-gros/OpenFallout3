# S2-VV-MECH-F2-STATUS — 修正レーン VV-MECH-F2（行 00d9ea80 / ledger-G255）

- 実施: 2026-12-07 JST / VM only
- 対象行: 00d9ea80（hkpendofstepcallbackutil.cpp）— 整列分岐マージキーの MISMATCH 修正
- 作業ツリー: `vm-drafts/vv-mech-f`（base `2c93807`、push なし）
- 前任レーン VV-MECH-F の確定済み修正仕様（S2-VV-MECH-F-STATUS.md）をそのまま適用した。
- オーナー承認: 2026-12-07 14:57 の明示承認に基づき編集・テスト・コミットを実施。execution-risk 通知による停止は発生しなかった。

## 適用した修正（`crates/fo3_physics/src/b050_end_of_step.rs` のみ）

1. `EndOfStepEntry` に `point_a_owner_offset: u32` / `point_b_owner_offset: u32` を追加（doc コメントは日本語、逆コンパイル由来の識別子なし）。
2. キー計算 `merge_key()` を追加: `((point_a_owner_offset as u64) << 32) | point_b_owner_offset as u64`。
3. `merge_entries_by_object` の比較を `av.object < bv.object` から `av.merge_key() < bv.merge_key()` へ変更。同キー時は既存列側優先の骨格は不変。新規列が空なら早期 return、新規列は統合後に空、という他の要素も不変。関数 doc のキー説明も実態に合わせて更新。
4. 回帰テスト 2 件を追加:
   - `merge_entries_uses_owner_offset_key_not_object_id`: X（object=1, キー=(5,0)）新規列 vs Y（object=2, キー=(3,0)）既存列 → 結果は Y → X の順。
   - `merge_entries_equal_keys_take_existing_first`: 両列ともキー (7,7)、識別子が異なっても既存列側が先。

## 仕様からの軽微な逸脱（1件、理由つき）

- 既存テスト `merge_entries_by_object_interleaves` の構築クロージャについて、仕様は「新フィールド既定 0」としていたが、全エントリ同キー (0,0) では正典の同キー規則により既存列が全て先行し（実測: 結果 [2,3,1,4] で 1 件失敗）、既存テストの「キー順に交互に混ざる」という検証意図と両立しない。そのため A 側オフセットに識別子の値を入れてキー順が識別子順と一致する形にし、既存テストの期待結果 [1,2,3,4] と検証意図は不変に保った。

## テスト結果

- スコープテスト: `cargo test -p fo3_physics b050`（flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、テスト後に target 削除済み）
- 1回目: 21/22（上記 interleaves のみ失敗 → クロージャ修正）
- 2回目（最終）: **22/22 passed**（基準 20 + 新規回帰 2）

## コミット

- `271aa63` — "VV-MECH-F2 fix: end-of-step merge keyed by point owner offsets (00d9ea80)"
- 変更: 1 ファイル、+59 / −4。コミット後ツリーはクリーン。

## 分類

- 行 00d9ea80: **class (b) fixed-by-me**。台帳の flip はしていない（実装レーンの権限外）。独立再照合は別レーンが行うこと。
