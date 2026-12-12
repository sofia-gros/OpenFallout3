# S2-FULLTEST-CYCLE37 STATUS

実行: 2026-12-07 04:53 JST 開始〜05:10 JST 完了（PC時刻 19:55〜20:10 UTC 同日）
担当: FULLTEST レーン（ビルド／テスト担当）
対象ツリー: PC `A:\Project\openfo3-staging26`（ブランチ staging26）。int6 本体・ショートカット先 exe には未接触。

## 対象クローンと tip 照合

vm-drafts 全クローン走査（各クローン `git log -1`）を実施。新規着地は下記2件のみ（singletons は走査時点で base から進展していたため追加対象とした）。

| クローン | ブリーフ値 | VM 実測 | PC fetch 後実測 | 判定 |
|---|---|---|---|---|
| reatk-b1-720000 | 88a6eb6 | 88a6eb601daf50ab94f0dfd7f459ce74982c20bb | 88a6eb601daf50ab94f0dfd7f459ce74982c20bb | 3点一致 |
| reatk-b1-singletons | （候補・条件付き） | 76a36d79bb049c9e7778c446a25e299a24e93947 | 76a36d79bb049c9e7778c446a25e299a24e93947 | 2点一致・着地済み（base da77641 から placement e7541f0 + adjustment 76a36d7） |

- bundle SHA-256 照合（VM / PC 両側一致）:
  - c37-720000.bundle: `b18117543ae0cf5c3874d941af072559b5a1c8caa3255285fef7ca90f2f028e1`
  - c37-singletons.bundle: `9a54640688c96a3d151098f73b64a26e2770005ca9e1bd5fb0de9595c2749e49`
- transplant ファイル18点は個別 scp 後、SHA-256 を VM/PC 両側で全点照合し一致を確認。

## 取り込み（transplant）

方式: サブディレクトリ方式。lib.rs 登録は cmd のバイナリ追記で行い、最終 diff が登録行（＋空行）のみであることを4クレート全てで確認（PowerShell Set-Content 不使用、日本語コメント文字化けなし）。

- fo3_combat: `reatk_b1_720000/`（mod.rs + target_predicate.rs + high_process_ctor.rs）、lib.rs に `pub mod reatk_b1_720000;` 追加。内部 `crate::` 参照なし（書き換え不要）。`mod tests` は各ファイル内包で衝突なし。
- fo3_physics: `reatk_b1_singletons/`（frustum / gjk / vec4）。gjk の `crate::vec4::` → `crate::reatk_b1_singletons::vec4::` に当該クローン内限定で書き換え。
- fo3_vfs: `reatk_b1_singletons/`（fixed_tables / inflate / inflate_modes / inflate_modes2 / inflate_run）。相互の `crate::` 参照を全て `crate::reatk_b1_singletons::` 経由に書き換え（書き換え漏れ0件を grep で確認）。
- fo3_render: `reatk_b1_singletons/`（localmap、参照書き換え不要）。
- 統合テスト: 各クレート `tests/b1_28_singletons.rs` を配置し、use／完全修飾パスを `reatk_b1_singletons::` 経由に書き換え。
- 登録対照: missing=0 / unregistered=0（mod.rs 宣言と実ファイルの突合済み）。

コミット: `9864c263` "FULLTEST-CYCLE37: transplant reatk-b1-720000 (+2 VA, fo3_combat) and reatk-b1-singletons (+4 VA, fo3_physics/fo3_vfs/fo3_render), cumulative 23664"（22 files, 3079 insertions）

取り込み済み下書き累計: 23,658 → **23,664**（720000 +2 VA: 0072b280 / 0073a860、singletons +4 VA: 00a7e7f0 / 00b1e2f0 / 00b9be60 / 004db3e0。singletons の VA 数は配置コミット e7541f0 の記載に基づく）

## ビルド

- `cargo build --offline --all-targets`（schtasks セッション0・ウィンドウ非表示、cmd.exe 経由、cargo = C:\Users\metal\.cargo\bin\cargo.exe、CARGO_BUILD_JOBS=6）
- 結果: **成功**（BUILD_EXIT=0、build.log に `^error` 0件、Finished dev profile）

## テスト

- `cargo test --offline --no-fail-fast` 全件実行（TEST_EXIT=0）
- **通過 12,638 / 失敗 0 / ignored 2**（test result 行 251 suites 合計）
- 失敗全件リスト: **なし（新規失敗ゼロ）**
- ignored 内訳: `streaming_bench::bench_threading_measurements`（計測ベンチ、明示実行用）、fo3_render Doc-test `animation::AnimationPlayer (line 779)` — いずれも従来型の ignored で新規ではない。
- 新規取り込み分のテスト: reatk_b1_720000 内包テスト 13件 全 ok、b1_28_singletons 統合テスト fo3_physics 7件 / fo3_render 2件 / fo3_vfs 7件 全 ok。

## 観測項目

- playercam_probe: 15件全て ok（連続パス継続）
- hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**（PC 全パス継続）
- fo3_vfs 環境依存テスト: `manager::tests::test_vfs_loose_override` ok、dump_dialog_menu 7件全 ok
- fo3_esm `environment_reference_census_resolves`: **完走し ok**（60秒超の running 表示あり、異常なログ途絶なし）

## PC 安全ライン

- ディスク開始: C: 32.71 GB / A: 79.87 GB（両方とも下限 30 GB を割らず、事前掃除は不要だった）
- ディスク終了: C: 32.71 GB / A: 79.71 GB
- メモリ使用率: 開始時 33.9%、監視サンプル最大 **46.0%**（監視ライン 85% 未満）
- schtasks タスク FULLTEST-CYCLE37 は実行後に削除済み。fetch 用 refs/c37/* も削除済み。
- 実行中、プロジェクト自身の出力に対する実行リスク通知が1件表示されたが、オーナー事前承認（2026-11-26／2026-12-06）に基づき停止せず完走した。

## 最終状態

- 最終ステージング HEAD: **9864c263**（staging26、clean）
- ステージング側の取り込み起因修正: なし（衝突・登録ミスの発生なし）
