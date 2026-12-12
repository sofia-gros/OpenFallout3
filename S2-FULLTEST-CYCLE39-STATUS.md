# S2-FULLTEST-CYCLE39-STATUS

FULLTEST 担当レーンによる CYCLE39 実行記録（2026-12-07 05:37–05:53 JST、PC 側実行はウィンドウ非表示・セッション0）。

## 着手時実測

- ステージングツリー: A:\Project\openfo3-staging26（ブランチ staging26）
- 着手時ステージング HEAD（PC 実測 git log -1）: **163a352**
  - コミット件名: `FULLTEST cycle38 transplant: reatk-b1-unbucket (bcab07f, +32 rows, fo3_gamebryo_core::reatk_b1_unbucket) + adep2 (4142aa5, +15 rows, fo3_esm::adep2 subdir; crate::/fo3_esm:: path rewrites in chunk_loaders_b and adep2_trace_tests only)`
  - → CYCLE38 は両クローンを取り込み済みであることをステージング側の実記録で確認。作業ツリーはクリーン（porcelain 0件）。
- 取り込み済み累計の検証: CYCLE37 終了時 23,664 + reatk-b1-unbucket 32 + adep2 15 = **23,711**。ブリーフの見込みと一致（不一致なし）。

## 対象クローンと tip 照合結果

- VM 側 vm-drafts 全 263 クローン（.git あり）を git log -1 で走査。コミット時刻の新しい順の先頭2件は adep2（4142aa5、2026-12-06 20:08 UTC）と reatk-b1-unbucket（bcab07f、同 19:58 UTC）で、それより後に着地した新規クローンは**無し**。
  - adep2 VM tip: 4142aa5 ＝ CYCLE38 取り込み記録と一致
  - reatk-b1-unbucket VM tip: bcab07f ＝ 同上一致
  - tip が da77641 のままのクローンは BASE のみ（未着地・対象外、ブリーフ通り）
- PC 側照合: ステージング HEAD 163a352 のコミット件名に両 tip（bcab07f／4142aa5）が明記されており、VM 実測と2点照合が一致。
- 結論: **本サイクルは取り込みなし**。transplant コミット無し。現行ステージングの全体ビルド＋テストのみを実行（ブリーフ指定の本サイクルの役割）。

## 実行方式

- ドライバ run.cmd／mem.ps1 を A:\tmp\c39\ へ scp（オプションはインライン引用符つき）。SHA-256 を VM／PC 両側で照合一致（run.cmd ef6f2be8…、mem.ps1 d370dff0…）。
- schtasks「MuseFulltestC39」（/IT なし、セッション0）で実行し、実行後にタスクを削除済み。
- cargo は cmd.exe 経由、C:\Users\metal\.cargo\bin\cargo.exe、CARGO_BUILD_JOBS=6。
- 成否は build.log／test.log／done.txt の実内容で判定（ドライバは 05:39 開始、build_done 05:39、done.txt 05:50）。

## ビルド結果

- `cargo build --offline --all-targets`: **成功**（エラー 0 件、`Finished dev profile ... in 1.78s`、警告のみ）。

## テスト結果

- `cargo test --offline --no-fail-fast`: 全 252 スイート完走。
- **通過 12,690 ／ 失敗 0 ／ ignored 2**
- 失敗全件リスト: **無し**（FAILED スイート 0、test.log 内 error 行 0）。

## 観測項目（個別結果）

- playercam_probe: `probe_skeleton_camera_nodes ... ok`、`probe_gmst_dump ... ok`（連続パス継続）
- hk_string_ptr::tests::assign_returns_the_holder_itself: **ok**（PC 全パス継続）
- fo3_vfs の環境依存テスト: fo3_vfs 関連スイート全て ok（失敗なし）
- fo3_esm `environment_reference_census_resolves`: **完走し ok**（60秒超の実行表示あり、その後 ok で終了。ログ途絶異常なし）

## PC 安全ライン実測

- ディスク開始: C: 32.70 GB（35,116,748,800 B）／ A: 79.87 GB（85,766,643,712 B）— 両方とも下限 30 GB 以上、掃除不要で開始。
- ディスク終了: C: 32.70 GB（35,116,384,256 B）／ A: 79.87 GB（85,765,365,760 B）
- メモリ使用率: 20秒間隔サンプリング（05:39:42–05:50:25、35件）、最大 **49.5%**（監視ライン 85% 未満）。

## 最終状態

- 最終ステージング HEAD: **163a352**（着手時から不変。取り込み・修正コミット無し）
- 新規失敗: 無し。ステージング側の修正: 無し。
- int6 本体・ショートカット先 exe には触れていない。
- ログ保全: ~/workspace/openfallout3/c39-driver/logs/（build.log／test.log／mem.log）、ドライバは ~/workspace/openfallout3/c39-driver/。
