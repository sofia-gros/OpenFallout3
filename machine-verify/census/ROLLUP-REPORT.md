# ROLLUP-REPORT — 台帳総計 rollup とセンサス欠陥の修復

2026-12-11 実測（VM のみ）。入力: CENSUS-REPORT.md の権威センサス
（PASS 12,574／残り 16,996／バグ修正済み 14、規則は census.py で再現可能）。
行単位の機械監査は `machine-verify/census/rollup_audit.json`（全 31 件）。

## 1. Rollup（STEP2-STATUS.md 総計）

STEP2-STATUS.md の末尾に rollup 節「台帳総計 rollup（2026-12-11）」を追記し、
公式数字を前進させた。census.py の実行結果は rollup 前後とも総計行と一致する
（rollup はチャンクを読まないため、修復後センサスがそのまま総計になる）。

| 時点 | 合格 | 残り | バグ修正済み | 整形不良 |
|---|---|---|---|---|
| 旧公式総計（2026-12-10 時点） | 12,396 | 17,511 | 14 | — |
| 修復前センサス（権威規則） | 12,574 | 16,996 | 14 | 11 |
| 修復後センサス = 新公式総計 | **12,593** | **16,996** | **14** | **0** |

合格の累積内訳（旧公式 12,396 から）:
- 証明済みフリップ +178: proofeasy +57 → 12,453、proofmass +117 → 12,570、
  proofjudge +4 → 12,574（行数規則センサスが全チェックポイントを再現）。
- 表記統一 +19: 本修復 §2.2（element 標準ラベル `PASS` → `合格`）。
  **新規の証明発行はゼロ** — 既存の証明記録のラベル統一のみ。

残り 17,511 → 16,996 の差（−515）はフリップ分（−178）だけでは再現できない。
旧総計は母数 29,907 ベースの増分管理、新センサスは現在のチャンク全体
（81,416 行、当初簿外の行を含む）の実数であり、母集合が異なるためである。
今後の権威数値はセンサス実数とする（STEP2-STATUS.md rollup 節に明記）。

## 2. 欠陥修復（監査付き）

バックアップ: 修復前 = `backup-rollup-pre/`（STEP2-STATUS.md 全文＋
全 435 チャンクの tar）、修復後 = `backup-rollup-post/`（変更した
12 ファイル＋rollup 後の STEP2-STATUS.md）。

### 2.1 G349:174 キー誤記 — 修復した（00abbc00 → 00cc1970）

- 対象: ledger-G349.tsv:174、`?LoadBinary@FUN_00cc1970@@…`、
  verdict `関数がない未実装`（変更なし）。
- 正典側の根拠: `f3_decomp/src/staging/blk_00cc0000_o2.cpp:54-59` に
  `// @fnv 0x00cc1970` として記録された本体
  （`FUN_00cc1970::LoadBinary` → `NiExtraData::LoadBinary(stream)`；
  `stream.ReadUnsignedInteger()`）が、この行の canon_trace と要素単位で一致する。
- 行自身の仲裁記録（ARB S2-ARB-LOADSAVE-ABBC00）も「この行は誤った VA に
  結合されている」と明記し、exe 本体 00abbc00 は NiPSysEmitterCtlr::LoadBinary
  で、その作業項目は ledger-G072:66 が担う（REPAIR ROUND-2 で G072:66 側は
  00abbc00 へ再キー済み）。
- 衝突検査: 全チャンクでキー 00cc1970 の行は修復前 0 件。修復後、
  00abbc00 をキーとする行は G072:66（合格）の 1 件のみ、
  00cc1970 は G349:174 の 1 件のみ — 跨台帳衝突は解消した。
- 行末に修復注記 `[ROLLUP-REPAIR 2026-12-11: RE-KEYED …]` を追記した。

### 2.2 英字 `PASS` ラベル 19 行 — 全件 `合格` へ統一した

判断基準: 各行の証明記録を確認し、element 標準（audit/PROTOCOL.md
「ELEMENT-LEVEL RECORD FORMAT」— 両体の element 列を転記し、要素単位の
対応が取れた場合の verdict ラベルが `PASS`）の記録が揃っている行のみ統一する。

全 19 行とも、canon_trace／port_trace の両 element 列が実在し、difference
欄に要素単位の対応（"element streams correspond operation-for-operation"、
"Element-for-element correspondence"、対応なしを示す `-` 等）が明記されていた。
G068 の 3 行は「旧 PASS を取り消し element 標準で再記録して再確立」と
行自身が記録している。よって 19 行全件を `合格` へ統一した（合格 +19、
内訳は §1 のとおり。証明の新規発行ではない）。

対象行: G001:53（VA -、NiPSysRotationModifier data）／G007:68（00b46590）／
G060:315（008cc780）／G060:322（008ccb20）／G061:447・448・449（VA -、data 3 件）／
G062:31（007ff810）／G062:165（008c1450）／G062:207（VA -、data）／
G068:78（008181c0）／G068:83（00823eb0）／G068:268（0083faa0）／
S011:19（0x00581770）／S011:93（0x005851e0）／S011:98（0x00585330）／
S011:99（0x005853d0）／S011:101（0x005854e0）／S016:192（006cd5d0）。

### 2.3 整形不良 11 行 — 全件、親行への統合で修復した

11 行の実体は全て、直前のデータ行に対する継続注記行（` || …` で始まる
coordinator-4 twin 仲裁の注記）であり、独立した行ではなかった。
各行を親行の末尾フィールドへ結合し、1 レコード 1 行の形に戻した。
内容・verdict は一切変更していない（親行は従来どおり自身の verdict で
数えられていたため、verdict 分布は不変）。

対象: G041:452（親 00c074ef／SPLIT-FOLDED）／G041:454（親 00c0c737／
SPLIT-FOLDED）／G043:65（親 VA -／現代化層）／G072:459・461・473・476・
478・511・534・536（親はいずれも VA - の UNBOUND-BODY 行／現代化層）。

## 3. 修復後センサス（census.py 実測）

```
counted rows: 81416
malformed rows (<5 cols, excluded): 0
verdict distribution:
   51062  現代化層
   16702  関数がない未実装
   12593  合格
     294  関数あるが中身が違う
     283  データ差異
     238  移植側にのみ存在
     226  SPLIT-FOLDED
      14  バグ修正済み
       4  NOT-YET-READ
PASS （合格）: 12593
残り （未実装 16702 + 中身が違う 294): 16996
バグ修正済み: 14
```

- PASS 件数の変動は +19 のみで、その全量が §2.2 の表記統一である
  （意図しない変動ゼロ）。残り・バグ修正済みは不変。
- 数えた行総数 81,416 は修復前と同一（統合した継続行は元々数えられて
  いなかったため）。英字 `PASS` バケットは消滅した。

## 4. 変更ファイル一覧

- 台帳チャンク 12 件: ledger-G001/G007/G041/G043/G060/G061/G062/G068/
  G072/G349/S011/S016.tsv
- STEP2-STATUS.md: 末尾に rollup 節を追記（既存行の変更なし）
- 新規: 本報告、rollup_audit.json、backup-rollup-pre/、backup-rollup-post/

制約の遵守: VM のみ、PC 不使用、gen8/calib-tl/work/ には未接触、
鍵素材に未接触、証明の新規発行なし。
