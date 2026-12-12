# layer2 レーン STATUS

開始: 2026-12-11。目的: 第2層の同一性解決（構造体・extern）の試作と実測。
設計は CONSULT-20261211-1354 の 4/4 合意（構造的指紋＋アンカー伝播＋連結成分分割、大域求解なし）。

## 対象（実測済み）
- emit 失敗「extern struct conflict」2,566 行（gen8/rerun/vmrun/gen8/out/full/residue.tsv で確認）。
- typedb defs_parsed.jsonl: 定義 146,840 件、laid 111,169 件、 distinct 名 91,716、同名複数定義 9,434 名。
  衝突上位名の断片化: Owner 2,412 定義／1,150 レイアウト sig、Entry 580／421、Node 866／430、Item 583／354、Form 342／196、Link 104／71。

## 進捗
- [x] 資産確認（oracle/defscan・markers、typedb、生成機の競合発生箇所 emit.py _merged_info）
- [x] 指紋インデックス構築（defs_compact.jsonl 111,169 件、clusters.json）
- [x] ベンチマーク: レイアウト指紋のみの判定は精度 61.7%（SAME 標本 3,477／DIFF 8,889、bench_results.json）。
      組合せ tier（sig 一致／メソッド重なり／骨格クラスタ／近似一致）でも 73〜81% 止まり（bench2_results.json）。
      → 指紋単独・単純組合せは確定チャネルとして不採用。確定は「レイアウト厳密互換＋特異メソッド共有＋
      矛盾なし＋サイズ整合」の全条件を要求するリゾルバとした（resolver.py）。
- [x] オラクル金標本の点検: Link#620a3c00 の3レイアウトはレイアウト条件を全て満たすが、オラクル側
      レイアウトにメソッド記録が無いためリゾルバは棄権（誤確定はしない側）。
- [x] リゾルバ＋生成機フック（work/gen8 のコピーに emit.py パッチ済み）、標本 160 行（40 構造体名）
      を再実行完了（workers=2、cap=240s）: 確定 0 件、emit 通過 +0 行。相談 62 件＝相異なるビュー対。
      venv の symlink が無いと libclang が見つからず locate が全滅する点に注意（修正済み）。
- [x] LAYER2-REPORT.md（方式・精度・解消行数と次の手）
