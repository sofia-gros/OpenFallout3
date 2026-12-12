# gencover レーン STATUS（生成機の被覆解消）

開始: 2026-12-11。根拠: 外部AI相談 CONSULT-20261211-1354 の確定方向「生成側の最大投資は生成機の被覆解消」。

## 進め方

- 残件分類の正本は gen8/rerun/FULL-RERUN-REPORT.md と vmrun results.jsonl（凍結全数実行 17,396 行）。
- work/cluster.py で理由を再クラスタリング（clusters.json）。範囲外は対応付け第1層（decl only 4,982）・第2層（extern struct conflict 2,566／unresolved struct 1,312）・locate 482・verify 118。
- 優先順位は「1修正あたりの解消行数」降順。修正は live gen8（gen.py／emit.py 等）へ入れ、効果は work/run_subset.py（live ツリー直接実行・cfg モード・2ワーカー・45秒キャップ）で対象クラスタ行を再測定して数える。
- 証明済み・手書き済み行は上書きしない。公式台帳は変更しない。

## クラスタ優先順位（凍結実行での行数）

| 順 | クラスタ | 行数 | 状態 |
|---|---|---|---|
| 1 | exc_valueerror_int_hex（_num の16進接尾辞バグ） | 154 | **修正済み: 例外消滅 154/154、生成成功 +17** |
| 2 | unmodeled_call_named（__rdtsc 55／free 26／strcat_s 18 他） | 約330 | **モデル追加分は修正済み: 133行測定で生成成功 +28**（__rdtsc は境界として残置） |
| 3 | call_nonfunction_expr | 247 | **修正済み: スロット経由の間接呼出を実装、生成成功 +32、同理由 247→40** |
| 4 | parse_expected（decl パーサ） | 205 | 未 |
| 5 | struct_construction | 339 | 未（境界判定要） |
| 6 | member_on_scalar | 222 | 未 |
| 7 | conversion_fail / no_rust_type / pointer_ops | 190/43/120 | 未 |
| 8 | unknown_identifier / unknown_lvalue / not_lvalue | 159/61/47 | 未 |
| 9 | array_model | 117 | 未 |
| 10 | exc_typeerror_lt_none / unhashable | 39/15 | **lt_none は修正済み: 例外 39/39 消滅、生成成功 +2**／unhashable は未着手 |
| — | emit_other（長尾） | 1,230 | 標本調査 |
| — | unmodeled_variadic（FUN 1,070＋named 607） | 1,677 | 境界（下記） |

注: unmodeled call 全体は 1,685 行。そのうち FUN_* extern（約950）は呼出先解決＝対応付け寄りで境界案件として報告に残す。名前付き（CRT／intrinsic／Win32）は生成機のライブラリモデルが担当範囲。

## 進捗

- 2026-12-11 測定基盤構築（cluster.py／run_subset.py）。スモーク3行で EXC ValueError '0x' を live ツリーで再現済み。
- 修正1（_num）: emit.py の16進リテラル処理を正規表現で桁部と接尾辞に分離。対象154行を再測定: EXC ValueError は 0 件に消滅、17 行が生成成功（ok）に到達、残り137行は次段ブロッカーへ前進（最大は decl only 64＝対応付け側）。回帰確認: 凍結ok 60行中59行維持。1行（00cbb850）は live ツリーで locate 段失敗＝凍結版との乖離で本修正とは無関係（_num は emit 段のみ）と切り分け済み。
- 修正2（ライブラリモデル追加）: _intrinsic へ free／strcat_s／_strnicmp を追加、_memmove／_stricmp／acos／asin（+f形）を既存モデルへ統合。対象133行の測定完了: 生成成功 +28。
- 修正3（_struct_sig）: settrace 診断で発生箇所を特定し、ソートキーを全順序化。対象39行: 例外消滅 39/39、生成成功 +2。
- 修正4（間接呼出）: 被呼出式の形状診断から `*(Fn**)slot` 形を特定し、ディスパッチ分岐を追加。対象247行: 生成成功 +32、同理由は40行まで減少。
- 回帰確認: 凍結ok 60行中59行維持（1行は live ツリーの locate 乖離で無関係と切り分け済み）。
- **レーン完了**。詳細は GENCOVER-REPORT.md。新規に生成成功 +79行（実測、クラスタ互いに素）。
