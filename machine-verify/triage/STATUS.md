# トリアージレーン STATUS

開始: 2026-12-11 01:1x JST。方向転換の第2項: 全 17,396 行の難易度クラス分類と易しい層の量産準備。

## 入力データ（所在確認済み）

- 旧全数実行（VM コピー）: gen8/out/full/residue.tsv（17,397 行＝ヘッダ+17,396、全行の stage/reason）、results.jsonl（1,527 行のみ＝部分コピーとみられる）
- 全数再実行: PC で実行中（gen8/rerun/STATUS.md）。75 秒キャップ付きランナー、8 ワーカー。結果は PC 側 out/full/results.jsonl に蓄積中。VM 側には progress-200.jsonl（上限なし先行 232 行）のみ
- Cpp2Rust: gen7/prod/full/row_results.jsonl（17,396 行、全行の stage/reason）
- 校正: gen8/CALIB-TL-REPORT.md（層別の一致率: ポインタ返値 14/36、アロケーション 0/10 が構造的に弱い）

## 進捗

- 01:1x 開始。データ構造の把握。
- 特徴抽出完了（extract_features.py → features.jsonl）: 署名カバー 16,746/17,396（96.3%）、本体カバー 16,573（95.3%）。
- 分類確定（classify.py → classes.jsonl）: 易 2,547／中 9,251／難 4,956／特殊 642。仮想のみの行は実測（生成 34%）に基づき難→中へ移動し監視付きとした。
- 検証: 全数再実行の完了済み 1,300 行で 易 46.6%／中 16.9%／難 14.7%／特殊 12.6%。無作為標本の交差確認では 易 34.6%。易の即時生成見通しは約 880–1,190 行。
- 成果物: TRIAGE-REPORT.md、classes.jsonl、easy_rows.jsonl、hard_track.jsonl、features.jsonl、rerun_snapshot.jsonl。
- 完了（2026-12-11）。
