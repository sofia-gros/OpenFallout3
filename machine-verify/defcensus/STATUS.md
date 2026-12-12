# 定義不在の自動存在性分類 — 作業記録

開始: 2026-12-11。VM のみ。公式台帳は変更しない。gen8/calib-tl/work/ には触らない。

## 目的

全宣言（typedb/decl_methods.jsonl の 762,408 件）を次の5分類へ自動で分ける:
定義確認済み／生成定義（テンプレート・マクロ・インライン）／外部定義／定義不在確定／未解決。
根拠: 外部AI相談 CONSULT-20261211-1354 の収束点「自動の存在性分類を並行して進める」「未解決を残し、証明できない不在を不在として確定しない」。
オーナー訂正（2026-12-11）: 正典に定義の無い宣言は「一致させる対象が原典に存在しないもの」として証拠で分類する。

## 資産の実測（2026-12-11）

- 母集団: typedb/decl_methods.jsonl = 762,408 行（identity, owner_name, method, def_vas, matched）
- oracle/defscan.json: 86,395 名 → 165,507 定義サイト {unit, owner, kind∈qualified/structbody/free}
- oracle/markers.json: 59,075 VA → サイト {unit, owner, name, kind}
- typedb/functions.jsonl: 63,681 件の定義センサス（VA 主キー、kind∈method/free/ctor/dtor/operator）
- typedb/types.jsonl: 84,694 型同一性（宣言側メソッド＋body フラグ）
- typedb/defs_parsed.jsonl: 解析済み定義（所有者名→メソッド→sig 群、body フラグ）
- typedb/defs_text.jsonl: 146,840 件の構造体テキスト（origin cpp 143,971／h 2,869、tparams 付き 2,534）
- 先行実測（correspond2/absence.py）: 候補なし層の標本 2,269 件で「定義の痕跡なし」49.5%。ただし痕跡なし＝不在の兆候であり確定ではない。本レーンはこれを全人口＋厳密な証拠規則＋標本検証に拡張する。

## 進捗

- [x] 資産の棚卸しと構造確認
- [x] 分類器の実装（classify.py）— 証拠源は defscan／定義センサス／defs_parsed／types／markers／imports.tsv に、正典全文を独立再走査した「生テキストガード」を加えた（不在を弱める方向にのみ作用）
- [x] 標本による精度検証 — 不在 120/120、確認済み 60/60、生成 40/40、外部 26/26（全件）、いずれも分類に使っていない独立経路（正典テキスト全文検索＋目視）で確認。規則の変更は不要だった
- [x] 全人口への適用と件数集計 — 確認済み 98,653／生成 3,340／外部 26／不在確定 343,632／未解決 316,757
- [x] DEFCENSUS-REPORT.md

## 最終結果（2026-12-11）

- 存在が確定した宣言: 445,651 件（58.5%）。未解決: 316,757 件（41.5%）、主塊は「定義は存在するが未結合」309,095 件。
- 成果物: work/classified.jsonl（全件＋証拠フラグ）、work/classified_slim.jsonl、work/summary.json、検証標本と目視材料一式。
- 台帳は無変更（分類結果と証跡まで）。
