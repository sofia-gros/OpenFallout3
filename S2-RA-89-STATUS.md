# S2-RA-89 STATUS — 独立再照合 (VV-80 適用6行)

完了: 2026-12-07 22:27 開始 → 同日完了。判定者 RA-89（VV-80/INV-13 の記録は仕様出典としてのみ使用し、全判定は自前の要素トレースで実施）。
バイナリ: Fallout3.exe VMコピー3件 md5 全て `cca1519163124089e768cfe336c416a5`（原典同一性確認済み）。
作業: ~/workspace/openfallout3/ra-89/（canon 抽出・ログ・自前抽出テーブル）。PC 不使用。専用 CARGO_TARGET_DIR は終了後削除済み。

## 判定集計: PASS 4 / MISMATCH 1 / 保留 1（要素保留）

| 行 | 判定 | 要点 |
|---|---|---|
| 0054ecd0 (g1c) | **PASS** | CNTO/COED 独立逐次・先読みなし、CNTO 両ワード bswap、node+0=第2ワード/node+4=第1ワード/node+8=0、stash 無条件 set・COED は stash 時のみ {int,int,f32}（3ワード bswap）→clear、レコード跨ぎ stash:out、SNAM 先頭ワードのみ（FUN_0044f130 を自前 objdump で確認: 先頭 dword のみ bswap） |
| 0055bc40 (g1d) | **PASS** | 同型処理、stash は CREA の 0x01072130 と別グローバル 0x010722a0（正典本文で別 DAT_ を確認、下書きは独立保持で一致）、SNAM 先頭のみ bswap 追加を確認 |
| 00558640 (g1h) | **PASS** | 第1モデル use/clone は第2モデルの存在+refcount<=1 で決定（正典本文と一致）、第2は自己 refcount、skin rebind は両ループとも firstSkin（first-holder）使い回し、bone-copy 二段ゲート（+0xbc 非null かつ +0x0c 非0）・ターゲット側 count/bones 昇順 SetBone・失敗時エラー先行・成否無関係に partition rebind（second-holder）、controller shared は無条件 set / own は非null 時のみ、生成分岐の race 格納+両 root 書き戻し |
| 0054c5c0 (g1j) | **保留（要素1件）** | 下記以外は PASS（詳細参照）。Sound 名引きの照合方式のみ保留 |
| 0054f830 (g1k creature) | **PASS**（VV-80 適用要素） | SayOnce 追加条件、P: topic 常に0・idle!=9 で menu(4,target,0)/==9 で v-call、Q: aim 失敗時 delete なし return false、R: schedule+v-call 列。※差分外の観察1件あり（下記） |
| 00556810 (g1k NPC) | **MISMATCH** | 分岐R の配置が正典と違う（仕様 INV-13 §6 の誤りが原因）。修正仕様は下記 |

## 0054c5c0 詳細（保留要素以外は全て PASS）
- グループ表183件: バイナリ 0x00f5aca0 から自前で全件抽出（ra-89/my_group_table.json）し、下書き GROUP_TABLE と全件照合 → **183/183 一致**（name/looping/kind/actions[5]）。INV-13 付録もバイナリと全件一致。
- スロット表 [slot][kind] 5×10、Enum 名表17件、morph 接頭辞: バイナリから自前実読 → スロット表・Enum 表は下書き定数と一致、morph は 0x00f781d0 の char* 初期値先 0x00e2cfb4 = `"m:"` を確認し下書き実装と一致。
- エントリ構造: 16バイト、初期値 flag=0xFA / word8=1.0f / word12=0、書込ガード非対称（enum writer のみ index==count 可）を AnimEntries で確認。Sound/Enum 手順: 値オフセット無条件+1文字、','優先分割、第2要素のみ空白詰め、第3要素は詰めない、Enum data=((行オフセット<<8)|キー添字)、Sound preload 先行、(u8)((f32)値*250.0)、third は空でも格納、bad 時 frame=(keyTime*30.0) 切り捨て警告、group 無しでは無言。group-scan: action/prevGroup 持続、特例A/B、接頭辞一致時のみ生成、keyTime>-1.0 のみ slot 時刻、looping 警告2種、183 到達で全打ち切り。全て正典本文と一致。
- モデル化注記（MISMATCH としない）: action==5 時の正典の配列外読み（actions[5]）は UB 側であり、VV-80 の「slot 無し→bad-note」固定は記録済みモデル化として許容。行オフセットは '\r' 分割基準（NextLine の行担当に依存する seam）。

### 保留要素（0054c5c0）: Sound 名引きの照合方式
- 切り分け: この要素は**本行のトレースに含まれる**。g1j は名前引きを入力リスト `sound_ids` への `eq_ignore_ascii_case`（大文字小文字無視）として自ら実装しており、照合方式が下書きの計算の一部になっている。
- 不足証拠の名指し: 正典側の名前引き FUN_0043bcc0 は FUN_004551c0 → EditorIDMap::GetAt へ委譲する（正典本文で確認）だけで、その **GetAt の比較・ハッシュ方式（大小文字を区別するか）が本行の範囲では確定できない**（GetAt 実装は別行担当で、本再照合では未照合）。よって大小無視固定の正しさは判定不能 → 当該要素のみ保留。他要素の PASS はこの保留に影響されない。

## 00556810 MISMATCH 詳細（仕様の誤り + 下書きの誤り）
- 正典証拠: 正典本文 FUN_00556810 の括弧対応を機械確認。RemoveItem(true)+FUN_0070c3b0+return true 等のいわゆる分岐Rブロックは、dialogue 入口条件（activator==プレイヤー OR (target==プレイヤー AND package 条件)）の **else 側**（入口条件が**偽**のとき）に置かれている。INV-13 §6 はこれを「分岐R（FUN_006191f0()==0x3f1）」と誤ってラベルし、VV-80 はその誤読のまま dialogue 入口の内側・magic 失敗時へ実装した。
- 実測（自前プローブ、ra-89/probe-run.log）: 正典由来プローブ3件が現行 g1k で**全件失敗**。
1. 入口条件偽（非プレイヤー起動・target 非プレイヤー・object 有・cast 失敗）: 正典=remove-item:1+take+return true。下書き=何も起きない。
2. 入口条件真（target=プレイヤー・package 型0）+ magic 失敗: 正典=P/Q どちらも走らず item:delete のみ。下書き=remove-item:1+take を誤発。
3. 分岐R 内 package 型2: 正典=SetProcessTarget(activator,2) のみ（target ブロック/face/v-call は else 側）。下書き（現行配置）では到達不能/継続してしまう。
- 修正仕様（修正レーン向け）:
1. npc_branch_r の呼び出しを dialogue_entry の内側（magic 失敗分岐）から外し、**dialogue_entry が偽のとき**に実行する（ゲート内・死亡時の位置は現行どおり）。この経路では item:delete は無い。
2. dialogue_entry が真で activator 非プレイヤーかつ magic 失敗（FUN_006191f0()==0x3f1）のときは、P/Q どちらも実行せず末尾の item:delete のみ。
3. 分岐R 内部: activator package 型==2 のときは SetProcessTarget(activator,2) のみで残り（target ブロック・face・v-call）を実行しない。型!=2 の else 側でのみ後続を実行し、target ブロック/face/v-call はいずれも target!= プレイヤー の内側にある。
4. 既存テスト vv80_npc_dead_branch_q_aim_failure_and_r_object_path の R 部は誤仕様を固定しているため、上記1の条件（入口条件偽）へ書き換えること。
- なお 00556810 の他の VV-80 要素は正典と一致: 健康時は dialogue 構築一切なし（menu(1)/cast 失敗時のみ RemoveItem(false)）、死亡時両方向攻撃判定（verdict が true のときだけ return true、target 方向は第1引数 true）、topic 取得条件（プレイヤー起動/detected）と item fetch 第1引数の使い分け、SayOnce の sit9（combat-state+Unk_106・delete なし・return true）と topic 除去先、P（両 idle query・activator package 由来 topic・dead store・anim 無し）、Q（aim 失敗 delete なし、topic は非戦闘時のみ、0x400 post-anim の使い分け）。

## 差分外の観察（VV-80 の変更ではない既存下書き分、本判定の対象外として記録）
- 0054f830 creature の essential 分岐: 正典の第2選言は `player->FUN_0045c200() &&!teammate` だが g1k は `!teammate` のみ（player_c200 ゲート欠落）。NPC 側 pickpocket では同フィールドが使われている。別レーンでの確認を推奨。
- 00558640 生成分岐: 正典は unk110 非null が条件だが g1h には対応入力が無く無条件に生成イベントを出す。モデル入力の seam として別途確認を推奨。

## テスト（自前実行・ログ裏付け）
- 全体: `ra-89/test-run1.log` — **61 passed / 0 failed**（flock + CARGO_BUILD_JOBS=2 + 専用 target、自分の手で実行しログを読んで確認）。
- 判別力1（MISMATCH の実証）: `ra-89/probe-run.log` — 正典由来プローブ3件（上記）を現行 g1k へ追加実行し**3件全て失敗**（期待どおり落ちる＝MISMATCH の実証）。
- 判別力2（既存テストの有効性）: `ra-89/discrim-snam.log` — g1c SNAM を誤形（両ワード bswap）へ戻すと vv80_creature_snam_swaps_first_word_only が**失敗**することを確認。
- プローブ用コピーと target は検証後削除済み。
