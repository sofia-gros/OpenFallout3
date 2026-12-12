# S2-VV-80 STATUS — f3blk_00540000_o2.cpp 保留6行への INV-13 完成仕様適用

開始: 2026-12-07 22:19 JST / テスト完了: 同日。対象スクラッチ: step2-scratch-reatk-b1-540000（git 管理外のためコミットなし。push なし。vm-drafts 同期なし。PC 不使用）

## 正典での自己確認（適用前、bodies/ 抽出＝正典本文で目視）
- 0054ecd0: CNTO/COED は外側 case で peek し直し内側 dispatch が常に外側タグと一致、CNTO は両 dword bswap・COED は stash 非0時のみ extra 読込+stash 0化、SNAM は bounds への専用 swap 呼び出しを確認。仕様と一致。
- 0055bc40: stash が CREA と別グローバルであること、SNAM 同型を確認。仕様と一致。
- 00558640: 第1モデルの use/clone が第2モデルの refcount で決まること、第2ループの skin rebind が firstSkin 使い回しであること、bone-copy 二段ゲート・失敗時エラー・成否無関係の partition rebind、生成分岐の race 格納＋両 root 書き戻しを確認。仕様と一致。
- 0054c5c0: morph が行チェーン先頭で group の morph バイトが 0 のときだけ格納、Sound:/Enum: の分割・Enum 名表走査・data 合成式・group-scan（prevGroup 持続、特例A/B、slot 接頭辞一致時のみ生成、keyTime > -1.0、looping 警告、183 到達で残り全打ち切り）を確認。仕様と一致。
  - 注: スロット表 JSON の 6〜8 行目は Enum 名表等の別表データであり、スロット表は先頭5行（slot 0..4）が実値。仕様書の記載どおり 5 スロットで実装した。
  - 注: group-scan で action==5 のとき正典は actions[5]（配列外）を読む。仕様の手順（slot 読取→不一致時に action==5 で bad-note）を、モデルでは「action>=5 では slot 無し＝接頭辞一致なし→bad-note 警告」として固定した（配列外読み自体は再現しない）。
- 0054f830 / 00556810: ゲート内 P/Q/R の存在、NPC 健康時は menu モード1 / RemoveItem のみで dialogue 構築が無いことを確認。仕様と一致。
- 仕様と正典の食い違い: なし（上記2注は仕様内の解釈・モデル化の記録）。

## 行ごとの適用結果

### 0054ecd0 (g1c) — 適用済み
- CNTO/COED を独立した逐次チャンク処理へ変更（次チャンク peek＋consume を廃止）。CNTO: 両 dword bswap（endian 時）、エントリ node+0=第2ワード / node+4=第1ワード / node+8=0、stash を無条件に set。COED: stash があるときだけ extra {0,0,1.0f} 初期化→12バイト {int,int,f32} 格納（endian 時 3ワード全 bswap）→ stash clear。stash は入力 `stash_present`＋末尾イベント `stash:out:{0|1}` でレコード跨ぎをモデル化。
- SNAM: endian 時は先頭ワードのみ bswap（従来は両方交換していた誤りを修正）。

### 0055bc40 (g1d) — 適用済み
- CNTO/COED を g1c と同型の逐次処理へ変更（stash は NPC 側の別グローバル相当として独立に保持）。
- SNAM: endian 時に先頭ワードのみ bswap を追加（従来は無交換だった誤りを修正）。

### 00558640 (g1h) — 適用済み
- 第1モデルの use/clone 判定を第2モデルの存在＋refcount<=1 へ変更。第2モデルは自己 refcount のまま。
- 第1ループ: clone 時のみ skin clone（first-holder）、holder 非null のときだけ set-skin。controller clone の null 結果をモデル化。
- 第2ループ: (a) skin rebind を追加（clone 時のみ、first-holder 使い回し）。(b) bone-copy を二段ゲート（bone node 有り＋その count ワード非0）へ変更、成功時はターゲット側 skin data の count/values で昇順に SetBone、失敗時はエラーイベントを先行、成否無関係に partition rebind（second-holder）を実行。
- 生成分岐: race-partition 格納と両 root のキャッシュ書き戻しイベントを追加。
- 子の null スキップ、controller の shared/own 分岐（shared は無条件 set、own は clone 結果非null のときだけ）も仕様どおりに修正。

### 0054c5c0 (g1j) — 適用済み
- morph 接頭辞 `"m:"` を実装（group がある場合のみ、morph 未設定のときだけ line[2] を格納。group 無しは UB として note のみ）。
- Sound:/Enum: の全手順を実装: 値オフセット（Enum +6 / Sound +7、無条件に1文字食う）、',' 優先・無ければ ' ' の分割、第2要素のみ先頭空白詰め、Enum 名表17件（実値）、data = (行オフセット<<8)|キー添字、Sound の preload 先行、第2要素→(u8)((f32)値*250.0)、第3要素（空でも）→f32 格納、bad 時は frame=(keyTime*30.0) 切り捨ての bad-note 警告。group 無しでは無言で何もしない。
- エントリ配列を実モデル化: 16バイト構造、初期値 flag=0xFA / word8=1.0f / word12=0、書込ガードの非対称（enum writer だけ index==count 可）を `AnimEntries` として実装。
- group-scan を実データで実装: グループ表183件（name/looping/kind/actions[5]、INV-13 付録の実値を静的表に埋め込み）、スロット表 [slot][kind] 5×10、action/prevGroup の関数全体持続、特例A（group2・action1）/特例B（kind5・action2）、slot 接頭辞一致時のみ group 生成（group2 は型2、その他は MakeType イベント）、keyTime > -1.0 のときだけ slot 時刻格納、looping 警告2種、183 到達時は unable-to-find 警告＋残りの行・キー全打ち切り。
- 残存するモデル化上の注記: 行分割は従来の下書きモデルどおり '\r' 区切り（キー内オフセットはこの分割基準で計算）。Sound 名引きは大文字小文字無視で照合（正典の名前引き関数の内部仕様は他行担当のため、この行では照合方式を固定できていない点として記録する）。

### 0054f830 (g1k, creature) — 適用済み
- SayOnce 条件に extra 条件（2つの追加チェック）を追加。
- ゲート内を P/Q/R の呼び出し列へ置換:
  - P（プレイヤー起動）: stop-movement（idle query が阻まないとき）→両者の clear→package-target ブロック→flag4→casting-art 除去＋両者の anim→idle state != 9 なら menu(4, target, topic=0)（creature 版 topic は常に 0）、== 9 なら target の v-call。
  - Q（非プレイヤー起動・magic 一致・target=プレイヤー）: aim チェック失敗時は item を delete せず false（正典の漏れをそのまま記録）。flag4→両者 clear→activator package からの topic→schedule rule→casting-art/anim→menu(4, activator, topic)。
  - R（その他）: target package 型 1/2 以外なら process-target(target,1)、sit 0 なら face、package query が無いとき schedule rule＋v-call（成功時 両方へ 2）、あるとき (activator,1)。
- ゲート不成立時は従来どおり item:delete のみ。

### 00556810 (g1k, NPC) — 適用済み
- 健康時: dialogue 構築を一切行わないよう変更（プレイヤー起動→menu(1, target)、非プレイヤー起動で object-to-get があり cast 失敗時のみ RemoveItem（flag=false））。
- 死亡時: 攻撃判定を両方向化（activator 方向は verdict が true のときだけ return true、target 方向は unk_c1 でなく activator が阻まれていないとき、verdict2 で判定）。
- dialogue 入口条件を仕様どおりに（プレイヤー起動、または target=プレイヤー＋package の3条件のいずれか）。pickpocket 副経路（menu(1,…,2)）はその内側へ移動。
- topic 取得条件（プレイヤー起動 / detected）と item fetch の第1引数（target / activator）の使い分けを実装。SayOnce: extra 条件追加、sit 9 は combat-state＋unk106 で delete 無し return true、topic 除去先（target=プレイヤーなら activator 側）＋末尾 delete。
- menu 構築 P/Q/R を実装: P は両 idle query・activator package からの topic・dead store・casting-art のみ（anim 呼び出し無し）・sit 9 は combat-state＋unk106。Q は aim 失敗で delete 無し false、topic は activator が戦闘中でないときだけ、target/activator 側は player か否かで anim と post-anim 0x400 を使い分け。R は object-to-get の RemoveItem（flag=true）＋take＋return true、package 型による process-target、face の package query 条件、両者 character のときだけ v-call 列。

## テスト（実行ログ裏付け）
- 実行: `~/workspace/openfallout3/vv-80/cargo-test.log`（flock ＋ CARGO_BUILD_JOBS=2 ＋ 専用 CARGO_TARGET_DIR、終了後に target 削除済み）。
- 結果: **61 tests passed, 0 failed**（ユニットテスト全体）。うち新規 VV-80 判別テストは tests3.rs の **21件**（g1c 3件 / g1d 2件 / g1h 3件 / g1j 6件 / g1k 7件）、全て合格。既存テスト 40件も全て合格（tests.rs の CreatureLoadIn/NpcLoadIn 構築箇所には新フィールド `stash_present: false` を追加したのみ）。
- 各判別テストは修正前の誤形（peek+consume、SNAM 両交換/無交換、第1モデル自己 refcount 判定、第2ループ rebind 欠落、morph/Sound/Enum の汎用記録、健康時 dialogue 構築、Q の delete 有り return 等）に戻すと落ちる形で書かれている。
