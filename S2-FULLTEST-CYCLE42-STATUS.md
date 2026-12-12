# FULLTEST-CYCLE42 STATUS

実行: 2026-12-07（JST）。ステージング: PC A:\Project\openfo3-staging26（ブランチ staging26）。int6 本体・ショートカット先 exe には未接触。

## 対象クローンと tip 照合（VM 実測 → bundle → PC fetch 後実測の2点照合）

vm-drafts 全クローンを着手時に走査し、新規着地は下記2件のみ（tip が da77641 のままのクローンは未着地として対象外、その他は既取り込み分）。

| クローン | VM tip | PC fetch 後 tip | 照合 |
|---|---|---|---|
| dx1 | f62d2ba5e91ae67a7d2f289a5634220a15e11c82 | f62d2ba5e91ae67a7d2f289a5634220a15e11c82 | 一致 |
| dx1b | ed28b19ff379c233699e53cc358c9ef0e6bed870 | ed28b19ff379c233699e53cc358c9ef0e6bed870 | 一致 |

bundle SHA-256（VM/PC 両側照合済み）:
- dx1.bundle: 288d488e61cb986d3ce5b71959128d66470e4926f3ceff246ca9e3d6b6b5a91a
- dx1b.bundle: 40c8cfda8ae338510f2fcf5e871cffa42b2ade2ab480e3d545ceeaa47372c64f

## 重複分の処理（開示）

dx1 と dx1b は process_model.rs / process_vtable_layout.rs / process_layout_tests.rs を同内容で含む。3ファイルとも両クローン間でバイト同一であることを SHA-256 で実測確認:
- process_model.rs: b593be42fca6d99769fa08da7eb7aeacf7b9d3a6818dbbf23525edb4b01b2214
- process_vtable_layout.rs: e34d6aea545fda5692231fef8304fc23bd4493856c7e930226008170db6236ac
- process_layout_tests.rs: 6c21e76bfb9670d9ce34426e9f396f6f733a1eeb8e2a954c9ef563a41c056d47

処理: 共有3ファイルは dx1 サブディレクトリ側に1回だけ配置し、dx1b 側には配置しない。dx1b のモジュールからの参照は crate::dx1::process_model / crate::dx1::process_vtable_layout へ書き換えた。二重登録なし。

## transplant

方式: サブディレクトリ方式。配置先は crates/fo3_gamebryo_core/src/dx1/（mod.rs + 12ファイル）と src/dx1b/（mod.rs + 7ファイル）。lib.rs には登録行のみ追加（cmd のバイナリ追記で実施、Set-Content 不使用。最終 diff は登録行4行のみであることを確認済み）。

crate:: 書き換え（当該クローン自身のモジュールに限定）:
- dx1 内: crate::process_model:: → crate::dx1::process_model::、crate::process_vtable_layout → crate::dx1::process_vtable_layout、crate::process_lists:: → crate::dx1::process_lists::
- dx1b 内: crate::process_model:: → crate::dx1::process_model::、crate::process_vtable_layout → crate::dx1::process_vtable_layout、crate::process_named_seams:: → crate::dx1b::process_named_seams::

登録対照: mod.rs 宣言と実ファイルの対応で missing=0 / unregistered=0 を確認。各ファイル内の `mod tests` はファイル内私有モジュールのため衝突なし（事前確認済み）。

transplant コミット: **deebe6ad16c7bcf3f1093105f1be094f12febcbf**（22 files changed, 4621 insertions）。ベース HEAD は 995c3ee（着手時実測、ツリー clean）。

## ビルド

`cargo build --offline --all-targets`（schtasks セッション0・/IT なし・cmd.exe 経由・C:\Users\metal\.cargo\bin\cargo.exe、CARGO_BUILD_JOBS=6）: **成功**。Finished in 1m 46s、エラー 0 件。

## テスト

`cargo test --offline --no-fail-fast` 全件完走（253 スイート）:

- **passed: 12,827**
- **failed: 0**
- **ignored: 2**（streaming_bench::bench_threading_measurements＝測定ベンチ、fo3_render animation Doc-test＝従来分）

失敗全件リスト: なし（新規失敗ゼロ）。

新規テスト: dx1:: 配下 37 件 ok、dx1b:: 配下 23 件 ok（共有 layout テスト3件は dx1 側に一括配置のため dx1b FIN 自レーン分26件との差3件は重複分。ユニーク新規テスト合計60件、全パス）。

## 観測項目

- playercam_probe: `playercam_probe::probe_skeleton_camera_nodes ... ok`（連続パス継続）
- hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**（PC 全パス継続）
- fo3_vfs 環境依存テスト: fo3_vfs スイート含め全スイート ok、失敗なし
- fo3_esm `environment_reference_census_resolves`: **完走・ok**（「running for over 60 seconds」表示後 ok。所属スイートは 53 passed / 0 failed、finished in 282.63s）

## PC 安全ライン

- ディスク開始: C: 32.70 GB / A: 79.74 GB（両方とも下限 30 GB を割らず、事前掃除不要だった）
- ディスク終了: C: 32.70 GB / A: 79.68 GB
- メモリ使用率サンプル最大: 47.1%（監視ライン 85% 未満）
- ウィンドウ非表示（schtasks セッション0）で実行、タスク FULLTEST42 は実行後に削除済み

## 最終状態

- 最終ステージング HEAD: **deebe6ad16c7bcf3f1093105f1be094f12febcbf**（ツリー clean）
- 取り込み済み累計: **24,025**（23,938 + dx1 71 + dx1b 16）
