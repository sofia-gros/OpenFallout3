# 宣言のみ・本体なし桶レーン（gen4）STATUS

開始: 2026-12-10 15:0x JST
作業場所: gen4/（gen/・gen2/ には触らない。gen4 は gen2 の 15:0x 時点スナップショットの作業コピー。原版は gen4/orig/ に保存し、納品パッチはその差分）

## 対象
- gen2 全数再計測（coverage_run2）で「宣言のみ・本体なし」桶に入った 3,489 行。
  内訳（理由文字列）: method declaration only 3,119／declaration only 312／init of base・field: ctor declaration only 58。

## 進行
- 15:0x 前提確認: coverage.py の桶分類、gen.py の解決フロー（resolve_target→_locate→_search_entry、呼出側は extern_resolver／method_resolver）、emit.py の raise 箇所を精読。
- 15:0x 具体例2件を実地確認（00af34e0 UpdateWaterTint、00eb3890 ctor）: いずれも定義は同一ファイル内に実在し、パーサ／探索が辿れていない。
  - decl.py の登録は無条件上書き（後着の宣言が本体つき定義を潰しうる。名前空間再帰の update も同様）。
  - gen.py _search_entry の ctor 分岐は、クラス宣言側に decl-only ctor があると info.methods の本体つき修飾定義を見に行かない（遮蔽）。
- 次: 全ユニットのテキスト定義索引（所在の証拠）を構築し、3,489 行を段階プローブで失敗箇所ごとに帰属させる。
- 15:1x 段階プローブ（transpile 再実行＋traceback 帰属）を開始したが、構造体コンセンサスのパース嵐＋他レーン競合で約8行/分と判明。方針変更: プローブは停止し、分類は「run2 の理由文字列（失敗実体を含む）＋対象ユニット群のピンポイント解析（パース状態とテキスト所在）」で行う。スナップショットでの状態変化は、修正後の再計測で測る。
- 15:1x 実体抽出完了（out/entities.jsonl）: METHOD 3,119（FUN_ 2,439／実名 680）／ENTRY 312／CTOR 58。相異なる実体 3,131。
- 15:2x テキスト定義索引（defindex2）は初版が怪物ファイル（f3blk 2.7MB）で二乗オーダーに遅かったため、線形スキャン版に書き換え（同一ファイル 8.6 秒）。全樹の構築中（約13分見込み）。
- 次: forensics.py で実体ごとの証拠（units.json 対応・パース状態・テキスト所在・呼出側宣言パラメータ）を集め、classify.py で全行を分類する。
- 15:2x 全樹テキスト定義索引の構築完了: 2,643 ファイル走査、定義サイト 171,328 件、ユニット 1,866（out/global_def_index.json、64MB）。defindex2 は定義スパン（brace/end）と構造体スパンも記録する版に拡張（怪物ファイル 3.9 秒）。
- 15:3x パッチ実装完了（gen4 作業コピー上、orig/ との差分が納品パッチ）:
  - decl.py: 本体つき優先の登録規則 _register（後着の宣言が本体つき定義を潰さない）＋名前空間再帰の構造体マージ _merge_struct。→ patches/decl.py.patch
  - gen.py: ①_search_entry が全スロット横断で本体つきを優先（ctor 遮蔽の解消）②_supplement_from_sites: 全体パースで本体を失った定義を、テキストサイト（名前空間ブロック／クラス定義／文断片）の部分パースで補完。_locate・extern resolver・method resolver の失敗経路に接続 ③gindex（全樹索引）による候補ユニット追加（units.json 未登録 VA・定義テキストが別ユニットにある場合）④パラメータ照合に「ユニット別リネーム modulo レイアウト等価」を追加（VA で固定された対象と、候補が一意な場合のみ）。→ patches/gen.py.patch、新規 gindex.py／defindex2.py
  - emit.py: _call_ctor に宣言のみ ctor の外部フォールバック（_ctor_call_on と同型）。→ patches/emit.py.patch
- 15:36 解消再計測を開始（resolve_run.py、2シャード並列、対象は run2 の宣言のみ 3,489 行ちょうど）。forensics.py も継続中（VM は他レーンと共用で各プロセス ~15% CPU の競合状態。単一行の試行は 280 秒でタイムアウトしたが CPU 実時間は約 30 秒＝飢餓であり、パッチ側の病理ではない）。
- 16:0x〜17:0x 計測プロセスがメモリ逼迫で2回強制終了。再開機能（行単位スキップ＋パースキャッシュ定期破棄）を追加して継続。forensics は完全証拠 2,219 行で凍結し、残り 1,270 行は軽証拠分類（classify_light.py、統合クラス表記）に切り替えた。
- 分類完了（全 3,489 行）: ENTRY=A1 100／A2 114／A1/A2 86／A5 12。FUN_=B2c 715／B1/B2 794／B4-site 315／B6 238／B1 131／B2a 128／B3 83／B4-nodef 31／B2b 4。実名=D3 319／D1 201／D6 143／D5 11／D2 5／統合 1。CTOR=F3 21／F2 17／F1/F2 12／F1-crossunit 6／F1-sameunit 1／X 1。A3・A4・B5 は 0 件。
- 追加で特定した欠陥: 名前空間内の定義が、署名にブロック外宣言のテンプレート型（NiPointer<...> 等）を使うと、シードが名前空間再帰へ伝播せず「unknown type」で黙って捨てられる（B1 の主因、f3blk で多発）。decl.py のシード伝播＋サイト補完のシード化で修正。
- 追加の仕組み: VA 固定の一意定義の受理（呼出側スタブ署名と定義が食い違っても、名前＝VA＋登録ユニット内一意で対応を固定）、マーカー誘導対応（200 字以内・別 VA の FUN_ 名なら棄却）。マーカーのみが根拠の行は 165 行（うち 200 字超の緩い対応 84 行は対象外）。
- 解消再計測（部分集合 163 行、データセット順先頭で偏りあり）: 生成成功 5／桶脱出 86／依然 72。B2c は 49/53 脱出、D3 は 0/15（本パッチ対象外）。全数再計測は resolve_run.py で再開可能な形で残置。
- 17:2x 納品完了: DECL-ONLY-REPORT.md、patches/（decl 155 行／gen 562 行／emit 24 行、原版適用と一致を検証済み）、新規 defindex2.py・gindex.py・build_global_index.py、索引データ（定義サイト 171,328 件）。公式台帳・gen/・gen2/ は無変更。
