# S2-NEXTWAVE-B058-FIN STATUS（最終）

- 完了: 2026-12-06。VM のみで作業（PC 接続なし）。push なし（ローカルコミットのみ）。
- 先行: S2-NEXTWAVE-B058-DRAFT（対象 74 行＝実装 72 ＋ 部分 2 ＋ 保留 0、scratch 側テスト 26/0）。本レーンは配置・登録・テスト・コミットのみ。本体の書き直し・拡張なし。

## 配置（PLACEMENT.md 対応表どおり）

作業クローン: ~/workspace/openfallout3/vm-drafts/b058（branch nextwave-b058-draft、base da77641）

| ファイル | 配置先 |
|---|---|
| b058_point3_interp.rs / b058_point3_extra.rs / b058_mesh_update.rs / b058_mesh_update2.rs / b058_crt_callbacks.rs / b058_crt_callbacks2.rs | crates/fo3_gamebryo_core/src/（各 lib.rs に pub mod 登録） |
| b058_linear_cast.rs / b058_linear_cast2.rs | crates/fo3_physics/src/（lib.rs に pub mod 登録） |
| tests/b058_tests_a.rs（15 件: point3＋mesh） | crates/fo3_gamebryo_core/tests/b058_tests_a.rs |
| tests/b058_tests_b.rs 前半（7 件: linear cast） | crates/fo3_physics/tests/b058_tests_b.rs |
| tests/b058_tests_b.rs 後半（4 件: CRT） | crates/fo3_gamebryo_core/tests/b058_tests_b.rs |

- gamebryo_core 側 6 モジュールは scratch とバイト同一（cmp で確認）。
- 例外 2 件（配置表が要求する import パス調整のみ、意味変更なし）:
  - b058_linear_cast.rs / b058_linear_cast2.rs は `crate::b058_point3_interp` を参照するが、point3 は別クレート配置のため `fo3_gamebryo_core::b058_point3_interp` へ書き換え（同一アイテムへの参照。fo3_physics は既に fo3_gamebryo_core に依存）。差分は各 1 行のみ（diff で確認）。
  - 統合テストは配置先クレート名に合わせて `use` のクレート名のみ差し替え（b058_draft → fo3_gamebryo_core / fo3_physics）。テスト本体は不変。

## テスト（クローン側で実測）

- flock -w 1800 ~/workspace/.cargo-build.lock ＋ CARGO_BUILD_JOBS=2 ＋ プライベート CARGO_TARGET_DIR（scratch 内 fin-target、終了後削除）で実行。
- 1 回目: フィルタ文字列 `b058` を付けたためテスト関数名に一致せず 0 件実行（バイナリ内件数 15/4/7 は確認）。フィルタなしで再実行し実測:
- **26 passed / 0 failed**（b058_tests_a 15 ＋ gamebryo b058_tests_b 4 ＋ physics b058_tests_b 7）——scratch 側 26/0 と一致。
- 警告: 触ったファイル（b058_* 全ファイル＋両 lib.rs）は警告 0。ビルド全体では既存ファイル由来の警告あり（fo3_physics/src/mopp/splitter.rs の unused mut 等、本レーン未編集分）。

## コミット

- `d1c18ec` "B058 draft integration: point3/mesh/CRT modules into fo3_gamebryo_core, linear cast into fo3_physics (74 ledger rows)"（13 files, +2268）。作業ツリー clean。push していない。

## 着地

- B058 の 74 行（実装 72 ＋ 部分 2）が作業クローンへ着地として数えられる状態になった。
