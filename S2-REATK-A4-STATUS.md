# S2-REATK-A4 STATUS（阻害要因不明 A 行の依存抽出機械化）

- 開始: 2026-12-06 18:37 JST。VM 側のみ・読み取り専用分析＋スクラッチ内スクリプト作成。cargo/ビルド/テストなし、PC アクセスなし、台帳 TSV 編集なし。
- 前提確認済み: HOLD-CLUSTER WAVE-PLAN §1/§4/§6、cluster.py、stats.json（A 2,876行／理由文明示 callee あり 318行／不明 2,558行／辺ベースカバー 1,834行・候補なし 1,042行）。
- 抽出元を特定: (a) 台帳トレース = audit/chunks/ledger-G*.tsv の canon_trace 列（integrated_holds.ledger 列 "G012:15" が台帳番号に対応）。(b) 原典本体 = f3_decomp/build/units.json（VA→unit→source/symbol）→ src ファイル内の `// @f3 0x<va>` マーカー区間。
- 完了: 2026-12-06。成果物は step2-scratch-reatk-a4/（extract_deps.py／cluster_a2.tsv／unresolved.tsv／A4-REPORT.md／per_row_deps.json／stats_a4.json）。
- 対象集合: A 2,876 → 理由文不明 2,558 → 辺候補なしを除き **1,031行**（HOLD-CLUSTER の 1,042行は A 全行基準で、うち 11行は明示 callee ありのため差し引き一致）。
- 結果: 抽出成功 499行（トレース 475／本体 491／両方 467・食い違い 35）。未解消依存で再クラスタ化 **334行／447クラスタ**、全依存解消済み 165行、抽出不能 532行（静的呼び出しなし 478／間接のみ 51／トレース＋本体喪失 2／トレース喪失 1）。
- A 全体の不明: 2,558行 → **532行**。
- 上位クラスタ: 006195d0（関与75／単独24、保留中A）／00bee190（11、保留中G）／00517950（11、保留中B、波A1 と同一 callee）。
