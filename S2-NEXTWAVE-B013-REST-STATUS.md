# S2-NEXTWAVE-B013-REST STATUS — 完了 (下書き)

日時: 2026-12-06 13:59 JST。VM下書きレーン。コミット c9bf91a (branch nextwave-b013-rest-draft, clone vm-drafts/b013r)。
注記: セットアップ時のプロジェクト自身の git 出力に実行リスク通知が付いたが、オーナー事前承認（恒常ルール）に基づき記録の上で継続（AGENTS.md 2026-11-26 指示）。PASS自己認証はしていない（下書きのみ）。

## 対象確定 (41行)
rows.json 72行 − Claude着地31行 = 41行。着地済みは PCコミット 5ccd1ca の b013_* モジュール名と FLEET-RESULT-B013.md の記述内容（populate/check_valid/orthonormal/check_positive/breakable_info/extend_ray/PointTable 等）から行対応を推定し、合計31行で FLEET 記載数と一致させた。詳細: step2-scratch-nextwave-b013-rest/target-determination.md。

## 行別表
実装 (中核計算フル, シームは被呼出のみ):
- G185:2,4,5 (phantom dispatch) / G189:5 (symmetric packet) / G193:2,4,5 (list agent) / G195:2 (defaulting forward) / G198:2,3 (slot mask, pair flags) / G216:2,3,4 (extended mesh) / G221:2,3 (mopp forward) / G226:10,11 (convex translate) / G238:2,3 (heightfield flag/table) / G243:4 (multiray statistics) / G261:4 (=1) / G270:2 (=0xc) / G273:8,12 (forward invoke, =0)
部分 (中核＋名前つきシーム明示):
- G141:5,6 (AABB tree / filter rays: プロファイル・木処理・バンドルはシーム、walk_sectors の呼出後位置進行は安全側に変更した差異あり) / G195:3,4 (sector walk / collect) / G198:4 (extended result: 割当・本計算・復元はシーム) / G215:2,3,4 (integrate job / jacobian build / distributed kdtree) / G221:5 (mopp process) / G226:12 (translated cast) / G238:4 (destroy) / G243:6 (multiray AABB: 初期 min/max テーブル値は特定不能のため引数シーム)
保留 (理由つき, 偽スタブなし):
- G141:4 — トレースに本文なし（他行からの呼出シグネチャのみ）
- G270:5 — トレースが仮想呼出一覧のみで本文なし
- G273:6 — トレースが割当/解放の宣言のみで本文なし
- G261:6 / G265:4 / G272:4 — b013_constraint_data の orthonormal 系1件がこの3行のどれか特定不能。二重実装回避のため保留（要: 着地コード実物での照合）

## テスト
cargo test -p fo3_physics b013r (flock, CARGO_BUILD_JOBS=2, scratch内プライベート target, toolchain 1.95.0): **32 passed / 0 failed** (新規 b013r テスト32件)。触ったファイルの警告 0（既存 mopp 等の警告は対象外）。target dir は削除済み。
