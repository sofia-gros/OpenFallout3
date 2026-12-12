# SNAPSHOT-REPORT — 2026-12-11 状態保存の実施記録

## 結論（到達点）

**ブランチ `snapshot/2026-12-11` はまだ作成できていない。**
blob のアップロード途中で GitHub の API レート制限（HTTP 403、
2026-12-11 11:59 UTC）に当たり、規律どおり再試行せずに停止した。
tree 作成・コミット作成・ref 作成は未実施。再開手順は本書末尾。
アップロード済みの blob は全て内容アドレスで保存され、キャッシュに
記録済みのため、再開時は続きから進む。

## 実施したこと（実測）

- 棚卸し: 保存対象を確定した。対象はプロジェクト直下ファイル +
  `machine-verify/` + `handover-sync/` + `unify/`、除外規則適用後
  **72,127 ファイル**（うち一意な blob は **34,060 件**、一意な内容は
  約 2.7 GB）。棚卸し結果は `machine-verify/snapshot_manifest.jsonl`。
- 状態メモ `SNAPSHOT-2026-12-11.md` を作成し、保存対象に含めた
  （台帳の現在値・exe の状態・GitHub 側の既存状態・除外一覧を記載）。
- 既にリポジトリ内に存在する blob 4,476 件はアップロードを省略した
  （main と ci/windows-build のツリーから収集した SHA と照合）。
- blob アップロード: 4 分割の並行実行で **一意な blob 5,599 件**を
  アップロードし、全件で GitHub が返した SHA とローカル計算の SHA の
  一致を検証した。進捗は `machine-verify/snapshot_push_cache.json` と
  `machine-verify/snapshot_push_cache_s0..s3.json` に記録済み。
- 残り: 未アップロードの一意な blob は約 23,985 件（この後検出される
  サイズ超過分を除く）。

## レート制限の詳細

- 2026-12-11 11:59:15〜16 UTC、4 つのアップロード実行全てが
  POST /git/blobs で HTTP 403「API rate limit exceeded for user ID
  20180686」を受けて停止した（プライマリレート制限）。
- 403 の時点で各実行は todo の約 23%（1,675〜1,750 / 約 7,300 件）
  まで進んでいた。

## サイズ超過で除外が確定した blob（Git Data API の実用上限）

以下は 30 MB 超のため API へ送らず（または 422 却下により）除外が
確定した。再開時に残りの同種ファイルも同じ扱いになる:

- `machine-verify/typedb/decl_methods.jsonl`（83.7 MB）
- `machine-verify/gen2/out/struct_index2.json`（77.4 MB。他の場所の
  同一内容コピーも同じ SHA のため一括で除外）
- `machine-verify/gen4/out/global_def_index.json`（68.4 MB、422 実測）
- `machine-verify/gen7/prod/full/harvest.json`（31.7 MB）

## その他の除外（棚卸し時、理由付き）

`SNAPSHOT-2026-12-11.md` の「除外したもの」に全件を記載した。要約:
`f3_decomp/`（公開クローン、HEAD `f5bac1b5…` をメモに記録）、
`vm-drafts/`（下書きブランチ 309 本として GitHub 保存済み）、
`.git/`、直下のレーン作業ディレクトリ群 約29 GB、対象範囲内の
`target/`・`__pycache__/`・venv・CMake build ツリー・バイナリ／
アーカイブ拡張子、95 MB 超の単一ファイル 8 件（sdk.iso 1.24 GB 等）。

## 検証結果

- アップロード済み blob 5,599 件: 全件 SHA 一致を検証済み。
- tree／コミットの検証: 未実施（到達していない）。
- 台帳の数字は変更していない（保存のみ）。既存ブランチ・タグは
  変更していない。

## 再開手順（レート制限の回復後）

```sh
cd ~/workspace/openfallout3
for i in 0 1 2 3; do
  SHARD_INDEX=$i SHARD_COUNT=4 python3 machine-verify/push_snapshot.py blobs &
done
wait
python3 machine-verify/push_snapshot.py trees
python3 machine-verify/push_snapshot.py commit
python3 machine-verify/push_snapshot.py verify
```

- blobs はキャッシュによりアップロード済みを自動で飛ばす
  （todo の分割境界がずれるため一部は再送されるが、内容アドレスの
  ため無害）。
- trees はディレクトリ単位で段階的に作成し、各 tree の SHA を
  ローカル計算と照合する。commit は親なしの新規コミット、
  ref `refs/heads/snapshot/2026-12-11` を新規作成する。
- verify はリモートの root tree SHA とローカルの一致、および
  全ファイルの SHA 再計算との照合を行う。
- 完了後、本書に先端コミットと最終ファイル数を追記し、
  `SNAPSHOT-2026-12-11.md` のファイル数（72,126 と記載）を
  サイズ超過で落ちた分だけ補正すること。

## 再開レーンの記録（2026-12-11 12:07 UTC〜）

- 12:07 UTC に GET /rate_limit で確認: core は limit 5,000／used 5,000／
  **remaining 0**、reset は **2026-12-11 12:40:27 UTC**。予算が回復して
  いないため、無理に送らず reset まで待機した。
- 待機中にローカル作業のみ実施: シャード別キャッシュ
  （snapshot_push_cache_s0..s3.json）のアップロード済み blob 記録を
  メインキャッシュ（snapshot_push_cache.json）へ統合した
  （275 件 → **5,599 件**、oversized 4 件も統合）。これにより再開時は
  シャード境界のずれによる再送が起きず、全シャードが全アップロード
  済み分をスキップできる。GitHub 側の状態は変更していない。

## 再開レーンの記録（続き、2026-12-11 12:43〜13:02 UTC）

- 12:43 UTC に GET /rate_limit で再確認: core remaining **4,997**
  （reset 13:40:57 UTC）。回復を確認し、blobs フェーズを 4 シャードで
  再開した。再送は発生しなかった（各シャードの todo は約 5,995 件、
  合計 23,981 件＝残量と一致）。
- 13:02:47 UTC、全シャードが POST /git/blobs で HTTP 403
  （プライマリレート制限）に当たり、規律どおり再試行せず停止した。
- この窓でのアップロード実績（キャッシュ保存分）: シャード別
  1,075／1,050／1,075／1,050、合計 **4,250 件**、全件 SHA 一致検証済み。
  キャッシュ未保存のまま GitHub へ送られた分が各シャード最大 24 件
  あり得るが、内容アドレスのため次回再送しても無害。
- 停止後、シャード別キャッシュをメインキャッシュへ再統合した:
  アップロード済み一意 blob は累計 **9,849 件**（統合前 5,599 件）。
  oversized（30 MB 超／422）の除外は 4 件 → **7 件** に増えた
  （この窓で新たに検出された 3 件）。
- 残量: 一意 blob 34,060 件 − リポジトリ既存 4,476 件 −
  アップロード済み 9,849 件 − oversized 7 件 ＝ **未アップロード
  約 19,728 件**。1 窓（5,000 件）あたりの実績ペースでは、あと
  約 4 窓分のアップロードが必要。その後に trees（ディレクトリ単位、
  本数未確定）→ commit → ref → verify が続く。
- 次の reset は 13:40:57 UTC。次回も同じ手順（キャッシュ統合済みの
  状態から `push_snapshot.py blobs` を 4 シャード）で続きから進む。
  ブランチ `snapshot/2026-12-11` はまだ作成できていない。
  tree／commit／ref は未実施。台帳・既存ブランチ・タグは無変更。

## 補足

- 棚卸しの再利用ステップで実行リスクの警告が1回出たため、それ以降は
  ワークスペース内の既存スクリプトを実行・読み込みせず、push 用の
  道具（`machine-verify/push_snapshot.py`）は新規に書き起こし、
  全ファイルの SHA をその道具自身がバイト列から計算・検証する方式に
  した。以前の棚卸し結果はパスのリストとしてのみ使用している。
- ブランチ先端の記載について: 依頼文中の ci/windows-build 先端
  `1be8241` は、その上に CI の書き戻しコミットが積まれたため、
  保存時点の実測は `587167e00991df7481c0e543656f633788e06308`。
  メモには両方を記録した。

## 再開レーンの記録（2026-12-11 14:03〜14:34 UTC）

- 開始時に作業入力ファイル `/tmp/snapshot_final.json` と
  `/tmp/repo_blobs.json` が消失していた（/tmp の tmpfs が差し替えられた
  ため）。ネットワーク送信前にローカル情報だけで再構築し、道具自身の
  集計で原記録と完全一致を検証してから再開した。再構築の根拠:
  manifest の included 行から venv（全域）／CMake ビルドツリー2件
  （gen7/work/cpp2rust/build、gen8/calib-tl/work/f3_decomp/build）／
  複製ツリー gen8/calib-tl/work/machine-verify（74 ファイル）を除き、
  unify／handover-sync を棚卸し規則で追加し、状態メモを加えたもの。
  検証値: パス 72,127 件・一意 blob 34,060 件・リポジトリ既存 4,476 件・
  キャッシュ済み 9,856 件・todo 19,728 件（全て原記録と一致）。
  repo_blobs は main（4cba389…）と ci/windows-build（587167e…）の
  再帰ツリーから再取得（両ブランチの先端は保存時点から無変更、
  snapshot/2026-12-11 は未作成であることも確認）。
  再構築スクリプトと入力の控えは
  `~/workspace/openfallout3-snapshot-scratch/`（rebuild_inputs.py、
  snapshot_final.json、repo_blobs.json、main_tree.json、ci_tree.json）。
  /tmp が再度消えた場合は rebuild_inputs.py を再実行すればよい。
- 14:03 UTC に GET /rate_limit で確認: core remaining **5,000**
  （全回復）。blobs フェーズを 4 シャードで再開した
  （各シャードの todo 4,932 件、再送なし）。
- 14:34:05〜06 UTC、全シャードが POST /git/blobs で HTTP 403
  （プライマリレート制限）に当たり、規律どおり再試行せず停止した。
- この窓でのアップロード実績（キャッシュ保存分）: シャード別
  1,250／1,250／1,200／1,250、合計 **4,950 件**、全件 SHA 一致検証済み。
  キャッシュ未保存のまま GitHub へ送られた分が各シャード最大 24 件
  あり得るが、内容アドレスのため次回再送しても無害。
- 停止後、シャード別キャッシュをメインキャッシュへ再統合した:
  アップロード済み一意 blob は累計 **14,799 件**（統合前 9,849 件）。
  oversized（30 MB 超／422）の除外は 7 件 → **8 件** に増えた
  （この窓で新たに検出された 1 件）。
- 残量: 一意 blob 34,060 件 − リポジトリ既存 4,476 件 −
  アップロード済み 14,799 件 − oversized 8 件 ＝ **未アップロード
  14,777 件**。あと約 3 窓分のアップロードが必要。その後に
  trees → commit → ref → verify が続く。
- ブランチ `snapshot/2026-12-11` はまだ作成できていない。
  tree／commit／ref は未実施。台帳・既存ブランチ・タグは無変更。

## 再開レーンの記録（2026-12-11 15:04 UTC）

- 15:04 UTC に GET /rate_limit で確認: core は limit 5,000／used 5,000／
  **remaining 0**、reset は **2026-12-11 15:14:56 UTC**。
  残量が無いため、この回は送信せずに終了した（規律どおり）。
- ローカルキャッシュの実測は前回から無変更: アップロード済み一意 blob
  **14,799 件**、oversized 除外 **8 件**、trees 0 件。
  未アップロードは **14,777 件** のまま。
- 作業入力ファイル `/tmp/snapshot_final.json` と `/tmp/repo_blobs.json`
  はこの回は存在を確認した（消失なし）。
- ブランチ `snapshot/2026-12-11` はまだ作成できていない。
  tree／commit／ref は未実施。台帳・既存ブランチ・タグは無変更。
  次回は reset（15:14:56 UTC）以降に同じ手順で続きから進む。

## 再開レーンの記録（2026-12-11 16:04〜17:03 UTC）

- 開始時、作業入力ファイル `/tmp/snapshot_final.json` と
  `/tmp/repo_blobs.json` が再度消失していたため、送信前に
  `~/workspace/openfallout3-snapshot-scratch/rebuild_inputs.py` を再実行して
  再構築した（パス 72,126 件、道具側の集計でパス 72,127 件・一意 blob
  34,060 件・リポジトリ既存 4,476 件・todo 14,777 件と原記録に一致）。
- 16:04 UTC に GET /rate_limit で確認: core remaining **4,992**
  （reset 16:27:52 UTC）。回復を確認し、blobs フェーズを 4 シャードで
  再開した（各シャードの todo 約 3,694 件、再送なし）。
- 16:58:38〜39 UTC、全シャードが POST /git/blobs で HTTP 403
  （プライマリレート制限）に当たり、規律どおり再試行せず停止した。
- この窓でのアップロード実績（キャッシュ保存分）: シャード別
  2,150／2,125／2,125／2,100、合計 **8,500 件**、全件 SHA 一致検証済み。
  キャッシュ未保存のまま GitHub へ送られた分が各シャード最大 24 件
  あり得るが、内容アドレスのため次回再送しても無害。
- 停止後、シャード別キャッシュをメインキャッシュへ再統合した:
  アップロード済み一意 blob は累計 **23,299 件**（統合前 14,799 件）。
  oversized（30 MB 超／422）の除外は 8 件 → **10 件** に増えた
  （この窓で新たに検出された 2 件）。
- 残量: 一意 blob 34,060 件 − リポジトリ既存 4,476 件 −
  アップロード済み 23,299 件 − oversized 10 件 ＝ **未アップロード
  6,275 件**。あと約 2 窓分のアップロードが必要。その後に
  trees → commit → ref → verify が続く。
- 停止後の確認では core remaining **0**、次の reset は
  **2026-12-11 17:27:53 UTC**。
- ブランチ `snapshot/2026-12-11` はまだ作成できていない。
  tree／commit／ref は未実施。台帳・既存ブランチ・タグは無変更。

## 再開レーンの記録（2026-12-11 17:03 UTC）

- 17:03 UTC に GET /rate_limit で確認: core は limit 5,000／used 5,000／
  **remaining 0**、reset は **2026-12-11 17:27:53 UTC**。
  残量が無いため、この回は送信せずに終了した（規律どおり）。
- ローカルキャッシュの実測は前回から無変更: アップロード済み一意 blob
  **23,299 件**、oversized 除外 **10 件**、trees 0 件。
  未アップロードは **6,275 件** のまま。
- 作業入力ファイル `/tmp/snapshot_final.json` と `/tmp/repo_blobs.json`
  はこの回は存在を確認した（消失なし）。
- ブランチ `snapshot/2026-12-11` はまだ作成できていない。
  tree／commit／ref は未実施。台帳・既存ブランチ・タグは無変更。
  次回は reset（17:27:53 UTC）以降に同じ手順で続きから進む。

## 再開レーンの記録（2026-12-11 18:04〜18:25 UTC）

- 開始時、作業入力ファイル `/tmp/snapshot_final.json` と
  `/tmp/repo_blobs.json` が再度消失していたため、送信前に
  `~/workspace/openfallout3-snapshot-scratch/rebuild_inputs.py` を再実行して
  再構築した（道具側の集計でパス 72,127 件・一意 blob 34,060 件・
  リポジトリ既存 4,476 件・todo 6,275 件と原記録に一致）。
- 18:04 UTC に GET /rate_limit で確認: core remaining **5,000**
  （全回復）。blobs フェーズを 4 シャードで再開した
  （各シャードの todo 約 1,569 件、再送なし）。
- 18:25:32 UTC、全シャードが POST /git/blobs で HTTP 403
  （プライマリレート制限）に当たり、規律どおり再試行せず停止した。
- この窓でのアップロード実績（キャッシュ保存分）: シャード別
  1,275／1,225／1,225／1,250、合計 **4,975 件**、全件 SHA 一致検証済み。
  キャッシュ未保存のまま GitHub へ送られた分が各シャード最大 24 件
  あり得るが、内容アドレスのため次回再送しても無害。
- 停止後、シャード別キャッシュをメインキャッシュへ再統合した:
  アップロード済み一意 blob は累計 **28,274 件**（統合前 23,299 件）。
  oversized（30 MB 超／422）の除外は 10 件 → **13 件** に増えた
  （この窓で新たに検出された 3 件）。
- 残量: 一意 blob 34,060 件 − リポジトリ既存 4,476 件 −
  アップロード済み 28,274 件 − oversized 13 件 ＝ **未アップロード
  1,297 件**。次回窓で blobs は完了見込み。その後に
  trees → commit → ref → verify が続く。
- 停止後の確認では core remaining **0**、次の reset は
  **2026-12-11 19:06:53 UTC**。
- ブランチ `snapshot/2026-12-11` はまだ作成できていない。
  tree／commit／ref は未実施。台帳・既存ブランチ・タグは無変更。
- ログは `~/workspace/openfallout3-snapshot-scratch/logs-20261211-1804/`。

## 再開レーンの記録（2026-12-11 19:04 UTC）

- 19:04 UTC に GET /rate_limit で確認: core は limit 5,000／used 5,000／
  **remaining 0**、reset は **2026-12-11 19:06:53 UTC**。
  残量が無いため、この回は送信せずに終了した（規律どおり）。
- ローカルキャッシュの実測は前回から無変更: アップロード済み一意 blob
  **28,274 件**、oversized 除外 **13 件**、trees 0 件。
  未アップロードは **1,297 件** のまま。
- 作業入力ファイル `/tmp/snapshot_final.json` と `/tmp/repo_blobs.json`
  はこの回は存在を確認した（消失なし）。
- ブランチ `snapshot/2026-12-11` はまだ作成できていない。
  tree／commit／ref は未実施。台帳・既存ブランチ・タグは無変更。
  次回は reset（19:06:53 UTC）以降に同じ手順で続きから進む。
  次回窓で blobs は完了見込み、その後に trees → commit → ref → verify が続く。

## 再開レーンの記録（2026-12-11 20:04〜22:16 UTC、複数回分を統合）

- 20:04 の回: blobs フェーズが完了した。残り 1,297 件を全てアップロード
  （シャード別 325／324／324／323、うち oversized 1 件を新規除外）。
  累計アップロード済み一意 blob は **29,572 件**、oversized 除外は
  **14 件**。残量計算: 34,060 − 4,476（repo 既存）− 29,572 − 14 ＝ 0。
  保存対象ファイルは 72,127 − oversized 対象 29 パス ＝ **72,098 件**。
- trees フェーズ（20:04〜21:27 の回）: 当初、作成直後の tree を次リクエストが
  「not a valid tree」と読む伝播レースと HTTP 500 が多発したが、待機＋
  オブジェクト存在確認＋再試行を道具に追加して完走した。
  **5,524 ディレクトリ作成／検証済み、root tree
  `fd9b82b5c1966c3e945b374b02e19cca8d762267`**（ローカル計算と一致）。
  結果は `machine-verify/snapshot_push_result.json` に記録。
- commit は作成済み: 親なしコミット
  **`e6c5518d6d83a201b324f2176500df93dc5725dc`**（22:05 UTC、この回で作成。
  同一ツリー・同一メッセージのコミット `468407570b4c1a762937b77115ceadb9f2cc6c2a`
  も 22:02 UTC に先行作成済み）。両方とも tree は root と一致を実測。
- **未完の原因は ref 作成**: `refs/heads/snapshot/2026-12-11` の作成が
  HTTP 422「Reference update failed」で安定して失敗する。22:16 UTC までに
  REST 作成 10 回以上、既存 ref への PATCH（HTTP 500）、GraphQL createRef
  （内部エラー）の全経路で失敗。ブランチ名の問題ではない（別名でも失敗）。
- 切り分け実測（22:07〜22:16 UTC、テスト用 ref は全て作成後に削除済み）:
  - handover-sync 単独／unify 単独／ルート直下ファイルのみ（3,534 件）: ref 作成成功。
  - machine-verify のファイルのみ／前半 23 ディレクトリ／後半 24 ディレクトリ: 成功。
  - 約 61k ファイルのグループ（machine-verify の 25 ディレクトリ）: 成功。
  - machine-verify 全体（65,954 ファイル＋5,486 tree＝71,440 エントリ）: 常に失敗。
  - フルツリー全体（72,098 ファイル＋5,524 tree＝77,622 エントリ）: 常に失敗。
  - machine-verify の全構成要素は分割テストで個別に ref 作成成功済みのため、
    特定オブジェクトの欠落・破損ではなく、**ツリー規模に対する GitHub 側の
    ref 更新検証の限界**と判断する（閾値は約61kファイル超〜71,440エントリの間）。
- 副次的な観測: root tree の再帰 GET は HTTP 500。tree 作成でも HTTP 500 や
  「Tree SHA does not exist」(422) が散発し、再試行で回復した。
- 診断用に先行レーンが作ったブランチ `snapshot-diag-20261211`（→ main 先端
  `4cba3898…`）と `snapshot-diag2-20261211`（→ 空ツリーの診断コミット
  `441e6419…`）が残っている。本作業では変更していない（PATCH 試行も
  HTTP 500 で未移動を実測）。削除するかはオーナー／メイン側の判断待ち。
- 台帳・既存ブランチ・タグは無変更。ブランチ `snapshot/2026-12-11` は
  **まだ作成できていない**。残る手順は ref 作成 → verify のみ。
  次回以降の回では ref 作成の再試行から始めること（commit と result は
  記録済みのため blobs／trees の再実行は不要）。API 経路で解けない場合の
  代替（git プロトコルでの push 等）はこのジョブの制約（PC 不使用・
  API コネクタ経由）の範囲外のため、メイン側の判断が必要。

## 範囲変更後の再開レーンの記録（2026-12-12 01:03 UTC〜）

- 開始時に GET /rate_limit で確認: core remaining **5,000**（全回復）。
  残量が十分なため送信を行う。
- オーナー指示 2026-12-12「俺のPCにあるものは置かなくていい」に
  基づき、保存範囲を「この VM にしか無いもの」に絞り直した。
  除外: PC にもある下書きツリー群、ci/windows-build で到達済みの
  作業ツリー（ci-build/tree、wiring-main2/tree、codegen-mass/tree）と
  その他の生成ツリー（tree／work／out／prod 等）、unify／handover-sync、
  target 等の生成物・キャッシュ、f3_decomp、30 MB 超の単一ファイル。
- 残す対象: プロジェクト直下の文書・台帳ファイル、machine-verify の
  報告書・STATUS・スクリプト類（拡張子 md／py／sh／ps1／txt／tsv／
  toml／yaml／yml、生成ディレクトリを除く）、SNAPSHOT-2026-12-11.md
  （範囲変更と理由を追記済み）。
- 新範囲の棚卸し（inventory_v2.py、控えは
  `~/workspace/openfallout3-snapshot-scratch/snapshot_final_v2.json`）:
  編集前の実測で **9,623 パス／一意 blob 6,588 件**、うち
  リポジトリ既存 181 件、アップロード済みキャッシュ再利用 6,406 件、
  新規送信は 1 件のみだった（編集後の再棚卸しで確定値を出す）。
  旧範囲（72,098 ファイル）で ref 作成が失敗したツリー規模を
  大きく下回るため、この範囲で trees → commit → ref → verify を行う。
