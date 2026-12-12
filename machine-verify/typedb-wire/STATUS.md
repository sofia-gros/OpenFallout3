# typedb 接続レーン STATUS

開始: 2026-12-11 02:15 JST
作業場所: ~/workspace/openfallout3/machine-verify/typedb-wire/
方針: gen8 live ツリーには触らない。toolunify/host（R3 確定 15/42 を再現したスナップショット）を typedb-wire/host へコピーし、そこへ typedb 接続を追加する。接続は環境変数 TYPEDB_WIRE=1 で ON/OFF し、同コードで接続前後を測る。公式台帳は変更しない。生成成功は合格ではない。

## 接続点（設計）
1. gen.py struct_consensus: コンセンサス不成立時に typedb の一意同一性（unit なしで一意な名前のみ）へフォールバック。
2. gen.py augment_structs / _unit_snippet_structs: ユニット範囲で一意に定まる同名異型も unit 付きで解決。
3. emit.py _merged_info の extern struct conflict: typedb の一意レイアウトと一致する側を採用（どちらにも一致しなければ従来どおり失敗＝推測しない）。
4. emit.py _emit_method_extern: method_resolver 失敗時、typedb resolve_call（呼出グラフ対応）で目標 VA を特定し、定義側ユニットから本体を取得（VA＝同一性、引数個数で検証。対処2(d) の前例に従う）。

## 計測計画
- 困難標本 42 行: OFF で 15/42 再現確認 → ON で差分。
- クラス標本（typedb/sample_results.json の detail 408 行から）: 構造体系（未解決構造体＋conflict）と宣言のみ＋曖昧。typedb 推定（51.8% / 25.8%）と実地を突き合わせ。
- 回帰: e2e_cfg.jsonl で成功していた 72 行を ON で再実行し全件成功を維持するか。
- Cpp2Rust: universe.h 前置で SSE __m128 クラス／不完全型ユニットの変換可否を標本実測。

## 進行
- 02:15 typedb 報告書・typedb.py・gen8/emit/gen の接続点を精読。host スナップショットをコピーし venv の動作（clang import）を確認済み。wiring への symlink を作成。
- 02:2x slim インデックス構築（build_slim.py）: 名前 91,716 件・同一性 84,694 件を typedb_slim.jsonl（76MB、名前単位の遅延読込）＋オフセット索引に変換。実 TypeDB と照合し identity_of の一致を確認（同名異型 A の unit 絞り込み等）。
- 02:2x 接続コード実装: host/typedb_wire.py（layout_struct / arbitrate_conflict / resolve_call_va、TYPEDB_WIRE=1 で有効化）＋ gen.py 3箇所（struct_consensus フォールバック、_unit_snippet_structs と augment_structs の unit 付き解決）＋ emit.py 2箇所（conflict 仲裁、_emit_method_extern への呼出グラフ解決 _typedb_callgraph_method）。
- 計測行ファイル作成: rows_struct.jsonl（構造体系 186 行、typedb 解ける推定 99）、rows_decl.jsonl（宣言のみ＋曖昧 192 行、型のみ推定 6／呼出グラフ込み推定は集計のみ 54/209）、rows_regress.jsonl（e2e_cfg 成功 72 行）。
- スモークテスト（WIRE 無効、4 行）: R3 結果を再現（006dac90 ok／00608510 unresolved struct Target2／006dda40 conflict（名称は TESForm→Link と差異・同クラス）／00c6b980 は負荷下で 600 秒タイムアウト、R3 では完走）。
- subset 42 行 WIRE 有効の計測を開始（バックグラウンド、600 秒/行、並列 2）。

## Cpp2Rust + universe.h 実測（完了分）
標本 8 ユニット（SSE クラス 4＋不完全型クラス 4、全て gen7 prod で変換失敗を確認済みのもの）。変換成功＝.unsafe.rs が空でないこと（gen7 prod と同一基準）。
- base（gen7 prod と同一条件）: 0/8（ベースライン失敗を再現）。
- uni（universe.h をユニット別にフィルタして前置: 前文＋前方宣言全件＋言及型の完全定義、static_assert は除去）: **0/8**。失敗は全てヘッダ起因の衝突: ①前方宣言 `struct NiTArray;` 等がユニット自身の support ヘッダのクラステンプレート定義と衝突（different kind of symbol）②前文の `struct __m128/__m64` が clang の intrinsic ヘッダ（mmintrin/xmmintrin）と衝突、ユニット自身の __m128 定義とも再定義衝突。
- def（定義のみ版: 前文なし・前方宣言は定義が参照する名前だけ・テンプレート名を除外）: **0/8**。衝突は消え、失敗は一段深い本来のブロッカーへ前進: ①同名異型（split）は universe.h に定義自体が無い（NiD3DVertexShader）②描画された定義は基底クラスとメソッドを持たないため基底メンバ呼出が落ちる（NiD3DPixelShader の IncRefCount）③定義が DB 外の名前（typedef 等）を参照し、前置時点では未宣言（TargetActor）。
- full（universe.h 無加工を前置）: **0/2**。universe.h 自身の static_assert 内でエラーになり（A00 の offsetof assert 等）ユニット本体に到達しない。元レーンのスモークは assert-free 版・別条件（c++-header 扱い）だったため、この形では通らない。
- 付随所見: universe.h の定義は基底サブオブジェクトを落として描画されており（NiPoint3 が 12 バイト・x@0 として描画される）、static_assert は元レーンのスモークでも assert-free 版で検証されていた。つまり universe.h は「変換を通すための足場」としても現形では衝突し、レイアウト忠実な定義集でもない。typedb の JSON（decl 形式と同系）→ gen8 接続が本筋。

## 仕上げレーンによる締め（2026-12-11、終了）

前任レーンは subset ON 計測 5 行で終了していた（バックグラウンド実行は VM 再起動で 35/42 まで進んだ後に死亡）。仕上げレーンが chain2.sh で再開・完走させた。最終報告は TYPEDB-WIRE-REPORT.md。要点:

- subset 42（完走）: WIRE 有効 **15/42、R3 と同一集合（増減ゼロ）**。timeout 1→8（接続が働くクラスで探索が深くなり 600 秒超過）。失敗の深さは前進（conflict の停止構造体が深部へ、00608510 はフィールド段へ）。
- regress 72（完走）: **72/72 ok、回帰ゼロ**。
- 構造体クラス（部分 26/186）: ok 2（7.7%）。19/26 が構造体ブロッカーを通過・前進 —— 構造体層の解消は接続が設計どおり機能。ok 率の門は次層（宣言のみ等）。
- 宣言のみ＋曖昧クラス（部分 24/96 標本）: ok 1（4.2%、00a3a730 が呼出グラフ経由で完走）。13/24 が宣言のみを脱出。
- Cpp2Rust + universe.h は前任の確定結果（全方式 0/8・行き止まり）を報告書に収録。
- 未計測: 構造体 160 行・宣言標本 72 行（＋標本外 96 行）。*_on.jsonl から VA 単位で再開可能（再開コマンドは報告書「次の手」4）。decl_on.jsonl の rc=-15 アーティファクト 2 行（00b48f60・00ab0cf0、チェーン切替時の kill 由来）は除去済みで、この 2 行は未計測として残る。
- 公式台帳・gen8 live ツリーは変更なし。生成成功は合格ではない。本レーンはここで終了。
