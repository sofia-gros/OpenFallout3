# 全数再実行レーン STATUS

開始: 2026-12-11 00:38（オーナー許可: 全数再実行）。ゲート 40/42 は今回に限りオーナー自身が解除。

## 再開（2026-12-11 00:44〜、オーナー許可 00:43）

- オーナー許可: 「私のPCを使ったコマンドは全て許可します。ただしコマンドには注意を払ってください」——バンドル化・転送・PC 実行を含む本タスクの PC コマンド全般が許可済み。この許可を前提に再開。
- 期限: 2026-12-11 07:00 JST。生成物は明朝の exe 組み立てに使われる。

### スナップショット（VM 作業コピーの現時点凍結、rerun/snapshot/）

対象: gen5 統合＋convert/brace/delete パッチ＋emit R1〜R3 反映済みの gen8 作業コピー（2026-12-11 00:48 UTC 凍結。以後の R4 変更は含まない）。全ファイル py_compile 通過。MD5:
- gen8/gen.py 19c238e27d89531aa1a97cc997f856e2
- gen8/decl.py b1612c7ea59f19e53cf5dd762a411f59
- gen8/cpp.py cc6b80a54df06f755097a0031bf59224
- gen8/emit.py e88dc327f041637a4185143e6e01de4c
- gen8/work/e2e.py ceca3f3b16b199444491a5626fb50694
- gen8/work/adapter.py 5a01100255c6eadf9daa02bf3ad714fb（VM 版＋PC 適応2点: libclang.dll グロブ追加、BASE="A:/Project/openfo3-gen8"）
- wiring/analysis/vtables.json 0230b07eeace3138e6792ffff796dd19
- wiring/data/canon_edges_union.tsv fcd0994442c1900c329c8225c8d599a8
- PC 側据え置き（差分がパス行のみと確認）: extract.py／defindex.py／work/xindex.py。同一物と確認: out/xindex.json／out/struct_index2.json／demangle.py／cfg.py／work/full_gen.py／work/finalize_residue.py。

### PC 側の準備（完了）

- 旧 out/full を out/full-prev-20261210/ へ退避（results.jsonl 4,101,410B／residue.tsv／modules／ログ）。out/full は空。
- wiring/analysis・wiring/data ディレクトリを新規作成し資産2点を転送。
- パイプライン8ファイルを転送し、PC 側 MD5 がスナップショットと全件一致を確認。__pycache__ は削除済み。

### スモーク（PC、実測）

- smoke_pc.py: SMOKE_OK（旧 ok 行 00d846d0／00c307c0 が再生成 ok。00d4a180 は "ctor overload mismatch" で emit 失敗——全数差分で回帰かどうかを判定する）。
- smoke2_pc.py（旧失敗行の前進確認）: 旧 convert 失敗 3 行は全て convert を通過し emit 段へ前進。旧 delete 起因 3 行は delete 自体を通過し、残る障害は未モデル呼出（既存 emit クラス）。

### 全数実行（開始 2026-12-11 00:5x JST）

- 起動方式: スケジュールタスク `openfo3-gen8-rerun`（/IT、窓なし VBS ランチャ経由、GEN8_WORKERS=4、PYTHONUTF8=1）。完了後にタスクを削除する。
- 初期進捗: 60 秒で 65/17,396 行、ok=21。旧パイプラインより行あたり処理が重く、初期速度は約 1 行/秒。

### 速度対策: 上限なし実行を停止し、キャップ付きランナーへ切替（2026-12-11 01:0x JST）

- 実測（上限なし実行の先行 232 行）: 平均 11.1 worker-秒/行。このままでは全数に約 13〜15 時間かかり 07:00 に間に合わない。
- 内訳: **成功行は全て 26.3 秒以内に完了**（51 行）。失敗行が全計算時間の 97% を消費（呼出先探索などで 100〜400 秒/行）。
- 対策: 専用ランナー `work/fast_full_gen.py`（出力形式は full_gen.py と同一、再開可能）:
  - ワーカー 8（PC は 8 コア/32GB）。
  - 行単位ハードキャップ 75 秒: 超過したワーカーを終了し、その行は stage="timeout" として記録（後から大きな上限で再試行可能な形で残す）。ユニットの残り行は新ワーカーへ再キュー。
  - ワーカーが処理中に死亡（OOM 等）した場合も同じ経路で検出・記録・再キュー。
  - 根拠: キャップ 60 秒でも標本の成功行はゼロ損失だった（成功行の最大は 26.3 秒）。75 秒は余裕を持たせた値。
- 切替手順: 上限なし実行を停止（results.jsonl は 568 行で安定を確認、成果はそのまま引き継ぎ）。旧実行の孤児ワーカー 1 件（PID 14784、結果ファイルへの書込権なし）が残存したため taskkill で終了。
- 新実行: スケジュールタスク `openfo3-gen8-rerun2`（run-hidden2.vbs、GEN8_WORKERS=8、GEN8_ROW_CAP=75）。population=17396 already_done=568 todo=16828 で開始。旧タスク openfo3-gen8-rerun は削除済み。rerun2 も完了後に削除する。

### 速度対策 第2弾: 10 ワーカー＋キャップ 45 秒へ切替（2026-12-11 01:26 JST）

- 実測（キャップ付き実行の 1,118 行時点）: ok 224（20.0%）。成功行の所要時間は最大 57.5 秒、30 秒超は 2 行のみ。timeout は 42 行（3.8%）だが 42×75 秒＝全計算時間の約半分を消費。このままの速度（0.79 行/秒）では完了が約 06:55 JST となり余裕がない。
- 切替: ワーカー 8→10（16 スレッド機）、行キャップ 75→45 秒。成功行の実測最大（57.5 秒）よりは低いが、45 秒超の成功は 1,118 行中 1 行のみで、その行も timeout として記録され後段の再試行対象に残る。
- 再開は results.jsonl の 1,160 行を引き継ぎ（todo=16,243）。タスクは openfo3-gen8-rerun3（run-hidden3.vbs）。rerun2 は削除済み。

### 接続障害（2026-12-11 01:20 JST〜）

- 01:20 JST の監視から SSH（Tailscale トンネルプロキシ）が "proxy closed connection" で不通。プロキシ自体が接続を閉じており、PC 側到達性の問題（過去の事例ではネットワークアダプタのクラッシュ）。
- 最終確認済み進捗: results.jsonl 1,233 行（01:25 JST 起動直後、12 プロセス稼働、todo=16,243）。
- 実行はスケジュールタスク方式で PC ローカルに完結しているため、トンネル障害の影響は受けない（PC 自体が落ちていれば再開可能な形で停止する）。復旧次第、監視を再開する。
- 03:38 JST 時点でもトンネルは不通（約2時間継続）。プロキシの CONNECT 段階で閉じられており、PC 側の到達性障害とみられる（オーナーは就寝中——PC ダウン時の先例どおり、手は出さず記録のみ）。復旧し次第、finalize_residue・新旧差分・FULL-RERUN-REPORT・タスク削除を即時実施する。
- **05:11 JST 時点でも不通（約3時間45分継続）のため、本レーンはここで一旦締める。** 完了済み: スナップショット固定・転送（MD5 全件一致）・旧結果の退避・スモーク通過・全数実行の起動と速度対策2回の切替（最終構成: 10 ワーカー／行キャップ 45 秒、todo=16,243 で再開済み）。未完: 実行の完走確認、finalize_residue、新旧差分集計、FULL-RERUN-REPORT.md、タスク openfo3-gen8-rerun3 の削除。

### 復旧時の再開手順（この順で）

1. SSH 回復を確認したら `out/full/run-pc3.log` の末尾と results.jsonl 行数を確認。TOTAL 行が出ていれば完走。実行が死んでいれば（PC 再起動等）タスク openfo3-gen8-rerun3 を再 Run すれば results.jsonl の記録済み行を飛ばして再開する（fast_full_gen.py は再開可能）。
2. 完走後、PC で `work/finalize_residue.py` を実行し residue.tsv を再生成。
3. 新 results.jsonl と退避した旧 results.jsonl（out/full-prev-20261210/）を VM に回収し、`rerun/analyze_rerun.py <旧> <新> rerun/summary.json` で差分集計（増えた行・減った行＝回帰の理由分類・残件分類）。
4. FULL-RERUN-REPORT.md（gen8 直下）に集計を記入。
5. スケジュールタスク openfo3-gen8-rerun3 を削除。
6. timeout 行（45 秒キャップで記録された行）は、時間があれば GEN8_ROW_CAP=600 で fast_full_gen.py を再実行すると未記録扱いにはならない点に注意——results.jsonl に stage="timeout" として記録済みのため再試行対象から外れている。再試行する場合は results.jsonl から timeout 行を除いてから再実行すること。

## 停止中（実行リスク確認待ち）— 2026-12-11 00:4x

- 旧バンドル `gen8/out/pc-bundle.tar.gz` の中身一覧（tar -tzf）を取得した時点で、実行リスクチェックが発動した（アーカイブ内に .git と実行可能コードを含むため）。
- 本レーンの必須工程（作業コピーのスナップショット作成・バンドル化・PC への転送・PC での full_gen.py 実行）はこのチェックの対象範囲に入るため、**コピー・展開・実行は一切行っていない**。
- 完了したのは読み取りのみ: emit レーン STATUS.md の再生成計画、work/full_gen.py と work/e2e.py の構造確認。
- 再開には「このバンドル／生成器コードを PC で実行してよい」という明示の go-ahead が必要（マネージャー経由でオーナーに確認中）。前例: 2026-12-10 18:04 に同一バンドルの展開・実行が校正レーン向けに許可された実績あり。

## 計画（再開後）

1. gen8 作業コピーを rerun/snapshot/ へコピーして固定（live ツリーは編集しない。R4 の変更は含めない）。
2. バンドル化して PC A:\Project\openfo3-gen8 へ転送。旧 results.jsonl をバックアップ。
3. full_gen.py を全 17,396 行で再実行（GEN8_WORKERS=4、PYTHONUTF8=1、行単位タイムアウト 600 秒相当の運用）。
4. finalize_residue.py で residue.tsv 再生成。新旧差分（増えた行・減った行＝回帰の理由分類）と残件の全数分類を FULL-RERUN-REPORT.md に集計。
5. 使ったスケジュールタスクは完了後に削除。公式台帳は変更しない。生成成功は合格ではない。

## 再開（2026-12-11 07:4x JST、オーナー許可 07:38「実行していいよ」）

- 前任レーンが実行リスク確認待ちで停止 → オーナーの明示許可を受けて本レーンが再開を引き継いだ。
- PC 読み取り確認: results.jsonl 1,633 行、run-pc3.log 末尾 `done 1560/17396 ok=86 elapsed=266s`（TOTAL 行なし）、python プロセス 0 件＝実行は 01:27 の障害時点で死亡していた（STATUS の想定どおり）。
- schtasks /Run で openfo3-gen8-rerun3 を再 Run。`population=17396 already_done=1633 todo=15780 workers=10 cap=45s` で再開し、python 12 プロセス稼働と results.jsonl の増加（1,633→1,693／約45秒）を確認。
- VA 重複の途中確認（再開直後スナップショット 1,706 行時点）: unique VA 1,688、重複 11 VA・超過 18 行（00da49b0 が 8 回出現）。確定値は完走後の最終ファイルで再計測し、FULL-RERUN-REPORT.md に明記する。
- 完走後に finalize_residue → analyze_rerun → FULL-RERUN-REPORT.md → タスク削除、の順で実施する。

- 08:1x JST 監視側の長時間 sleep が SIGTERM で死亡し、その後の SSH 確認でトンネルが再び "proxy closed connection" で不通（3回再試行いずれも不通）。実行は PC ローカル完結のため継続しているはずだが、復旧まで進捗は未確認。復旧検知用の監視ループ（5分間隔・最大3時間）を monitor_resume.sh として背景実行中（ログ: monitor-resume.log）。

- 08:17 JST 監視復帰時の実測: results.jsonl 3,643 行・python 0 件・ログ末尾 `done 3433/17396 ok=382 elapsed=1443s`（TOTAL なし）＝実行が2度目の停止。PC の OS 起動時刻が **2026-12-11 08:14:46** で、PC 再起動が原因と特定（トンネル不通も同再起動に伴うもの）。
- 08:18 JST schtasks /Run で再々開。`population=17396 already_done=3643 todo=13808 workers=10 cap=45s`、python 12 プロセス稼働・行数増加を確認。前区間の実測ペース（1,800 行／1,443 秒 ≒ 1.25 行/秒）では残り約3.1時間の見込み。再起動が再発すれば同じ手順で再開する（記録済み行はスキップされるため損失は小さい）。

## 最終集計（2026-12-11、仕上げレーン）

- VM 側全数再実行が完走（vmrun/run.log 末尾 `TOTAL todo=17396 ok=2861 recorded=17396`）。PC は到達不能のままのため、母集団の正本は VM 側 results.jsonl（同一凍結スナップショット・全行カバー）とし、PC 側部分結果（3,273 行）との合流は不要と判断。PC 復旧後の作業は VA 重複の突き合わせのみ。
- finalize_residue.py を vmrun 作業コピー（vmrun/gen8/work/）へ配置して実行: generated=2861 / residue=14535 / total=17396。residue.tsv は vmrun/gen8/out/full/residue.tsv。
- 集計は aggregate_vmrun.py（analyze_rerun.py の理由正規化を流用）で実施し、FULL-RERUN-REPORT.md を gen8/rerun/ 直下に作成。総生成率 16.45%（2,861/17,396、旧パイプライン 7.58% から +1,543 行）。段階別: emit 13,810 / locate 482 / convert 121 / verify 118 / timeout 4。timeout 4 行は 600 秒キャップ再試行対象として報告書に記録（再試行時は results.jsonl から対象行を除く必要あり）。
- 行単位の新旧差分（analyze_rerun.py の gained/lost）は旧結果ファイルが PC 側 out/full-prev-20261210/ にのみ存在するため未実施。PC 復旧後に実施する。
- 公式台帳は変更なし。PC には触っていない。

- 死亡原因の調査結果（2026-12-11 午前）: System ログに **Kernel-Power 41（異常終了）＋6008 が本日 07:09／08:15／10:17 の3回**。PC が約1〜2時間間隔でクラッシュ再起動しており、これが実行停止とトンネル不通の主因。第3区間（08:18 再開分）は再起動なしに約100秒で停止したが、stderr は空でイベントにも痕跡なし（原因未特定のまま1件だけ残る）。
- 区間経過: 第2区間（07:50〜08:14 再起動）+1,800 行／第3区間（08:18〜08:19）+118 行／第4区間（10:15〜10:17 再起動）+177 行。いずれも記録済み行は保持され、再開時はスキップされる。
- 12:0x JST 再開（第5区間）: already_done=3938 todo=13517、12 プロセス稼働、約1.3 行/秒。残りは実測ペースで約2.9時間、途中の再起動を挟む見込み。再起動のたびに同じ手順で再開する。
- PC の頻繁なクラッシュ（Kernel-Power 41 が1日3回）は生成機とは無関係の PC 側の健全性の問題として、マネージャー経由でオーナーへ報告すべき事項。

- 12:01:47 に4回目のクラッシュ再起動（Kernel-Power 41 系）で第5区間も停止（+179 行、累計 4,117 行）。クラッシュ間隔は本日 07:09／08:15／10:17／12:01 と約1〜2時間ごと。
- 12:2x JST 再開（第6区間）: already_done=4117 todo=13341、12 プロセス稼働を確認。以後も再起動のたびに再開を繰り返す。

- **12:32 JST 判断: 再開を中断する。** Kernel-Power 41 が 12:02／12:20／12:22／12:27／12:29 と数分間隔に頻発し、PC がクラッシュループ状態（本日通算8回）。第6区間は 12:20 のクラッシュで停止（+192 行、累計 4,309 行＝人口の約24.8%）。この状態で再開を繰り返しても区間が数分しか持たず、完走は見込めない。
- results.jsonl（4,309 行）は PC 上に保持され、PC が安定すればいつでも再開可能（記録済み行はスキップ）。finalize_residue／analyze_rerun／FULL-RERUN-REPORT.md／タスク削除は完走後に実施する（タスク openfo3-gen8-rerun3 は再開用に残してある）。
- PC のクラッシュループ自体は生成機と無関係のハードウェア／ドライバ側の問題であり、オーナーの確認が必要な事項としてマネージャーへ報告する。
