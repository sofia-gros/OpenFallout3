# S2-IDENT147-AUDIT — STATUS: COMPLETE （台帳側の誤り説を両側検証：(a) 0件 / (b) 147件 / (c) 0件、形式注記つき）

レーン: VM のみ（PC 未使用）。オーナー指示 2026-12-06 13:32「台帳自身の間違い説もあるのか。一応原典と台帳側も確認してみて」を受け、IDENT-WAVE2 で同定不能として保留された147行について、台帳側の欠陥（重複／誤キー／実在しない関数）が混ざっていないかを台帳・原典の両側から全数検証した。台帳 TSV の書き換えなし、flip なし。

## 結論（先に要点）
- **(a) 台帳欠陥（重複／誤キー／実在しない）: 0件。** 147行全件で、VA は実在関数の先頭を指し、台帳の VA・ファイル帰属は原典（f3_decomp units.json）と完全一致し、同 VA の重複行・同一シンボルの他行・関数本体の途中を指す行は存在しなかった。過去に実証された欠陥パターン（ARB-RTTI-GAP の重複キー、VA 誤注釈、IDENT-SEH の誤帰属）はこの147行には混ざっていない。
- **(b) 関数は実在するが現行証拠では同定不能（保留は正当）: 147件**（うち1件は下記※の特殊事情）。
- **(c) 既存の証拠で実は同定可能（WAVE2 の見落とし）: 0件。**
- **形式注記（同定の成否には無関係）**: 台帳シンボルが原典の完全形と違う行が24件あるが、全て形式差。内訳：短縮形（`FUN_xxxxxxxx` のみ）19件、シンボル欄が「-」（空欄）5件（G025:122/123/124/148/149）。いずれも VA トークン・ファイル帰属・トレースが原典と一致しており誤キーではない。空欄5件は修復ラウンドでのシンボル補完候補として記録する価値がある。
- **もう一つの形式注記**: シンボル内の `FUN_` トークンが VA と一致しない行が43件あるが、全件で台帳シンボルと原典シンボルがバイト一致している。これは f3_decomp の FNV ハッシュ規約（トークンはアドレスではなくハッシュ、例：`FUN_00a53070` が 0x007e1050 に配置）であり、欠陥ではない。
- **※ G068:186（VA 00854220）**: 行自体は同定済み（実名 `InitializeGameSystems`、トレースと原典本体の一致を本レーンでも確認）。保留の理由はこの行の同定ではなく、その callee（登録テーブル側）の同定であり、既に専用レーン S2-IDENT-G068-186 に分離済み。「147行は同定不能」という括りはこの1行には当たらない（実質は146行＋別件1行）。

## 検証方法（全数・両側）
1. **台帳側**: audit/chunks 全435台帳を census し、各行について (1) results.tsv の ledger:line に実在し VA 欄が一致するか、(2) 同じ VA を持つ他行がないか（重複）、(3) 同じ canon_symbol を持つ他行がないか、(4) 他行が対象関数の本体範囲内を指していないか、(5) canon_file 帰属が原典と一致するか、を確認。
2. **原典側**: f3_decomp build/units.json（63,681関数）で各 VA を照合——関数先頭か、どのユニットが claim するか、シンボルとファイルが台帳と一致するか。加えて function_index.json の関数先頭集合と、exe（p12-3-scratch/Fallout3.exe、WAVE2 と同一ファイル）のセクション配置（全件 .text 内）を確認。
3. **トレース抜き取り照合**: 10行（gated／PROBABLE／UNIDENTIFIED／空欄シンボル／実名行／メガフォールド等から抽出）について、台帳 canon_trace と f3_decomp 原典本体を直接突き合わせ、全件一致（00abbc00 型のトレース誤対応はサンプル内に無し）。

## 集計
- 台帳行の実在と VA 一致: 147/147
- VA が原典関数の先頭: 147/147（units.json で単一ユニットのみが claim、function_index にも全件一致）
- ファイル帰属の原典一致: 147/147
- シンボルの原典バイト一致: 123/147（残り24は上記の形式差のみ）
- 重複行（同 VA／同シンボル／本体内挿入）: 0件

## 行ごとの分類
分類は全行 (b)。根拠欄は全行共通の実測事実、注記欄は行固有の事項。

| 台帳 | 行 | VA | WAVE2区分 | 分類 | 注記 |
|---|---|---|---|---|---|---|

| ledger-G020.tsv | 148 | 0076b3f0 | gated | (b) | — |
| ledger-G020.tsv | 171 | 0076be70 | gated+acc-UNIDENTIFIED | (b) | — |
| ledger-G020.tsv | 179 | 0076c8e0 | gated | (b) | — |
| ledger-G020.tsv | 184 | 0076cc00 | gated | (b) | — |
| ledger-G020.tsv | 203 | 0076d290 | gated | (b) | — |
| ledger-G020.tsv | 214 | 0076d7f0 | gated | (b) | — |
| ledger-G020.tsv | 222 | 0076db40 | gated | (b) | — |
| ledger-G020.tsv | 230 | 0076de80 | gated | (b) | — |
| ledger-G020.tsv | 375 | 0077b320 | gated+acc-PROBABLE | (b) | — |
| ledger-G021.tsv | 328 | 007ddb80 | gated | (b) | — |
| ledger-G021.tsv | 33 | 007c3280 | gated | (b) | — |
| ledger-G022.tsv | 221 | 007f1400 | gated+acc-UNIDENTIFIED | (b) | — |
| ledger-G022.tsv | 255 | 007f3270 | gated | (b) | — |
| ledger-G022.tsv | 265 | 007f8824 | gated+acc-UNIDENTIFIED | (b) | — |
| ledger-G022.tsv | 314 | 007faff0 | gated | (b) | — |
| ledger-G022.tsv | 347 | 0083ec20 | gated | (b) | — |
| ledger-G022.tsv | 348 | 0083ec30 | gated | (b) | — |
| ledger-G025.tsv | 127 | 0090b210 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G025.tsv | 148 | 0090c750 | gated | (b) | 台帳シンボル欄が「-」（空欄）。ただし VA＋ファイル帰属＋トレースで関数は一意に特定でき、同定保留の原因ではない。修復ラウンドでのシンボル補完候補（形式欠陥） |
| ledger-G025.tsv | 149 | 0090c760 | gated | (b) | 台帳シンボル欄が「-」（空欄）。ただし VA＋ファイル帰属＋トレースで関数は一意に特定でき、同定保留の原因ではない。修復ラウンドでのシンボル補完候補（形式欠陥） |
| ledger-G025.tsv | 192 | 0090efc0 | gated+acc-PROBABLE | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G025.tsv | 27 | 00902500 | gated+acc-PROBABLE | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G040.tsv | 113 | 00840c30 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G040.tsv | 114 | 0086a880 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G040.tsv | 319 | 0076cc10 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G040.tsv | 321 | 0089f4f0 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G040.tsv | 366 | 0076ceb0 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G041.tsv | 117 | 008d40b0 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G041.tsv | 130 | 008e8b00 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G041.tsv | 152 | 009479b0 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G041.tsv | 46 | 007527c0 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G041.tsv | 47 | 0076b210 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G041.tsv | 50 | 0078bd10 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G041.tsv | 53 | 007f3a90 | gated | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G060.tsv | 52 | 007e1050 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G063.tsv | 132 | 00811480 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G063.tsv | 133 | 00811490 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G063.tsv | 178 | 008257f0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G063.tsv | 182 | 00923040 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G063.tsv | 183 | 0095b0b0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G063.tsv | 65 | 00802330 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G068.tsv | 23 | 00882710 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G068.tsv | 403 | 007f9230 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G069.tsv | 213 | 008404e0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G069.tsv | 436 | 0093e450 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G069.tsv | 50 | 0082a040 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G070.tsv | 42 | 00860380 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G105.tsv | 5 | 00923030 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G232.tsv | 2 | 00896c00 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G236.tsv | 2 | 00919ef0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G241.tsv | 2 | 0090e7b0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G244.tsv | 3 | 0090e9a0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G261.tsv | 4 | 00923020 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G270.tsv | 2 | 007efe40 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G280.tsv | 3 | 007ee830 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G289.tsv | 8 | 008f8400 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G294.tsv | 12 | 009021e0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G294.tsv | 69 | 00921b90 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G345.tsv | 147 | 00830ca0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G345.tsv | 168 | 0083cb50 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G345.tsv | 200 | 008491f0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G345.tsv | 243 | 00850cc0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G345.tsv | 285 | 0085e200 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G345.tsv | 324 | 0086b750 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G345.tsv | 344 | 0089ffa0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G348.tsv | 16 | 00887da0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G348.tsv | 229 | 00901e10 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G348.tsv | 288 | 0091dd50 | gated+acc-UNIDENTIFIED | (b) | — |
| ledger-G348.tsv | 289 | 0091dda0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G348.tsv | 290 | 0091ddd0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G348.tsv | 291 | 0091dde0 | gated | (b) | 原典シンボルは実名形式だがクラス名 GetterCAC990 自体が FNV 由来の仮名であり、真の所有者は依然不明。WAVE2 の見落としではない |
| ledger-G349.tsv | 121 | 0094df00 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G349.tsv | 137 | 009509e0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G349.tsv | 150 | 00959c80 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G349.tsv | 153 | 00959f80 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G349.tsv | 155 | 0095a000 | gated | (b) | — |
| ledger-G349.tsv | 33 | 008e90c0 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G349.tsv | 48 | 0093e470 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G351.tsv | 350 | 00811470 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-G351.tsv | 7 | 0078bd80 | gated | (b) | シンボル内 FUN_ トークンは FNV ハッシュ（アドレスではない）で、台帳・原典でバイト一致する正常な規約 |
| ledger-S019.tsv | 185 | 007961c0 | gated+acc-UNIDENTIFIED | (b) | — |
| ledger-S019.tsv | 257 | 00798580 | gated | (b) | — |
| ledger-S019.tsv | 287 | 00799400 | gated | (b) | — |
| ledger-S019.tsv | 291 | 007995a0 | gated | (b) | — |
| ledger-S019.tsv | 292 | 007995b0 | gated | (b) | — |
| ledger-S020.tsv | 179 | 007ab510 | gated | (b) | — |
| ledger-S020.tsv | 180 | 007ab520 | gated | (b) | — |
| ledger-S020.tsv | 80 | 007a65e0 | gated | (b) | — |
| ledger-G068.tsv | 186 | 00854220 | gated | (b)※ | 行自体は同定済み（実名 InitializeGameSystems、トレースと本体一致を確認）。保留理由は行の同定ではなく callee（登録テーブル）の同定であり、既に専用レーン S2-IDENT-G068-186 に分離済み。「同定不能」というラベルはこの行には当たらない |
| ledger-S001.tsv | 166 | 00405e40 | acc-PROBABLE | (b) | — |
| ledger-S002.tsv | 126 | 00424320 | acc-PROBABLE | (b) | — |
| ledger-G011.tsv | 140 | 0046c650 | acc-PROBABLE | (b) | — |
| ledger-S005.tsv | 4 | 004c0150 | acc-PROBABLE | (b) | — |
| ledger-S005.tsv | 5 | 004c0160 | acc-PROBABLE | (b) | — |
| ledger-S005.tsv | 6 | 004c0170 | acc-PROBABLE | (b) | — |
| ledger-S005.tsv | 192 | 004d2b20 | acc-PROBABLE | (b) | — |
| ledger-S007.tsv | 19 | 005010d0 | acc-PROBABLE | (b) | — |
| ledger-S007.tsv | 20 | 005010e0 | acc-PROBABLE | (b) | — |
| ledger-S009.tsv | 362 | 00550740 | acc-PROBABLE | (b) | — |
| ledger-S016.tsv | 14 | 006c0eb0 | acc-PROBABLE | (b) | — |
| ledger-G018.tsv | 116 | 0070c910 | acc-PROBABLE | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-S018.tsv | 250 | 0072a410 | acc-PROBABLE | (b) | — |
| ledger-S018.tsv | 500 | 0073b340 | acc-PROBABLE | (b) | — |
| ledger-S018.tsv | 505 | 0073b3a0 | acc-PROBABLE | (b) | — |
| ledger-G020.tsv | 60 | 00765430 | acc-PROBABLE | (b) | — |
| ledger-G022.tsv | 125 | 007eb080 | acc-PROBABLE | (b) | — |
| ledger-G025.tsv | 122 | 0090afa0 | acc-PROBABLE | (b) | 台帳シンボル欄が「-」（空欄）。ただし VA＋ファイル帰属＋トレースで関数は一意に特定でき、同定保留の原因ではない。修復ラウンドでのシンボル補完候補（形式欠陥） |
| ledger-G025.tsv | 123 | 0090afb0 | acc-PROBABLE | (b) | 台帳シンボル欄が「-」（空欄）。ただし VA＋ファイル帰属＋トレースで関数は一意に特定でき、同定保留の原因ではない。修復ラウンドでのシンボル補完候補（形式欠陥） |
| ledger-G025.tsv | 124 | 0090afc0 | acc-PROBABLE | (b) | 台帳シンボル欄が「-」（空欄）。ただし VA＋ファイル帰属＋トレースで関数は一意に特定でき、同定保留の原因ではない。修復ラウンドでのシンボル補完候補（形式欠陥） |
| ledger-S021.tsv | 362 | 00ab3dc0 | acc-PROBABLE | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-S021.tsv | 415 | 00ab6b20 | acc-PROBABLE | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-S023.tsv | 150 | 00bc8610 | acc-PROBABLE | (b) | 台帳シンボルは短縮形（FUN_ のみ）。原典の完全形と VA トークン・ファイルが一致しており誤キーではない（形式差） |
| ledger-G349.tsv | 328 | 009b0620 | acc-PROBABLE | (b) | — |
| ledger-G349.tsv | 371 | 009e5240 | acc-PROBABLE | (b) | — |
| ledger-G351.tsv | 119 | 00a6abc0 | acc-PROBABLE | (b) | — |
| ledger-S002.tsv | 70 | 00422880 | acc-UNIDENTIFIED | (b) | — |
| ledger-S002.tsv | 100 | 00423bd0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S002.tsv | 462 | 004343d0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S002.tsv | 576 | 0043c5f0 | acc-UNIDENTIFIED | (b) | — |
| ledger-G011.tsv | 244 | 004750a0 | acc-UNIDENTIFIED | (b) | — |
| ledger-G011.tsv | 245 | 004750b0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S004.tsv | 579 | 004bc700 | acc-UNIDENTIFIED | (b) | — |
| ledger-S004.tsv | 580 | 004bc710 | acc-UNIDENTIFIED | (b) | — |
| ledger-S005.tsv | 191 | 004d2b10 | acc-UNIDENTIFIED | (b) | — |
| ledger-S005.tsv | 252 | 004d3f10 | acc-UNIDENTIFIED | (b) | — |
| ledger-S005.tsv | 286 | 004d5110 | acc-UNIDENTIFIED | (b) | — |
| ledger-S007.tsv | 32 | 00501200 | acc-UNIDENTIFIED | (b) | — |
| ledger-S009.tsv | 40 | 005429f0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S009.tsv | 262 | 0054b770 | acc-UNIDENTIFIED | (b) | — |
| ledger-S009.tsv | 263 | 0054b780 | acc-UNIDENTIFIED | (b) | — |
| ledger-S009.tsv | 281 | 0054bd60 | acc-UNIDENTIFIED | (b) | — |
| ledger-S009.tsv | 289 | 0054bef0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S009.tsv | 534 | 0055c780 | acc-UNIDENTIFIED | (b) | — |
| ledger-S011.tsv | 25 | 00581a50 | acc-UNIDENTIFIED | (b) | — |
| ledger-S011.tsv | 41 | 00582630 | acc-UNIDENTIFIED | (b) | — |
| ledger-S012.tsv | 238 | 005acce0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S012.tsv | 266 | 005ad6b0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S012.tsv | 412 | 005b8e30 | acc-UNIDENTIFIED | (b) | — |
| ledger-S013.tsv | 640 | 0061e7a0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S016.tsv | 230 | 006ce2b0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S017.tsv | 364 | 006f50b0 | acc-UNIDENTIFIED | (b) | — |
| ledger-G031.tsv | 264 | 00a4c6e0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S022.tsv | 312 | 00bb45c0 | acc-UNIDENTIFIED | (b) | — |
| ledger-S024.tsv | 149 | 00be7480 | acc-UNIDENTIFIED | (b) | — |
| ledger-S024.tsv | 170 | 00be81b0 | acc-UNIDENTIFIED | (b) | — |
| ledger-G349.tsv | 364 | 009e27e0 | acc-UNIDENTIFIED | (b) | — |
| ledger-G349.tsv | 400 | 00a811f0 | acc-UNIDENTIFIED | (b) | — |

## 根拠データ
- 抽出スクリプトと証拠 JSON: ~/workspace/openfallout3/step2-scratch-ident147-audit/（audit147.py、evidence.json、classification.json）
- 対象リスト: ~/workspace/openfallout3/step2-scratch-ident-wave2/results.tsv（147行）
- 原典: ~/workspace/openfallout3/f3_decomp/build/units.json、同 function_index.json、f3_decomp/src 配下の原典本体

## 修復ラウンドへの申し送り（台帳 TSV は本レーンでは書き換えていない）
1. シンボル空欄5件（ledger-G025.tsv:122/123/124/148/149）: 原典シンボル（units.json の完全形）で補完可能。同定の成否には影響しない形式補完。
2. それ以外の修復候補は無し。この147行の保留を解くには、台帳修復ではなく「exe 外の証拠（記号マップ等）」か「証拠グレードのオーナー判断」が必要という WAVE2 の結論は、本検証でも裏付けられた。

