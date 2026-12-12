# 総通しロワリング本線化レーン（gen8）STATUS

開始: 2026-12-10 15:4x JST
作業場所: gen8/（gen2 パイプラインの作業コピー＋gen6 アダプタを土台。他レーンのツリーには触らない。公式台帳は変更しない）

## 土台
- gen6 スパイク実測: clang(libclang)→cpp.py タプル AST の層化標本 918 行で変換成功 68.1%（現行 9.6%）。ただしフロントエンド到達度の上限で、emit の意味モデルが後段で落とす分は未計測。
- gen8 には gen2 の cpp/cfg/decl/defindex/demangle/emit/extract/gen をコピー済み。libclang は gen8/venv（clang 17.0.6 バインディング＋libclang 18.1.1）に分離導入し動作確認済み。

## 進行
- 15:4x 前提精読完了（gen6 スパイク報告、gen2 gen.py/emit.py の接続点＝_emit_fn_body の parse_body 差し替え点、gen4 の全体定義索引 out/global_def_index.json 171,328 件の存在を確認）。
- 任務1 診断センサス（現行スタブ再現）: 全 1,712 ユニットで OK 1,220 / FAIL 492 = 71.3%（スパイクと一致）。失敗の第一エラー内訳: 呼出規約不一致 118・戻り値のみ違う再宣言 85（正典内部、ヘッダでは直らない）・未宣言識別子 67・setjmp.h 欠落 55・スタブ起因の型衝突 20・C リンケージ衝突 28・名前空間内 operator new 14・__m128 メンバ 12、他。
- 任務1 ヘッダ v2 完成（gen8/headers/）: windows.h を MSVC 実態に合わせて全面書き換え（__stdcall＋volatile 引数、TlsGetValue 等の追加、型・定数の拡充）、stdlib/string/stdio/math/float の CRT 表面拡充（atexit 2,316 件の未宣言が最大項）、intrin.h・setjmp.h・stddef.h・process.h・io.h・wchar.h・mmsystem.h・d3d9.h を新設、xmmintrin.h は __m128 を MSVC 型の union で定義（clang のベクタ型を回避、実地検証済み）、STL は vector/string/map/memory/algorithm/iterator/stdexcept/exception/utility/functional/locale/ios/streambuf/fstream＋C ラッパのシェルを新設。再センサス実施中（途中経過 605 OK / 122 FAIL 時点で 83%）。
- 任務2 索引完成（work/xindex.py）: units.json（権威）＋@fnv 走査＋gen4 全体索引（VA 83,622 件・名前 127,455 件）を統合し out/xindex.json にキャッシュ。候補ユニットの提示順まで実装。
- 任務3 アダプタ（work/adapter.py）: スパイクの Conv を土台に、複合代入ノード（COMPOUND_ASSIGNMENT_OPERATOR→assign）、UNEXPOSED_EXPR の一般化（コンストラクタ参照→ctor 呼出、式の子が1つだけなら透過）、TYPE_REF の式位置（cast 経路で除去＋単独は ident 化）、DECL_STMT の宣言のみの子の読み飛ばし、sizeof の子なしトークンフォールバック、ctor 初期化子リストの token 列化（decl の init 形式に一致）を実装。delete・関数型は従来どおり別理由で失敗させ、意味モデル側の判断事項として切り分け。
- emit.py（gen8 コピー）に ast_bodies 差し替え口を追加（_emit_fn_body の body_ast 引数。対象・同一ユニット内呼出先・extern 解決先で共用）。
- AST 到達度の再計測（スパイクと同じ 926 行）: **変換成功 826 行 = 89.2%**（スパイク 625 行 = 67.5%）。locate 失敗は 95→26 行。桶別では「宣言のみ・本体なし」97.0%、「正典関数が見つからない」38.5%→56.7%（なお最弱）。残る変換失敗の主因は delete 20・関数型 22（意味モデル判断として切り分け済みの2件）、switch 外 case 10（CFG 側の課題）。
- 申し送り（メソッド対応レーン GEN-METHOD-REPORT の確定知見）: units.json のシンボル対応は照合可能な 629 行中 105 行（16.7%）が不一致で、隣の関数の本体を生成している可能性がある。標本 16 ユニット中 5 ユニットで「シンボルがユニット実体に存在しない」不整合も検出。→ 対応: xindex は units.json を候補提示のヒントに留め、特定は常にユニット実体の clang AST 上で VA（@fnv／FUN_ 名）により検証する。さらに e2e では decl 側エントリと clang 側定義の署名（引数の数・メソッドの所有クラス）突き合わせを追加し、不一致行は生成せず verify 段階の失敗として分類する。
- 次: 任務4 e2e（CFG 強制を主、構造化を参考）を同じ 926 行で実施。
- e2e 途中診断（約300行時点）: emit 段階の失敗はメソッド解決・未解決構造体・未モデル呼出など従来パイプラインと同じ意味モデルの限界であり、失敗箇所を実地で確認したところ対象関数本体ではなく**推移的な呼出先**で落ちている（clang 統合の不整合ではない）。フロントエンドが早期に落とさなくなった分、意味モデルの落下が全量で露出する形。行あたり平均約11秒はユニット単位の固定費（decl 全体パース＋構造体コンセンサス）が支配的で、標本がユニット疎（926行／約700ユニット）なため割高に出る。
- 申し送り（gen5/CALL-MODEL-REPORT の確定成果、意味層への再利用資産）: ①仮想ディスパッチのモデルが実証済み（vtable 台帳 2,913 件＋呼出グラフでスロット特定、候補クラスごとの分岐ディスパッチャ生成。計測済み 63 行すべてで仮想呼出自体の障害が解消。ただし候補クラスの vtable VA が特定できない行は「腕ゼロのディスパッチャ」になり判定で落ちる見込み）②CRT/Win32/intrinsic モデル実装済み（rand は MSVC の状態遷移そのもの、Interlocked は read-modify-write、__RTDynamicCast は候補クラス分岐）③正典データ側の欠陥として関数途中・int3 パディングへの呼出（生成器では直せない）が unit-unknown の一部にある。本レーンの e2e は gen2 スナップショットの emit で計測しており、gen5 のモデルは未統合。emit 段階の落下のうち仮想呼出・intrinsic 家族は gen5 側に対処資産がある、とレポートに明記する。
- e2e（CFG 経由）標本計測を確定: 処理済み 844/926 行で生成成功 72 行 = 8.5%（emit 失敗 677・変換失敗 65・locate 失敗 25・署名不一致の生成拒否 5）。verify ガードは units.json の所有クラス不一致 5 行を実際に捕捉（誤生成の防止として機能）。4 並列実行は VM メモリ枯渇で OOM 終了（844 行保全）、2 並列＋再開可能化に切替。
- **方針転換（オーナー指示 2026-12-10 17:20）**: 計測完了を待たず一括実装を開始。標本計測は現数字で確定し、そのまま全母集団（残存 17,396 行）の生成試行へ移行した。成果物は `out/full/`（results.jsonl／modules/<定義ユニット>/<va>.rs／residue.tsv）。実行は `work/full_gen.py`（nohup 起動、run.log に進捗、再開可能）。residue.tsv は `work/finalize_residue.py` で再生成でき、未試行行も含め全母集団を常にカバーする。
- レポート `TOTAL-LOWERING-PROD-REPORT.md` を作成（全母集団の最終数字は実行完了後に §5 へ追記する）。
- **全数生成を PC へ移行（オーナー許可 2026-12-10 17:24）**: VM 区間は 1,527 行（成功 134）で停止し、結果＋モジュールを種として PC `A:\Project\openfo3-gen8\` へ転送。PC 側スモークで VM と同サイズのモジュール生成を確認後に本実行を再開（二重実行なし）。PC 環境は Python 3.13.12＋venv（clang 17.0.6/libclang 18.1.1、VM と同版）、正典・exe・索引は同一物を転送（バンドルは `out/pc-bundle.tar.gz`）。障害2件を解決: cp932 で UTF-8 が読めない問題は PYTHONUTF8=1、SSH セッションから切り離した子が巻き込まれて死ぬ問題はスケジュールタスク方式（タスク名 `openfo3-gen8-fullgen`、非表示 VBS ランチャ、窓なし）。**このタスクは実行完了後に削除すること**。PC 区間の初期速度は約 9.8 行/秒（VM 区間の約4.5倍）。成果物の正は PC 側 `A:\Project\openfo3-gen8\machine-verify\gen8\out\full\`（results.jsonl／modules／residue.tsv、スナップショット時点で累計生成成功 250 行）。VM 側 out/full は種データとして凍結。

---

## emit 改善レーン（2026-12-10 17:45 開始 → 17:51 主作業へ格上げ）

方針（オーナー指摘 2026-12-10 17:51 で確定）: 保持（原典機械語の埋め込み）は最終手段と開発中の検証用足場に限る。製品は変換済み Rust で構成するのが正道であり、**生成率の実測値がそのまま製品の変換済み割合**になる。本レーンは並行レーンから主作業へ格上げ。生成成功は合格ではない（判定はハーネス）。公式台帳は変更しない。

### 統合したもの（gen5 意味モデル → gen8 emit）

- gen8 の gen.py／decl.py／cpp.py は gen2 とバイト同一だったため、gen5 のパッチ適用済み版（gen2 の上位集合）で置換した。gen5 gen.py の追加配線（named_resolver／va_target／td_class／call_edges／symbol_vas／method_index／vtable_va_lookup／census）は prepare_emitter のシグネチャ互換を確認済み。wiring 資産（vtables.json／canon_edges_union.tsv）は gen.py 自身の位置からの相対パスで解決され、gen8 配置でも正しく引ける。
- emit.py は gen5 版を土台に、gen8 独自の ast_bodies 変更（clang アダプタの事前パース本体を渡す5箇所の差分）を再適用した。差分がその5箇所のみであることは diff で確認済み。統合前の gen8 ファイルは `gen8/premerge/` に保全。
- extract.py は gen8 の校正修正版（gen2 と同一）を維持（gen5 の旧コピーでは置換していない）。defindex.py／demangle.py は全レーン同一のため無変更。

### ベースライン再現（統合前コード、サブセット 42 行）

- 標本 844 行からクラス別に抽出した 42 行（呼出先解決=method declaration only 12／構造体=unresolved struct＋extern struct conflict 12／仮想呼出 6／未モデル呼出 8／成功行 4）を統合前コードで再実行し、**42/42 が gen8 基準計測と段階・理由まで完全一致**（再現性を確認）。所要 400 秒（2 並列）。
- 統合後コードでの同サブセット再実行と、標本 844 行全数の再計測を続けて実施する。

### クラス別解消の実装（サブセット 42 行で検証しながら）

- **再現**: 統合前コードでサブセット 42 行（呼出先解決 12／構造体 12／仮想 6／未モデル 8／成功 4）を再実行し、基準計測と 42/42 一致を確認。
- **統合のみ（gen5 意味モデル）**: 成功 4→7。仮想呼出は 6 行全てで仮想ディスパッチ自体の障害が解消（gen5 の主張を再現）。未モデル呼出も intrinsic/CRT/Win32 モデルで大半が下流へ移動。回帰なし（成功行 4 行は全て成功のまま）。
- **呼出先解決の根本原因を特定**: 呼出側が VA で指す先の定義が、定義側ユニットの宣言パースで落ちていた。例: FUN_00a52550 の定義（SplData::FUN_00a52550、nianimation/nibsplinedata.cpp）は、引数型 NiBSplineBasisData 等がそのユニット内で未宣言のため "unknown type" で定義ごと脱落していた（同ユニットはメソッド 1 件しか登録されず）。
- **対処1（cpp.py）**: 宣言パースで未知の型名を不透明な構造体参照として保持する（修飾名に対する既存の扱いと同規則）。使う側でレイアウトが必要な箇所は従来どおり unresolved struct として落ちる。実証: 上記定義が本体つきで登録されるようになった。
- **対処2（gen.py の resolver 群）**: 索引（gen8 の xindex: VA 83,622 件／名前 127,455 件）を候補提示に使い、検証は実パース定義で行う経路を追加。(a) メソッド FUN_ 名: 候補ユニットを units.json＋xindex に拡大し、本体つき定義を名前で走査。(b) 名前つきメソッド: シンボル索引で外れた場合に xindex の名前サイトを所有者表記ごとに探る。(c) 自由関数 extern: xindex の VA 候補を追加。(d) FUN_ 名の第2段: 呼出側宣言と定義側署名の型表記が食い違う（int/unsigned int、ポインタの引数が整数で宣言される等）ため、VA を同一性として引数の個数が一致する一意な本体つき定義を受理する（定義側の署名が正）。実証: 00a50ba0 行は呼出解決を通過し、下流の式モデルの失敗へ進んだ。
- **対処3（gen.py struct_consensus）**: 全定義一致を要求していた構造体コンセンサスに「部分ビューの受理」を追加: 最大サイズのレイアウトが一意に存在し、他の全定義がそのバイト配置と矛盾しない部分ビューである場合のみ、そのレイアウトを採用する。矛盾するもの（同名異型など）は従来どおり推測しない。なお extern struct conflict（SceneHolder 型: 同名で全く違うレイアウト同士）は名前空間の分離が本筋であり、本レーンでは未着手（レポートに明記）。
- **対処4（e2e.py）**: 本番入口 transpile_target が設定する em.self_va を計測側でも設定（バイナリ呼出グラフによる解決経路が計測で死んでいた。全数生成 full_gen.py も e2e.attempt を使うため同じ効果）。
- サブセット最終形（統合＋対処1〜4）: 全数再計測で確定させる（下記）。

### 標本 844 行の全数再計測

- 実行中: `work/e2e.py cfg work/emitimp/rows844.jsonl out/e2e_cfg_v2.jsonl`（2 並列、再開可能）。基準は out/e2e_cfg.jsonl（成功 72 行 = 8.5%）。
- 結果は EMIT-IMPROVE-REPORT.md に集計する。

### PC 側の再生成計画（改善分の全数再実行）

前提: 現在 PC で継続中の全数生成は旧パイプライン（gen5 未統合）で回っている。改善が標本で実測できた範囲は下記の通りで、再生成の対象は「旧パイプラインで失敗した行のうち、今回の対処が効くクラス」に限る。

再生成の手順（PC 側 A:\Project\openfo3-gen8）:
1. 現在の PC 実行の完了（またはマネージャー指示による停止）を待つ。スケジュールタスク `openfo3-gen8-fullgen` は完了後に削除する（gen8 申し送り）。
2. 改善済みパイプライン一式を新しいバンドルで転送し、PC 側の gen8 ツリーの gen.py／decl.py／cpp.py／emit.py／work/e2e.py を差し替える（out/xindex.json は同一物。__pycache__ は消してから実行）。
3. results.jsonl をバックアップした上で、stage が ok でない行のうち再試行対象クラスの行を results.jsonl から除き（full_gen.py は追記・再開式で、既記録の行を飛ばすため）、PYTHONUTF8=1 で full_gen.py を再実行する。再試行対象クラス: emit の呼出先解決（method/callee declaration only、extern 系）、未解決構造体（unresolved struct）、未モデル呼出、仮想呼出、および convert/env/locate のうち宣言パース起因のもの。
4. 完了後に finalize_residue.py で residue.tsv を再生成し、新旧の成功行差分（増えた行・減った行）を記録する。減った行（回帰）があれば理由を分類して報告する。
5. 再生成で新たに成功したモジュールは、ハーネス側の env（gen5 の genharness-env.rs パッチ: obj_base_peek／tls／crt_rand 等）を取り込んだ校正環境で判定する前提であることを申し送る（生成成功は合格ではない）。

本実行の開始はマネージャーへの報告に含める（本 STATUS の記録時点では未開始）。

- 追記: PC 側の旧パイプライン全数生成は完了していた（run-pc.log 実測: PC 区間 15,869 行を試行し成功 1,184。VM 区間の成功 134 と合わせて旧パイプラインの全数実績は成功 1,318／17,396 ≒ 7.6%）。完了に伴いスケジュールタスク `openfo3-gen8-fullgen` は削除済み。再生成計画の前提1は満たされたため、残る前提はマネージャーの開始指示のみ。

### 方針変更（オーナー指摘 2026-12-10 18:54）: 全数再生成は開始しない

- PC 側の全数再生成は**開始しない**（本レーンは計画と前提確認までで、本実行には着手していない。止める対象は無い）。理由: 部分集合 42 行で 4→7 では小さすぎて、全数にかけても率の動きは誤差の範囲というオーナーの判断。
- **新しいゲート**: クラス別部分集合で **42 行中 40 行程度（約95%）** が生成できるようになった時点で初めて、全数再実行と全体の再計測を行う。それまでは標本（844 行）と部分集合での反復に集中する。対処の方向性自体は変更なし。
- 上記「PC 側の再生成計画」はゲート到達まで凍結する（手順自体は到達後にそのまま使う）。
- 現在の到達点: 部分集合は最終形コードでの再計測をこれから行う（統合＋対処1〜4 の途中計測では 7/42）。残りの失敗は、曖昧なメソッド解決（呼出グラフでの絞り込みが次の手段）、extern struct conflict（同名異型の分離）、unresolved struct local（__m128 等の型・無名構造体）、および下流の式モデル（field/member 系）に分布する。ゲートに向けて部分集合の失敗を1件ずつ潰す反復に入る。
- 標本 844 行の再計測（out/e2e_cfg_v2.jsonl）は「標本での反復」の一環として継続する。

### ゲートへの反復 第1ラウンド（部分集合 post5 で計測中）

post4 の失敗 35 件の内訳: extern struct conflict 10／extern method ambiguous 6／method declaration only 5／unresolved struct 5／式モデル等 9。頻度順に対処した。

- **decl.py: クラス内 operator メンバで構造体全体が未解決になる欠陥を修正**。`static void* operator new(...)` のある構造体は、メソッド名の取り違え（'new' を名前、'operator' を戻り値型と解釈）で本体ごと脱落していた（再現: BaseArrayCtor／ArrayCtor が未解決→解決し SetNull が登録された）。operator new/delete/=/[]/変換演算子を名前として受理するよう _parse_method_sig を修正。Gamebryo 系はクラス内 operator new が常套で、影響はこの1行に留まらないはず。
- **decl.py: 同名構造体の複数定義をマージ**。f3blk 等では同名クラスがブロックごとに再定義され、従来は最後の定義が丸ごと勝ち、メソッドを持つ定義が消えていた（実例: Vec4 はファイル内に多数の定義があり、SetMax を持つ定義が単純な定義に潰されていた→マージ後はメソッド 14 件・SetMax あり）。フィールドのバイト配置が矛盾しない範囲で和集合を取り、矛盾時はメソッド数の多い方を丸ごと残す。名前空間のマージ・保留中構造体の解決・スタブ化の3箇所に適用。
- **emit.py: _merged_info の extern struct conflict にレイアウト和集合を導入**。従来はレイアウトが食い違うだけで行を落としていた。和集合がバイトレベルで矛盾しない（同名フィールドは同一オフセット、同オフセットは同一サイズ、部分重なりなし）場合に限り統合する。SceneHolder 型（同名で全く違うレイアウト）は矛盾として従来どおり落ちる想定だったが、フィールド名の付け方の違い（unk000 系／unk00 系）は別名として和集合に入るため、解ける分がある（post5 で実測）。
- **gen.py＋emit.py: 曖昧なメソッド解決に呼出側の証拠で切り分ける経路を追加**。候補列挙（make_method_candidates: 本体つき＋引数一致、重複は同一性で畳む）を新設し、emit 側で (1) バイナリ呼出グラフで「編集中の関数の直接の呼出先に VA が一致する候補が1つ」ならそれを採用、(2) 静的型の階層（所有者が静的型自身かその基底）で1つに絞れるならそれを採用、決め手がなければ従来どおり失敗（推測で結ばない）。Unlock の 51 候補のような同名多数のケースが対象。
- 残りの判明分: FUN_00a6cc80 は定義側が __fastcall 自由関数（pThis 明示）・呼出側がメソッドという提示の食い違い（呼出規約の橋渡しが要る、未着手）。FUN_007ff810 は正典テキスト内に定義が存在しない（宣言と呼出だけ）＝正典データ側の欠落で生成器では直せない。ListW::Insert は自ユニットに宣言のみで定義は他所の別形と推定（未特定）。

### 第1ラウンド結果（post6／fix2、2026-12-10 19:5x 時点）

- **post6（部分集合 42 行、全対処適用）**: 成功 7/42（ベースライン 4）。41 行記録（0050c300 は OOM で未記録、fix2 でも 10 分超で未完＝最悪ケース行として要タイムアウト運用）。**41 行中 33 行で失敗箇所がベースラインより下流へ移動**。成功数の見出しは 7 で不変だが、失敗の重心は呼出解決・構造体未解決から、レイアウト競合と式モデルへ移った。
- post6 残存（34 件）: extern struct conflict 11／式モデル 8／method declaration only 4／extern method ambiguous 4／未解決構造体 3／フィールド欠落 2／未モデル呼出 2。
- **fix2（ピンポイント 7 行）**: 成功 4 行は回帰なし。__m128 行は SSE 構造体のシードで解け、次の障害（_mm_store_ss 未モデル＝SSE intrinsic のモデル追加が次の手）へ。_delete 行は intrinsic 化で通過し次の障害へ。
- **標本 844 行の部分実測**: 改善後パイプラインで 170/844 行まで実行して停止（再開可能）。同一 170 行の比較で 17/170（10.0%）→ 21/170（12.4%）、新規成功 4・喪失 0。完走ではないので全体率は未確定。
- 性能: 候補探査に近いユニット順＋上限 32 件を導入（SetAt 行 645 秒→108 秒）。一方で構造体マージにより最悪ケース行（0050c300）は post4 の 435 秒から OOM／10 分超へ悪化。行単位タイムアウトが前提。
- 実装した対処の一覧は EMIT-IMPROVE-REPORT.md §1〜§3、実測は §4。ゲート（42 行中 40 行程度）までは複数ラウンドの見込み。次の手: SSE intrinsic（_mm_*）のモデル追加、extern struct conflict の矛盾内訳の型別対処（基底クラスの平坦化／非平坦化の違い）、GetInstance の静的メソッド解決、FUN_ の __fastcall 自由関数↔メソッド提示の橋渡し、式モデル（not an lvalue 系）の個別対処。
- PC 再生成はゲート未達のため引き続き開始しない（18:54 のマネージャー指示どおり）。

### emit 改善 第2ラウンド（後継レーン、2026-12-10 20:2x 開始）

- 引き継ぎ確認済み: 部分集合 7/42、標本 170 行比較 10.0%→12.4%、post6 残存 34 件の内訳はレポート §4 のとおり。
- convert レーンのパッチ（adapter_convert_rules.patch、convert 通過 1,070 行）を作業コピーの work/adapter.py に適用済み（クリーン適用）。以降の計測は convert 改善込み。
- 計測は行単位サブプロセス＋タイムアウト 240 秒＋メモリ上限 3GB のランナー（work/emitimp/run_subset.py）を新設。0050c300 のような最悪ケース行は timeout として記録され、バッチ全体を止めない。
- まず現行コード＋convert パッチで部分集合 42 行のラウンド2ベースライン（subset_r2base.jsonl）を取る。回帰確認はこのベースラインと post6 成功 7 行の照合で行う。
- 攻撃順: extern struct conflict（最大クラス）→ 式モデル → method declaration only（FUN_00a6cc80 の fastcall 橋渡し含む）→ ambiguous → 未解決構造体（__m128 の SSE モデル等）。
- 全数再実行はゲート（40/42）まで引き続き禁止。
- **SSE 行 00e61a10 が生成成功**（ラウンド2初の新規成功）。実装: emit.py に _mm_* モデル群（ps/ss 算術・比較・shuffle・load/store・set 系・movemask・整数系の一部、約40種）を追加。併せて (a) ビルトイン構造体の1引数コピー構築／0引数値初期化、(b) アダプタの従属呼出フォールド由来の「0引数で呼出結果を呼ぶ」ノードの恒等扱い、(c) 参照ローカルのアドレス取得（&ref = 保持するポインタ）を _addr_of／addr_of_lvalue に追加、(d) _mm_store_ss の &スカラーローカル宛を直接代入でモデル化。rcp/rsqrt は正確な逆数でモデル化（FP 校正での確認対象として明記）。
- r2base は emit.py 変更と混在したため 11 行で停止（部分結果は失敗スナップショットとして保持）。クリーンな部分集合計測は修正バッチごとに行う。
- ラウンド2追加対処: (a) post ノードの引数順バグ修正（両プロデューサ ("post", op, target) に対し emit 側 post ディスパッチだけ逆だった→ "not an lvalue: +" の根本原因。typeof 側も同誤りを修正）。(b) 複合代入 _bin_raw に x87f 経路とポインタ += / -= を追加（_bin 本体と同モデル）。(c) _member_lvalue に ptr/ref・struct・array フィールドの書き込み対応（読み側と対称化）、_index / _index_lvalue に ptr 要素対応。(d) コンパニオンヘッダ補完: ユニットの <unit>_decls.h（canon 内 227 ファイル）を _whole_info で gap-fill マージ（NiBSplineBasis_float_3_ 等が解決）。(e) _whole_info で全ユニットに struct 拡張（コンセンサス解決）を実施（従来は主ユニットのみ→推移的呼出先のホームユニットの未解決構造体が残っていた）。(f) struct_consensus の健全性修正: フィールドを1つも持たない定義（メソッドのみの宣言ビュー）をレイアウト候補から除外（size=1 の空レイアウトが「解決済み」として誤って採用される穴を塞いだ）。
- 00a50ba0 は kBasis 解決まで前進したが、SplData→NiBSplineData→NiObject→NiRefObject の基底チェーンがユニット跨ぎで未解決のため残存（m_pfControlPoints）。基底チェーンの跨ぎ解決は別ラウンドの課題として記録。
- **brace init パッチを適用**（braceimp レーン納品、検証済み）: braceimp/patches/brace_init.patch（539 行）を作業コピーへ適用。全ハンクが文脈一致で成功（emit.py は行オフセットのみで reject なし）。対象 135 行で brace init は全行解消済み（レーン実測: convert 通過 130/135、残りは既存クラスへ移行、回帰 150/150 一致）。適用後スポットチェック: 既存 ok 行 00a57da0 は ok のまま（回帰なし）、brace 対象行 00a4adc0 は convert を通過し emit 段の既存クラス（unknown identifier DAT_）で停止＝申し送りどおり brace 起因の失敗は消えた。
- 部分集合 42 行のラウンド2計測は、コード状態を均一にするため brace 適用込みで最初から取り直す（旧 subset_r2 の 3 行分は破棄）。

### emit 改善 第3ラウンド（後継レーン、2026-12-10 22:19 開始）

- 引き継ぎ確認: subset_r2 は 39/42 行で停止（成功 9、post6 の成功 7 行は全て維持＝回帰ゼロ、新規成功 00b489b0・00e61a10）。欠けている 3 行（0056fbf0・00619c60・00a81a20）を完走させてラウンド2を確定させる。
- 最初の仕事: delete レーン納品パッチ2件（adapter_delete_node.patch／emit_delete_model.patch）を作業コピーへ適用しスポットチェック。
- ゲート厳守: 計測は部分集合 42 行と標本 844 行のみ。全数再実行は 40/42 到達まで禁止。回帰ゼロを毎回確認。
- subset_r2 完走確定（42/42）: 成功 9/42、post6 成功 7 行は全維持＝回帰ゼロ。レポート §6 に集計追記。
- delete パッチ2件を作業コピーへ適用完了（adapter はクリーン、emit は hunk #2 のみ手挿入）。スポットチェック 8 行: delete ok 行 3/3 ok、クッキー残件 3 行は設計どおりの専用理由で停止、既存 ok 行 2/2 不変。レポート §7 に記録。
- timeout 9 行が部分集合の最大クラス。第2ラウンド対処 (d)(e) の固定費増が主因の見込み。代表 2 行（00ee9cc0 SetAt・00c6b980 Unlock）を 900 秒上限で再実行中（完走するか・基底クラスは何かを確認）。
- 第3ラウンド対処1（cpp.py）: token パーサに delete/delete[] 文の受理を追加（parse_unary に sizeof と並ぶキーワード単項演算子として実装、ノード形はアダプタと同一）。アダプタ経路だけに delete モデルがあったため、token 解析されるデストラクタ本体 `{ delete this; }` が "expected ';' got 'this'" で落ちていた。実証: 00a61a60 が ok（部分集合 10/42 見込み、ラウンド末の再計測で確定）。
- 第3ラウンド対処2（emit.py）: deref の型分岐にポインタへのポインタの読み（env.fix::<u32>）と書き（set_fix::<u32>）を追加。実証: 00a8f060 が ok（部分集合 11/42 見込み）。
- timeout 検証: 00ee9cc0 は 900 秒上限では 200 秒で完走し、基底クラスは method declaration only: GroupMap::SetAt（post6 と同じ）。timeout 9 行の相当部分は「遅いが完走する」行で、240 秒上限と VM 競合で落ちていた。性能対処の価値は残るが、クラス自体は既存クラスに帰着する。
- 第3ラウンド対処3（adapter）: 被呼出側が CXX_METHOD への DECL_REF_EXPR（UNEXPOSED ラッパ越し含む）の場合、宣言クラスを qident 修飾として保持するようにした（Class::Method() の修飾が落ちて "unmodeled call GetInstance" になっていた）。実証: 00aa06f0 は GetInstance 本体の emit まで前進。
- 第3ラウンド対処4（decl.py）: 静的データメンバでクラス全体が未解決になる欠陥を修正。parse_struct_body で static データメンバをインスタンスフィールドから外し info.globals へ登録する（emitter の既存 globals 束縛で解決可能に）。実証: 最小再現で解決、実ユニットでも FUN_00aa05a0 が未解決→解決（size 68）、ms_pShaderFactory が globals に登録。
- timeout 検証完了: 00c6b980 は 423 秒で完走し基底クラスは extern method ambiguous World_c6b::Unlock (43 candidates)（post6 と同じ）。timeout 2 行とも「遅いが完走する」行と確定。ただし 1 行 200〜423 秒は性能課題として残る（候補探査×全体パースの積）。
- 第3ラウンド対処5（decl.py）: `__pragma(...)` 指令が次の定義と融合し、本物の定義を飲み込んでいた欠陥を修正（strip_pragma を strip_declspec と並べて追加）。実証: NiGlobalStringTable::AddString(const char*) が本体つきで登録されるようになった（従来は __pragma のエラーで消失）。
- 00aa06f0 の FUN_00c31750 は今回の実行では表面化せず、行の失敗は AddString 側に移っていた（探索順で先に当たる障害が変わる）。FUN_00c31750 自体は PositionState のインスタンスメソッドを自由関数として呼ぶ形で、別途の課題として残る。
- 第3ラウンド対処6（decl.py）: _merge_struct_layouts のフィールド和集合規則を emit 側 _union_layouts と同じ「異名フィールドはバイトビューとして重なり可（ビットフィールド時のみ厳格）」に揃えた。実証: 006dac90 が ok（名前空間内の局所 Item 定義 {unk,a,b} が他ブロックの Item 定義に潰されず残った）。00474c70 は「no field holder in Entry」が解消し、変換クラス（RefObj* → Object[20]、同名異型 Holder の object フィールド衝突）へ前進＝同名異型の分離という構造課題に帰着。
- 第3ラウンド対処7（emit.py）: _converting_ctor に (a) 単一スカラフィールド集約体の直接実体化フォールバック（vtable/基底なしの場合）、(b) 型が呼出側 info に無い場合の解決経路（この行がマージした info 群内の一意レイアウト→struct_consensus の順）を追加。実証: 00dfb290 が ok（FinishFlag は定義側 variant ユニットの {int m_bFinishing} が権威）。
- 00aa06f0 はさらに前進: 現在は extern method ambiguous CharPtrArr::SetAt (3 candidates)。
- 第3ラウンド対処8（emit.py conv）: ポインタ系→整数型の変換（定義側がポインタ引数を dword と綴る場合、渡す値はアドレス自体）と、グローバル配列の arrayref→ポインタ減衰／整数化（env.obj_base）を追加。実証: 00d41860 が ok。
- 第3ラウンド対処9（adapter）: operator()/operator[] 呼出の clang 子レイアウト（[オブジェクト, 演算子指定子, 引数…]）をメンバ呼出へ再構成（従来はオブジェクトを被呼出側と誤読し ('ident','operator()') を引数に混入させていた）。
- 第3ラウンド対処10（emit.py）: 参照を返す呼出を lvalue として扱う経路を追加（lvalue／typeof_lvalue／addr_of_lvalue の call ケース）。実証: 009e93b0 は "not an lvalue: call" を通過し、Vec::operator() の宣言のみ問題（同名 Vec が多数の名前空間ブロックに存在する名前空間スコープ問題）へ前進。
- 第3ラウンド対処11（emit.py）: _disambiguate_method にレイアウト証拠を追加（候補オーナーのレイアウトが呼出側の静的型レイアウトとバイト互換なら同一クラスの別名とみなす）。実証: 008a2700 の NiColorSaveHelper::SaveBinary が NiColor を正しく選択。
- 第3ラウンド対処12（emit.py）: _field_lookup を新設（typeof／_member_on／_member_lvalue 共通）。統合レイアウトに無いフィールドを、この行が統合した他レイアウト群から (offset, 型) が一意な場合に限り引く。
- 第3ラウンド対処13（gen.py）: コンパニオンヘッダ補完を拡張 — `<unit>_decls.h` に加え、ユニット自身の `#include "..."` 行が指す同ディレクトリのヘッダも gap-fill 対象にした（例: nipoint3.cpp → nipoint3_stream.h の NiStream 実レイアウト）。併せて「フィールド無しのメソッドのみブロック」はヘッダ側にフィールドがある場合に譲るよう構造体規則を緩和。実証: nipoint3 の NiStream に padding/input/output が入った。
- 008a2700 は NiStream.output を通過し処理が大幅に深くなったため 240 秒では終わらず、600 秒で再実行中（one_8a2700）。既存 ok 17 行の回帰スポット（spot_r3b）も並行実行中。
- 回収（仕上げレーン、2026-12-10 23:2x）: spot_r3b 完走 **17/17 全て ok**＝既存 ok 17 行（第2ラウンド成功 9＋第3ラウンド個別実証 5＋delete スポット 3）に**回帰なし**。one_8a2700 は **600 秒でも完走せず timeout**（対処11〜13で SaveBinary の曖昧さ解消と NiStream.output 通過まで進み処理は大幅に深くなったが、600 秒以内に終了しない。600 秒超の範囲での基底クラスは未観測）。
- ラウンド末の部分集合 42 行再計測（subset_r3）を開始: 行単位タイムアウト 600 秒、並列 2。全数再実行は行わない（ゲート未達）。
### emit 改善 第4ラウンド（後継レーン、2026-12-11 00:2x 開始）

- 引き継ぎ確認: 第3ラウンド確定 15/42、回帰ゼロ。残存 27 行: extern struct conflict 7／method declaration only 7／extern method ambiguous 6／unresolved struct 3／conversion 1／unknown identifier 1／unmodeled call 1／timeout 1。
- 攻撃順: conflict 7 → declaration only 7 → ambiguous 6（大きい順）。曖昧さは同一性の根拠がなければ推測で結ばない。
- ゲート厳守: 計測は部分集合 42 行と標本 844 行のみ。全数再実行は 40/42 到達まで禁止。
- 計測条件: 行単位タイムアウト 600 秒、並列 2。ラウンド末に subset 再計測して確定値をレポート §9 に追記する。
- 作業開始: conflict 7 行（006dda40 TESForm・0050c300 Owner・009e6380 Body・007a2ea0 Obj・00765600 Cell・0056fbf0 Cell・00619c60 Obj）の両レイアウト実データを dbg_conflict で採取中。
- **第4ラウンド対処1（emit.py `_merged_info`）: ソフト競合への home priority（incoming 勝ち）を導入**。和集合が失敗した場合でも、同名＋同型フィールドのオフセット差分ヒストグラムが「1つのデルタに集中（非ゼロデルタは3件以上の証拠が必要）＋異常は少数（max(1, 集中数/20) 件まで、異常がある場合は同型共通フィールド総数4以上かつ集中数3以上）」を満たせば、同型と判定して incoming（これから本体を出すユニット）のレイアウトを採用する。根拠: 各ユニットのオフセットはバイナリ由来で、本体は自ユニットのビューでアクセスするのが機械語と一致する。同名異型の分離（名前空間化）の代替として、証拠のある範囲でのみ緩和する。スナップショットは work/emitimp/r4/emit.py.pre-r4。
- 実測した競合ペアの内訳: TESForm（unk06 の幅ビュー差）・TESObjectREFR（extraList の型名＋オフセット差、他は全一致）・Body（unk00 幅）・FUN_0097a090（同型5フィールドが一様に +16 シフト＝基底分だけ前に付いた同一メンバー列）はいずれもソフト側。**Link（next が同名同型でオフセットのみ相違、証拠1件）・Owner 80B vs 928B（flags が同型で @8 vs @660、証拠が割れる）はハードのまま維持**（推測で結ばない）。
- 個別実測（対処1 適用後）: 006dda40 は TESForm・TESObjectREFR を通過し Link で停止（設計どおり）。009e6380 は Body・Node・FUN_0097a090・Pair を通過し Owner（80B/928B）で停止。007a2ea0 は Obj・Entry（同型15件一致＋異常1件）・Owner（同型335件一致＋異常3件）を通過し PathingLocation（証拠1件の +4 シフト）で停止。いずれも失敗箇所が下流へ移動。
- 連鎖センサス用に dbg_conflict_all.py を新設（競合を全て incoming 勝ちで続行し、行が触る全ペアのデルタ分布を採取する。生成結果自体は無意味、採取専用）。
- **回帰スポット（対処1 適用後）: spot_r3b 17/17 全て ok＝回帰なし**。
- **第4ラウンド対処2（gen.py `make_method_resolver` FUN_ 枝に第3段）: __fastcall 自由関数への橋渡し**。定義が `__fastcall FUN_<va>(T* pThis, int edx, args...)` 形の自由関数として書かれているメソッド呼出について、形状を厳密に検証（cc=__fastcall 記録あり・第1引数が構造体ポインタ・第2引数が整数ダミー・残りの引数数が呼出と一致・ダミーが本体で読まれていない）した上で、本体トークンの pThis を `this` に読み替えてメソッドエントリとして受理する。VA が同一性の根拠。
- **第4ラウンド対処3（decl.py SPEC_WORDS）: 正典マクロ FNV_FORCEINLINE／FNV_CDECL を spec ワードに追加**。署名ヘッドに残ると型名と誤読され "name confusion" で構造体全体が未解決に落ちていた（最小再現で特定）。実証: nitimecontroller.h の NiRefObject が解決（size 8）し、連鎖して NiObject も解決。
- **第4ラウンド対処4（cpp.py 配列境界）: 定数式の配列境界を評価**。`char pad2[0x2c - 0x1c]` のようなリテラル演算の境界で構造体が落ちていた（最小再現で特定）。`_array_bound`＋`_eval_const_int` を新設し、境界パース3箇所を置換。実証: TCEq が解決（48 バイト・9 フィールド）。
- **第4ラウンド対処5（emit.py）: 現在本体 VA の追跡＋宣言のみメソッドの呼出グラフ救済**。`_va_stack`／`_cur_va()` を追加し、FUN_ 名の extern 本体 emit 中はその VA を積む（従来は行の主関数の VA しかなく、入れ子本体内の呼出で呼出グラフ証拠が誤った本体を指していた）。`_disambiguate_method` と bare 呼出側の救済を _cur_va 化。`_emit_method_extern` の "method declaration only" でも呼出グラフ救済（`_rescue_method_by_callgraph`: 現在本体の直接呼出先のうち、そのメソッド名を持つ所有者が一意な場合のみ、引数数一致を検証して受理）を試みる。※実装時に __init__ を分割する事故を起こし ast_bodies 等が未初期化になったが、その場で復旧し動作確認済み。
- **第4ラウンド対処6（gen.py 名前付きメソッド解決に最終段）: 引数数一致＋正典内で一意な本体つき定義の受理**。所有者リネームで型表記が食い違う（NiObject vs A5d470Object）ため型一致で落ちる真の定義を、名前の一意性と引数数で受理する（同一重複は畳む。複数定義がある名前は従来どおり失敗）。
- **実証: 00a57b20 が ok**（declaration only クラスで初の解消）。対処2〜6 の積み重ねで FUN_00a6cc80 の橋渡し→TCEq 解決→IsSameAs の一意名解決まで貫通した。
- 個別実測の続き: 0097afd0 は ShapeVtable::getBounds で不変（関数ポインタの vtable フィールド呼出という別小クラス: ShapeVtable の getBounds は `void (__thiscall* getBounds)(...)` フィールドで、メソッド定義の探索に落ちている）。009e93b0 は Vec::operator() で不変（主本体に該当呼出はなく、推移的呼出先か clang 経路由来で未特定）。00a4d4b0 は CopyMemberData で不変（同名定義が多数あり一意名段は不発）。
- **方針転換（マネージャー連絡 2026-12-11 01:11）**: emit 規則の逐次追加と 40/42 ゲートは主軸から外れた。第4ラウンドはここで締め、ラウンド末計測（subset_r4、600 秒・並列2）と報告で終了する。新ラウンドは開始しない。conflict／ambiguous／declaration only の根は「型・同一性情報の欠落」であり、新主軸の typedb レーン（machine-verify/typedb/）が全ユニット共通の型・同一性 DB を構築する。本レーンの知見はレポート §9 に typedb 向けとして集約する。全数再実行の禁止は解除済み（別レーンが実施中）だが、本レーンの計測は従来どおり部分集合のみ。

- **第3ラウンド締め（仕上げレーン、2026-12-10 23:5x）**: ラウンド末の部分集合 42 行再計測（subset_r3、行単位 600 秒・並列 2、サービス再起動で 5 行時点から再開し 42/42 完走）で確定。**成功 15/42**（第2ラウンド 9 から +6）、**回帰ゼロ**（第2ラウンド成功 9 行全維持＋spot_r3b 17/17 ok で独立確認）。新規成功: 00a61a60・00a8f060・006dac90・00dfb290・00d41860（対処1・2・6・7・8 の個別実証どおり）＋00a5b470（timeout の陰から完走して ok）。timeout は 9→1（007a9e50 のみ残存、他は基底クラスが表面化）。残存 27 行: conflict 7・declaration only 7・ambiguous 6・未解決構造体 3・conversion 1・unknown identifier 1・unmodeled call 1・timeout 1。集計は EMIT-IMPROVE-REPORT.md §8。ゲート 40/42 未達のため**全数再実行は行っていない**。公式台帳は無変更。

## 2026-12-11 第4ラウンド終了（方針転換により本ラウンドで締め）

- 部分集合42行の最終計測（subset_r4.jsonl、600秒上限・並列2、サービス再起動で一度中断・再開して完走）: **成功 15/42**（第3ラウンド 15/42 と同数、内訳は変動）。
  - 新規成功: 00a57b20（declaration only 初解消。対処2〜6 の積み重ね）。
  - 回帰: 00a61a60（ok → unmodeled `__sync_add_and_fetch`）。単一ファイル差し戻しの二分で対処3（decl.py）が引き金と特定。スポット17行の最終再実行でも 004792a0（`__sync_sub_and_fetch`）が同じ原因で回帰（15/17）。`__sync_*` アトミック組み込み関数は生成器全体で未モデル化＝具体的残件（部分集合2行＋スポット1行が停止中）。
  - conflict 残6行は全て最初の停止構造体が前進。timeout は 1→5（対処追加による探索増と VM 競合の切り分けは未確認）。
- 報告は EMIT-IMPROVE-REPORT.md §9 に集約（確定値・対処1〜6・conflict 到達点・typedb への引き継ぎ知見7件・残存内訳）。typedb レーンは §9 を参照。
- 本レーンはここで終了。新しいラウンドは開始しない。公式台帳は未変更。

## 2026-12-11 `__sync_*` モデル化レーン（§9 残件の解消）

- 正典全体のセンサス: `__sync_*` は `__sync_add_and_fetch`／`__sync_sub_and_fetch` の2種のみ、各9件・計18件、全て layout-support 系ヘッダ内の InterlockedIncrement／Decrement の非 MSVC 本体（被演算子は volatile long*）。他のバリアントは正典に存在しない。
- 対処: emit.py `_intrinsic` の Interlocked 家族直後にモデルを追加（+25行、この1箇所のみ）。要素型幅で wrapping 加減算し新しい値を返す読み–変更–書き。詳細は EMIT-IMPROVE-REPORT.md §10。
- 計測（600秒・並列2）: 被影響3行のうち 00a61a60・004792a0 が ok、00474c70 は `__sync` を通過し Pool::Allocate の ambiguous（17候補）まで前進。部分集合 15/42 → **16/42**、スポット 15/17 → **17/17**、**回帰ゼロ**（R4 確定値と全行突き合わせ、変化は上記2行のみ）。
- 生データは work/emitimp/sync/。公式台帳は未変更。
