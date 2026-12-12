# S2-CORR-02 — 未証明 flip 2行の差し戻し（2026-12-07）

ルールガード検査（2026-12-07 17:19）が検出した「未証明要素を含む flip」2件を台帳上で差し戻した。判定の是正のみで、どのツリーのコードも変更・削除していない（2026-12-07 15:19 の是正前例と同方式）。

## 差し戻し内容

| 台帳 | 行 | 対象 | 変更前 | 変更後（復元値） |
|---|---|---|---|---|
| ledger-G071.tsv（8行目） | 00823590 | nimatrix3.cpp `DecomposeToEulerAngles` | 合格 | 関数がない未実装 |
| ledger-G072.tsv（229行目） | 00ac5c50 | bsstrippsysdata.cpp `GetViewerStrings`（FUN_00c26630） | 合格 | 関数がない未実装 |

- 復元値は flip 前バックアップからそのまま取得（推測なし）:
  - G071: `step2-verify-coord/ledger-reflect-53/backup-before/ledger-G071.tsv.mg09-pre`
  - G072: `step2-verify-coord/ledger-reflect-54/backup-before/ledger-G072.tsv.mg10-pre`
  - 両行とも flip 前の第5フィールドは「関数がない未実装」であったことをバックアップ実物で確認。
- 差し戻し理由:
  - 00823590: 半π定数（extern float、1.5707964 と仮定）が原典ソース・units.json・バイナリデータのいずれでも未証明。RA-23 自身の報告（S2-RA-23-STATUS.md）が取消条件付きで明記していた。原典バイナリのデータから直接証明されるまで差し戻し。
  - 00ac5c50: 原典の書式テンプレート文字列が原典ソースに無く未検証。RA-19（S2-RA-19-STATUS.md）がラベル文言を原典ソースから検証不能と記録していた。原典文字列をバイナリから取得し証明されるまで差し戻し。

## 証明（diff）

- 編集前バックアップ: `step2-verify-coord/corr-02/backup-before/ledger-G071.tsv.corr02-pre` / `ledger-G072.tsv.corr02-pre`
- バックアップ対現行のフィールド単位 diff: 変更行は各チャンク exactly 1行（G071 8行目、G072 229行目）、差分フィールドは第5フィールド（index 4）のみ。他の全フィールド・全行はバイト一致。
- 変更ログ: `step2-verify-coord/corr-02/change_log_corr02.tsv`、再集計ログ: `step2-verify-coord/corr-02/revert_corr02.log`

## 再集計（実測）

- 作業中に MG-12（f3blk_00aa0000_o2_2.cpp、G032 に +16 flip）が着地し、その再集計で全体合格 7,311 を確認済み。本レーンでも編集前に実測 7,311 を確認した。
- 差し戻し後の全チャンク再集計（確立済みの reflect 方式、第5フィールド＝合格の行数）: **7,311 → 7,309（−2、exactly）**。
- 帰結:
  - nimatrix3.cpp: flip 集合 15行中 **14/15**（ファイル完了ではなくなった）
  - bsstrippsysdata.cpp: flip 集合 15行中 **14/15**（ファイル完了ではなくなった）
  - 完了ファイル: **47 → 45 / 1,267**（上記2ファイルが未完に戻り、同時期に f3blk_00aa0000_o2_2.cpp が完了）
  - 残り: **22,598**（総数 29,907 − 7,309）
  - 両ファイルのコードペイロードは main に蓄積されたまま（状態 (a)）。取り消されたのは合格判定のみ。

## shadowscenelight 統合記録の確認（読み取りのみ）

両記録とも存在を確認:

1. **STEP2-STATUS.md**（10515–10516行）: 「統合完了: shadowscenelight.cpp（2026-12-07 17:33 JST 時点）— 合格 7,295／残り 22,612、完了 46/1,267」。ペイロード11ファイル（b055_shadow／vv19_shadow 系、blob id 三者一致）、PC スコープテスト通過（vv19 10/10、b055 抽出分 7/7、integrate・main 両ツリー）、integrate コミット 751b6eb、main コミット 6c2c14b、G008 の18行 flip・再集計 7,295（7,277＋18）一致、状態 (a) を記録。
2. **S2-MG-11-STATUS.md**: 「PC scoped test」節（80行〜）に両ツリーのコミット（integrate 751b6eb44f80e6904935ffe3cf1101602121f623、main 6c2c14b921b99a15003027e7fd0b038d64511acc）を記録し、結論部（118–119行）に「scoped PC tests green on both trees (vv19 10/10, b055-shadow 7/7)」と明記。欠落なし。

## 備考

- push はしていない。他の台帳行には一切触れていない。
- コーディネーター側 STEP2-STATUS.md には本是正の着地見込み（7,309、完了 45/1,267）が既に併記されており、本実測と一致する。
