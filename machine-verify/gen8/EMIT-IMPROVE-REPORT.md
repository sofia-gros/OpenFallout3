# emit 改善レポート（gen8 第2ルート: 意味モデル側の生成率引き上げ）

2026-12-10 実測。作業ツリー: `machine-verify/gen8/`。生成成功は合格ではない（判定はハーネスの仕事）。公式台帳は変更していない。標本と全数の数字は混同しないこと。

## 結論サマリ

| 計測 | 基準（gen8 計測） | 改善後 |
|---|---|---|
| エンドツーエンド生成率（標本 844 行、CFG 経由） | 72 行 = 8.5% | 完走した再計測はゲート未達のため未実施。部分実測（同一 170 行）: 10.0% → 12.4%（§4） |
| 部分集合 42 行（クラス別抽出） | 成功 4 | 成功 7（41 行中 33 行で失敗箇所が下流へ移動。§4） |

やったことは3つ。(1) gen5 の意味モデル資産（呼出解決・仮想ディスパッチ・CRT/Win32/intrinsic モデル）を gen8 の emit に統合した。(2) 2大失敗クラス（呼出先解決 189 行・未解決構造体 182 行）について、実データで根本原因を特定し、生成器側の対処を実装した。(3) decl 側のパース欠陥（クラス内 operator で構造体が丸ごと落ちる／同名構造体の複数定義でメソッドが消える）を直し、extern の構造体競合と曖昧なメソッド解決に証拠ベースの統合・切り分けを入れた。ゲート（部分集合 40/42）にはまだ遠く、成功数の見出しは 7/42 で止まっているが、失敗の重心は「呼出先・構造体が解けない」から「解けた先の式モデル・レイアウト競合」へ移っている。

## 1. gen5 意味モデル資産の統合

前提の確認: gen8 の gen.py／decl.py／cpp.py は gen2 とバイト同一、emit.py は gen2 ＋ ast_bodies 変更（clang アダプタの事前パース本体を渡す差分、5箇所）のみだった。したがって統合は:

- gen.py／decl.py／cpp.py: gen5 のパッチ適用済み版（gen2 の上位集合）で置換。gen5 gen.py の追加配線（named_resolver／va_target／td_class／call_edges／symbol_vas／method_index／vtable_va_lookup／census）は prepare_emitter のシグネチャ互換を確認済み。wiring 資産（vtables.json／canon_edges_union.tsv）は gen.py 自身の位置からの相対パスで解決され、gen8 配置でも正しく引ける。
- emit.py: gen5 版を土台に ast_bodies の5箇所の差分を再適用（diff で差分がその5箇所のみであることを確認）。
- extract.py は gen8 の校正修正版（gen2 と同一）を維持。defindex.py／demangle.py は全レーン同一で無変更。
- 統合前の gen8 ファイルは `gen8/premerge/` に保全。

サブセット 42 行での統合のみの効果（統合前コードで基準再現 42/42 一致を確認した上で）: 成功 4→7、回帰ゼロ。仮想呼出は抽出 6 行全てで「仮想ディスパッチ自体の障害」が解消（gen5 の主張を再現）。未モデル呼出は intrinsic／CRT／Win32 モデルで大半が下流の別失敗へ移動した。

## 2. クラスA: 呼出先解決（基準 189 行）

### 再現と根本原因

サブセットの呼出先解決 12 行で再現し、個別に追跡した結果、主因は「呼出側は VA で先を特定できているのに、定義側ユニットの宣言パースが定義を落としている」ことだった。

実例 FUN_00a52550（呼出側 nibsplinefloatinterpolator.cpp、理由 "method declaration only: NiBSplineEvalTarget::FUN_00a52550"）:
- 定義は nibsplinedata.cpp に `SplData::FUN_00a52550(...)` として実在する。
- しかし同ユニットの宣言パースはメソッドを 1 件しか登録できていなかった。引数型 NiBSplineBasisData／NiStream／NiObject がそのユニット内で未宣言で、cpp.py の型パーサが "unknown type" で宣言ごと落としていたため。
- さらに呼出側の宣言は定義側の署名と型表記が食い違う（第3引数 int 対 unsigned int、第4引数 unsigned int 対 NiBSplineBasisData*）。従来のリゾルバは引数型の完全一致を要求するため、定義が登録されていても突き合わせで落ちる構造だった。

### 対処

1. **cpp.py: 未知型名を不透明な構造体参照として保持**。修飾名（A::B）に対する既存の扱いと同じ規則。レイアウトが必要な箇所では従来どおり unresolved struct として落ちる。実証: 上記定義が本体つきで登録されるようになった。
2. **gen.py: 索引を使う解決経路**。gen8 の xindex（VA 83,622 件／名前 127,455 件、units.json＋@fnv 走査＋gen4 全体定義索引）を候補提示に使い、採用は常に実パース定義の検証（本体あり＋引数型一致＋重複は同一性で畳む）を通過したものだけにした。
   - メソッド FUN_ 名: 候補ユニットを units.json ＋ xindex に拡大し、本体つき定義を名前で走査。
   - 名前つきメソッド: シンボル索引で外れた場合、xindex の名前サイトを所有者表記ごとに探る（所有者の単体リネームに対応）。
   - 自由関数 extern: xindex の VA 候補を追加（"extern: unit unknown" の解消）。
3. **gen.py: FUN_ 名の第2段受理**。VA が同一性そのものであるため、呼出側宣言との型表記が食い違っても、引数の個数が一致する一意な本体つき定義を受理し、定義側の署名を正とする。実証: 00a50ba0 行は呼出解決を通過し、下流の式モデルの失敗（"not an lvalue"）へ進んだ。
4. **e2e.py: self_va の配線**。本番入口 transpile_target が設定する em.self_va を計測側でも設定した。バイナリ呼出グラフによる解決経路（gen5 実装）は self_va が無いと発火せず、基準計測では死んでいた。全数生成 full_gen.py も e2e.attempt を使うため、本番側も同じく有効化される。

### 残るもの（実測ベースで分類）

- "extern method ambiguous": 名前索引で複数の異なる本体つき定義が見つかるもの（例: CopyMemberData、Unlock）。同一性の根拠がないため推測で結ばず失敗のまま。呼出グラフ（self_va の直接呼出先）との突合せが次の機械的手段。
- 所有者リネームの対応付けそのもの（gen4 の D3 319 行と同根）: RTTI 型名と逆コンパイル名を結ぶ情報が正典内に乏しく、本レーンでは手を付けていない。

## 3. クラスB: 未解決構造体（基準 182 行 = unresolved struct 121 + extern struct conflict 61）

### 再現と根本原因

- unresolved struct: 構造体コンセンサス（struct_consensus）が「全ての定義が同一レイアウトで一致すること」を要求していた。逆コンパイル側の実態は、ユニットごとに「そのユニットが触るフィールドだけを宣言した部分ビュー」が混在し、完全な定義と部分ビューが併存すると一致が取れず未解決になっていた。
- extern struct conflict: 推移的呼出先の再帰生成で、ユニット間で同名構造体のレイアウトが食い違うと _merged_info が行を落とす。実測した SceneHolder の例では、呼出側の 32 バイト／8 フィールドと定義側の 12 バイト／2 フィールドで、フィールド名の付け方自体が異なる（unk000 系と unk00 系）——同名の別型か、見ている範囲が全く違う部分ビューか、名前だけでは判別できない。

### 対処

- **struct_consensus に部分ビューの受理を追加**: 最大サイズのレイアウトが一意に存在し、他の全定義がそのバイト配置と矛盾しない（同一オフセットのフィールドは同サイズ、部分的な重なりなし、サイズ超過なし）場合に限り、そのレイアウトを採用する。矛盾する定義が1つでもあれば従来どおり推測しない。
- **extern struct conflict にはレイアウト和集合を導入**（第1ラウンド追加対処）: `_merged_info` で、両レイアウトがバイトレベルで矛盾しない（同名フィールドは同一オフセット、同オフセットは同一サイズ、部分重なりなし）場合に限り和集合を採用する。加えて曖昧なメソッド解決には呼出グラフ（直接の呼出先 VA）と静的型の階層による切り分けを追加し、候補列挙の探査には近いユニット順＋上限 32 件を入れた（SetAt のような同名多数メソッドで探査が爆発していたため）。

## 4. 再計測の実測（部分集合と標本の一部）

ゲート（2026-12-10 18:54 オーナー判断）により、全数再実行と標本 844 行の完走は「部分集合 42 行中 40 行程度」に達するまで行わない。以下はその部分集合での反復実測である。

- **ベースライン再現**: 統合前コードで部分集合 42 行（呼出先解決 12／構造体 12／仮想 6／未モデル 8／成功 4）を再実行し、基準と 42/42 一致（段階・理由まで）。所要 400 秒。
- **post6（全対処適用後）**: 成功 7/42（ベースライン 4/42）。ただし **41 行中 33 行で失敗箇所がベースラインより下流へ移動**した。各行には複数の障害が積み重なっており、1つ解くごとに次の障害が露出する構造で、成功数の見出しはまだ動いていない。0050c300 は post6 で OOM のため未記録（post4 の extern struct conflict Pool が最後の完走記録）。
- post6 の残存失敗（41 行中 34 件）: extern struct conflict 11（TESForm×2、Vec4、NiStream、Obj、FormType、ThreeByThreeMatrix ほか）、式モデル 8（not an lvalue ×4、変換・添字・呼出形式など）、method declaration only 4、extern method ambiguous 4、未解決構造体 3（Target2、無名構造体、S_00ca59d0_Bin）、フィールド欠落 2（no field b/holder）、未モデル呼出 2（GetInstance、_delete→解消済みは次項）。
- **fix2（ピンポイント検証）**: __m128 行は構造体が解けるようになり次の障害（_mm_store_ss 未モデル）へ前進。_delete 行も _delete を通過し次の障害へ前進。ベースライン成功 4 行は全対処後も成功のまま（回帰なし）。
- **標本 844 行の部分実測**: 改善後パイプラインで 170/844 行まで実行した時点で停止（部分集合を優先したため。再開可能）。同一の 170 行で比較するとベースライン 17/170（10.0%）→ 改善後 21/170（12.4%）、新規成功 4 行・喪失 0 行。**これは完走した再計測ではない**（844 行全体の率は未確定）。
- 性能の注意: 構造体マージ等の対処で最悪ケースの行は遅くなった（0050c300 は post4 で 435 秒→post6 で OOM、fix2 でも 10 分超で未完）。候補探査の上限で SetAt 行は 645 秒→108 秒に改善。行単位のタイムアウト前提の運用が要る。

## 5. 注意・申し送り

- 生成成功は合格ではない。特に今回の対処で新たに生成できるようになった行は、呼出側宣言と定義側署名の食い違いを定義側で吸収したものを含むため、ハーネス校正での確認が前提。
- 新たに生成可能になったモジュールは gen5 のモデルが導入した env 機能（obj_base_peek／tls／crt_rand／tick 等）を使うため、校正・統合の際は gen5 の genharness-env.rs パッチを取り込んだ環境が前提。
- delete 式・関数型・ネスト case は従来どおり未決定／別作業として residue に残る。
- PC 側の再生成計画は STATUS.md に記載（旧パイプラインの全数生成は完了済み: 成功 1,318／17,396 ≒ 7.6%。再生成はマネージャーの開始指示待ち）。

## 6. 第2ラウンド確定（部分集合 42 行、2026-12-10 第3ラウンド冒頭で完走確認）

subset_r2.jsonl が 42/42 完走したことを確認した（第2ラウンド計測は 39/42 で止まっていたため、欠けていた 0056fbf0・00619c60・00a81a20 を同じランナーで追加実行して確定させた）。

- **成功 9/42**（第1ラウンド post6 の 7 から +2）。post6 の成功 7 行（00723660・009b2d90・00a54f40・00a57da0・00a7b870・00c81aa0・00d5e2e0）は全て成功のまま＝**回帰ゼロ**。
- 新規成功: 00b489b0（post ノード引数順バグ修正で "not an lvalue: +" が解消）、00e61a10（SSE モデル _mm_* 約40種）。
- 残存 33 件の内訳: **timeout 9**（240 秒上限。00c1fde0・00a38cb0・00c6b980・0094c360・0050c300・00ee9cc0・007a9e50・009e6380・00a5b470。うち 0050c300 以外は post6 では完走していた行であり、第2ラウンドの対処 (d)(e)（コンパニオンヘッダ gap-fill・全ユニット struct 拡張）で行あたり固定費が増えたことが主因とみられる。基底クラスは ambiguous／conflict／式モデル等で、timeout は観測不能化した分を含む）、extern struct conflict 5（TESForm・PlayerCharacter・Owner・Cell・Node。同名・幅相違の分割ビュー）、method declaration only 4（CopyMemberData・getBounds・FUN_007ff810＝正典側に定義なし・FUN_00a6cc80＝fastcall 橋渡し未着手）、未解決構造体 3（Target2・無名構造体・S_00ca59d0_Bin）、extern method ambiguous 2（SaveBinary 2候補・Method 3候補。Unlock 43候補・Eq・SetAt は timeout 側に隠れている）、式モデル等 8（conversion ×2、unknown identifier m_pfControlPoints＝基底チェーン跨ぎ、not an lvalue: call、no field ×2、deref of void ptr、expected ';' got 'this'）、未モデル呼出 2（GetInstance・FUN_00c31750）。
- クラス遷移の要点: 008c4870 は _delete を通過し FUN_00c31750 へ前進。00a4d4b0 は ambiguous から declaration only へ（候補が本体なしに収束）。00a81a20 は conflict（ThreeByThreeMatrix）を通過し ambiguous へ。00765600・007a2ea0・0056fbf0・00619c60 は conflict のまま対象型が下流へ移動。

## 7. delete パッチの適用（第3ラウンド最初の仕事、実測）

delete レーン納品の2パッチを作業コピーへ適用した（適用順序は convert パッチの後、申し送りどおり）。

- adapter_delete_node.patch: クリーン適用。
- emit_delete_model.patch: hunk #1 は offset 323・fuzz 2 で適用。hunk #2（expr ディスパッチへの "delete" 追加）は第2ラウンドの編集で文脈がずれ reject になったため、`if k == "new":` の直後へ同内容を手で挿入した。適用前スナップショットは work/emitimp/r3base/ に保全。py_compile 通過。
- スポットチェック（8 行、パッチ適用後の作業コピーで実測）: delete レーン計測で ok だった 3 行（00a819e0・00aa6130・004792a0）は **ok**。要素数クッキー残件 3 行（00a2ccd0・0049eed0・0063fdf0）は設計どおりの専用理由「delete[] of X: element count unmodeled (env array new stores no cookie)」で停止＝delete 構文は通過し残件クラスが正確に表面化。既存 ok 行 2 行（00a57da0・00c81aa0）は **ok のまま（回帰なし）**。

## 8. 第3ラウンド確定（部分集合 42 行、仕上げレーンが回収・再計測して確定、2026-12-10）

前任レーンが最終報告なしで終了したため、仕上げレーンが実行中だった2件を回収し、ラウンド末の再計測を行って第3ラウンドを確定させた。計測条件: run_subset.py、行単位タイムアウト **600 秒**（第2ラウンドの 240 秒から引き上げ）、並列 2、出力 work/emitimp/subset_r3.jsonl。途中でサービス再起動により 5 行時点で一度中断したが、ランナーの再開機能で欠損なく完走（42/42）。**全数再実行は行っていない**（ゲート 40/42 未達のため禁止）。

### 回収した2件

- **spot_r3b（既存 ok 17 行の回帰スポット）: 17/17 全て ok**。対象は第2ラウンド成功 9 行＋第3ラウンド個別実証 5 行＋delete スポット 3 行で、対処1〜13＋delete パッチ適用後のコードで全行が ok のまま＝回帰なし。
- **one_8a2700（008a2700 の 600 秒単独再実行）: timeout**。対処11〜13で SaveBinary の曖昧さと NiStream.output は通過したが、単独実行では 600 秒以内に終わらなかった。ただし下記の部分集合計測では同行が完走し "extern method ambiguous NiBinaryStream::Write (5 candidates)" を返した。実行順・キャッシュ状態で所要時間が大きく振れる行であり、判定は「600 秒級の性能課題を抱えつつ基底クラスは ambiguous へ前進」とする。

### 確定値

- **成功 15/42**（第2ラウンド 9/42 から +6）。第2ラウンド成功 9 行は全て成功のまま＝**回帰ゼロ**（spot_r3b でも独立に確認）。
- 新規成功 6 行: 00a61a60（対処1: delete 文の受理）、00a8f060（対処2: ポインタへのポインタの読み書き）、006dac90（対処6: レイアウト和集合規則の統一）、00dfb290（対処7: converting ctor のフォールバック）、00d41860（対処8: ポインタ→整数変換と配列減衰）、00a5b470（第2ラウンドでは timeout に隠れていた行。600 秒上限で初めて完走し、そのまま ok）。
- 前任の見込み 13〜14/42 に対し実測 15/42（差は 00a5b470）。

### クラス別遷移（第2ラウンド → 第3ラウンド）

- **timeout 9 → 1**（残るは 007a9e50 のみ、600 秒でも完走せず）。他の 8 行は全て基底クラスが表面化した: ok 1（00a5b470）、method declaration only 2（00ee9cc0 GroupMap::SetAt・0094c360 ListW::Insert）、extern method ambiguous 3（00c6b980 Unlock 43候補・00a38cb0 ViewerStrings::SetSize 13候補・00c1fde0 Equals 2候補）、extern struct conflict 2（0050c300 Owner・009e6380 Body）。「遅いが完走する」行が大半という前任の検証と一致する。
- extern method ambiguous 2 → 6（timeout からの流入 3＋00aa06f0 が unmodeled call から前進。008a2700 は SaveBinary を通過し NiBinaryStream::Write 5候補へ移動）。
- method declaration only 4 → 7（timeout からの流入 2＋009e93b0 が "not an lvalue: call" を通過し Vec::operator() の宣言のみ問題へ。残存には正典側に定義のない FUN_007ff810、fastcall 橋渡し未着手の FUN_00a6cc80 を含む）。
- extern struct conflict 5 → 7（timeout からの流入 2。対象型は下流へ移動: 00619c60 Node→Obj、00765600 PlayerCharacter→Cell、007a2ea0 Owner→Obj。同名異型の分離という構造課題は未着手のまま）。
- 消滅したクラス: no field 2→0（006dac90 が ok、00474c70 は conversion へ前進＝RefObj* → Object[20] の同名異型 Holder 衝突）、not an lvalue 1→0、deref of void ptr 1→0、expected ';' 1→0、conversion は旧2行が共に ok になり 00474c70 の流入で 1。
- 不変: unresolved struct 3（Target2・S_00ca59d0_Bin・無名構造体）、unknown identifier 1（00a50ba0 の m_pfControlPoints＝基底チェーン跨ぎ未解決）、unmodeled call 1（008c4870 の FUN_00c31750＝インスタンスメソッドを自由関数として呼ぶ形）。

### 残存 27 行の内訳

extern struct conflict 7、method declaration only 7、extern method ambiguous 6、unresolved struct 3、conversion 1、unknown identifier 1、unmodeled call 1、timeout 1。

### ゲート判定

15/42 でゲート（40/42 程度）には遠く、全数再実行は行っていない。生成成功は合格ではない（判定はハーネスの仕事）。公式台帳は変更していない。
## 9. 第4ラウンド（2026-12-11、方針転換により本ラウンドで締め）

方針転換（マネージャー連絡 2026-12-11 01:11）: emit 規則の逐次追加と「部分集合 40/42」ゲートは作業の主軸から外れた。conflict／ambiguous／declaration only の根は「型・同一性情報の欠落」であり、新主軸は typedb レーン（machine-verify/typedb/）による全ユニット共通の型・同一性データベース構築に移る。本節は第4ラウンドの実測と、typedb レーンへの引き継ぎ知見を集約する。

### 確定値（実測、subset_r4.jsonl、42 行・600 秒上限・並列2。実行中にサービス再起動で一度中断、再開して完走）

- **成功 15/42**（第3ラウンド 15/42 と同数。ただし内訳は変動した。下記）。
- **新規成功 +1: 00a57b20**（declaration only → ok。本ラウンドの対処2〜6 の積み重ねで貫通）。
- **回帰 −1: 00a61a60**（ok → unmodeled call `__sync_add_and_fetch`）。原因特定済み: 単一ファイル差し戻しで二分した結果、**対処3（decl.py の FNV_ マクロ追加）が引き金**。同対処で従来落ちていた構造体が解決するようになり、到達する本体が GCC アトミック組み込み関数 `__sync_add_and_fetch` を含むようになった。生成器は `__sync_*` を一切モデル化していない（生成器全体の欠落）。対処3 自体は宣言パースの正しさの修正であり 00a57b20 の貫通にも必要だったため維持し、回帰は隠さずここに記録する。なお 00474c70 も同じ組み込み関数で停止するようになった（第3ラウンドは conversion 失敗で、その手前で止まっていた。段階としては前進）。**`__sync_*` の未モデル化は現在この部分集合で2行を止めている、生成器側の具体的残件**。
- **回帰スポットの最終確認（全対処適用後の生成器で spot_r3b 17 行を新規に再実行、実測）: 15/17 ok**。落ちた2行は 00a61a60（`__sync_add_and_fetch`）と **004792a0（`__sync_sub_and_fetch`、部分集合には含まれない行）** で、004792a0 も decl.py 差し戻しで ok に戻ることを確認済み＝同じく対処3 起因・同じ `__sync_*` 未モデル化が原因。すなわち本ラウンドの回帰はこの1クラスに限られ、対処1・2・4・5・6 起因の回帰は部分集合＋スポットの範囲で観測されなかった。
- **クラス別遷移**（第3ラウンド → 第4ラウンド）: ok 15 → 15／conflict 7 → 6（残る6行全てで最初に止まる構造体がより深いものに前進: TESForm→Link、Cell→State、Obj→Node、Cell→Item、Obj→PathingLocation、Body→Owner。0050c300 は conflict のまま 600 秒超過に転じた）／declaration only 7 → 6（00a57b20 解消）／ambiguous 6 → 3（残り3行は 600 秒超過で失敗到達前に打ち切られ timeout に記録されたため、実質は未解消のまま）／unresolved 3 → 3／unknown identifier 1 → 1／unmodeled 1 → 3（上記 `__sync_*` の2行が加わった）／conversion 1 → 0（00474c70 が段階前進）／timeout 1 → 5（007a9e50 は両ラウンドとも。0050c300・008a2700・00a38cb0・00c6b980 が新たに 600 秒超過。これら4行は第3ラウンドでは 600 秒以内に失敗へ到達していた。対処追加で1行あたりの探索量が増えた可能性と、実行がサービス再起動を跨いだこと・VM 共有の競合の両方が考えられ、切り分けは未確認）。

### 実施した対処（全て実データの根本原因に基づく）

1. **emit.py `_merged_info`: ソフト競合への home priority（incoming 勝ち）**。レイアウト和集合が失敗しても、同名＋同型フィールドのオフセット差分ヒストグラムが1つのデルタに集中し（非ゼロデルタは3件以上の証拠が必要、異常は max(1, 集中数/20) 件まで、異常がある場合は同型共通フィールド総数4以上かつ集中数3以上）、同型と判定できる場合は incoming（これから本体を出すユニット）のレイアウトを採用する。根拠は「各ユニットのオフセットはバイナリ由来であり、本体は自ユニットのビューでアクセスするのが機械語と一致する」。証拠が割れる・薄い場合は従来どおり失敗（Link: next が同名同型でオフセットのみ相違・証拠1件／Owner 80B vs 928B: flags が同型で @8 vs @660・証拠が割れる、はハードのまま維持）。適用後の回帰スポット: spot_r3b 17/17 ok（対処1 時点）。
2. **gen.py メソッド解決 FUN_ 枝・第3段: __fastcall 自由関数への橋渡し**。定義が `__fastcall FUN_<va>(T* pThis, int edx, args...)` 形（Ghidra の thiscall 回復形）で書かれたメソッドについて、形状を厳密検証（cc 記録・第1引数が構造体ポインタ・第2引数が整数ダミー・残引数数が呼出と一致・ダミーが本体で未読）し、本体の pThis を `this` に読み替えてメソッドとして受理。VA が同一性の根拠。
3. **decl.py SPEC_WORDS: 正典マクロ FNV_FORCEINLINE／FNV_CDECL を追加**。署名ヘッドに残ると型名と誤読され "name confusion" で構造体全体が未解決に落ちていた（最小再現で特定、該当124箇所＋42箇所）。実証: nitimecontroller.h の NiRefObject／NiObject が解決（従来はコンセンサスが別ユニットの 40 バイト fat ビューで置換していた）。
4. **cpp.py: 定数式の配列境界を評価**（`char pad2[0x2c - 0x1c]` 等）。リテラル演算のみを評価し、非定数は従来どおり ParseError。境界パース3箇所を `_array_bound` に統一。実証: TCEq が解決（48 バイト・9 フィールド、正典の static assert と整合）。
5. **emit.py: 現在本体 VA の追跡（`_va_stack`／`_cur_va()`）＋宣言のみメソッドの呼出グラフ救済**。従来は呼出グラフ証拠が常に行の主関数の VA で引かれ、入れ子本体内の呼出では誤っていた。FUN_ 名の extern 本体 emit 中はその VA を積む。`_emit_method_extern` の declaration only でも呼出グラフ救済（現在本体の直接呼出先のうち当該メソッド名の所有者が一意な場合のみ、引数数一致を検証）を試みる。ただし実測では対象呼出（FUN_00a6cc80→IsSameAs）は呼出グラフに辺自体が無く（呼出グラフは 56,982 呼出元を収録するが a57b20／a6cc80 の辺は欠落、IsSameAs は仮想呼出の可能性）、救済は不発だった。呼出グラフの被覆欠落は typedb 側でも注意。
6. **gen.py 名前付きメソッド解決・最終段: 引数数一致＋正典内で一意な本体つき定義の受理**。所有者リネームで型表記が食い違う（NiObject vs A5d470Object）ため型一致で落ちる真の定義を、名前の正典内一意性と引数数で受理する。実証: TCEq::IsSameAs → A5d470Class::IsSameAs（正典で唯一の本体つき定義、VA 0x008258d0）。

**00a57b20 が ok**（対処2〜6 の積み重ねで貫通。declaration only クラスで本ラウンド初の解消）。

### conflict クラスの到達点（対処1 適用後の個別実測）

- 006dda40: TESForm✓・TESObjectREFR✓ → Link（ハード）で停止
- 009e6380: Body✓・Node✓・FUN_0097a090✓（一様 +16 シフト）・Pair✓ → Owner（80B/928B、ハード）で停止
- 007a2ea0: Obj✓・Entry✓（同型15件一致＋異常1件）・Owner✓（同型335件一致＋異常3件）→ PathingLocation（証拠1件の +4 シフト、ハード）で停止
- 00765600: Cell✓ ほか多数 → Item（{0:2, -28:1}、総数3で証拠不足、ハード）で停止。連鎖の末端には未モデル variadic call も控える
- 0056fbf0: Cell✓ ほか多数 → State（{280:1}、ハード）で停止。末端には declaration only（RefForm4E7B::GetNode4E7B）も控える
- 00619c60: Obj✓ → Node（ハード）で停止
- 連鎖センサス（dbg_conflict_all.py）: 深い行は20件前後の競合ペアを抱え、大半はソフト側に倒れるが、証拠の薄い汎用名（Link／State／PathingLocation／LNode 等）で必ず止まる

### typedb レーンへの引き継ぎ知見

1. **構造体の同一性は「名前」では決まらない**。同一名で別型（Link の2種、Owner の 80B/928B、Pair の2種）、別名で同型（TESObjectREFR の複数ビュー、NiObject＝A5d470Object 系）が常態。同一性の証拠として有効だった順: (a) VA（関数・メソッドは名前内の FUN_ VA／シンボル表の VA が最強）、(b) 同名＋同型フィールド列のオフセット一致（一様シフトは基底の前置として許容、ただし証拠3件未満の単独フィールドは汎用名の偶然とみなす）、(c) 呼出グラフの直接辺（ただし被覆に欠落あり、過信不可）、(d) 名前の正典内一意性（メソッド名が正典で1定義しかない場合は強い）。
2. **所有者リネーム対応付け（gen4 の D3 319 行と同根）が最大の未解決課題**。RTTI 型名・シンボル名（A5d470Class 等）と各ユニットの逆コンパイル名（TCEq 等）を結ぶ情報が正典内に乏しい。typedb が VA を主キーに型同一性を一元化すれば、declaration only／ambiguous の大半は構造的に消えるはず。
3. **基底チェーンの跨ぎ解決**（00a50ba0 の m_pfControlPoints: SplData→NiBSplineData→NiObject→NiRefObject の基底列がユニット跨ぎで未解決）は手つかず。基底関係もユニット横断で一元化が必要。
4. **レイアウトの「正」はユニット相対**。同じ型でもユニットごとに部分ビュー／fat ビュー／シフトしたビューが混在する。typedb が一つの正レイアウトを決めるなら、根拠（どのユニットのビューを採るか、バイナリの static assert や RTTI との照合）を併せて持つべき。本レーンの FNV_STATIC_ASSERT（sizeof／offsetof の正典内アサート）は未活用の検証材料（nitimecontroller.h に NiObjectNET == 0x18 等）。
5. **decl パースの落下要因（型 DB の入力品質に直結）**: FNV_FORCEINLINE 等の正典マクロ（対処3 で一部解消）、定数式の配列境界（対処4 で解消）、`struct FNV_ALIGN(16) hkVector4` 形式（未対処: struct キーワードと名前の間に align マクロが入る。Havok 系に多い）、同名構造体のブロック別再定義（マージ規則は decl.py 側に実装済み: バイト配置が矛盾しない範囲で和集合、矛盾時はメソッド数の多い方）。
6. **関数ポインタの vtable フィールド**（ShapeVtable::getBounds）はメソッドと誤認され declaration only に落ちる。型 DB では「関数ポインタフィールド」と「メソッド」を区別して持つべき。
7. 計測条件の注意: 行単位タイムアウトは 600 秒が必須（240 秒では完走する行を timeout と誤分類する）。並列は VM メモリ上限のため2。生データ: work/emitimp/subset_r3.jsonl（第3ラウンド）、subset_r4.jsonl（第4ラウンド）。

### 残存（第4ラウンド終了時点、subset_r4 実測の内訳）

- conflict 6: 006dda40（Link）／0056fbf0（State）／00619c60（Node）／00765600（Item）／007a2ea0（PathingLocation）／009e6380（Owner 80B/928B）。いずれも「証拠の薄い汎用名の一致」か「同名で実は別型」で、同一性の追加情報なしに機械的に決めるのは誤生成の危険がある。typedb の VA 主キー化が本命。
- declaration only 6: 0094c360（ListW::Insert）／0097afd0（ShapeVtable::getBounds＝関数ポインタフィールドの誤認）／009e93b0（Vec::operator()、発生経路未特定）／00a4d4b0（NiTransformController::CopyMemberData、同名定義多数）／00ab6580（FUN_007ff810 は正典内に定義自体が無い。生成器側では解消不能）／00ee9cc0（GroupMap::SetAt）。
- ambiguous 3＋timeout に隠れた3: 00a81a20／00aa06f0／00c1fde0、および 008a2700／00a38cb0／00c6b980（600 秒超過で未到達）。
- unresolved struct 3: 00608510（Target2）／00ca77f0（S_00ca59d0_Bin）／00d3d520（Havok ファイル内の無名構造体。`struct FNV_ALIGN(16)` 形式が関係する可能性）。
- unknown identifier 1: 00a50ba0（m_pfControlPoints、基底チェーン跨ぎ。引き継ぎ知見3）。
- unmodeled 3: 008c4870（FUN_00c31750）／00a61a60・00474c70（`__sync_add_and_fetch`。GCC アトミック組み込み関数の未モデル化）。
- timeout 5: 007a9e50／0050c300／008a2700／00a38cb0／00c6b980。
- 本ラウンドで導入した対処の副作用として記録すべき点: 対処3 が 00a61a60・004792a0 の回帰の引き金になった（確定値の項）。全対処適用後のスポット再実行は実施済み（15/17、失敗は `__sync_*` の2行のみ）。`__sync_add_and_fetch`／`__sync_sub_and_fetch` 等の GCC アトミック組み込み関数のモデル化は、意味が明確（アトミック加減算し新しい値を返す）で小さい対処だが、本ラウンドの締めの範囲では実施しない。次に生成器を触るレーンの最優先候補としてここに残す（部分集合2行＋スポット1行、計3行がこれだけで止まっている）。

## 10. `__sync_*` アトミック組み込み関数のモデル化（2026-12-11、§9 の残件への対処）

§9 が「次に生成器を触るレーンの最優先候補」として残した残件への対処。全て実測。

### 対象範囲の確定（正典全体のセンサス）

- 正典テキスト（f3_decomp の src/＋include/ 全体）で実在する `__sync_*` バリアントは **`__sync_add_and_fetch` と `__sync_sub_and_fetch` の2種のみ**。テキスト上の出現は各9件・計18件で、全て layout-support 系ヘッダ9ファイル内の `InterlockedIncrement`／`InterlockedDecrement` の非 MSVC 側本体（`return __sync_add_and_fetch(value, 1);` 等、被演算子は `volatile long*`）。fetch_and_* 系・compare_and_swap・lock 系は正典に存在しないためモデル化していない。
- 生成器側でこの呼出が表面化するのは、上記ヘッダ本体が emit される経路。呼出側の `InterlockedIncrement`／`Decrement` 自体は既存モデル（Interlocked 家族）で処理される。

### 実施した対処（emit.py `_intrinsic`、Interlocked 家族の直後、+25行）

- `__sync_add_and_fetch(p, v)` / `__sync_sub_and_fetch(p, v)`: ポインタ被演算子の要素型（正典では long＝i32）で `env.fix` 読み→ `wrapping_add`／`wrapping_sub` → `env.set_fix` 書き戻し、新しい値を返す。GCC の意味どおり（アトミックに加減算し新しい値を返す、被演算子幅でラップ）。単一スレッドのハーネスでは読み–変更–書きが正確な意味になる（Interlocked 家族と同じ根拠）。要素型が prim でない場合は従来どおり unmodeled で落とす。
- 変更はこの1箇所のみ（作業前後の emit.py スナップショットを work/emitimp/sync/emit.py.pre-sync／post-sync に保存、diff で確認済み）。

### 計測（600 秒上限・並列2、cfg モード）

- **被影響3行**: 00a61a60 **ok**（18.5 秒）／004792a0 **ok**（23.3 秒）／00474c70 は `__sync_*` を通過し下流へ前進——部分集合計測では 475.5 秒で「extern method ambiguous Pool::Allocate（17 candidates）」（同一性問題、typedb 側の課題）に到達。単独3行計測では 600 秒超過で判定未到達（計測条件のばらつきとして記録。`__sync` がブロッカーでなくなったことは部分集合側の到達点で確認できる）。
- **部分集合42行: 成功 15/42 → 16/42**（+1 は 00a61a60）。R4 確定値（subset_r4.jsonl）と全行突き合わせた結果、stage・理由が変わったのは 00a61a60（unmodeled → ok）と 00474c70（unmodeled → ambiguous）の2行のみ。**従来 ok の15行は全て ok のまま＝回帰ゼロ**。timeout は 5 のまま（内訳も同一）。
- **スポット17行: 15/17 → 17/17**。落ちていた2行（00a61a60・004792a0）が共に ok になり、他15行に変化なし。
- 生データ: work/emitimp/sync/（rows3.jsonl／base3_out.jsonl／fix3_out.jsonl／spot_out.jsonl／subset_out.jsonl）。部分集合計測は途中でランタイム再起動により一度中断し、再開可能なランナーの性質（出力済み VA をスキップ）で残り20行を再開・完走した。
- 公式台帳は未変更。生成成功は合格ではない（校正は別途）。
