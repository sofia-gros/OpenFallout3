# S2-FULLTEST-CYCLE38 STATUS

実行: 2026-12-07 05:12–05:37 JST（ビルド／テスト担当レーン FULLTEST）
対象: PC ステージングツリー A:\Project\openfo3-staging26（ブランチ staging26）。int6 本体・ショートカット先 exe には触れていない。

## 対象クローンと tip 照合（3点: ブリーフ / VM 実測 / PC fetch 後実測）

vm-drafts 全クローンを走査（各クローン git log -1）し、新規着地は下記2件のみ（tip が da77641 のままのクローンは未着地として対象外、その他は既取り込み済みシリーズ）。

| クローン | ブリーフ | VM 実測 | PC fetch 後 | 行数 | 配置クレート |
|---|---|---|---|---|---|
| reatk-b1-unbucket | bcab07f | bcab07f85c846d5ee9739e1c0eb0d40fc8e6b96d | bcab07f85c846d5ee9739e1c0eb0d40fc8e6b96d | +32 | fo3_gamebryo_core |
| adep2 | 4142aa5 | 4142aa52d88b97d3bd957b566f6534e7595104a3 | 4142aa52d88b97d3bd957b566f6534e7595104a3 | +15 | fo3_esm |

bundle SHA-256（VM / PC 両側一致）:
- reatk-b1-unbucket.bundle: 0dd50542d493b3de5b5088655bf1b19589cd73cb7ada2fae36565e9fe45e5dc4
- adep2.bundle: 98cdbde40d093e0eaebd3ab98a75ff4e9c702d64d409422a44e9ca5a1a117d9b

## Transplant

- 方式: サブディレクトリ方式。reatk-b1-unbucket はクローン側で既に `reatk_b1_unbucket/`（mod.rs + 6ファイル）として配置済みのためそのまま配置。adep2 は `crates/fo3_esm/src/adep2/`（mod.rs 新規 + chunk_loaders_a.rs / chunk_loaders_b.rs / predicate_users.rs）に配置し、統合テストは `crates/fo3_esm/tests/adep2_trace_tests.rs` に配置。
- 書き換え（クローン自身のモジュール内に限定・開示）: chunk_loaders_b.rs の `crate::chunk_loaders_a::` → `crate::adep2::chunk_loaders_a::`（1箇所）、adep2_trace_tests.rs の `fo3_esm::{chunk_loaders_a,chunk_loaders_b,predicate_users}::` → `fo3_esm::adep2::{...}::`（3箇所）。UTF-8 明示の .NET API で実施（日本語コメント保持）。
- それ以外の全ファイルは hash-object 照合でクローン原典と byte-identical を確認（unbucket 7ファイル + adep2 2ファイル、全て match=True）。
- lib.rs 登録: fo3_gamebryo_core に `pub mod reatk_b1_unbucket;`、fo3_esm に `pub mod adep2;` を cmd バイナリ追記で追加（Set-Content 不使用）。最終 diff は登録行のみ（空白行1行 + 登録行1行、各 lib.rs）。登録行末尾に cmd echo 由来の空白1文字が付くがコンパイル・意味に影響なし。
- 登録対照: unbucket = ファイル6件 ↔ mod.rs 宣言6件、adep2 = ファイル3件 ↔ mod.rs 宣言3件、lib.rs 登録2件。missing=0 / unregistered=0。`mod tests` は各ファイル内部の私有モジュールでサブディレクトリ分離により衝突なし。
- transplant コミット: **163a3522b219711ab2b97b1e3560ac0f8332df36**（14 files changed, 2935 insertions）

## 累計

取り込み済み下書き累計: 23,664 + 32 + 15 = **23,711行**（ブリーフ見込みと一致）

## ビルド

- `cargo build --offline --all-targets`（schtasks セッション0・ウィンドウ非表示、cmd.exe 経由、CARGO_BUILD_JOBS=6、cargo は C:\Users\metal\.cargo\bin\cargo.exe）: **成功**（build_code=0、build.log に error 行なし）

## テスト

- `cargo test --offline --no-fail-fast` 全件実行: **12,690 passed / 0 failed / 2 ignored**（252 suites、test_code=0）
- 失敗全件リスト: **なし（0件）**
- ignored 2件: `streaming_bench::bench_threading_measurements`（明示実行用ベンチ）、fo3_render doctest `animation::AnimationPlayer (line 779)`
- 新規取り込み分も全パス（adep2_trace_tests 実行・ok、reatk_b1_unbucket 内テスト群 ok）

## 観測項目

- playercam_probe: 全テスト ok（probe_collision_census_full 等の 60秒超テスト含め全件パス、連続パス継続）
- hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**（PC 全パス継続）
- fo3_vfs 環境依存テスト: 全パス（失敗0件に含む）
- fo3_esm `environment_reference_census_resolves`: **完走し ok**（60秒超の実行を経て正常終了、282.67s の suite 内）

## PC 安全ライン

- ディスク開始: C: 32.71 GB / A: 79.71 GB（下限30 GBを割っていないため掃除は実施せず）
- ディスク終了: C: 32.71 GB / A: 79.88 GB
- メモリ使用率最大: **49.3%**（監視ライン85%未満、mem.log 15サンプル）
- schtasks FT38Build / FT38Mem は実行後に削除済み。ウィンドウは終始非表示。

## 最終状態

- 最終ステージング HEAD: **163a3522b219711ab2b97b1e3560ac0f8332df36**（clean）
- 新規失敗: なし。ステージング側の最小修正: なし（取り込み起因の衝突なし）。
- ログ保全: ~/workspace/openfallout3/fulltest-cycle38/（build.log / test.log / mem.log / bundle 2件 / driver.cmd / mem.ps1）
