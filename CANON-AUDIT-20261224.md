# OpenFallout3 原典照合棚卸し — CANON-AUDIT-20261224

監査日: 2026-12-24
分類: オーナー指定の4分類（1. 原典と同じ / 2. 原典と違う・モック / 3. 原典と違う・実装ミス / 4. 未実装）
判定基準: ふるまいの一致（2026-12-14 オーナー決定）。名前・目的の一致では「同じ」にしない。各項目の判定は処理内容（条件・順序・定数・副作用）の読み比べに基づく。
引用形式: 正典側は decomp ファイルパス＋行範囲、Rust 側はファイル＋関数＋行番号（可能な範囲で）。

## 監査対象スナップショット

### 対象A（主節 01〜10）
PC ローカルツリー `A:\Project\open-fallout3-rust`（GitHub ではない、オーナー訂正どおりローカル最新）の第1スナップショット。
- 取得: 2026-12-24 12:1x〜12:2x JST、target\ 除外で tar 化し VM へ転送・展開（`~/workspace/openfallout3/audit-20261224/pc-local-tree/`）
- HEAD: `fc16db6ebea275e29b7995a7753894aa45926d60`（Test-literal follow-ups: ref_vars, script_sources, linked_ref, RefEntry）
- 未コミット変更を含む: 修正 57 件＋未追跡 2 件（check-game.cmd、saves/）
- 規模: Rust 638,591 行 / 15 クレート / 1,592 ファイル

### 対象B（第11節 シェーダー、および症状診断）
最新スナップショット（オーナー指示「シェーダーは最新のコードから棚卸しして」により別途取得）。
- 取得: 2026-12-24 12:39〜12:40 JST（`~/workspace/openfallout3/audit-20261224/pc-local-tree-shaders/`、状態記録 SNAPSHOT-STATE.txt）
- HEAD: `fc16db6ebea275e29b7995a7753894aa45926d60`（同一）
- 未コミット変更: modified 61 件＋untracked 2 件
- 対象Aとの実差分（内容）: `crates/fo3_engine/src/action/interact.rs`、`crates/fo3_engine/src/ui/dialog.rs`、`crates/fo3_engine/src/update.rs`、`crates/fo3_game/src/ui/mod.rs` の4ファイルのみ（取得6クレート内の実測）。詳細と差分再監査は差分文書 `CANON-AUDIT-20261224-DELTA.md`。

### 症状診断（最新スナップショットで実施、差分文書に headline 収録）
- 症状#1 ゲーム画面が真っ黒（シェーダー）: 第11節に候補順位付きで収録。
- 症状#2 顔が前にぐるぐる回る: 原因確定（`look_at.rs` の `apply_head_tracking` 蓄積フィードバック、実装ミス）。同一コードは対象Aにも存在する（関係8ファイル全てバイト同一）。詳細は差分文書。
- 症状#3 CG01 の Dad/Amata 会話が終わらない: 主因確定（GOODBYE トピックの二重除外＋INFO フラグ誤読＝第04節 B-1 と連動）。原因1・2は対象Aにも存在し、最新版でのモック出口撤去が顕在化の引き金。詳細は差分文書。

## 総括（節別件数）

数え方の単位は節ごとに異なる（項目／関数群／レコード型／家族など、各節の冒頭に明記）。合計は「列挙された項目数」の単純合算であり、均一な分母の割合ではない。

| 節 | 対象 | 原典と同じ | モック | 実装ミス | 未実装 |
|---|---|---:|---:|---:|---:|
| 01 | fo3_script | 6 項目 | 11 | 5 | 6 項目 |
| 02 | fo3_engine | 12 | 8 | 8 | 7 |
| 03 | fo3_game | 20 | 9 | 7 | 14 |
| 04 | fo3_esm | 14 項目 | 3 | 9 | 46 型＋2 項目 |
| 05 | fo3_combat + fo3_navigation | 20 | 14 群 | 2 | 6 |
| 06 | fo3_physics | 7 | 9 | 2 | 6 |
| 07 | fo3_render + fo3_nif | 12 | 3 | 8 | 11 |
| 08 | fo3_gamebryo_core | 12 | 5 | 1 | 9 家族 |
| 09 | fo3_ui | 11 項目 | 5 | 3 | 6 |
| 10 | fo3_bsa + fo3_vfs + fo3_save + fo3_testbed | 20 | 7 | 6 | 8 |
| — | 主節（01〜10）合計 | 134 | 74 | 51 | 121 |
| 11 | シェーダー（対象B、分母42） | 7 | 9 | 11 | 15 |

### 分母のある被覆率（実測）
- スクリプト関数（SCDA）: 正典 580 関数に対し Rust 表は 294 件、うち実効する明示実装は 120 件、174 件は seam 落ち（0.0 を返して記録のみ）、286 件は表自体に欠落（第01節）。
- レコード型: 正典 119 種に対し 73 種がパース対象（第04節）。未実装46型のうち実 ESM に実在するのは 18 型（残り28型は出荷データに現れない）。
- NIF ブロック型: 出荷 Meshes.bsa 実測の出現 150 種中 103 種が型付きパース、47 種が Unknown 落ち（第07節）。
- シェーダー単位: 分母 42（第11節）。

## 最悪クラスタ（全体俯瞰）

1. **セーブ往復の欠落**（02節 U1-U3/M2/M3、10節 U2）: 変更レコード payload は QUST 以外未モデル化。所持品・アクター値・有効/無効・解錠・セル変更・時計・グローバル値がセーブを跨ぐと初期状態に戻る。形式層（.fos のパース/書戻し）は実セーブでバイト一致するほど強いが、エンジン状態との接続範囲が狭い。
2. **スクリプト関数の半数不在**（01節）: SCDA 580 関数のうち実効 120。GetActorValue の既定値が経路ごとに 50.0/0.0/100.0 と割れる等の発明値も混在。
3. **アニメーション駆動の欠落**（08節）: NiTimeController の ScaledTime 評価・補間器家族・ControllerSequence が未実装で、シーングラフ単体ではアニメーションが進まない。fo3_render 内の大型「原典写し」約11,000行は実行経路から未参照（07節）。
4. **イメージスペース/HDR 土台**（07節 U1-U3/B4/B5、11節）: 露出順応なし（1.0固定）、HDR 合成式が原典と不一致、ブルームは内装で不発、IMAD 名前付き効果の大半が無効。白飛び問題は「解消」ではなく HDR 経路の未完成な単純化として残存。真っ黒問題の最有力候補もこのチェーン（合成 FS のフェード項）。
5. **物理の定数ミスと代用パラメータ**（06節）: 重力が原典の10倍（換算係数 69.9904、正しくは 6.99904…）。カプセル寸法・コントローラゲイン等は未同定の代用値、衝突フィルタ本番経路は手書き近似表（原典一致の転写層は未使用）。
6. **会話終了経路の喪失**（04節 B-1、13節＝差分文書）: INFO DATA フラグの誤読（byte2 が flags なのに先頭2バイトを u16 と読む）＋ GOODBYE トピックの収集除外で、全会話の終了トピックが構造的に欠落。
7. **パッケージ実行本体の汎用化**（02節 U5/D3/D4）: AI パッケージは選択機構は原典どおりだが実行は Travel/Escort/Dialogue のみ。Patrol/Wander/Sandbox/UseItemAt の固有挙動なし。検知モデル（視覚・聴覚・隠密の統合）も未実装で NPC が自律的に戦闘を開始する経路が無い。
8. **戦闘の実ヒット解決が自前合成**（05節）: 公式核（paper_damage 等）は定数まで一致する一方、実際に HP を減らす resolve_hit は原典未照合の合成。fo3_combat の pub fn 約955件中約900件は下書き群で本番公式は約50関数。

## カバレッジ総括（正直な範囲声明）

- 全節とも「モジュール棚卸しは全数、深追いは ふるまい担持部分を優先した部分照合」が基本形。深追いしていない範囲は各節末に未照合として明記し、「原典と同じ」には数えていない。
- 全数に近い節: 10節（bsa/vfs/testbed は全数、save は全モジュール）、04節のレコード型カバレッジ（型は全数、フィールド照合は主要型のみ）、07節の NIF ブロック被覆（出荷データ実測）。
- 大きく部分的な節: 01節（生成系サブツリー数万行は標識サンプルのみ）、05節（下書き約900関数は見出し＋抜き取り）、08節（家族マップ全数＋代表深追い）、09節（51k行の全数トレースはせず、精読範囲を明示）。
- 未監査として残る主なもの: fo3_engine の combat ダメージ式全数・VATS・furniture・loader 実体化・radio/music/sound（02節残件）、fo3_game の pipboy_presenter 内部・input バインド表詳細（03節残件）、fo3_render 写しモジュール内部の行単位照合（未配線のため判定対象外とした）。

---

---

# 01-script 監査 — fo3_script（script VM + script functions）

- 対象: `crates/fo3_script/`（PC-local snapshot）。src の .rs は 256 ファイル・約 61,564 行（src 集計）、`pub fn` 約 1,411 件。
- 正典: `~/workspace/openfallout3/decomp/`（src/f3staging/f3blk_*.cpp の FUN_ 関数群、src/fallout_shared/）。
- 照合方式: **部分照合**。中核経路（SCDA デコード／実行ループ／式評価／SCDA ディスパッチ、CTDA 条件評価、テキスト経路 functions/*、クエスト／時計／イベント）を読み比べ、モック標識 grep と SEAMS.md の Step 12〜13 系リードを原典・現行コードの双方で裏取りした。
- 未照合の残り: reatk_*/vv*/nextwave_* の生成系サブツリー（0x520000・0x6e0000 帯の FUN_ 写し群、数万行）は標識と構造のサンプル確認のみで、関数単位の全数照合はしていない。これらは大半が ScriptFunction ディスパッチ本体ではなくエンジン内部関数の写し＋seam クロージャであり、本節の件数には含めない。
- 分母: SCDA 関数については exe の ScriptFunction 表（VA 0xF54B78、**580 件**。SEAMS.md Step 12 記録＝exe から直接読んで照合、および現行コード内引用で確認）を正典分母とする。Rust 側の写し `crates/fo3_script/src/scda_table.rs: FUNCTION_TABLE (L21-)` は **294 エントリ**（うち name 空欄 86 件、最大 index 566）しか持たない。CTDA 条件関数は別系統で、Rust 側 `conditions.rs` の実装アームは約 132 件（`FN_* =>` 実測）。

## 件数表

| 分類 | 件数（項目） | 関数レベル換算 |
|---|---|---|
| 原典と同じ | 6 | — |
| 原典と違う・モック | 11 | SCDA seam 落ち 174 関数＋blk52 混成 7 関数＋テキスト経路の定数/locals 代用アーム群（標識 118 行級）を含む |
| 原典と違う・実装ミス | 5 | 到達不能アーム 2 関数を含む |
| 未実装 | 6 | SCDA 表欠落 284 関数を含む |

## 原典と同じ

- 条件比較 FUN_005add30 — 正典 `decomp/src/f3staging/f3blk_005a0000_o2.cpp:933-970` — Rust `crates/fo3_script/src/conditions.rs: fn evaluate_single_condition_ex (L1182-1210)`。演算子 0〜5 の厳密 float 比較、6/7 はどの分岐にも入らず true、epsilon 無しまで一致（旧実装の ±1e-4 許容誤差は除去済み）。
- 単一条件の deferred（special）判定 FUN_005ae510 — 正典 `decomp/src/f3staging/f3blk_005a0000_o2.cpp:23380-23405`（関数 0x4c=76 は比較演算子 > / >= のときのみ、0x193=403 は常時 special） — Rust `crates/fo3_script/src/conditions.rs: fn evaluate_single_condition_deferred (L1306-1330)`。対象関数（FN_GET_DISPOSITION=76 / FN_HAS_FRIEND_DISPOSITION=403、`opcodes.rs: L137, L273`）と条件が一致。
- 条件リスト評価 FUN_005ade90 — 正典 `decomp/src/f3staging/f3blk_005a0000_o2.cpp:24263-24360` — Rust `crates/fo3_script/src/conditions.rs: fn evaluate_conditions_ex (L1235-) / fn evaluate_conditions_deferred (L1343-)`。OR グループの開始・終了、グループ確定後の残員スキップ、AND 不成立での即時 false、deferred と failed の分離まで転写されている（ただし deferred の消費者と limited モードは未実装、下記）。
- SetStage FUN_0055c9c0＋ステージ項目実行 FUN_0055e8a0 — 正典 `decomp/src/f3staging/f3blk_00540000_o2.cpp:2190-2295` および `decomp/src/f3staging/f3blk_00540000_o2.cpp:12672-` — Rust `crates/fo3_script/src/quest.rs: fn set_stage (L192-275)`。存在しないステージは無効、現在ステージ +0x60 は max で単調、visited ゲート（反復許可 bit3 で再実行可）、項目の全ログエントリの Result Script を順に返す点が一致。SCDA 側アーム（`scda.rs: fn dispatch の 57 => (L1571-)`）も結果スクリプトを次フレームへ遅延させる原典の流儀を守る。
- GameClock 進行 FUN_006e28b0（本体部分） — 正典 `decomp/src/f3staging/f3blk_006e0000_o2.cpp:42704-42750` — Rust `crates/fo3_script/src/clock.rs: fn advance_game_clock (L94-128)`。`timeScale * delta / 3600`、`hour > 24.0` の厳密比較、月の日数を当月分だけ引く 1 回判定、年跨ぎ時のみ year 書込み、daysPassed への `step / 24` 加算が一致。内部カウンタだけ欠ける（未実装に記載）。
- SCDA GetDistance の FLT_MAX 意味論 — 正典 `decomp/src/f3staging/f3blk_00500000_o2.cpp:19571-`（FUN_0050eb80） — Rust `crates/fo3_script/src/scda.rs: fn dispatch の 1 => アーム (L2267-2302)` と `crates/fo3_script/src/functions/movement.rs: fn distance_between_refs (L42-)`。位置が無い／セル・ワールドスペースが食い違う参照は 0 ではなく FLT_MAX を返す。

## 原典と違う・モック

### M-1. SCDA ディスパッチの seam フォールバック（最大クラスタ、表内 174 関数）
- 正典: ScriptFunction 表の各関数は本体を持つ。代表として GetPos/SetPos 等の変換系、GetTalkedToPC（idx 50）等の会話系も実本体がある（表自体は `decomp/src/fallout_shared/tesscriptfunctions_layout_support.h:163` の ScriptFunctionInfo 構造と f3blk_00520000 帯の各 FUN_ 本体）。
- Rust: `crates/fo3_script/src/scda.rs: fn seam (L1534-1538)`、`fn dispatch の _ => アーム (L2806-2807)`、`fn seam_reason (L2814-2840)`。
- 相違: FUNCTION_TABLE に載る 294 件のうち明示アームは 122 件のみで、**残り 174 件（index 5,6,7,8,9,18,22,23,24,27,28,29,… 566 まで）は seam に落ち、効果なしで `Value::Num(0.0)` を返す**。記録はされる（無言ではない）が、ふるまいはプレースホルダそのもの。照会系では「0.0＝偽／0 件／無傷でない」等の極端値としてスクリプトに読まれる。

### M-2. テキスト経路 stats.rs の AV 系代用値群
- 正典: GetActorValue の worker FUN_0050ef90 はアクターの実 AV を返す — `decomp/src/f3staging/f3blk_00500000_o2.cpp:45159-`。
- Rust: `crates/fo3_script/src/functions/stats.rs: "getactorvalue" アーム (L37-)` ほか同ファイル全体。
- 相違: 実 AV 未接続のため locals の**既定値 50.0 という発明値**を返す（L36 のコメント自身が「正典に無い仮値」と明記）。SetLevel は第 1 引数だけ locals に書く（L214）、GetXPForNextLevel は GMST 定数未同定で locals 上書きか 0.0（L697）、GetHealthPercentage/GetFatiguePercentage は locals の health/base 比による近似（L172-, L187-）。

### M-3. テキスト経路 actor.rs の定数スタブ群
- 正典: 各照会はアクター実状態を読む（例: 性別は FUN_0050f130/0050f190 系の実データ経路）。
- Rust: `crates/fo3_script/src/functions/actor.rs` の L36-38（非プレイヤーの性別は仮値）、L349-350（参照種別 1.0 固定）、L513-514（速度 100.0 固定）、L560（種族係数 1.0）、L578-579（LOS 1.0 固定）、L606-607（1.0 固定）、L673-674（好感度 1.0 固定）等。
- 相違: エンジン状態が VM に無い箇所を定数で埋めており、条件分岐が常に片側へ倒れる。

### M-4. テキスト経路 state.rs の定数スタブ群
- Rust: `crates/fo3_script/src/functions/state.rs` L175（MenuMode 定数 0）、L213（破壊段階 定数 0）、L234-235（IsOwner 定数 0.0、正典本体未同定）、L244（定数 0.0）、L279-283（天候系 6 件、定数 1.0 は「発明値」と自認）、L309（種別を問わず定数 1.0）、L331（HasLoaded3D 系 定数 1.0）、L336（ロック破壊 定数 0.0）。
- 相違: いずれも保持先が無いための仮値で、正典の実状態照会ではない。

### M-5. テキスト経路 magic.rs の locals 仮保存群
- 正典: AddSpell の FUN_0053bcb0 はアクターへ実追加し成功時 result=1.0 とプレイヤー通知を行う。
- Rust: `crates/fo3_script/src/functions/magic.rs` L47（AddPerk は vm.locals 仮保存のみ）、L72（AddSpell は仮保存で戻り値も常に 0.0、正典と戻り値まで違う）、L86（RemoveSpell は仮保存キーの削除のみ）、L146（Dispel は「適用中効果を解く」ものなのに仮保存キーを消すだけ＝別機構への置換）、L314/L333（Perk ランクの仮保存と読み戻し）。
- 相違: 実スペル／Perk リストが VM に無いための代用機構。

### M-6. テキスト経路 dialogue.rs の会話状態代用群＋正典に無い発明コマンド
- Rust: `crates/fo3_script/src/functions/dialogue.rs` L54（GetTalkedToPC は書く経路の無い locals キーを読み実質常時 0）、L75（IsGreetingPlayer 常時 0.0 プレースホルダ）、L79-（IsTalking は対象自身でなく全体の say_queue で代用）、L88（GetSayDone 系に正典の -1.0 の場合分け無し）、L100-（Say/SayTo は say_queue へ積むのみで第 3・第 4 引数フラグ未処理、正典 FUN_00534660 `decomp/src/f3staging/f3blk_00520000_o2.cpp:48252-` は option1 を SpeakThroughProcess の firstFlag にし、option2=0 のときだけ対話値設定と `target->lastSpeaker = subject` を行う）、L185（StartConversation は条件評価も会話開始もせず locals 記録のみ）。
- 発明コマンド: 同ファイル L119-（SayDone / GetSayDone）、L155-（RemoveTopic）、L170-（GetInVoiceList）、L200-（ForceGreeting）、L209-（Goodbye）は **ScriptFunction 表に存在しない移植側追加**で、コメント自身が「非正典・シーム」と明記する。正典に無い機構を足している。

### M-7. blk52 ハンドラ群の混成・投影 7 件（正典に一致本体なし）
- Rust: `crates/fo3_script/src/functions/blk52_handlers2.rs: L32, L88-94 の同定メモ、同 L195 (clear_current_target_field), L203 (query_flag_bit_with_level_gate), L213 (write_unity_when_query_and_flag_clear), L330 (apply_subject_as_byte_result), L403 (forward_object_to_worker), L490 (toggle_reference_ai_state)`、`crates/fo3_script/src/functions/blk52_handlers.rs: L127 (forward_first_argument_to_console_sink)`。
- 相違: SEAMS.md S12-4 の裏取りどおり、toggle_reference_ai_state は ToggleGrabIK の XOR 式と AI トグルの混成、forward_object_to_worker の単一引数 worker 形状は原典に存在しない、apply_subject_as_byte_result は u8 切捨て投影、等。いずれも原典の単一本体に対応しない生成側の合成物。なお名前ディスパッチには参加しない（宣言のみ）ため実害は限定的だが、移植物としてはモックである。

### M-8. GetLocked の戻り値 2 を 1 に畳む（S13-6）
- 正典: FUN_0050f380 は対象の FUN_0041cd50() が成立すると 2 を返す — worker 側 `decomp/src/f3staging/f3blk_00500000_o2.cpp:22881-`。
- Rust: `crates/fo3_script/src/vm.rs: fn locked_state (L1463-1473)`。
- 相違: FUN_0041cd50 未同定のため施錠を 1 に畳む。2 を期待するスクリプト条件は永遠に成立しない。

### M-9. クエスト反復許可ビット（+0x3C bit3）の初期化が常時 0（S12-2）
- 正典: SetStage FUN_0055c9c0 は bit3（f3）を読む — `decomp/src/f3staging/f3blk_00540000_o2.cpp:2190-2295`。
- Rust: `crates/fo3_script/src/quest.rs: L87-90 の定数注記、fn register_all_quests / register_quest (L58-)` は QUST DATA から bit0（有効）だけを初期化し bit3 は常に 0 で始まる。
- 相違: 反復許可クエストでもステージ項目が初回しか実行されない。原典ローダーの初期化対応が逆コンパイルで未確認という事情はあるが、現行ふるまいは仮置きである。

### M-10. SCDA GetHealthPercentage（431）の最大値 100 仮定
- 正典: FUN_005221a0 → FUN_0050f190 → FUN_006f65e0 は「現在値／そのアクターの実最大値、最大値 0 なら 1.0」 — `decomp/src/f3staging/f3blk_00520000_o2.cpp:5154-5160`、`decomp/src/f3staging/f3blk_00500000_o2.cpp:17021-17035`、`decomp/src/f3staging/f3blk_006e0000_o2.cpp:22281-22289`。
- Rust: `crates/fo3_script/src/scda.rs: fn dispatch の 431 | 128 アーム (L1979-2005)`。
- 相違: VM の疎ストアに記録が無い AV は「満タン」とみなし、分母は実最大値ではなく一律 100。cur <= 0.0 では無条件 0.0 を返す点も、最大値 0 のとき 1.0 を返す正典と食い違う。エンジン実体力がこのストアへ同期されていない残存シーム（S16-TUTORIAL-HEAL）。

### M-11. その他テキスト経路モジュールの標識群
- Rust: `crates/fo3_script/src/functions/ai_combat.rs`、`control.rs`、`item.rs`、`movement.rs`、`math.rs` にも「未同定・シーム／仮値」標識が残る（crate 全体で標識 118 行級、生成系サブツリーを除く）。個別の深追いは本監査ではファイル単位の確認に留めた。
- 代表: 乱数の種は M ではなく実装ミス I-4 に分離した。

## 原典と違う・実装ミス

### I-1. SCDA 表欠落により到達不能な実装アーム 2 件（idx 128 / 337）
- 正典: idx 128 GetFatiguePercentage のハンドラ FUN_00522180 → worker FUN_0050f130、idx 337 SetIgnoreFriendlyHits の FUN_0052bb90 は実在する（前者は `decomp/src/f3staging/f3blk_00520000_o2.cpp:5150-5152` 付近の f3m_00522180）。
- Rust: `crates/fo3_script/src/scda.rs: fn dispatch の 431 | 128 アーム (L1979)` と `337 アーム (L2609)` は書かれているが、`fn dispatch (L1550-1553)` が冒頭で `function_spec(function).is_none()` を検査して unknown として 0.0 を返してしまう。`crates/fo3_script/src/scda_table.rs: FUNCTION_TABLE` に **index 128 と 337 のエントリが無い**ため、両アームは到達不能（デッドコード）。
- 相違: 実装済みのつもりの 2 関数が SCDA 経路では常に「未知関数・0.0」になる。特に 128 は CGTutorialSCRIPT の疲労判定に直結する。

### I-2. ResetQuest の意味論が正典 FUN_0055cac0 と違う（S12-3）
- 正典: `decomp/src/f3staging/f3blk_00540000_o2.cpp:31912-32010`。バケットの active 解除とエントリ資源の解放、items への FUN_00547860(0)、キャッシュ差し替えの後、フラグは bit4（0x10）があれば有効 bit0 を立て直し、完了 bit1（0x02）と bit6（0x40）は落として通知する。現在ステージ（+0x60）には触れない。
- Rust: `crates/fo3_script/src/quest.rs: fn reset_quest (L377-390)` は current_stages・stage_history・目標・完了集合・**quest_flags ごと全消去**・変数全消去という移植側の従来モデル。
- 相違: 正典が保持する現在ステージを消し、正典が再設定する有効フラグを丸ごと消す。後半部未読を理由に据え置かれたままの実装ミス。

### I-3. SayToDone の Custom イベントが対象トピックで絞り込まない（S12-7）
- 正典: Begin ブロックはそのパラメータ（対象トピック／発火者）で入場が制限されるのが原典のブロック実行モデル。
- Rust: `crates/fo3_script/src/event.rs: GameEvent::Custom 処理 (L682-702)` はコメントで「引数文字列による絞り込みは行わない」と明言し、全付着インスタンスの該当ブロック種別を実行する。
- 相違: 複数アクターが同時に同名ブロックを持つ場面で誤発火し得る（CG00 の Dad/Mom の talking 解除が相互に走る実例が SEAMS.md に記録済み）。

### I-4. 共有乱数生成器の種が正典と違う
- 正典: FUN_0086c4b0 は初回生成時に `FUN_0086c460(GetTickCount())` で種まきする — `decomp/src/f3staging/f3blk_00860000_o2.cpp:1509-1511`。
- Rust: `crates/fo3_script/src/functions/math.rs: fn canon_random_u32 (L28-)` はシステム時刻（UNIX エポックミリ秒の下位 32bit）で代替する（コメントに「シーム」と自認）。
- 相違: MT19937 の twist 自体は正典転写だが、種の出所が「起動後経過ミリ秒」から「暦時刻」へ変わっており、生成系列は正典と一致しない。GetRandomPercent 等の全消費者が影響を受ける。

### I-5. 同一関数の経路間不一致（GetActorValue の既定値が 3 通り）
- 正典: worker FUN_0050ef90 は 1 つで、実 AV を返す — `decomp/src/f3staging/f3blk_00500000_o2.cpp:45159-`。
- Rust: テキスト経路は既定 50.0（`functions/stats.rs: L37-`）、SCDA 経路は未記録 AV に 0.0（ただし AV 25..=31 のみ 100.0、`scda.rs: fn unset_actor_value_default (L1202-1209)`）、CTDA 経路は 0.0（`conditions.rs: FN_GET_ACTOR_VALUE アーム (L879)`）。
- 相違: 同じ GetActorValue が実行経路によって違う既定値を返す内部不整合。どれも実 AV ではないが、少なくとも経路間でふるまいが割れている点は実装ミスである。

## 未実装

### U-1. ScriptFunction 表の 284 関数に SCDA 側の対応物が無い
- 正典: exe ScriptFunction 表 VA 0xF54B78 の 580 件（SEAMS.md Step 12 で exe から直接読み照合済み。各本体は f3blk_00520000 帯ほかの FUN_ 群）。
- Rust: 無し。`crates/fo3_script/src/scda_table.rs: FUNCTION_TABLE (L21-)` は 294 件のみで、index 1..580 のうち **286 件が欠落**し、そのうち I-1 の 2 件（128/337）を除く **284 件**はディスパッチ以前に `unknown_functions` 行きで 0.0 を返すだけである。
- 備考: 欠落には実データで使われる関数も含まれ得る（表の name 空欄 86 件も含め、テーブル自体が未完）。テキスト経路に同名実装がある関数でも SCDA 経路（実機の実行経路）では未実装であることに変わりはない。

### U-2. FUN_005ade90 の limited モードと deferred の消費者（会話フォールバック選択）
- 正典: `decomp/src/f3staging/f3blk_005a0000_o2.cpp:24263-24360` の limited 引数（種別 0x44..0x48 と 0x174 以外を skip）と、INFO 選択 FUN_00564650（`decomp/src/f3staging/f3blk_00560000_o2.cpp:324-`）が deferred を受けてフォールバック候補にする経路。
- Rust: 無し。`conditions.rs` の評価層は実装済みだが、limited モードは無く、deferred を消費する会話メニュー経路（force=false の GetResponse フォールバック）は移植側に存在しない（S13-5）。

### U-3. GameClock の内部ロールオーバーカウンタ
- 正典: FUN_006e28b0 は日跨ぎ時に `counter++` する — `decomp/src/f3staging/f3blk_006e0000_o2.cpp:42704-42750`。
- Rust: 無し。`crates/fo3_script/src/clock.rs: L120-122` のコメントが「消費者は未同定」として再現していないことを明記（S13-1）。現時点で観測可能な差は無いが、正典の状態更新としては欠落。

### U-4. ブロック型フラグ表ハンドラ FUN_00518430（2 形状・16 本体）
- 正典: `decomp/src/f3staging/f3blk_00500000_o2.cpp:3698-`（FUN_00518430 のキー付きフラグ表照会群）。
- Rust: 無し。SEAMS.md S12-4 の残件どおり、イベントフラグ表そのものとキー／ビットの書き込み側（発生側）が本ポートに存在せず、表だけを発明しない方針で未実装のまま。

### U-5. ドア固有ロックレベル経路と錠の新規作成（S13-7）
- 正典: GetLockLevel FUN_0050f430／GetLocked FUN_0050f380 にはロックエクストラの無い DOOR についてベース側 FUN_004a85a0／FUN_004a8bb0 を読む経路があり、Lock コマンド FUN_00527e70（`decomp/src/f3staging/f3blk_00520000_o2.cpp:22447-`）は錠の無い参照へエクストラを新規作成する（ドアは固有レベルを 0..5 にクランプ）。
- Rust: 無し。`crates/fo3_script/src/functions/state.rs: "lock" アーム (L103-)` は登録済み錠（XLOC 由来）のみを扱い、この経路は未モデル化。

### U-6. INFO 選択の話者別「発言済み」追跡・除外リストと DATA bit3 マーク（S13-2 / S13-4）
- 正典: INFO 選択 FUN_00564650（`decomp/src/f3staging/f3blk_00560000_o2.cpp:324-`）は DATA byte1 bit0 を持つ INFO に話者ごとの既発言チェック FUN_00767530（`decomp/src/f3staging/f3blk_00760000_o2.cpp:41137-`）を行い、会話内 exclusions で使用済み INFO／グループを外す。即時発話経路では bit3 を持つ INFO に FUN_00566d50（`decomp/src/f3staging/f3blk_00560000_o2.cpp:15938-`）＋プレイヤー側リスト登録を行う。
- Rust: 無し。移植側の spoken_infos は全体で 1 つの集合であり、話者別追跡・除外リスト・bit3 マークの 3 機構とも未モデル化。

## まとめ（率直な所見）

- 実機の実行経路である SCDA について言えば、**580 関数中、実効する明示実装 120＋seam 落ち 174＋表欠落 286（うち 2 件は到達不能アーム付き）** で、半数以上が「0.0 を返して記録するだけ」か「未知関数」である。デコード／制御構造／式評価の骨格と、クエスト・時計・条件評価の中核は正典転写として信用できる一方、関数カバレッジは表の時点で 294/580 に留まる。
- テキスト経路（SCTX 解釈系、実機は実行しない補助経路）は同名関数の別実装を大量に抱え、定数スタブと locals 代用が各ファイルに残り、経路間で既定値が割れている（I-5）。実害の中心は SCDA 側だが、テキスト経路の「実装済み」件数を全体の被覆と混同してはならない。
- 生成系サブツリー（reatk_*/vv*/nextwave_*）は未照合であり、本節の「同じ」件数には一切含めていない。

---

# 02 fo3_engine 監査（ゲームプレイ中核）

監査対象: `crates/fo3_engine/`（PC-local snapshot、総行数 約33,400行 / 本レーン集計。依頼文の約55k行とは一致しない点に注意）
正典: `decomp/src/fallout/ai/`、`decomp/src/fallout/misc/`、`decomp/src/f3staging/f3blk_*.cpp`

## カバレッジ

- 部分監査（全数ではない）。モジュール棚卸しは全数（`lib.rs` の全モジュール＋サブモジュール）。
- 深追いした単位: 35件。対象は gameplay 影響優先で、`GameState::update` の処理順、`AiManager::update`（パッケージ選択・完了意味論・移動/到着・Dialogue 手続き）、`action::package`、`update_scripts`（MenuMode/GameClock）、`ui::dialog`（INFO begin/end）、`save`/`save_state`（往復面）、`player_age`（AgeRace/SetPCYoung）、`chargen` / `chargen_menu`、`triggers`、`npc_locomotion`、`hud_state` の検知供給。
- 未深追い（残件として明記）: `combat/` 配下のダメージ式の全数照合、`vats_*` の確率・再生順、`furniture` / `interactive_anim` の全分岐、`loader/` のセル実体化、`radio` / `music` / `sound` の選曲・放送順、`player/locomotion` の経路表全数、`action/interact.rs`（2,154行）の有効化分岐全数。これらは「未監査」であって「同じ」ではない。
- クエストステージ進行そのものの実装は `fo3_script`（QuestManager / ScriptVm）側にあり、本レーンでは engine 側の供給・消費面（条件コンテキストへの stage / stage_history 供給）のみを判定した。

## 件数表

| 分類 | 件数 |
|---|---|
| 原典と同じ | 12 |
| 原典と違う・モック | 8 |
| 原典と違う・実装ミス | 8 |
| 未実装 | 7 |
| 合計（深追い単位） | 35 |

## 原典と同じ（コンパクトリスト）

- スケジュール瞬間の構築 — 正典: `decomp/src/f3staging/f3blk_006e0000_o2.cpp:42717-42760`（GameClock::FUN_006e28b0 が GameYear/Month/Day/Hour/DaysPassed/TimeScale の GLOB を進行） — Rust: `crates/fo3_engine/src/ai.rs: schedule_instant_from_vm (L210-232)`（GLOB 実値をそのまま読み、曜日は DaysPassed % 7、hour フォールバック 12.0）
- MenuMode 中の時計停止と GameMode/MenuMode 振り分け — 正典: `decomp/src/f3staging/f3blk_006e0000_o2.cpp:42717-42760` — Rust: `crates/fo3_engine/src/update_scripts.rs: update_scripts (L97-141)`（非メニュー時のみ `advance_game_clock`、メニュー時は MenuMode イベントのみ）
- MenuMode 種別番号（RaceSex 1036 / TextEdit 1051 / CharGen 1048 / SPECIALBook 1060） — 正典: `decomp/src/fallout/interface/menus/` 配下の各メニュー RTTI（Rust 側コメントで実証済みと明記、旧仮値 1007/1011 を是正済み） — Rust: `crates/fo3_engine/src/update_scripts.rs: open_menu_type (L62-95)`
- パッケージ実行可否の評価順（スケジュール AND CTDA） — 正典: `decomp/src/fallout/ai/middlehighprocess.cpp:1055-1070`（TESPackage の SetPackageAndTarget 経路） — Rust: `crates/fo3_engine/src/ai.rs: package_runnable (L444-454)`
- PKID 順の先頭一致パッケージ選択 — 正典: `decomp/src/fallout/ai/middlehighprocess.cpp:1055-1070` — Rust: `crates/fo3_engine/src/action/package.rs: resolve_pack_for_actor (L76-95)`
- IDLE の CTDA 条件フィルタ（856/1247件が条件付きという実データ根拠付き） — 正典: `decomp/src/fallout/ai/middlehighprocess.cpp:597-597`（BGSIdleCollection 参照） — Rust: `crates/fo3_engine/src/action/package.rs: resolve_idle_kf_from_pack_filtered (L33-74)`
- パッケージ Begin/End セクション発火と切替時の完了状態リセット — 正典: `decomp/src/fallout/ai/middlehighprocess.cpp:1055-1070` — Rust: `crates/fo3_engine/src/ai.rs: update (L456-720)` 内の `fire_section` 呼び出し群
- INFO begin/end スクリプトの分離実行（選択時 begin、表示終了時 end、二重実行なし） — 正典: `decomp/src/fallout/ai/processlists.cpp:92-109`（会話経路の前提） — Rust: `crates/fo3_engine/src/ui/dialog.rs: advance_with_vm (L232-332)`
- XPRM トリガーの形状構築（種別2=球、種別1/3=箱、XSCL 適用、配置回転） — 正典: `decomp/src/fallout/ai/processlists.cpp:75-90`（アクター更新経路） — Rust: `crates/fo3_engine/src/triggers.rs: TriggerVolume / intersects (L38-120)`
- AgeRace の種族チェーン走行（RACE の younger/older リンクを実効種族から辿る） — 正典: `decomp/src/fallout/ai/actor_o2_variant.cpp:1-80`（Actor の種族保持） — Rust: `crates/fo3_engine/src/player_age.rs: walk_age_chain / effective_race_for (L43-92)`、`apply_player_age_requests (L444-467)`
- セーブヘッダのプレイ時間書式 `"%03i.%02i.%02i"` — 正典: `decomp/src/f3staging/f3blk_006e0000_o2.cpp:42717-42760` 付近の保存経路（FUN_006d4510、Rust 側コメントで同定） — Rust: `crates/fo3_engine/src/save.rs: format_play_time (L98-109)`
- 現在地名の解決（セル FULL 優先、無ければ EDID） — Rust: `crates/fo3_engine/src/save.rs: location_name (L111-115)`（FUN_006d5d20 のソース B 規則として実装、モジュール冒頭に明記）

## 原典と違う・モック

### M1. chargen 状態機械が本番に未接続の代替機構
- 正典: キャラ生成は CG00〜CG04 クエストスクリプトと各メニュー（RaceSex / SPECIAL 本 / G.O.A.T.）が駆動する。`decomp/src/fallout/misc/main.cpp` 全体に線形状態機械は存在しない。
- Rust: `crates/fo3_engine/src/chargen.rs: ChargenState / advance (L86-230)`。`Identity → SpecialBook → Goat → FinalReview → Complete` という発明された線形遷移で、`can_advance` は「名前＋種族が埋まっている」「ポイント残量 0」「タグ 3 つ」という独自ゲートを持つ。しかも `GameState` からは参照されておらず（利用は `item_use.rs` の `SPECIAL_BASE` 定数 import のみ）、本番の chargen 進行（`chargen_menu`＋クエストスクリプト）と二重に存在する死んだ代替機構。

### M2. プレイヤーレベルの固定値 1
- 正典: レベルは XP から導出されセーブヘッダへ書かれる（保存経路は `decomp/src/f3staging/f3blk_006e0000_o2.cpp:42717-42760` 付近の FUN_006d 系）。
- Rust: `crates/fo3_engine/src/save.rs: PLAYER_LEVEL (L89-91)` と `build_meta (L117-140)`。`player_level: PLAYER_LEVEL`（=1）固定。XP/レベル進行のランタイム接続自体が無く、レベル 2 以降でもヘッダは常に 1 を書く。モジュール冒頭でシームとして明示されているが、値は発明値である。

### M3. カルマ称号の空文字列
- 正典: 称号は FUN_0044f3e0 がカルマ帯域×レベル帯で選択する（Rust 側コメントで同定済み）。
- Rust: `crates/fo3_engine/src/save.rs: build_meta (L117-140)`。`karma_title: String::new()` 固定。選択関数が未同定のため空を書く代用。

### M4. 隠密検知レベルの常時 0.0
- 正典: 検知は視覚・聴覚・隠密の統合モデル（`decomp/src/fallout/ai/middlehighprocess.cpp` の検知処理群）。
- Rust: `crates/fo3_engine/src/hud_state/branches.rs: hud_sneak (L325-333)`。`level: 0.0` ハードコード供給。HUD の SneakMeter は「検知者が存在し得ない」前提で常に未検知を表示する。検知モデル未実装（U4）と対のモック。

### M5. PauseMenu / Pip-Boy の MenuMode 種別 0
- 正典: 各メニューは固有の MenuMode 種別を持ち、`Begin MenuMode <種別>` ブロックがそれを待つ。
- Rust: `crates/fo3_engine/src/update_scripts.rs: PAUSE_MENU_TYPE (L40-48)` = 0、`crates/fo3_engine/src/pipboy.rs: PIPBOY_MENU_TYPE (L1-24)` も固有番号未確定。種別 0 は「特定メニューなし」扱いのため、PauseMenu / Pip-Boy の固有種別を待つ出荷スクリプトの MenuMode ブロックは発火しない。

### M6. PACK Idle の先頭固定選択（IDLT/IDLF 未実装）
- 正典: Idle Collection は IDLT タイマーによる周期/ランダム切替と IDLF フラグ意味論を持つ（`decomp/src/fallout/ai/middlehighprocess.cpp:597-597` の BGSIdleCollection）。
- Rust: `crates/fo3_engine/src/action/package.rs: resolve_idle_kf_from_pack_filtered (L33-45)` のコメントで未実装を明示し、`load_first_clip (L97-140)` は候補を先頭から試し最初に読めた 1 本を固定で使う。同じ Idle が永遠に再生される代用選択。

### M7. ラグドール定数のシーム値群
- 正典: ラグドールは BGSRagdoll レコード＋Havok 側パラメータで決まる（`decomp/src/fallout_shared/bgsragdoll_o2_variant.cpp` 全体）。
- Rust: `crates/fo3_engine/src/ragdoll.rs: SEAM_RAGDOLL_CAPSULE_RADIUS = 7.0 / SEAM_RAGDOLL_DENSITY = 0.01 / SEAM_RAGDOLL_LINEAR_DAMPING = 0.1 / SEAM_RAGDOLL_ANGULAR_DAMPING = 0.5 (L40-50)`。名前自体が SEAM の発明値で全骨に一律適用される。

### M8. 名前入力の上限 24 文字（根拠未確認）
- 正典: TextEditMenu の入力上限は原典 UI 側仕様。
- Rust: `crates/fo3_engine/src/chargen_menu.rs (L252 付近)`。コメント自身が「原典根拠が未確認のシーム (S-GUI-3)」と認める仮値。

## 原典と違う・実装ミス

### D1. プロセスレベル（High/Middle/Low）の区別が無く全アクター毎フレーム全評価
- 正典: `decomp/src/fallout/ai/processlists.cpp:75-90`（RunActorUpdates は High リストのみ）、`decomp/src/fallout/ai/processlists.cpp:247-275`（UpdateHighProcess）、および Low/MiddleHigh の別リストで距離・種別ごとに更新頻度と処理内容が違う。
- Rust: `crates/fo3_engine/src/ai.rs: AiManager::update (L456-1070)` は登録全アクターを毎フレーム走査し、パッケージ評価・経路計算まで一律に行う。原典の階層処理（遠方アクターの間引き、低プロセスの簡易処理）が無く、挙動タイミングと負荷特性の両方が原典と違う。

### D2. AiManager の条件コンテキストで quest_stage_history が常に空
- 正典: GetStageDone 等は到達履歴を参照する。
- Rust: `crates/fo3_engine/src/ai.rs: update (L510-516)` は `quest_stage_history: HashMap::new()` を固定で渡す。一方 `action/interact.rs: condition context (L244-246)` や `action/package.rs (L414-415)` は `quest_manager.get_stage_history_u32()` を正しく供給している。パッケージ選択経路だけ履歴依存条件（GetStageDone 系）が常に未到達扱いになり得る不整合。

### D3. パッケージ完了意味論が Travel/Escort/Dialogue のみで、他種別は保持規則が汎用化されている
- 正典: 完了・継続意味論は手続き種別ごとに MiddleHighProcess 側で個別に定義される（`decomp/src/fallout/ai/middlehighprocess.cpp:1055-1070` 以降の各手続き）。
- Rust: `crates/fo3_engine/src/ai.rs: update (L590-640)`。Must Complete の解放条件は Travel/Escort の到着と Dialogue の `package_completed` のみで実装され、Wander 等は「従来どおり保持する（完了意味論は種別ごとに別途）」とコメントされたまま汎用保持になっている。種別固有の完了条件で切り替わる出荷パッケージが原典と違うタイミングで固着/切替し得る。

### D4. 目標位置が引けない Travel/Escort を「経路が無い＝完了扱い」で解放
- 正典: 到着は実到着でのみ完了する。
- Rust: `crates/fo3_engine/src/ai.rs: update (L595-625)`。未ロードセルの配置等で目標位置が引けない場合、`current_path.is_none()` をもって完了扱いにし Must Complete を解く（到着イベントは発火しない）。コメントで意図的と明記されているが、原典には無い発明規則であり、セルロード状態に依存してパッケージ進行が変わる。

### D5. NPC ロコモーションが Idle/WalkForward の 2 状態のみ、女性も男性集合
- 正典: ロコモーションは移動速度・姿勢（走行/隠密/戦闘）・性別バリアントでクリップ集合が切り替わる（`decomp/src/fallout/ai/actor_o2_variant.cpp` の Actor アニメーション経路）。
- Rust: `crates/fo3_engine/src/npc_locomotion.rs: apply_npc_locomotion (L64-130)`。経路の有無だけで WalkForward か Idle かを決め、走行・方向転回・戦闘姿勢が無い。さらに女性 NPC にも `_male` 集合を使うことをモジュール冒頭で明言している（単一スケルトン前提の代用）。

### D6. NPC のトリガー判定が足元点（物理形状なし）
- 正典: トリガー侵入は Havok ファントムとキャラクタ形状の重なりで判定される。
- Rust: `crates/fo3_engine/src/triggers.rs (L20-27 のモジュール注記)`。プレイヤーは実カプセルだが NPC は半径 0 の点で判定する近似と明記。壁際・大型 NPC で OnTrigger 系の発火境界が原典とずれる。

### D7. 経路探索の開始/終了三角形が全ノード線形探索の最近傍
- 正典: NavMesh 接続は空間構造とレイキャストで解決される。
- Rust: `crates/fo3_engine/src/ai.rs: compute_path (L1037-1070)`。コメント自身が「簡易的に全ノードから最も近い三角形を探索する。本来は空間分割・レイキャスト」と認める実装。壁の反対側の三角形を掴むケースでは原典と違う経路（または無経路）になる。

### D8. DialogState::advance() が使い捨て VM でスクリプトを実行する経路を残置
- 正典: INFO スクリプトは実 VM 上でのみ実行される。
- Rust: `crates/fo3_engine/src/ui/dialog.rs: advance (L224-230)`。`#[allow(dead_code)]` 付きで `ScriptVm::new()` の dummy を作って `advance_with_vm` を呼ぶ。本番経路は実 VM 版を使うが、この入口が使われると begin/end スクリプトの副作用が空 VM へ消える。死に経路としての残置自体が誤用リスク。

## 未実装

### U1. セーブ往復面の欠落群（インベントリ / アクター値 / 有効・無効・解錠集合 / ゲーム内時計 / 回転）
- 正典: これらは REFR/ACHR 変更レコード payload と ExtraDataList に載る（保存経路 FUN_006d 系、`decomp/src/f3staging/f3blk_006e0000_o2.cpp:42717-42760` 付近）。
- Rust: 無し。`crates/fo3_engine/src/save.rs (L60-85 のモジュール注記)` 自身が「payload 本体が未モデル化のため保存対象に含めない」と明記。節目ロードで所持品・有効状態・時計が復元されない既知の欠落（SEAMS S-SAVE-MILESTONE と一致を実測確認）。

### U2. セーブの目標状態・グローバル変数値のファイル出力
- 正典: クエスト目標はステージのログエントリ側に載り、グローバル値は保存される。
- Rust: 無し。`crates/fo3_engine/src/save.rs (L52-60)` が「`EngineSaveState` がキャプチャするがファイルへは未出力、ロード後は到達ステージ集合から現在ステージが導出され、それ以外の面は空に戻る」と明記。

### U3. プレイヤー配置の末尾フィールド群と DataHandler +0x194
- 正典: FUN_00657ca0 が書く 4 フィールド＋DataHandler +0x194 に実値が入る。
- Rust: 無し。`crates/fo3_engine/src/save.rs: PlayerPlacement::to_world_state (L155-175)` が全て 0 を書く。本エンジンが書いたセーブを原典で読む際の等価性は未検証と冒頭注記にある。

### U4. 検知モデル（視覚・聴覚・隠密）と NPC 戦闘開始トリガ
- 正典: `decomp/src/fallout/ai/middlehighprocess.cpp` の検知・戦闘開始処理群、`decomp/src/fallout/ai/combatcontroller.cpp` 全体。
- Rust: 無し。`crates/fo3_engine/src/combat/npc_attack.rs (L26 付近)` のコメントと SEAMS S14-1 / S-npc-detection が「呼び出しが無い、接続しない」と明記。NPC が自律的にプレイヤーを検知して戦闘を始める経路が存在しない（M4 の HUD 側モックと対）。

### U5. パッケージ手続き種別ごとの実行本体（Patrol / Wander / Sandbox / UseItemAt / Follow 等の固有挙動）
- 正典: `decomp/src/fallout/ai/middlehighprocess.cpp` 全体（180 関数、各手続き種別の実行）と `decomp/src/fallout/ai/spectatorpackage.cpp` 全体。
- Rust: 部分のみ。`crates/fo3_engine/src/ai.rs: update (L720-1000)` の移動ブロックは Travel/Escort の到着と Dialogue の接近・会話開始だけを実装し、Patrol のウェイポイント巡回、Wander/Sandbox のランダム移動・環境利用、UseItemAt の対象使用といった種別固有の手続き本体は存在しない（選択されても汎用の目標移動に潰れる）。

### U6. ProcessLists の一時効果・フォロワー更新群
- 正典: `decomp/src/fallout/ai/processlists.cpp:139-162`（UpdateMagicTempEffects）、`decomp/src/fallout/ai/processlists.cpp:163-189`（UpdateFollowerTempList）、`decomp/src/fallout/ai/processlists.cpp:190-246`（UpdateInterfaceTempEffects）。
- Rust: 無し。`GameState::update`（`crates/fo3_engine/src/update.rs: update (L106-620)`）の処理列に魔法一時効果・フォロワーの一括更新に相当する節が無い（プレイヤー個人の効果進行 `tick_player_effects` のみが `update_actors.rs (L36-38)` にある）。

### U7. レベル進行（XP→レベル）とパーク取得の engine 側接続
- 正典: レベルアップは XP 閾値で発火し、レベルアップメニュー（パーク選択）へ接続される（`decomp/src/fallout/interface/menus/` 配下）。
- Rust: 無し。`crates/fo3_engine/src/` 全体に XP 蓄積・レベル導出・パーク付与の実装は無く（grep 実測: perk/level_up/experience の本番コード該当なし）、M2 の固定レベル 1 はその帰結である。

## 備考

- 本セクションの判定は名前・ドキュメントコメントのみでは行っていないが、正典側は巨大（middlehighprocess.cpp 43,285行、processlists.cpp 17,252行）であり、上記「同じ」12件は各関数の条件・順序・定数を実読で確認した範囲に限る。未深追い領域（カバレッジ参照）には本表に現れていないモック/未実装が残る可能性が高い。
- SEAMS.md の記載は検証の入口にのみ使い、判定は全て Rust ソース実読に基づく（S12-8、S14-1、S-SAVE-MILESTONE、S-GUI-3/24 は実物と一致を確認した）。

---

# 03 fo3_game 監査（アプリループ／窓・入力／提示層：face/projector chargen・HUD・book・container・message・dialog）

- 対象: `crates/fo3_game/src/`（PC-local snapshot、監査対象ツリー。VM repo copy ではない）
- 原典: `decomp/src/fallout/interface/`、`decomp/src/bsmenu/`、`decomp/src/f3staging/f3blk_*.cpp`（FUN_ アドレス）
- 補助資料（自分でソース照合済み）: `~/workspace/openfallout3/SEAMS.md` GUI 節、`~/workspace/openfallout3/OWNER-PLAYTEST-20261218-CHARGEN4.md`（オーナー実機17件）
- 分類: 1.原典と同じ / 2.原典と違う・モック / 3.原典と違う・実装ミス / 4.未実装

## カバー範囲

**部分**（モジュール全数棚卸し＋指定提示器の精査、サブモジュール一部は冒頭契約と供給値のみ）。

- 全数棚卸し: `src/` 直下＋サブディレクトリ全ファイル（非テスト約90ファイル、31,626行）を一覧し、提示器・入力・アプリループへ分類した。
- 精査: `face_presenter/projector.rs`、`face_presenter/projector_pick.rs`、`face_presenter.rs`、`face_presenter/head_scene.rs`、`book_presenter.rs`、`book_model.rs`、`message_presenter.rs`、`container_presenter/mod.rs`、`dialog_presenter.rs`、`hud_presenter.rs`＋`hud_presenter/{subtitles,messages,reticle}.rs`、`hud/mod.rs`（ゲート規則）、`app/render.rs`（提示ディスパッチ全域）、`app/update.rs`、`window_input.rs`（chargen ポインタ経路）、`tile_assets.rs`、`ui/hacking.rs`、`ui/mod.rs`、`ui/dialog/render.rs`。
- 冒頭契約＋供給値のみ確認: `chargen_presenter.rs`、`racesex_presenter/mod.rs`、`menu_presenter.rs`、`main_menu_presenter.rs`、`loading_presenter.rs`、`pause_presenter.rs`、`terminal_presenter.rs`、`lockpick_presenter.rs`、`vats_presenter.rs`、`pipboy_presenter.rs`、`boot.rs`、`boot/present.rs`、`chargen_menu.rs`。
- 未精査（本節の件数に含めない）: `pipboy_presenter/{feed,items,map,stats,measure}.rs` の内部、`hud_presenter/branches/{enemy,sneak}.rs` の内部、`hud/{overlay,pipeline,video}.rs`、`input.rs` のバインド表詳細、`bink_player.rs`、`audio.rs`、`pipboy.rs`/`pipboy_wiring.rs` の状態モデル（中核寄り）、`playercam_probe.rs`/`cg00_fpview_probe.rs`（検証用プローブ）。

## 集計

| 分類 | 件数 |
|---|---|
| 原典と同じ | 20 |
| 原典と違う・モック | 9 |
| 原典と違う・実装ミス | 7 |
| 未実装 | 14 |
| 合計 | 50 |

最悪クラスタ: **Gene Projector（RaceSex）提示**（モック2＋実装ミス3が集中。オーナー実機項目4・5＝projector真っ黒／パネル分離と一致）、**仮置き定数群**（HUD分岐位置・tile_assets仮説値・顔/本カメラの手調整値）。

## 原典と同じ（簡潔リスト）

1. RaceSex コントロール提示: 出荷 `menus/chargen/race_sex_menu.xml` を `fo3_render::menu_tile` で評価し、systemcolor は正典ローダで差し替える。`crates/fo3_game/src/racesex_presenter/mod.rs: fn load (L115-138)`。
2. MessageMenu タイル機構: 出荷 `menus/message_menu.xml` を評価し、io() は root トレイト（_MinMenuWidth 200 等）を写す（値を埋め込まない）。`crates/fo3_game/src/message_presenter.rs: MessagePresenter (冒頭 L1-27)`。
3. ContainerMenu タイル機構: 出荷 `menus/container_menu.xml`（種別1008）＋個数時 `menus/quantity_menu.xml`（種別1016）を評価。種別は原典 `decomp/src/fallout/interface/interface.cpp:47`（eContainerMenu=1008）と `:52`（eQuantityMenu=1016）に一致。`crates/fo3_game/src/container_presenter/mod.rs (冒頭 L1-10)`。
4. DialogMenu タイル機構: 出荷 `menus/dialog/dialog_menu.xml` を評価、話者名は DM_SpeakerNameLabel、本文は DM_SpeakerText へ供給（HUD字幕と分離）。`crates/fo3_game/src/dialog_presenter.rs (冒頭 L1-36)`。
5. CharGenMenu タイル機構: 出荷 `menus/chargen/char_gen_menu.xml` を評価、行は CGM_AttributeTemplate 等の実体複製。`crates/fo3_game/src/chargen_presenter.rs (冒頭 L1-10)`。
6. TextEditMenu タイル機構: 出荷 `menus/dialog/texteditmenu.xml` を評価。`crates/fo3_game/src/menu_presenter.rs (冒頭 L1-8)`。
7. MainMenu タイル機構: 出荷 `menus/options/main_menu.xml`、ボタン id 2〜7 と `_spacing`=60 は XML 宣言どおり。`crates/fo3_game/src/main_menu_presenter.rs (冒頭 L1-20)`。
8. LoadingMenu タイル機構: 出荷 `menus/loading_menu.xml` を評価、LSCR の ICON/DESC をコード供給。`crates/fo3_game/src/loading_presenter.rs (冒頭 L1-24)`。
9. PauseMenu タイル機構: 出荷 `menus/options/pause_menu.xml` を評価、文字列は exe .rdata 実測値。`crates/fo3_game/src/pause_presenter.rs (冒頭 L1-40)`。
10. ComputersMenu タイル機構: 出荷 `menus/computers_menu.xml` を評価、ヘッダは exe 文字列 sComputersHeader1/2、サーバー行は TERM DNAM 由来。`crates/fo3_game/src/terminal_presenter.rs (冒頭 L1-50)`。
11. LockPickMenu タイル機構: 出荷 `menus/lockpick_menu.xml` を評価、供給値は生成手続き `FUN_0065be50` と XML から読む。`crates/fo3_game/src/lockpick_presenter.rs (冒頭 L1-12)`。
12. Pip-Boy タイル機構: 出荷 `stats_menu.xml` / `inventory_menu.xml` / `map_menu.xml` を評価し手描き `pipboy_render` を置換。`crates/fo3_game/src/pipboy_presenter.rs (冒頭 L1-10)`。
13. HUD タイル機構本体: 出荷 `menus/main/hud_main_menu.xml`＋`hudtemplates.xml` のテンプレート実体化で Reticle/Subtitles/Messages/メーター/Compass 等を駆動。`crates/fo3_game/src/hud_presenter.rs (冒頭 L1-34)`。
14. HUD ゲート規則: クロスヘア／メーター・通知は「探索中・モーダル無し・Movement有効・フェード無し・ムービー無し」、字幕は操作可否に従わない非対称。出荷 XML のルート visible と原典実機写真に基づき分離されている。`crates/fo3_game/src/hud/mod.rs: fn crosshair_visible / hud_chrome_visible / hud_subtitles_visible`、適用は `crates/fo3_game/src/app/render.rs: render (L350-372)`。
15. 起動順: INI 既定どおりウェルカム4枚（`fStaticScreenWaitTime`=3.0秒）→メインメニュー背景10秒回転（上限20）。`crates/fo3_game/src/boot.rs (冒頭 L1-24)`、`crates/fo3_game/src/boot/present.rs: fn splash_texture / menu_background`。
16. アプリループ委譲構造: 毎フレーム更新は入力スナップショット＋`FrameSeams` 組み立てのみで本体は `fo3_engine::GameState::update` へ委譲、Bink は `MovieOutput` 継ぎ目の提示側実装。`crates/fo3_game/src/app/update.rs: fn update (L96-163)`。
17. Projector グロー出し分け: `SexGlow:0` 等の名前引きと表示切替は原典がモデルから `SexBtn:0`/`SexGlow:0` 等を名前で引く構造と一致。原典 `decomp/src/f3staging/f3blk_00680000_o2.cpp:37103-37115`、移植 `crates/fo3_game/src/face_presenter/projector.rs: fn render (L262-270)`。
18. Projector 装置カメラのフラスタム式: 左右 tan＝tan(fFov)×0.75、上下はアスペクト比×0.75。原典 `decomp/src/f3staging/f3blk_00680000_o2.cpp:37140-37152`、移植 `crates/fo3_game/src/face_presenter/projector.rs: fn device_camera (L120-135)`。
19. Book モデル状態適用: 葉ピボット prefix 合成、値ディジットの `BBNumber{値}.dds` 差し替え、残点数ディジットは出荷 `babybook02.nif` 実測どおり。`crates/fo3_game/src/book_model.rs: fn apply_book_values`、`crates/fo3_game/src/book_presenter.rs (冒頭 L14-32)`。
20. 顔の部品解決: 頭部シーン構築は世界 NPC 構築と同じ経路（種族頭部部位＋HNAM髪＋PNAM眉＋EGMモーフ＋EGT合成＋EYES ICON）。`crates/fo3_game/src/face_presenter/head_scene.rs: fn build_head_scene`。

## 原典と違う・モック

### MO-1 Projector: `Screen:0` 貼付は未配線の死テクスチャ、全画面透過合成で代用
- 移植: `crates/fo3_game/src/face_presenter/projector.rs: ProjectorPresenter (L141-154)` の doc は「`Screen:0` のテクスチャバインドへ `screen_rtt` を直接割り当てる」と宣言するが、`screen_rtt_tex`/`screen_rtt_view`/`screen_rtt_sampler` は `fn ensure_loaded (L423-451)` で生成されるだけで以後どこからも使われず、`screen_bound` は `false` のまま。実際の提示は装置ビューを画面全面矩形で重ねる方式（同 `fn render (L366-371)`、背景透過で背後のワールドが透ける前提のコメント付き）。
- 原典: `decomp/src/f3staging/f3blk_00680000_o2.cpp:18585-18608`（`FUN_0069b430`: RT 0x2F へプレビューシーンを描き `FUN_0069a8a0` でタイルを重ねる）と `37100-37196`（`FUN_0069c6f0`: `Screen` ジオメトリを `m_spGeometry` として保持）。宣言した機構そのものが配線されていない代用合成である。

### MO-2 顔: 原典のプレビューシーン内3D頭部を、Face_Grab への2D矩形合成で近似
- 移植: `crates/fo3_game/src/face_presenter/projector.rs (冒頭 L35-38)` が自認するとおり「顔はタイルバッチ内の Face_Grab 領域へ合成する…本ポートの合成はその位置関係を再現する近似」。実体は `fn render (L227-245)` の `add_textured_rect`。
- 原典: 頭部はプレビューシーン側の3D内容であり、タイル矩形への平面合成ではない（`decomp/src/f3staging/f3blk_00680000_o2.cpp:18585-18608` の描画順＝シーン描画後にタイル重ね）。

### MO-3 顔カメラ／照明: 根拠の無い手調整値（fov 32°・斜め角度・ウォームキーライト）
- 移植: `crates/fo3_game/src/face_presenter.rs: fn render_face_view (L216-245)` — `fov_y = 32°`、`yaw = FRAC_PI_2 - 0.24`、`pitch = 0.04`、`distance = fit * 1.15`、環境光 `[0.14,0.13,0.12]`／キーライト色 `[0.95,0.88,0.78]`・方向 `[-0.45,-0.78,-0.43]` を固定値で与える。コメントは「原典…望遠寄り ~32°」と書くが FUN_ 引用が無い。
- 原典: RaceSex プレビューのカメラは `decomp/src/f3staging/f3blk_00680000_o2.cpp:37133-37156`（`FUN_0069c6f0` が GameSetting 由来の fFov×fRenderedTerminalFOV と式で構築）であり、上記の角度・色の定数は原典のどこにも対応しない。オーナー実機項目5「顔の提示全体が原典と別物」と整合。

### MO-4 ハッキング画面: 出荷 ComputersMenu を使わない全面手描き
- 移植: `crates/fo3_game/src/ui/hacking.rs: fn render_to_batch` — 全画面矩形＋固定英語文字列 `"HACKING"` / `"TARGET: {}"` / `"DIFFICULTY: … ATTEMPTS REMAINING: …"` / `"W/S: SELECT E: ENTER PASSWORD…"` を画面幅比（8%パディング、行高26px等）の手置きレイアウトで描く。呼び出しは `crates/fo3_game/src/ui/mod.rs: fn populate_batch (L201-203)` で常時この経路（タイル提示器が存在しない）。
- 原典: ハッキングは ComputersMenu の一部であり専用の手描き画面は無い。`decomp/src/fallout/interface/menus/computersmenu.cpp`（ComputersMenu 実装）。

### MO-5 MessageMenu: 手描き緑枠フォールバックが本番経路に到達可能なまま残存
- 移植: `crates/fo3_game/src/app/render.rs: render (L518-583)` — タイル提示が失敗すると 460px固定幅・緑枠・黄色本文の手描きボックスを描く。他メニュー（Book/RaceSex/Pip-Boy/Pause）が「モックへは落とさない（無表示＋ログ）」に統一されている中で、MessageMenu だけ代用描画へ落ちる。
- 原典: MessageMenu は `menus/message_menu.xml` のタイル提示のみ（種別1001、`decomp/src/fallout/interface/interface.cpp:42` eMessageMenu=1001）。

### MO-6 Book カメラ: 手調整の OrbitCamera（原典 FORenderedMenu カメラの引用なし）
- 移植: `crates/fo3_game/src/book_presenter.rs: fn render (L203-211)` — `focus(center, 100.0)`、`yaw = -FRAC_PI_2`、`pitch = 0.08`、`distance = fit * 1.12`。モデルのバウンドから合わせる汎用フィットであり、原典クラスの引用が無い。
- 原典: SPECIALBookMenu は FORenderedMenu 系でカメラはクラス側が持つ（`decomp/src/fallout/interface/forenderedmenu_decls.h:33-107` の FORenderedMenu 定義）。オーナー実機項目11「SPECIAL のカメラ位置がおかしい」と整合。

### MO-7 HUD 分岐位置: 提示器の仮置き定数群（S-GUI-16）
- 移植: `crates/fo3_game/src/hud_presenter.rs (冒頭 L35-42, L67-71)` — Subtitles 800×110・下端マージン20、Messages 左上マージン24/24、Reticle は画面中央合成。`crates/fo3_game/src/hud_presenter/branches.rs: INFO_ANCHOR_FROM_BOTTOM = 150.0 (L38-39)` も同族。本モジュール自身が「exe 側の実値は未到達」と明記する仮置き。
- 原典: 分岐位置は HUDMainMenu クラス側コードが決める（XML の分岐 rect に x/y が無い構造は移植側 doc も認めている）。オーナー実機項目2「字幕が画面左右両端で切れる」はこの仮置き幅・配置で説明が付く。

### MO-8 tile_assets 共通仮説値: resolutionconverter＝画面幅/1024、cropx/cropy＝0、hudmain パレット仮値
- 移植: `crates/fo3_game/src/tile_assets.rs: fn eval_env`（`resolutionconverter: screen_w / 1024.0`、冒頭 L21 で「仮説値 (S-GUI-11)」と自認）、`fn load_tile_assets`（`palette.insert("hudmain", [0.2, 1.0, 0.4])`＝「殻の既存 HUD 緑」）。全タイル提示器がこの評価環境を共有するため、縮尺と色の誤差が全メニューへ伝播する（RaceSex のみパレットを正典ローダで上書きして回避）。
- 原典: resolutionconverter と systemcolor は exe/INI 側の定義値であり、画面幅からの逆算式は原典に無い。

### MO-9 手描き提示の死コード群が残存（到達不可だが「置き換え済み」の宣言と矛盾する残置）
- 移植: `crates/fo3_game/src/chargen_menu.rs: fn render_chargen_menu (L101-)`（480×220緑枠ほか）は呼び出し元が無く、`crates/fo3_game/src/ui/dialog/render.rs: fn render_to_batch`（画面幅72%・最大900px等の手置き定数）も `populate_batch` から呼ばれない。`ui/terminal.rs` / `ui/lockpick.rs` の手描きも同様に本番経路から外れているがファイルとして残る。
- 判定理由: 現行の提示そのものではないため実害は無いが、各提示器 doc の「手描き近似を置き換えた」という記述に対し、代用実装が削除されず残っている事実をモック残存として記録する。

## 原典と違う・実装ミス

### IM-1 Projector クリア色: コメントと原典は Terminal 緑・alpha 1.0、コードは全ゼロ（黒・透明）
- 移植: `crates/fo3_game/src/face_presenter/projector.rs: TERMINAL_CLEAR (L73-79)` は doc で「カラーテーブル項目 #3 "Terminal" (0x21, 0xE7, 0x79) を alpha 1.0」と書きながら定数本体は `r:0.0, g:0.0, b:0.0, a:0.0`。使用箇所 `fn render (L315-325)` のコメントも「原典どおり Terminal 緑」と書く。
- 原典: `decomp/src/f3staging/f3blk_00680000_o2.cpp:18590-18594`（`FUN_0069b430`: `kBackground = GetColor(); kBackground.a = 1.0f; SetBackgroundColor(kBackground)`）。
- 帰結: 装置ビューが黒でクリアされ透過合成される。オーナー実機項目4「projector が真っ黒のまま／顔ビューは黒い矩形」と直接一致する。

### IM-2 Projector クリック写像: 実装済みの Screen:0 UV 逆投影を使わず線形スケールで代用
- 移植: `crates/fo3_game/src/face_presenter/projector_pick.rs: fn pick_screen_uv (L115-161)`（NIF 三角形の重心座標→UV→タイル空間）と `fn extract_screen_triangles` が実装され三角形も抽出されているのに、`crates/fo3_game/src/face_presenter/projector.rs: fn canvas_from_window (L376-389)` はそれを呼ばず `pick_canvas`（窓ピクセルの単純線形スケール）を返す。呼び出し側 `crates/fo3_game/src/window_input.rs: fn chargen_pointer_pos (L545-553)` のコメントは「画面ジオメトリの UV 経由」「原典キャンバス空間 (1280×1050)」と実態と異なり、1050 は現行キャンバス 960 とも食い違う。
- 原典: タイルは装置画面ジオメトリ上に載る提示であり（MO-1 参照）、全面線形写像では装置画面外のパネル位置とクリック位置が一致しない。オーナー実機項目5「パネルは装置画面でなく窓右下に分離表示」＋「クリック反応しない」（CHARGEN4 報告冒頭）と整合。

### IM-3 Book 葉回転角: 実測 −2.79 rad と doc に書きながらコードは −π を使用
- 移植: `crates/fo3_game/src/book_presenter.rs: PAGE_TURN_RAD (L54-59)` — doc は「モデル内蔵シーケンス群の終端キー実測値は -2.79（≈ -160°、π ではない）」と明記しつつ定数は `-std::f32::consts::PI`。適用は同 `fn render (L343-346)`。
- 帰結: めくれた葉の姿勢が実測より約20°行き過ぎる。オーナー実機項目11「本のページ下部のポイント表示が文字重なりで化ける」一因候補。

### IM-4 Projector モデル回転: 原典の RotZ・RotY 合成を「恒等になる」として無回転＋カメラ yaw で置換（等価性未検証）
- 移植: `crates/fo3_game/src/face_presenter/projector.rs (冒頭 L36-38)`「基底変換とモデル回転の合成は恒等になるため、本ポートでは無回転…を使う」、実体は `fn device_camera (L120-135)` の `camera.yaw = FRAC_PI_2` と無回転のモデル行列。
- 原典: `decomp/src/f3staging/f3blk_00680000_o2.cpp:37124-37130`（`FUN_0069c6f0`: `pModel->m_kRotate = kRotZ * kRotY` をモデルへ実際に設定し、カメラ回転はデータ値 `DAT_00f72574` をそのまま使う L37136）。モデル回転とカメラ回転の付け替えが等価である根拠は示されていない。

### IM-5 HUD ゲートの非対称: in_chargen 条件が chrome にだけあり、クロスヘア／字幕に無い
- 移植: `crates/fo3_game/src/app/render.rs: render (L350-372)` — `chrome_visible` には `&& !self.game.vm.in_chargen` が付くが、`crosshair` と `subtitles_visible` には付かない。キャラメイク中は PlayMode が Exploring のままで、`menu_open` は `open_menu_type()` 依存のため、chargen の開閉がメニュー種別として登録されていない経路ではクロスヘア／字幕が漏れる構造。
- 原典: HUDMainMenu は単一メニューとしてルートごと出し分ける（`crates/fo3_game/src/hud/mod.rs` 自身の根拠記述）。オーナー実機項目6「赤ちゃんシーンでコンパス・HP・AP が全部表示（レーンの『漏れ経路なし』結論が実機で否定）」と同型の漏れが、少なくともクロスヘア／字幕については現行コードにも残る。

### IM-6 VATS ブラケット向き: 画面位置からの発明ルールで justify を決める
- 移植: `crates/fo3_game/src/vats_presenter.rs (冒頭 L14-20)` — 「頭ノードは up、それ以外は画面中心より左は left、右は right、中心付近は down」とする提示側の合成規則（S-GUI-25 残件と自認）。原典クラスの割り当て規則の引用が無い。
- 原典: `_chanceToHitType` は justify から決まる XML 契約側は正しいが、justify の決定は VATSMenu クラス側の仕事であり、画面中心での左右分割は原典のどこにも無い。

### IM-7 「Set in code」合成規則の推定（Message 幅・Dialog リスト高）
- 移植: `crates/fo3_game/src/message_presenter.rs (冒頭 L14-19)` — MM_MainRect 幅を「本文実測幅と最長ボタン幅 (+60) の大きい方＋2×_horbuf」で合成し、+60 は XML 式からの逆算と自認（S-GUI-15）。`crates/fo3_game/src/dialog_presenter.rs (冒頭 L30-36)` — DM_TopicList 高の上限を「画面高 − 80」とする提示器側規則（S-GUI-15 同種と自認）。
- 判定理由: どちらも exe 側の実規則に到達しておらず、逆算・類推で決めた値がそのまま本番表示寸法になっている。

## 未実装

### UM-1 SleepWaitMenu（種別1012）が不在
- 原典: `decomp/src/fallout/interface/interface.cpp:49`（eSleepWaitMenu = 1012）、同 `3378-3397`（`class SleepWaitMenu : public Menu` と取得経路）。
- 移植: `crates/fo3_game/src/` 全域に sleep/wait 提示器・状態が存在しない（grep `SleepWait` 0件）。SEAMS.md S-GUI-26 と一致。

### UM-2 LevelUpMenu（種別1027）が不在
- 原典: `decomp/src/fallout/interface/interface.cpp:58`（eLevelUpMenu = 1027）、`decomp/src/fallout/interface/menus/levelupmenu.cpp:1-126`（LevelUpMenu 本体53関数）。
- 移植: `crates/fo3_game/src/` 全域に LevelUp 提示器が存在しない（grep `LevelUp` 0件）。

### UM-3 Pause の Settings が未接続（Audio/Video/Gameplay メニュー不在）
- 原典: `decomp/src/fallout/interface/interface.cpp:53-56`（eAudioMenu = 1017 / eVideoMenu = 1018 / eGameplayMenu = 1020）。
- 移植: `crates/fo3_game/src/window_input.rs: fn apply_pause_action (L525)` は Settings で「設定は未接続です (S-GUI-24)」とログするだけ。対応する提示器も存在しない。

### UM-4 ContainerMenu フィルタ分類（FilterFn）が未実装で矢印は XML 既定のまま
- 原典: `decomp/src/f3staging/f3blk_00620000_o2.cpp:16651`（`FUN_0063aa30` FilterFn 本体）、同 `30313-30319`（`ContainerMenu::FUN_0063bd00` が ID 0/1/2/5/6/7 で呼ぶ）。
- 移植: `crates/fo3_game/src/container_presenter/mod.rs (冒頭 L48-50)` が「カテゴリ分類は exe 側の FilterFn (FUN_0063aa30) 依存で未実装。矢印は XML 既定（表示）のまま」と明記。

### UM-5 Book: Pk_Message 差し替え対応表が無く初期テクスチャ固定
- 移植: `crates/fo3_game/src/book_presenter.rs (冒頭 L26-32)` — `Pk_Message:0` の9メッシュへの対応を導けず「初期テクスチャ (BBMessage01) のまま保持する (シーム S-GUI-18)」。
- 原典: FORenderedMenu 系のクラス側知識で差し替える機構（`decomp/src/fallout/interface/forenderedmenu_decls.h:33-107`）。

### UM-6 MessageMenu 題字 MM_Title が常に空＋非表示
- 移植: `crates/fo3_game/src/message_presenter.rs (冒頭 L20-22)` — MesgRecord が FULL（題字）と DESC（本文）を分離保持していないため題字を供給できない（S-GUI-17）。headline の線も連動して出ない。
- 原典: `menus/message_menu.xml` の MM_Title は題字表示が前提のタイル（移植側 doc 自身の記述）。

### UM-7 Pip-Boy: マップ画像・マーカー、RAD/EFF サブページ、効果一覧が未供給
- 移植: `crates/fo3_game/src/pipboy_presenter.rs (冒頭 L26-48)` — ParentImage は XML 既定（不可視）のまま、マーカー実体化なし（ワールド→テクスチャ射影機構が無い）、Status は CND 固定で RAD/EFF サブページ無し、stats_effects_container は常時0件、カルマ称号・画像も未供給。
- 原典: MapMenu は種別1023（`decomp/src/fallout/interface/interface.cpp:56` eMapMenu=1023）として独立メニューであり、マップ画像とマーカー表示が本体機能。

### UM-8 QuantityMenu の round 演算子が評価器に無く個数表示を導けない
- 移植: `crates/fo3_game/src/container_presenter/mod.rs (冒頭 L41-44)` は QM_AmountChosen が XML の `round` 演算子で導かれる契約を示すが、SEAMS.md S-GUI-28 のとおり `menu_tile` 評価器に round 演算子が無いため、その導出が成立しない。
- 原典: 個数メニュー種別1016（`decomp/src/fallout/interface/interface.cpp:52` eQuantityMenu=1016）。

### UM-9 ComputersMenu ログイン演出フェーズ（導入テキスト／カーソル／結果行）が空のまま
- 移植: `crates/fo3_game/src/terminal_presenter.rs (冒頭 L38-44)` — 導入行（id 9〜12）とカーソル（id 6）は「ログイン演出…でコードが書く」が、移植側 TerminalState がログイン後の状態しかモデル化していないため空文字列／不可視のまま。
- 原典: `decomp/src/fallout/interface/menus/computersmenu.cpp`（ComputersMenu 本体）。

### UM-10 CharGenMenu: タグボーナス（+15）の表示規則と題字・ボタン文字列が未確定
- 移植: `crates/fo3_game/src/chargen_presenter.rs (冒頭 L28-31, L40-48)` — スキル行の表示値へタグボーナスを含めるか原典規則未到達のため含めない（S-GUI-19）、題字は空、ボタンラベルは空文字列解決、カウンタは数字のみの暫定書式。
- 原典: CharGenMenu クラス側が文字列テーブルと表示規則を持つ（移植側 doc 自身の記述）。

### UM-11 mouseover 供給が大半の提示器で 0 固定（ホバー提示が無い）
- 移植: `crates/fo3_game/src/dialog_presenter.rs (冒頭末尾)`「mouseover は入力配線が描画経路に届いていないため供給しない」、`crates/fo3_game/src/chargen_presenter.rs (冒頭末尾)`「mouseover は 0 固定（矢印の over 画像は hover 時のみ切替）」、`crates/fo3_game/src/pipboy_presenter.rs (冒頭末尾)` も同旨。Pause/MainMenu のみ選択を mouseover で代用供給する。
- 原典: 各メニューの button_basic / list_box プレハブは mouseover 駆動でハイライトと over 画像を切り替える（出荷 XML の契約）。

### UM-12 RaceSex 開閉演出値（user10-16）が未接続
- 移植: `crates/fo3_game/src/face_presenter.rs (冒頭 L19-20)`「残るシームは user10-16 (開閉演出値) のみ」と明記され、提示器はこの値を供給しない。
- 原典: `FORenderedMenuRaceSex::OnMenuOpen` が開閉時に設定する値（移植側 doc の引用する `interface/forenderedmenuracesex_decls.h`）。

### UM-13 LoadingMenu: レベル進行メーターへ固定値（レベル1／進行0）を供給
- 移植: `crates/fo3_game/src/loading_presenter.rs (冒頭 L17-20)` — `loading_levelprog_meter` の user0/user1 は供給元（プレイヤーレベル保存層）が提示層へ届いていないため固定値。現在目標（id 3）と統計3件（id 4〜9）も空のまま。
- 原典: LoadingMenu 種別1007（`decomp/src/fallout/interface/interface.cpp:46`）で、進行・目標・統計はコード供給が前提のタイル。

### UM-14 PauseMenu フェードが未接続（alpha 255 即時表示）
- 移植: `crates/fo3_game/src/pause_presenter.rs (冒頭 L17-20)` — ルート alpha は原典ではフェード制御がコードから書く初期値0だが、本提示器は「フェード完了値 255 を供給する（フェードアニメーション自体は未接続、S-GUI-24）」。
- 原典: メニューフェードは InterfaceManager の遷移制御（`decomp/src/fallout/interface/interfacemanager.cpp`）側の機構。

---

# 04. fo3_esm 監査（ESM/ESP レコード定義・パース）

- 監査対象: `crates/fo3_esm/`（PC ローカルスナップショット、HEAD fc16db6 + 未コミット変更）
- 正典: `decomp/include/*.h`、`decomp/src/fallout*`、`decomp/src/f3staging/f3blk_*.cpp`
- カバレッジ: **部分**。レコード型カバレッジは全数（下表）。フィールド単位のスポットトレースは挙動に効く主要型（NPC_ / CREA / WEAP / ARMO / CELL / WRLD / QUST / DIAL / INFO / PACK / SCPT / RACE / FACT / GMST / LAND / REFR / LIGH / ヘッダ層）のみ。それ以外の型は「専用構造体＋パース関数の存在」を grep で確認したに留まる（フィールド正誤は未検証と明記する）。
- 分類: 1. 原典と同じ / 2. 原典と違う・モック / 3. 原典と違う・実装ミス / 4. 未実装

## 分母とカバレッジ

- 正典のフォーム型総数: **119 種**。根拠: `decomp/include/layout_support.h:1466-1588` の `ENUM_FORM_ID`（0=NO_FORM、1=TES4、2=GRUP、3=GMST … 120=SLPD、121=FORM_ID_COUNT）。NO_FORM と GRUP（レコードではない）を除く 119 種が分母。
- Rust 側に専用パーサがある型: **73 / 119 種**（内訳は「原典と同じ」節の型一覧。構造体実数は `records/*.rs` の `pub struct *Record` 71 件 + `Tes4Header` + REFR 系が ACHR/ACRE を兼ねる）。
- 未実装: **46 / 119 種**（「未実装」節）。
- 正典外の余分なパーサ: OTFT（Fallout 4 / Skyrim 形式。正典の型一覧に存在しない。「実装ミス」節）。
- 汎用層: `EsmReader` / `MergedRecordIndex` は全レコードを FourCC・FormID・フラグ・生サブレコード列として走査できる。したがって本節の「未実装」は「型固有フィールドの意味付けパースが無い（生バイト走査のみで捨てられる）」を指す。

| 分類 | 件数 |
|---|---|
| 1. 原典と同じ | 14 項目（型単位では 73 種に専用パーサがあり、うちスポット検証した主要型は概ね一致） |
| 2. 原典と違う・モック | 3 |
| 3. 原典と違う・実装ミス | 9 |
| 4. 未実装 | 46 レコード型 + 2 項目（PERK CTDA 未パース / PERK ability 文脈なしデコード） |

---

## 1. 原典と同じ（スポット検証で一致を確認したもの）

- **レコードヘッダー 24 バイト**: 正典 `decomp/include/FormRecordHeader.h:6-15`（form/length/flags/iFormID/VersionControlInfo/FormVersion/HeaderUnknown、sizeof 0x18）と完全一致。Rust: `crates/fo3_esm/src/header.rs: RecordHeader::read (L36-55)`。圧縮フラグ 0x00040000 の zlib 展開も正典どおり。Rust: `crates/fo3_esm/src/reader.rs: read_record_data (L195-210)`。`XXXX` 巨大サブレコード拡張も実装あり。Rust: `crates/fo3_esm/src/subrecord.rs`。
- **QUST DATA（8 バイト）**: 正典 `decomp/include/QuestData.h:7-12`（m_ucEntryType +0x0 / ucPriority +0x1 / fQuestDelayTime +0x4、sizeof 0x8）と一致。INDX/QSDT のステージ、複数ログエントリの SCTX を全件保持する点も原典のステージ実行（全エントリ実行）と一致。Rust: `crates/fo3_esm/src/records/quest.rs: QuestRecord::parse (L59-165)`。
- **DIAL DATA（2 バイト）**: 正典 `decomp/include/DialogueTopicData.h:7-11`（type +0x0 / cFlags +0x1、sizeof 0x2）と一致。Rust: `crates/fo3_esm/src/records/dial.rs: DialRecord::parse (L377-440)`。
- **CTDA（28 バイト）**: operator +0 / comparison f32 +4 / function u16 +8 / param1 +12 / param2 +16 / runOn +20 / reference +24。正典の条件レコード形式と一致。Rust: `crates/fo3_esm/src/records/dial.rs: TargetCondition::parse (L97-124)`。
- **INFO TRDT（24 バイト）**: emotion type +0 / emotion value +4 / response number +12 / speaker idle +16。実データ実測で旧誤読（+8/+12）を是正済みと明記され、現行は正しい。Rust: `crates/fo3_esm/src/records/dial.rs: ResponseData::parse (L172-190)`。
- **SCPT の SCHR / SLSD / SCVR（ファイル形式）**: SCHR 20 バイト（unused / refCount / compiledSize / variableCount / type u16 / flags u16）、SLSD の変数型は +16。スクリプトファイル形式として正しい（注: 正典のメモリ内 `ScriptHeaderData`＝`decomp/include/ScriptHeaderData.h:7-17` とは別物で、ファイル形式側が正）。Rust: `crates/fo3_esm/src/records/scpt.rs: ScptRecord::parse (L227-330)`。
- **RACE DATA（36 バイト）**: スキルブースト 7 組（i8×2）@0、male/female height @16/@20、weight @24/@28、flags @32。Rust: `crates/fo3_esm/src/records/race.rs: RaceRecord::from_record (L171-360)` の DATA 処理（L223-240）。
- **FACT**: DATA フラグ、XNAM 12 バイト（対象 FACT / i32 modifier / u32 flags）、RNAM+MNAM/FNAM のランク称号、CNAM 犯罪金倍率。実データ 451 件実測ベース。Rust: `crates/fo3_esm/src/records/fact.rs: FactionRecord (L50-160)`。
- **GMST**: EDID 先頭文字（b/i/u/f/s）で DATA の型を決める規約どおり。Rust: `crates/fo3_esm/src/records/items.rs: GmstRecord::parse (L381-450)`。
- **CELL**: XCLL 40 バイト（ambient/directional/fog 各 RGBA、fog near/far f32、rotation i32×2、fade/clip/power f32）、XCLC（grid i32×2 + forceHideLand）、DATA u16 フラグ、XCLR/XCCM/XCWT/XCMO/XCAS/XCIM/LTMP/LNAM を網羅。Rust: `crates/fo3_esm/src/records/cell.rs: CellRecord::from_record (L205-345)`、`CellLighting::read (L44-72)`。
- **WEAP**: DATA 15 バイト固定（Value i32 / Health i32 / Weight f32 / Damage i16 / ClipSize u8）、DNAM 136 バイト、CRDT 16 バイト。旧 Oblivion 形式（28 バイト前提）の誤読を実データ 301 件実測で是正済み。Rust: `crates/fo3_esm/src/records/equipment.rs: WeapRecord::parse (L134-260)`。軽微: `damage` フィールドの型が u16（正は i16、負値を持たないため実害は限定的）。
- **LIGH DATA**: time i32 / radius u32 / color RGBA / flags / falloff f32 / fov f32 / value / weight の順序一致。Rust: `crates/fo3_esm/src/records/light.rs: LightRecord::from_record (L44-130)`。
- **LAND**: VHGT（f32 offset + i8 gradient 1089）、VNML / VCLR（33×33×3）、BTXT / ATXT / VTXT レイヤー。Rust: `crates/fo3_esm/src/records/land.rs: LandRecord::parse (L63-200)`。
- **PACK**: PKDT（flags u32 / type +4 / behavior +6 u16 / tail +8）、PLDT / PSDT（month, dayOfWeek, date, time, duration i32）/ PTDT、POBA / POEA / POCA の手続きセクション振り分け。Rust: `crates/fo3_esm/src/records/pack_parse.rs: PackRecord::parse (L21-274)`、`pack_schedule.rs: PackSchedule (L35-105)`。
- **NPC_ / CREA の ACBS・AIDT のサイズと大半のフィールド**: ACBS 24 バイト、AIDT 20 バイトの読み取り枠は実測と一致（ただし ACBS +16 の意味付けに誤り →「実装ミス」節）。Rust: `crates/fo3_esm/src/records/crea.rs: CreatureBaseData / CreatureAiData (L85-160)`、`npc.rs: NpcRecord::from_record`。
- **マルチマスター解決（SEAMS Step 19 / S13-9〜S13-11 の検証結果）**: 後勝ち override と削除フラグ（flags bit5）の勝者化は原典のプラグイン意味論どおり。Rust: `crates/fo3_esm/src/merged.rs: MergedRecordIndex::build (L54-70)`。マスター index の再マップ（上位バイト→マスター表引き）も正しい。Rust: `crates/fo3_esm/src/load_order.rs: LoadOrder::globalize (L225-240)`。レコード内 FormID 参照の全体化パスも存在する。Rust: `crates/fo3_esm/src/master.rs: globalize_record_refs (L785-)`（gz_* 呼び出し 168 箇所）。

### 専用パーサのある 73 型（フィールド単位は未検証のものを含む）

TES4, GMST, TXST, GLOB, CLAS, FACT, HDPT, HAIR, EYES, RACE, SOUN, ASPC, MGEF, SCPT, LTEX, ENCH, SPEL, ACTI, TACT, TERM, ARMO, BOOK, CONT, DOOR, INGR, LIGH, MISC, STAT, PWAT, GRAS, TREE, FURN, WEAP, AMMO, NPC_, CREA, LVLC, KEYM, ALCH, NOTE, PROJ, LVLI, WTHR, CLMT, REGN, CELL, REFR, ACHR, ACRE, WRLD, LAND, NAVM, DIAL, INFO, QUST, IDLE, PACK, CSTY, WATR, EFSH, EXPL, IMGS, IMAD, PERK, BPTD, AVIF, IPCT, IPDS, MESG, RGDL, LGTM, MUSC, VTYP

---

## 2. 原典と違う・モック（推測で意味付けされた実装）

### M-1. AV_INDEX_TABLE の隙間補完 16 件（アクター値インデックス表）
- 内容: AV 名→インデックス表のうち 16 件が実証ではなく「AVIF FormID の作成順からの推定」で補完されている。本番コードにそのまま入っている（SEAMS A8 として登録済み、本スナップショットでも未解消）。
- Rust: `crates/fo3_esm/src/actor_values.rs: AV_INDEX_TABLE (L57-)`、推定の明記は同ファイル L49-55（「隙間補完 (16 件): …AVIF FormID の作成順」）。
- 影響: 推定が外れた AV はスキル計算・条件評価で別 AV と取り違えられる。

### M-2. IMGS DNAM のフィールド名対応（GECK ダイアログ順の仮説）
- 内容: IMGS の DNAM 33 f32 への「Saturation / Contrast / Brightness / Tint 等」のフィールド名割り当てが GECK ダイアログ順という仮説依存。同定根拠ではないことがコード内にも明記されている（SEAMS A1、本スナップショットでも未解消）。
- Rust: `crates/fo3_esm/src/records/image_space.rs: ImgsRecord (L70-160)`（L73「IMGS DNAM フィールド索引 (GECK ダイアログ順の仮説)」、L84-85 の colour 対応）。
- 影響: イメージスペース（ブルーム・露出・彩度）の見た目が仮説値で決まる。屋外の白飛び等、見た目系の不具合と切り分け不能な領域。

### M-3. IMAD の IAD スロットと IMGS フィールドの対応（仮説）
- 内容: IMAD（イメージスペースモディファイア）のアニメーションキー列スロット 0..=20 と IMGS フィールドの対応付けが仮説のまま実装されている。
- Rust: `crates/fo3_esm/src/records/image_space.rs: ImadRecord (L230-330)`（L251「IAD スロット 0..=20 のキー列 (IMGS フィールドとの対応は仮説 = シーム)」）。

---

## 3. 原典と違う・実装ミス

### B-1. INFO DATA のフラグを読むバイトが違う（Goodbye / Random / SayOnce が全滅）
- 正典: INFO の DATA は `TopicInfoData`＝ byte0=type、byte1=nextSpeaker、**byte2=flags**、byte3=metadata の 4 バイト。`decomp/include/TopicInfoData.h:7-11`。実体側でも `TopicInfo.data` の 3 バイト目が flags。`decomp/src/f3staging/f3blk_00560000_o2.cpp:29733-29735`（`struct TopicInfoData { unsigned char type, nextSpeaker, flags, flags2; }`）。
- Rust: `flags` を DATA 先頭 2 バイトの u16（＝type と nextSpeaker）として読み、その bit0/1/2 を GOODBYE / RANDOM / SAY_ONCE と判定している。参照元として OpenMW の ESM4（Fallout 4 形式）loadinfo.hpp を引いている。
- Rust: `crates/fo3_esm/src/records/dial.rs: info_flags (L18-30)`、`InfoRecord::parse の DATA 処理 (L505-515)`、`is_goodbye / is_say_once / is_random (L689-702)`。
- 影響: 会話の終了（Goodbye）・ランダム選択・一度だけ発言の判定が、type バイトの値で決まる誤動作になる。消費側（fo3_game の dialog presenter も `info.flags & 0x01` を使う）まで波及する。

### B-2. ACBS +16 の f32 を「レベル倍率スロット」と誤認（正は Karma）
- 正典系: 同じ ACBS ブロックを扱う正典ロードボディ再実装側（fo3_esm 内）は bytes 16..20 を **karma** として読み書きしている。Rust: `crates/fo3_esm/src/actor_base_data.rs (L268, L283)`（`block[16..20] ← self.karma`）。正典のメモリ配置でも f32 は +0x10 にある。`decomp/src/fallout_shared/tesscriptfunctions_TESActorBaseData.h:14-26`（ActorBaseAttributes、m_fField10 @+16、sizeof 24）。
- Rust（誤り側）: NPC_ / CREA 共通の `CreatureBaseData.level_offset_f32` として「FO3 ではレベル倍率スロット。実データでは 0.0」と意味付けしている。Rust: `crates/fo3_esm/src/records/crea.rs: CreatureBaseData (L100-105), parse (L328)`、`crates/fo3_esm/src/records/npc.rs (L287)`。
- 影響: NPC / クリーチャーのカルマ値がパース済みレコード経路では取得できず、カルマ依存の挙動（仲間条件・反応等）が別経路依存になる。クレート内に同一スロットの解釈が 2 通り併存していること自体が誤りの証拠。

### B-3. ARMO の DATA を型付きフィールドとして読んでいない
- 内容: `ArmorRecord` は EDID / FULL / OBND / MODL / MOD2 / MOD3 / MOD4 / BMDT・BODT しか型付きで読まない。防具の根幹である DATA（Value / Health / Weight / Damage Threshold）も、ETYP（装備種別）・ENAM（エンチャント）・SCRI も型付きフィールドが無い。全サブレコードを `unknown_subrecords` に生保持はする（ただしこのフィールドには未知分だけでなく全サブレコードが入っており名前と実態が違う）。
- Rust: `crates/fo3_esm/src/records/armo.rs: ArmorRecord / ArmorRecord::from_record (L36-125)`。
- 影響: 防具の価格・耐久・重量・ダメージ閾値を ArmorRecord からは取得できない（消費側が
...[truncated 5879 chars]生サブレコードを自前で再走査しない限り使えない）。

### B-4. QUST の QSTA（目標ターゲット）を捨てている
- 内容: クエスト目標（QOBJ/NNAM）の対象レコードとフラグを持つ QSTA がパース対象に無い。定数だけ定義され未使用。
- Rust: `crates/fo3_esm/src/types.rs: SUB_QSTA (L208)`（定義のみ）、`crates/fo3_esm/src/records/quest.rs: QuestRecord::parse (L59-165)`（QSTA 処理なし）。実データでも QUST 内に QSTA が存在することはテスト側が前提にしている: `crates/fo3_esm/tests/real_esm_test.rs (L350)`。
- 影響: クエスト目標マーカーの対象・表示条件が QuestRecord から取得できない。

### B-5. WRLD の NAM0 / NAM9 / OFST を捨てている
- 内容: `WorldRecord` は EDID / FULL / DATA（フラグ 1 バイト）/ WNAM / CNAM / NAM2 しか読まない。ワールドの使用可能範囲（NAM0/NAM9）とセルオフセット表 OFST、ICON が無い。
- Rust: `crates/fo3_esm/src/records/wrld.rs: WorldRecord::from_subrecords (L26-82)`。
- 影響: ワールド端の判定や OFST ベースのセル引きがこの構造体からはできない（cell_index 側の別経路で補っている範囲は本レーン未検証）。

### B-6. REFR の未知サブレコードを無保持で捨てている（XEZN / XSED / 巡回データ等）
- 内容: `RefrRecord::from_record` の未知アームは `_ => {}` で、WeapRecord / DialRecord 等にある `unknown_subrecords` のロスレス保持が REFR には無い。捨てられる主なもの: XEZN（エンカウンターゾーン参照）、XSED（レベルド個体のシード）、XRGD / XRGB（ラグドール）、XPRD / XPPA（ACHR/ACRE の巡回パッケージデータ）、XPWR、XCHG 等。
- Rust: `crates/fo3_esm/src/records/refr.rs: RefrRecord::from_record (L130-334)`。
- 影響: エンカウンターゾーン適用、レベルド個体の固定シード、配置アクターの巡回データが RefrRecord 経由では失われる。

### B-7. COED の global_or_rank を全体化対象から明示除外（S13-13 未解消）
- 内容: 所有者追加データ COED の第 3 スロットは「所有者が FACT なら GLOB FormID、そうでなければランク整数」という文脈依存値で、マージ時の全体化パスが明示的に対象外としている。値の意味付けも所有者文脈なしでは確定しない。
- Rust: `crates/fo3_esm/src/master.rs (L778, L871)`（「COED の `global_or_rank` は文脈依存 (S13-13) のため除く」）、パース側は `crates/fo3_esm/src/records/crea.rs: OwnershipExtra (L169-)`。
- 影響: DLC 出自の所有者付きアイテムで、所有者グローバル/ランクの解決が文脈なし経路では誤りうる。

### B-8. 正典に無い OTFT を Fallout 4 形式で実装（実データでは空振り）
- 内容: 正典の型一覧（ENUM_FORM_ID）に OTFT は無い（id 80 は TOFT）。にもかかわらず OpenMW の ESM4（Fallout 4）loadotft を参照元として OTFT パーサを作り、リーダーが OTFT グループを収集対象にしている。実 ESM センサス（下記 U-1）でも OTFT レコードは 6 ESM 中 0 件で、常時空のマップが返る。
- Rust: `crates/fo3_esm/src/records/otft.rs: OtftRecord::from_record (L24-60)`（参照元明記: `references/openmw/components/esm4/loadotft.hpp`）、収集側 `crates/fo3_esm/src/reader.rs: read_npc_and_armor_map (L580-680)`。
- 影響: NPC の衣装（アウトフィット）解決がこの経路では永遠に空。FO3 の NPC 装備は NPC_ 自身の CNTO / DOFT 等で決まるもので、このパーサは誤った土台。

### B-9. INFO の PNAM を「親 DIAL」と誤って意味付け
- 内容: INFO の PNAM は同一トピック内の前 INFO へのリンク（順序付け）であり、親 DIAL はグループ所属で決まる。Rust はフィールド名・コメントとも `topic_id`＝「親 DIAL (Topic) FormID (PNAM または所属グループ)」としており意味が違う。現状の消費側は master.rs の参照全体化のみで、トピック引きには使われていないため実害は限定的だが、意味付けとしては誤り。
- Rust: `crates/fo3_esm/src/records/dial.rs: InfoRecord.topic_id (L316-318)`、代入は同ファイル parse の PNAM 処理（L560-564）。

---

## 4. 未実装

### U-1. 専用パーサの無い 46 レコード型（全数）
正典の型定義は全て `decomp/include/layout_support.h` の `ENUM_FORM_ID`。Rust 側に該当構造体・パース関数が存在しないことを `records/*.rs` と `types.rs` の REC_* 定数（77 件）で確認した。さらに実 ESM センサスで裏取りした: GOTY 全 6 ESM（`~/workspace/openfallout3/p12-6-scratch/esm/*.esm`）を線形走査した総レコードは 932,168 件＋TES4 6 件＝932,174 件で `merged.rs` の主張値と一致し、実在する型は TES4 を除き 91 種だった。

**実 ESM に実在するのにパーサが無い 18 型（件数は 6 ESM 合計）:**
- MSTT（Movable Static）472 件 — `decomp/include/layout_support.h:1502`
- PGRE（Placed Grenade）410 件 — `decomp/include/layout_support.h:1530`。配置参照なのに RefrRecord の対象にも入っていない
- CPTH（Camera Path）308 件 — `decomp/include/layout_support.h:1560`
- FLST（Form List）306 件 — `decomp/include/layout_support.h:1553`。スクリプトや他レコードから FormID リストとして参照される
- SCOL（Static Collection）255 件 — `decomp/include/layout_support.h:1501`
- CAMS（Camera Shot）230 件 — `decomp/include/layout_support.h:1559`
- LVLN（Leveled NPC）186 件 — `decomp/include/layout_support.h:1513` ※ LVLC / LVLI はあるが LVLN だけ無い。レベルド NPC 配置の根幹
- ANIO（Animated Object）182 件 — `decomp/include/layout_support.h:1545`
- IDLM（Idle Marker）178 件 — `decomp/include/layout_support.h:1516`
- LSCR（Load Screen）171 件 — `decomp/include/layout_support.h:1543`
- ECZN（Encounter Zone）150 件 — `decomp/include/layout_support.h:1565`。REFR の XEZN から参照される（B-6 と連動）
- ARMA（Armor Addon）118 件 — `decomp/include/layout_support.h:1564`
- ADDN（Addon Node）41 件 — `decomp/include/layout_support.h:1556`
- DEBR（Debris）17 件 — `decomp/include/layout_support.h:1550`
- NAVI（Navigation Mesh Info）6 件 — `decomp/include/layout_support.h:1524`。NAVM 間の接続情報
- RADS 5 件 — `decomp/include/layout_support.h:1558`
- MICN（Menu Icon）2 件 — `decomp/include/layout_support.h:1473`
- DOBJ（Default Object）1 件 — `decomp/include/layout_support.h:1568`

**実 ESM に現れない 28 型（列挙のみ、実害なし）:**
SKIL（`decomp/include/layout_support.h:1483`）、CLOT（`decomp/include/layout_support.h:1494`）、FLOR（`decomp/include/layout_support.h:1506`）、COBJ（`decomp/include/layout_support.h:1518`）、PMIS（`decomp/include/layout_support.h:1529`）、PBEA（`decomp/include/layout_support.h:1531`）、PFLA（`decomp/include/layout_support.h:1532`）、TLOD（`decomp/include/layout_support.h:1536`）、LVSP（`decomp/include/layout_support.h:1544`）、TOFT（`decomp/include/layout_support.h:1548`）、IMOD（`decomp/include/layout_support.h:1571`）、REPU（`decomp/include/layout_support.h:1572`）、PCBE（`decomp/include/layout_support.h:1573`）、RCPE（`decomp/include/layout_support.h:1574`）、RCCT（`decomp/include/layout_support.h:1575`）、CHIP（`decomp/include/layout_support.h:1576`）、CSNO（`decomp/include/layout_support.h:1577`）、LSCT（`decomp/include/layout_support.h:1578`）、MSET（`decomp/include/layout_support.h:1579`）、ALOC（`decomp/include/layout_support.h:1580`）、CHAL（`decomp/include/layout_support.h:1581`）、AMEF（`decomp/include/layout_support.h:1582`）、CCRD（`decomp/include/layout_support.h:1583`）、CMNY（`decomp/include/layout_support.h:1584`）、CDCK（`decomp/include/layout_support.h:1585`）、DEHY（`decomp/include/layout_support.h:1586`）、HUNG（`decomp/include/layout_support.h:1587`）、SLPD（`decomp/include/layout_support.h:1588`）

### U-2. PERK の CTDA が未パース（生バイト保持のみ、S13-13）
- 内容: PERK エントリの条件 CTDA は `Vec<Vec<u8>>` の生バイト列のままで、`TargetCondition` へのパースが無い。PERK スクリプトブロックの SCRO も生バイト保持。消費側も未解析（SEAMS S13-13、本スナップショットでも未解消）。
- Rust: `crates/fo3_esm/src/records/perk.rs: PerkEntry.conditions (L69-70)`（「CTDA 条件ブロックの生バイト列」）、`PerkScriptBlock.scro (L118)`。
- 正典側の条件形式は CTDA 28 バイトで共通（B-節の TargetCondition 参照）。パーサ自体はクレート内に存在するのに PERK だけ接続されていない。

### U-3. PERK エントリの ability 参照の所有者文脈なしデコード（S13-13）
- 内容: PERK エントリの ability は `ability_spell()` が所有者文脈なしに生バイトから FormID をデコードしており、DLC 分では全体化で変わる値を含む（SEAMS S13-13 の実測: DLC 分 8 件中 7 件が全体化で変わる）。
- Rust: `crates/fo3_esm/src/records/perk.rs: PerkEntry / ability_spell`。

---

## 補足（検証範囲の明示）

- フィールド単位で正典照合したのは「原典と同じ」節に挙げた型のみ。残りの専用パーサあり型（CLAS / CSTY / ENCH / SPEL / MGEF / EFSH / CONT / DOOR / MESG / NOTE / IDLE / REGN / WTHR / CLMT / WATR / NAVM / BPTD / AVIF / IPCT / IPDS / RGDL / LGTM / MUSC / VTYP / ASPC / SOUN / HDPT / HAIR / EYES / TXST / LTEX / STAT / GRAS / TREE / PWAT / LVLC / LVLI / PROJ / EXPL / TERM / TACT / ACTI / MISC / BOOK / ALCH / KEYM / INGR / GLOB 等）は、構造体とパース関数の存在と、未知サブレコードの保持方針の有無を grep で確認した範囲であり、フィールド正誤は未検証。
- パーサの参照元の多くが OpenMW の ESM4（Fallout 4 形式）ヘッダーであり、正典（decomp）照合ではなく実データ実測で是正されてきた経緯がコメントに残っている。B-1（INFO）と B-8（OTFT）は、その参照元選択が誤読を生んだ実例。
- 実 ESM センサスは本監査で実施（GOTY 6 ESM 線形走査）。U-1 の「実在/不在」はその実測に基づく。

---

# 05 — fo3_combat + fo3_navigation（戦闘解決・ダメージ・命中・VATS・武器／経路探索・navmesh）

監査日: 2026-12-24（READ-ONLY 監査、ソース無編集）
監査対象: `crates/fo3_combat/`（src 27 ファイル + reatk_b1_580000{,a,b,c,d} + wv_b13 52 ファイル）、`crates/fo3_navigation/`（src 10 ファイル）
正典: `decomp/src/f3staging/f3blk_00580000_o2.cpp`（戦闘公式群の本体）、`decomp/src/fallout_shared/pathfinding/`、`decomp/src/fallout_shared/magic/`

## カバレッジ（正直な申告）

- **全行トレース済み**: `damage.rs` の公式核（paper_damage / expected_damage / arm_usability / condition_factor）、`hit.rs`（gun_spread_deg / vats_hit_chance）、`vats.rs`、`explosion.rs`、`projectile.rs`、`state.rs`（derive_skill_av / from_record）、`settings.rs`。原典側は FUN_00583a40 / FUN_00583cb0 / FUN_005830a0 / FUN_00582c90 / FUN_00582b90 / FUN_005838a0 の本体を全行読んだ。
- **サンプリングのみ（見出し＋抜き取り照合）**: `b118_*`、`reatk_b1_580000*`、`vv103_*`、`vv104_*`、`wv_b13/*`、`ai_process.rs`（合計 約900 pub fn）。いずれもモジュール見出し自体が「下書き（draft）・検証は後段・定数はシーム引数」と明示しており、全数トレースはしていない。分類は見出し宣言＋抜き取り本体に基づく。
- **navigation**: `astar.rs` / `graph.rs` / `path.rs` は全行。`b022_search{,_b,_c,_d}.rs`、`path_handler.rs`、`path_accessors.rs` は見出し＋抜き取り。
- **未照合**: 実際の被弾適用（Actor 本体の Hit/Die 処理、原典は 0x00620000〜0x007a0000 台ブロック側）との照合はしていない。`resolve_hit` はその領域に対する移植側モデルであり、原典本体との突き合わせは本レーン範囲外として明示する。XP 付与も同様に原典本体は戦闘クレート外。

## 件数表

| 分類 | 件数 | 内訳 |
|---|---|---|
| 1. 原典と同じ | 20 | 公式核 17 + 部位/AV 定数表 1 + navigation フィールド層 2 |
| 2. 原典と違う・モック | 14 群 | resolve_hit 一式、爆発減衰、derive_skill_av、from_record 既定値群、projectile 簡易物理、style、AP コスト表、下書き群 5 群（b118 / reatk / vv103+vv104 / wv_b13 / b022）、find_path |
| 3. 原典と違う・実装ミス | 2（+軽微記録 1） | expected_damage 近接コンディション係数ペア、paper_damage の double 定数シーム既定値。軽微記録: vats_hit_chance の原典バグ非再現（数値差なし、3-3） |
| 4. 未実装 | 6 | パーク修正 FUN_00543420 本体、部位別 VATS 命中（to_hit_chance 未使用）、XP 付与、武器摩耗（S-wear）、NavMesh 障害物/ドア閉塞、PathingRequest 本体・経路スムージング |

fo3_combat の pub fn 総数は 955、fo3_navigation は 28。その大半（約900）は下書き群であり、本番公式核は約50関数。件数表は「監査単位（関数または関数群）」で数えた。

---

## 1. 原典と同じ（compact list）

原典本体と定数・演算順序まで一致を確認したもの。

- `crates/fo3_combat/src/damage.rs: arm_usability (L16-40)` — 種別 {0,2,5,6,7,8,9} で左 AV27 を 100 で頭打ち→二値化、右 AV28 は二値化のみ、平均×0.5。その他は右のみ。原典 `decomp/src/f3staging/f3blk_00580000_o2.cpp:24456-24475`（FUN_00582b90）と一致（左だけ頭打ちする非対称性も再現）。
- `crates/fo3_combat/src/damage.rs: skill_factor (L47-49)` — `fDamageSkillBase + fDamageSkillMult * (skill/100)`。原典 FUN_00583cb0 の技能項と同形。
- `crates/fo3_combat/src/damage.rs: condition_factor (L58-80)` — 近接 1/2 = Melee ペア、投擲 10/11 = 1.0、銃器 = Gun ペア。原典 `decomp/src/f3staging/f3blk_00580000_o2.cpp:25046-25076`（FUN_00583a40 の switch）と一致（素手ペア分岐は下記シーム注記付き）。
- `crates/fo3_combat/src/damage.rs: ammo_bonus (L83-85)` — FUN_005838a0: `(cond * GunMult + GunBase) * effect_scale`。原典 `decomp/src/f3staging/f3blk_00580000_o2.cpp:8445` 側宣言および FUN_00583a40 の offset 呼び出し（L25096）と一致。
- `crates/fo3_combat/src/damage.rs: arm_factor (L89-93)` — `fDamageArmConditionBase + fDamageArmConditionMult * usability`。FUN_00583a40 の `FUN_00582b90 * DAT_00f60d50 + DAT_00f60d5c` に対応。
- `crates/fo3_combat/src/damage.rs: paper_damage (L128-227)` — 合成 `((offset + base) * factor + bonus) * finalScale`、base = rating × fDamageWeaponMult、bonus は近接 AV17 / 素手 AV56 に double 定数を加算、factor は種別 ≤2（符号なし比較、-1=0xff は除外）でのみ腕係数、adjustedFactor は種別 !=0 で技能 double チェーン、finalScale は flags&2 かつ種別 0/1/2 かつグローバル条件なしのときのみ。原典 `decomp/src/f3staging/f3blk_00580000_o2.cpp:25026-25108` と構造・順序一致。ただし double 定数群そのものはシーム入力（→ 実装ミス項参照）。
- `crates/fo3_combat/src/damage.rs: round_to_step (L229-236)` / `condition_rate_of_fire_factor (L238-246)` / `condition_jam_factor (L248-256)` — FUN_0047ca30 相当の 0.5 境界丸めと GMST 段階表（範囲外は RoF 1.0 / Jam 0.0）。FUN_00583cb0 の index 算出・FUN_005837c0 / FUN_005836d0 呼び出しと対応。
- `crates/fo3_combat/src/damage.rs: expected_damage (L335-443)` の主部 — 基礎ダメージ×fDamageWeaponMult＋extra、銃器コンディション係数、技能係数、攻撃時間 = RoF 係数×rate ＋ Jam 係数×発射体数×reload、発射体数/時間、count ≤ iMinClipSizeToAddReloadDelay で delay 加算、非プレイヤー時の単発平均ディレイ調整と自動武器バースト係数 `(base+fire)/base`、クリティカル期待項 `multiplier * AV14 * critDamage * 0.01`（flags&2 かつ rate!=0 で rate 割算）、最終 `(critMult * bonus + damage) * count / time`、素手/クリーチャー分岐（fUnarmedDamageMult、fUnarmedNPCDPSMult / fUnarmedCreatureDPSMult）。原典 `decomp/src/f3staging/f3blk_00580000_o2.cpp:30879-30951`（FUN_00583cb0）と一致。例外は近接係数ペア（→ 実装ミス項）。
- `crates/fo3_combat/src/hit.rs: spread_skill_factor (L35-37)` / `head_penalty (L42-52)` — 頭部項は AV25（PerceptionCondition）を `>100 || >0` で二値化する原典の冗長な条件まで再現。原典 `decomp/src/f3staging/f3blk_00580000_o2.cpp:10041-10048`（FUN_00582c90）。
- `crates/fo3_combat/src/hit.rs: gun_spread_deg (L67-119)` — 合成順序: 技能項（整数化して読む）＋コンディション項＋頭部項＋角度項（|drift| × DriftMult × 57.295776 ＋ DriftBase）、×アイアンサイト、×しゃがみ、×（走行 ? 走行係数 : 歩行係数）、[0,1] クランプ後に腕項を加算、IgnoreCrippledLimbs(AV72) で腕項・頭部項を 0、上書き有効かつ使用可否 <1 で NPC 腕ペア上書き。原典 FUN_00582c90 `decomp/src/f3staging/f3blk_00580000_o2.cpp:10031-10085` と一致。
- `crates/fo3_combat/src/hit.rs: vats_hit_chance (L200-...)` の主部 — 爆発近接値 !=0 で 0、投擲経路（射程 ×fVATSThrownWeaponRangeMult 超過で 0、falloff = 1 − max(dist − fVATSGrenadeRangeMin, 0)/gap、技能 = (技能 ×fVATSGrenadeSkillFactor/100 ＋ (1 − fVATSSkillFactor)) × 腕係数、odds = fVATSGrenadeChanceMult × (falloff＋技能) ×100）、銃器経路（angle = (spread ×fVATSSpreadMult ＋ fVATSSpreadUncertainty) ×0.01745329238474369、radius = tan(angle)×距離、area = radius^fVATSDistanceFactor ×π、target_area = bound/3×bound、ratio = min(target_area/area, fVATSRangeSpreadMax)、odds = fVATSHitChanceMult × condition × ratio × ammoChance）、破壊可能/手榴弾目標の ×100 と 0<odds<1 → 1.0、近接は fVATSMeleeMaxDistance 以内で 100、ステルス補正（目標 AV49 Chameleon / 攻撃者 AV48 Invisibility で ×fVATSStealthMult）、上限 fVATSMaxChance、condition の画面割合ブレンド `min(fVATSScreenPercentFactor,1) * damage + (1 − weight)`。原典 FUN_005830a0 `decomp/src/f3staging/f3blk_00580000_o2.cpp:21088-21186` と一致。軽微な順序差は実装ミス項参照。
- `crates/fo3_combat/src/vats.rs: max_action_points (L8-10)` — `fAVDActionPointsBase + fAVDActionPointsMult * Agility` の GMST 形。
- `crates/fo3_combat/src/state.rs: av モジュール定数表 (L16-56)` — AV17 MeleeDamage / AV56 UnarmedDamage / AV45 Unarmed / AV14 CritChance / AV25-30 部位コンディション等、原典呼び出し箇所（FUN_00583a40 の 0x11/0x38/0x2d、FUN_00582b90 の 0x1b/0x1c、FUN_005830a0 の 0x30/0x31）と相互一致。
- `crates/fo3_navigation/src/path_accessors.rs: find_triangle_for_location_water_filter (L28-...)` — 原典本体が定数 true を返すことの転写（引数を捨てる点まで一致）。
- `crates/fo3_navigation/src/path_handler.rs: DetailedActorPathHandlerState` および `crates/fo3_combat/src/explosion.rs: ExplosionState`、`crates/fo3_combat/src/ai_process.rs` のフィールドアクセス層 — 実証済みオフセットでのフィールド読み出しに限れば原典アクセサ本体と一致（ただしこれはレイアウト層のみで、振る舞い本体ではない。下書き群の項も参照）。

---

## 2. 原典と違う・モック

### 2-1. `resolve_hit` 一式（実ヒット解決はモデル合成）
- Rust: `crates/fo3_combat/src/damage.rs: resolve_hit (L489-...)`
- 内容: 紙面ダメージ → クリティカル抽選（確率% = AV14 × CRDT 倍率、乱数 < 確率で crit_damage 加算）→ 部位倍率 → 部位ダメージ蓄積（プレイヤー対象は ×fCombatPlayerLimbDamageMult）→ DR 適用、という合成を自前で組み立てている。モジュール doc 自身が「合成順序のうち部位倍率と DR の前後はモデル側の判断で、原典の最終適用順は未確定」と明記（damage.rs の resolve_hit doc、台帳 S6/S7）。
- 問題: クリティカル合成（S6: 期待値項からのモデル）、部位プール意味論（S7: `max_health * health_percent / 100` は BPTD フィールド説明に基づくモデル）は原典の実ヒット処理本体と照合されていない。原典の実ヒット適用は Actor 処理側（本レーン未照合領域）にあり、この関数は「原典と同じ」とは言えない代用合成である。

### 2-2. `apply_damage_resistance` 単独では原典適用順を再現しない
- Rust: `crates/fo3_combat/src/damage.rs: apply_damage_resistance (L444-447)` — `damage * (1 - min(DR, fMaxArmorRating) / 100)`。
- 式自体は FO3 の DR 形だが、本監査では原典の実ヒット経路における適用位置（部位倍率・クリティカルとの前後、DT 相当の有無）を原典本体で確認できていない。resolve_hit 内での使用順序は 2-1 のモデル判断に依存する。単体関数として「原典と同じ」には分類しない。

### 2-3. 爆発減衰は線形モデル（S11）
- Rust: `crates/fo3_combat/src/explosion.rs: falloff (L23-31)`、`explosion_at (L34-43)`
- 内容: `1.0 - distance / radius` の線形減衰を damage / force / radiation(field_44) の全てに一律適用。モジュール doc 自身が「減衰形状は原典バイナリから未抽出のため線形モデル (seam S-expl-falloff)」と明記。原典の爆発減衰曲線は未抽出であり、これはモックである。

### 2-4. `derive_skill_av` は代用表（S2）
- Rust: `crates/fo3_combat/src/state.rs: derive_skill_av (L178-...)`
- 内容: 原典は武器オブジェクト +0x15c の保持値（FUN_0073b220 が返す）をそのまま使うが、移植は「アニメ種別＋弾薬 Speed >= 10.0 またはビーム系発射体なら Energy Weapons」という推定表で代用。エネルギー武器判定の閾値 10.0 に原典根拠はない。台帳 S2 自認の代用。

### 2-5. `WeaponAttack::from_record` の既定値群
- Rust: `crates/fo3_combat/src/state.rs: from_record (L139-176)`
- 内容: `projectiles_per_shot: 1` 固定（ショットガン等の複数発射体が落ちる）、`flags: 0` 固定（paper_damage の finalScale 条件 flags&2 が実レコード経路では永遠に成立しない）、`is_current_weapon: false` 固定（種別 0 の現在武器判定が常に「非現在武器」になり、原典のポインタ同一性判定 `weapon != DAT_01071694`（`decomp/src/f3staging/f3blk_00580000_o2.cpp:25060`）と違う分岐に入る）、`effect_scale: None` 固定（FUN_005838a0 の offset が実経路で常に 0）、`rating: rec.damage`（GetRating() の代用と doc 自認）、`ammo_bonus_field = AMMO Speed`（S1 の代用）。実データ経路では紙面ダメージが原典と系統的にずれる。

### 2-6. projectile の簡易物理（原典本体未照合）
- Rust: `crates/fo3_combat/src/projectile.rs: flight_time (L11-)`、`drop (L22-)`、`within_range (L31-)`、`is_beam (L38-)`
- 内容: `drop = 0.5 * gravity * t^2` の教科書式、射程超過で消滅という規則、ビーム判定 `projectile_type == 4 || speed <= 0`（doc 自身が「fo3_esm 側の種別注記 (3: Beam) との差異は Phase 10 で再確認」と書く内部矛盾を含む）。原典の発射体更新本体（f3blk_007c0000 台、wv_b13 が下書きで追っている領域）とは照合されていない。

### 2-7. CSTY 取り出し（S12）
- Rust: `crates/fo3_combat/src/style.rs: chance_roll (L50-)`、`mult_in_range (L55-)`
- 内容: CSTY バイト列と行動名の対応は「レイアウト水準」と doc 自認（S-csty-semantics）。確率バイトを百分率として直接抽選する意味論は原典の戦闘スタイル決定本体と照合されていない。

### 2-8. VATS AP コスト表（原典本体未照合）
- Rust: `crates/fo3_combat/src/vats.rs: attack_ap_cost (L18-)`、`class_ap_cost (L26-)`、`power_attack_ap_cost (L41-)`
- 内容: DNAM @68 の値を優先し 0 なら種別クラス GMST へフォールバック、という規則と実測値（10mm ピストル 17 等）は Fallout3.esm 実測ベースであり、本監査では原典の AP 消費本体（VATS 実行側）と照合していない。「実測値が合う」ことと「原典の計算と同じ」ことは別であり、同じには分類しない。

### 2-9. 下書き群（b118 / reatk / vv103+vv104 / wv_b13 / ai_process 本体部）
- Rust: `crates/fo3_combat/src/b118_formulas_a.rs`、`b118_formulas_c.rs`、`b118_state_b.rs`、`b118_state_d.rs`、`reatk_b1_580000{,a,b,c,d}/`、`vv103_*.rs`、`vv104_apply_mesh.rs`、`wv_b13/`（52 ファイル）、`ai_process.rs`（6115 行）
- 内容: 各モジュール見出しが「下書き段階であり検証は後段」「未特定の定数は名前つきシーム引数として分離」と明示。原典トレースの計算順序は写しているが、原典のグローバル定数・callee は呼び出し側が渡すシーム値に置き換わっており、単体では原典の数値を返さない。`wv_b13` は呼び出しを `Log` への文字列記録で代用するイベント列モデル。`vv103_build` 等は FaceGen 組み立てであり戦闘公式ではない。これらは本番戦闘解決に接続された実装ではなく、検証未完了の下書き＝モック扱いとする（フィールドアクセス層として実証済みの部分のみ 1. に計上）。

### 2-10. navigation `find_path` は重心 A* の独自実装
- Rust: `crates/fo3_navigation/src/astar.rs: find_path (L32-...)`、`graph.rs: NavGraph / add_navmesh`、`path.rs: NavPath`
- 内容: 三角形重心間のユークリッド距離を辺コスト・ヒューリスティクスとする教科書的 A*。経路点は三角形重心の列であり、原典の経路探索が持つ要素——辺ポータルを通るスムージング（funnel）、優先経路・ドア閉塞・水中等のコスト係数、PathingRequest の非同期要求処理——が一切ない。原典側の対応物は `decomp/src/fallout_shared/pathfinding/navmesh_util.cpp:1-4314`（NavMesh の三角形探索・高さ・障害物群 100 関数）および `decomp/src/fallout_shared/pathfinding/pathingrequest_types_PathingRequest.h:1-221` の要求構造であり、重心 A* はその代用である。

### 2-11. navigation 下書き群（b022_search*）
- Rust: `crates/fo3_navigation/src/b022_search.rs`、`b022_search_b.rs`、`b022_search_c.rs`、`b022_search_d.rs`
- 内容: 見出し自体が「経路探索まわりの下書き」「未モデル化の呼び出し先は名前つきシーム（クロージャ引数）」。AStarTable / astar_insert / pov_search / expand_neighbors は計算トレースの写しだが、プローブ・調整はクロージャ供給であり単体では原典の探索として動作しない。2-9 と同じく下書き＝モック扱い。

---

## 3. 原典と違う・実装ミス

### 3-1. `expected_damage` の近接コンディション係数ペアが原典と違う（要修正）
- Rust: `crates/fo3_combat/src/damage.rs: expected_damage (L362-366)` — 種別 1/2 で `fDamageMeleeWeapCondMult / fDamageMeleeWeapCondBase` を使用。
- 原典: FUN_00583cb0 の種別 1/2 は `damage = (*DAT_00f5fbf4 * input + *DAT_00f5fbe8) * damage`（`decomp/src/f3staging/f3blk_00580000_o2.cpp:30895-30897`）。
- 問題: ポインタ対 (f5fbe8, f5fbf4) は FUN_00583a40 では種別 -1/0（素手系）のコンディション係数ペアとして使われる対であり（同ファイル L25060-25064）、移植自身も paper_damage 側ではこの対を `unarmed_cond_base / unarmed_cond_mult`（呼び出し側供給の素手ペア）として扱っている。同じ GMST 対が「素手ペア」と「近接ペア」の両方であることはあり得ず、expected_damage 側の近接ペア選択か paper_damage 側の素手ペア同定のどちらかが誤り。少なくとも expected_damage の現行選択は原典ポインタと一致しない。DPS 表示・AI 評価の近接武器数値が系統的にずれる。

### 3-2. `paper_damage` の double 定数群が未抽出の既定値で動く
- Rust: `crates/fo3_combat/src/damage.rs: PaperDamageInput (bonus_add / skill_scale / default_skill / final_scale_value)`、テスト既定は skill_scale = 0.01、bonus_add = 0.0（damage.rs テスト L 部の paper_input）。
- 原典: 対応する値は exe 固定定数 `DAT_00dc8028`（adjustedFactor の技能係数）、`DAT_00db38b0`（bonus 加算）、`DAT_00dc0bc8`（owner 無し時の技能）、`DAT_01090bac`（finalScale）（`decomp/src/f3staging/f3blk_00580000_o2.cpp:25056, 25084-25107`）。
- 問題: SEAMS.md も「紙面ダメージの double 定数群（skill_scale=0.01、bonus_add=0.0 等）は原典 exe から未抽出。fo3_combat 側の台帳済み既定値を使用」と認めている。0.01 / 0.0 が原典定数と一致する保証はなく、特に bonus_add = 0.0 は原典が double 定数を加算する項を丸ごと落とす可能性がある。式の形は正しいが、数値が原典と違う疑いが濃いまま出荷経路に入っている。分類は「定数未確定のまま既定値で計算している」実装ミスとする。

### 3-3. `vats_hit_chance` の target_area 縮小の適用条件（軽微）
- Rust: `crates/fo3_combat/src/hit.rs: vats_hit_chance` 銃器経路 — `if radius * 2.0 < bound` の縮小と destructible 乗算は thrown でない場合の else 内にある。
- 原典: FUN_005830a0 も同構造（`decomp/src/f3staging/f3blk_00580000_o2.cpp:21140-21146`）であり実質一致だが、Rust は destructible 判定を `t.destructible && !t.is_actor` で先行計算し、原典は `target->Destructible() && !target->IsActor()` を odds 計算前に一度だけ評価する点は同じ。差異として残るのは、原典が `target` NULL の場合に `target->IsThrown()` で無条件デリファレンスする（原典バグ）箇所を Rust が安全側に倒している点のみで、これは数値差ではない。よって本項は「実装ミス」ではなく原典バグの非再現として記録するに留める（分類件数には 3 件目の軽微項として挙げたが、実害のある数値ミスは 3-1 と 3-2 の 2 件である）。

---

## 4. 未実装

### 4-1. パーク/効果修正 FUN_00543420 本体（S4）
- 原典: FUN_00583a40 / FUN_00583cb0 の双方が `FUN_00543420(0, actor, weapon, actor, &damage)` を呼ぶ（`decomp/src/f3staging/f3blk_00580000_o2.cpp:30908`、および FUN_005843d0 経由 L7574）。
- Rust: `crates/fo3_combat/src/damage.rs: WeaponDamagePerkHook` は呼び出し位置と引数だけのフック型で、本体は未実装（apply_perks 時に呼び出し側フックが無ければ何も起きない）。paper_damage 側にはフック自体も無い。パークによるダメージ修正は戦闘数値に直接効く未実装項目。

### 4-2. 部位別 VATS 命中補正
- Rust: `crates/fo3_combat/src/state.rs: BodyPartTarget.to_hit_chance` は保持されるだけで、`vats_hit_chance`（hit.rs）は部位引数を取らず一切使わない。部位ごとの命中率差は VATS の中核仕様であり、未接続＝未実装。

### 4-3. XP 付与
- 原典: プレイヤーへの XP 付与は `RewardXP` 経路（`decomp/src/f3staging/f3blk_00620000_o2.cpp:34363, 34406`）。
- Rust: fo3_combat 全体に XP / 経験値のコードが存在しない（grep 実測 0 件）。キル XP の基礎量・難易度係数の計算も無い。

### 4-4. 武器・防具の摩耗（S8）
- 台帳 S8 自認: 摩耗率は GMST 値のみ確定で単位未確定。`crates/fo3_combat/src/settings.rs` に fDamageToWeapon* / fDamageToArmorPercentage の値はあるが、それを適用する摩耗計算関数はクレート内に無い。被弾・発射に伴うコンディション減少は未実装。

### 4-5. NavMesh の障害物・ドア閉塞・三角形探索群
- 原典: `decomp/src/fallout_shared/pathfinding/navmesh_util.cpp` の `NavMesh::AddDoorObstacle`、`GetClosedDoorInfo`、`FindHeightOnTriangle`（同ファイル L9-L110 ほか、計 100 関数 / 4314 行）、`NavMeshObstacleManager`（`decomp/src/fallout_shared/pathfinding/navmeshobstaclemanager_o2_variant.cpp:1-41`）。
- Rust: fo3_navigation にドア閉塞・障害物・高さ取得・三角形内包判定の実装は無い。`graph.rs` は頂点/三角形/外部接続の保持のみで、閉じたドアのある三角形をコストから外す仕組み自体が存在しない。

### 4-6. PathingRequest 本体と経路の平滑化
- 原典: `decomp/src/fallout_shared/pathfinding/pathingrequest_types_PathingRequest.h:1-221`（PathingRequest / PathingActorData / 回避ノード等）、`decomp/src/fallout_shared/pathfinding/PathingLocation.h:1-41`。
- Rust: 要求キューイング、回避、到達後の経路平滑化（直線化）の実装は無い。b022_search_b の pov_search は下書き（2-11）であり本番接続されていない。

---

## 総括（本レーンの最悪クラスタ）

1. **実ヒット解決が丸ごとモデル**: 紙面/期待ダメージの公式核は原典トレースと一致するが、実際に HP を減らす `resolve_hit`（クリティカル抽選・部位プール・DR 順序）は原典本体未照合の自前合成（S6/S7）。「公式が合っている」ことと「戦闘が合っている」ことは別。
2. **定数の未抽出が公式核の内部に残る**: paper_damage の double 定数群（3-2）と expected_damage の近接係数ペア取り違え（3-1）。どちらも全武器の数値に系統的に効く。
3. **量の大半は下書き**: pub fn 955 件中約 900 件が「検証は後段」のシーム付き下書き（b118/reatk/vv103/vv104/wv_b13/ai_process）で、本番公式は約 50 関数しかない。クレートの見かけの被覆率は実態を表していない。
4. **navigation は原典探索の代用**: 本番 `find_path` は重心 A* で、ドア閉塞・障害物・スムージング・PathingRequest は未実装。原典トレース側（b022）は下書き止まり。

---

# 06 — fo3_physics 監査（物理：衝突・キャラクタコントローラ・ラグドール・Havok ブリッジ）

- 監査対象: `crates/fo3_physics/`（PC-local snapshot、全 62,631 行、約130ファイル）
- 正典: `decomp/src/havok/`, `decomp/src/bshavok/`, `decomp/src/fallout_shared/havok/`, `decomp/src/f3staging/` の bhk* クラス、`decomp/src/fallout/`
- 分類: 1. 原典と同じ / 2. 原典と違う・モック / 3. 原典と違う・実装ミス / 4. 未実装

## 設計判断の注記（重要）

オーナー決定（2026-12-05）により、物理の正規設計は「Rapier3D コア + Havok 一致パラメータ／式 + Rapier で再現できない箇所の薄い原典式レイヤー」である。したがって**ソルバが Rapier であること自体はモック判定にしない**。判定対象は、原典のパラメータ・式・ふるまい（重力、コントローラの段差／登坂、カプセル寸法、衝突フィルタ、ラグドール骨剛体、浮力等）が実際に持ち込まれて一致しているか、近似・代用（モック）か、乖離（実装ミス）か、欠落（未実装）かである。

## カバレッジ

- **ふるまい側は全数**: `rapier/{world,character,adapter,ragdoll}.rs`、`world_core.rs`（3,012行、設定・重力・台帳部）、`collision_layers.rs`、`character_controller.rs`、`traits.rs`、`bhk_rigid.rs` を精読した。
- **データ側は全数（変換経路）**: NIF 抽出型 `fo3_nif::collision::{CollisionShape, RigidBodyData}` の全バリアントと adapter 変換をフィールド単位で照合した。抽出そのもの（fo3_nif 側）は他レーン担当。
- **転写層は部分（標本照合）**: `b020`〜`b082`、`wb*`、`nb*`、`physics_*`、`geometry_mesh.rs`、`mopp/` 等の Havok 内部転写モジュール群（全体の約8割の行数）は、本番バックエンド（Rapier）から呼ばれていない独立した純関数群であり、全数照合はしていない。標本としてグループフィルタを原典本体と完全照合した（下記「同じ」#2）。残りの転写モジュールは未検証であり、「同じ」とは数えない。
- 浮力: Havok 正典側に浮力アクションの実装は見つからず（`decomp/src/havok/physics/` 全域に buoy 系ファイルなし）、本クレートにも無い。水・浮力は原典でも Havok ではなくゲーム側（アクター状態）の領分とみられ、本レーンでは未実装に数えない。

## 件数表

| 分類 | 件数 |
|---|---|
| 1. 原典と同じ | 7 |
| 2. 原典と違う・モック | 9 |
| 3. 原典と違う・実装ミス | 2 |
| 4. 未実装 | 6 |
| 合計（監査項目） | 24 |

## 原典と同じ（コンパクト一覧）

1. **ワールド設定の既定値（データ側）** — `crates/fo3_physics/src/world_core.rs: WorldSettings::default (L127-161)` の全項目（broadPhaseQuerySize 0x400、TOI キュー 250、maximumConstraintViolation FLT_MAX、collisionTolerance 0.1、expectedMaximumLinearVelocity 200.0、expectedMinimumStepDeltaTime 0.033333335、solverTau 0.6、solverDamp 1.0、solverIterations 4、solverMicrosteps 1、snap 閾値 0.524/0.698、toiPenetrationThreshold 0.02、toiCollisionResponseRotateNormal 0.2、deactivationReferenceDistance 0.01、solverDeactivationClass 20、bounds ±500、contactPointGeneration 2 等）が原典 `hkpWorldCinfo` コンストラクタと一致。原典: `decomp/src/f3staging/f3blk_00900000_o2.cpp:11661-11700`。※ただし Rapier へは未適用（モック #9）。
2. **グループフィルタ判定（転写層）** — `crates/fo3_physics/src/b050_group_filter.rs: should_collide (L25-40)`。同一グループ時のサブグループ相互包含チェック（`>>5` と `0x3e0`）とレイヤマスク表引きが原典と一字一句一致。原典: `decomp/src/havok/physics/collide/filter/group/hkpgroupfilter.cpp:101-118`。
3. **形状変換（データ側）** — `crates/fo3_physics/src/rapier/adapter.rs: collision_shape_to_rapier (L20-137)`。Box（half_extents＋center オフセット）、Sphere（radius＋center）、Capsule（p1/p2/radius）、ConvexHull（頂点群）、TriMesh（頂点＋インデックス）を NIF/bhk データの値そのまま変換し、寸法の発明はない。例外はモック #8（クランプ）と実装ミス #2（Compound 混在時の欠落）。
4. **剛体パラメータの受け渡しと質量 0 = FIXED 規則** — `crates/fo3_physics/src/rapier/adapter.rs: rigid_body_data_to_rapier (L189-235)`。mass/friction/restitution/linear_damping/angular_damping/translation/rotation をそのまま builder へ渡し、質量ちょうど 0.0 を fixed とする判定は転写層のロード後修正と一致。転写側: `crates/fo3_physics/src/bhk_rigid.rs: apply_rigid_body_post_load_fixups (L297-319)`（質量 0 かつ計算質量 0 でモーション種別を 7=FIXED へ強制、maxLinearVelocity 1000 クランプ）。
5. **地形コリジョン生成** — `crates/fo3_physics/src/rapier/world.rs: add_land_collision (L397-...)`。LAND の 33×33 標高・実寸 4096.0（ステップ 128.0）から静的 TriMesh を生成する寸法は ESM 側定数どおりで発明なし。
6. **キャラクタ問い合わせフィルタの Trigger 除外** — `crates/fo3_physics/src/rapier/character.rs: character_query_filter (L148-...)`。Trigger / AcousticSpace を固体として扱わず検知専用とする扱いは、原典の bhkSimpleShapePhantom（接触応答を持たないファントム）の意味論と一致。
7. **地上移動のサーフェスフレーム式（式構造）** — `crates/fo3_physics/src/rapier/character.rs: calculate_character_movement (L59-...)`。接地面法線を第3軸とするフレームへ現在速度・希望速度を写し、差分へゲインを適用して上限で切り詰め、ワールドへ戻す計算構造、および前方×上方の長さ二乗 < 1.192092896e-07（HK_REAL_EPSILON）で無書き込み return するガードは原典キャラクタステート式の形。※ゲインと上限の**値**はモック #3。

## 原典と違う・モック

### M1. 衝突レイヤーフィルタの 5 グループ圧縮
- Rust: `crates/fo3_physics/src/collision_layers.rs: layer_to_interaction_groups (L21-...)`。Fallout3Layer 全種を GROUP_1〜5 の 5 グループへ圧縮し、ペア表を手書きしている。
- 原典は hkpGroupFilter の仕組み（フィルタ情報＝グループ／サブグループ／レイヤの合成値＋32レイヤ分の許可マスク表）で判定する（転写層 `b050_group_filter.rs` はその本体を正しく転写しているのに、本番経路では使われていない）。ゲーム側がマスク表へ書き込む初期値の表は未同定であり、5グループ表は原典の表ではない（ファイル冒頭のシーム記述自身が「移植側の近似であり原典の表ではない」と明記）。
- 原典: `decomp/src/havok/physics/collide/filter/group/hkpgroupfilter.cpp:101-118`。

### M2. キャラクタカプセルの初期寸法 44.0 / 20.0（全高 128）
- Rust: `crates/fo3_physics/src/rapier/character.rs: RapierCharacterController::new (L178-179)`（`half_height = 44.0`, `radius = 20.0`）。
- 原典 bhkCharacterController は単一の bhkCapsuleShape を所有し、半径変更は全高不変（原典: `decomp/src/f3staging/f3blk_008e0000_o2.cpp` の f3m_008ea020、CAPSULE-CANON-REPORT §1）という構造までは同定済みだが、**生成時の初期値（全高・半径）は原典生成関数が decomp 写しに未再構成で同定できていない**。現行値は根拠のない現行値であり、形態スケールを掛ける `resize_to_scale` もこの未同定の基準寸法を土台にする。台帳 S19-8。

### M3. 移動ゲイン 1.0 / 最大速度変化 500.0
- Rust: `crates/fo3_physics/src/rapier/character.rs: CHARACTER_MOVEMENT_GAIN / CHARACTER_MAX_VELOCITY_DELTA (L21/L32)`。
- 両値とも「原典の地上状態が渡す値」とされた出典が再調査でも同定できていない未同定値（doc 自身がシームと明記）。式（同じ #7）にこの代用値が入るため、加速のふるまいは原典と一致が証明されていない。

### M4. KCC オフセット 0.1 と接地再判定キャスト 0.2
- Rust: `crates/fo3_physics/src/rapier/character.rs: new (L187)` の `kcc.offset = CharacterLength::Absolute(0.1)` と、`step_move (L319)` の接地再判定キャスト距離 0.2（= offset×2）。
- いずれも Rapier 側の接触余裕／移植側補正であり、原典 hkpCharacterProxy 側の対応値・対応機構は同定できていない（doc 自身がシームと明記）。

### M5. オートステップ 28.0 / min_width 1.0
- Rust: `crates/fo3_physics/src/rapier/character.rs: new (L190-194)` の `CharacterAutostep { max_height: 28.0, min_width: 1.0 }`。
- 「ドア敷居や階段を幼児スケールでも越えられるよう」という移植側の都合で決めた値で、原典コントローラの段差処理（原典はファントムの拘束解決で段差を処理する）に対応する原典値は提示されていない。台帳 A11（KCC の段差・斜面パラメータ）の一部。

### M6. 登坂・滑落角の無効化（90° / 90°、snap_to_ground = None）
- Rust: `crates/fo3_physics/src/rapier/character.rs: new (L199-202)`。
- 原典 hkpCharacterProxy には maxSlopeCos による表面分類が実在する（鉛直成分が 0.01 超かつ maxSlopeCos 未満の面を拘束として分類する処理、原典: `decomp/src/havok/physics/utilities/charactercontrol/characterproxy/hkpcharacterproxy.cpp:3353-3356`）。移植側 doc は「原典に登坂限界と滑落開始の対は存在しない」と書くが、それは Rapier の角度ペア形式が無いという意味でしかなく、斜面の分類機構そのものは原典に存在する。それを直角へ置いて無効化しているため、壁面・急斜面のふるまいは原典と違う。台帳 A11。

### M7. ラグドール構築の代用（関節間カプセル＋シームパラメータ）
- Rust: `crates/fo3_physics/src/rapier/ragdoll.rs: spawn_ragdoll (L104-...)`。剛体はボーンごと、カプセル区間は「親関節→自関節」の幾何から導出し、半径は呼び出し側供給、質量はカプセル体積×密度（`ColliderBuilder::density`、L167）で決める。
- 原典のラグドール剛体はスケルトン NIF 内の bhkRigidBody＋bhkCapsuleShape（実データ：`characters\_male\skeleton.nif` に bhkCapsuleShape 18件＝bhkRigidBody 18件、CAPSULE-CANON-REPORT §2 で実測）として**出荷データに実在する**のに、本構築はそのデータを使わず骨格幾何から形を作り直している。半径・密度・減衰の実値は呼び出し側のシーム定数（fo3_engine 側 SEAM_CAPSULE_RADIUS 7.0 / SEAM_DENSITY 0.01 / SEAM_LINEAR_DAMPING 0.1 / SEAM_ANGULAR_DAMPING 0.5、台帳 S18R-1）であり原典値ではない。
- 原典: `decomp/src/f3staging/f3blk_008e0000_o2.cpp`（bhkCapsuleShape を持つ bhkRagdollController 系）、セットアップ FUN_008e7d40。

### M8. 形状寸法の `.max(0.001)` クランプ
- Rust: `crates/fo3_physics/src/rapier/adapter.rs: collision_shape_to_rapier (L27-29, L39, L51)` ほか。
- Rapier が零寸法形状を受け付けないための移植側ガード。原典 Havok は零寸法の bhk 形状をデータとして保持しうるため、零寸法形状のふるまいは原典と一致しない（doc 自身がシームと明記）。影響範囲は零寸法データを持つ形状のみ。

### M9. WorldSettings が台帳止まりでソルバへ未適用
- Rust: `crates/fo3_physics/src/rapier/world.rs: RapierPhysicsWorld::new (L93)` は `IntegrationParameters::default()` を使い、`step (L121)` では dt だけを差し替える。同じ #1 で原典どおりに保持された solverTau 0.6 / solverDamp 1.0 / solverIterations 4 / collisionTolerance 0.1 / deactivation 系の値は Rapier の統合パラメータへ一切写像されず、実際のソルバふるまいは Rapier 既定値で決まる。
- 設計判断（2026-12-05）の「Havok 一致パラメータを載せる」部分が、重力以外では配線されていない。

## 原典と違う・実装ミス

### B1. 重力の換算係数が原典の 10 倍（-685.906 vs 原典換算 -68.5906）
- Rust: `crates/fo3_physics/src/world_core.rs: gravity_in_game_units (L1033-1039)` が `HAVOK_TO_GAME_SCALE = 69.99040126800537` を使い、`crates/fo3_physics/src/rapier/world.rs: WORLD_GRAVITY_Z (L25)` も -685.906。テスト（world_core.rs L2853-2856）も -685.906 を期待値として固定している。
- しかし原典 exe の Havok→Gamebryo ベクトル変換は全箇所で **6.999040126800537** であり（原典: `decomp/src/f3staging/f3blk_004a0000_o2.cpp:46943` の FUN_00432ce0、`decomp/src/f3staging/f3blk_00420000_o2.cpp:2526-2528` ほか多数）、69.99 倍の換算は原典の変換箇所に存在しない。生成情報の重力 (0, -9.8, 0)（原典: `decomp/src/f3staging/f3blk_00900000_o2.cpp:11664`）を原典係数で換算すれば **-68.5906** になる。
- 決定的なのは移植側自身の doc が「6.999040126800537 を適用した -9.8 × 6.999040126800537 = -68.5906 を使う」と書き（world.rs L21-24、world_core.rs の同関数 doc）、プロジェクトの原典同定レポート（CAPSULE-CANON-REPORT §4）も「WORLD_GRAVITY_Z = -68.5906、原典同定済み」と記録しているのに、コードの定数だけがその 10 倍になっている点である。doc・レポート・原典の三者が一致し、コードだけが外れている。落下加速度が原典の 10 倍になる実装ミス。

### B2. Compound 形状で TriMesh とプリミティブが混在するとプリミティブが無言で欠落
- Rust: `crates/fo3_physics/src/rapier/adapter.rs: collision_shape_to_rapier (L115-119)` の `(Some(tm), false)` 分岐。Compound 内に TriMesh と Box/Sphere 等のプリミティブが混在する場合、コメントでは「プリミティブの頂点をメッシュ化して TriMesh に合流」と書かれているが、実際のコードは合流処理を一切せず `Some(tm)` だけを返し、`other_parts` に集めたプリミティブ形状を破棄する。
- 原典の bhkListShape / bhkTransformShape 系の複合形状は全子形状が衝突対象になる。該当データを持つ配置物は、箱・球部分の当たり判定が丸ごと消える。

## 未実装

### U1. ラグドール関節の角度制限（swing / twist）
- Rust: `crates/fo3_physics/src/rapier/ragdoll.rs: spawn_ragdoll (L189-...)` は `SphericalJointBuilder` のみで、制限角を一切付けていない（モジュール doc 自身が「シーム S18R-2、未実装」と明記）。
- 原典は hkpRagdollConstraintData がスイング／ツイスト制限を持つ（原典: `decomp/src/havok/physics/dynamics/constraint/bilateral/ragdoll/hkpragdollconstraintdata.cpp` 全体）。コントローラ ctor FUN_008e83f0 の調整定数 1.04719758f（= π/3）が制限角の候補として棚卸し済みだが未証明のため未実装のまま。結果として死体の関節は原典より自由に曲がる。

### U2. ラグドールのブレンド（アニメーション→物理の引き渡し補間）
- 本クレートの `spawn_ragdoll` は即時に剛体を生成するのみで、ブレンドに相当する API が無い。
- 原典にはブレンド専用関数 FUN_008e6d70 があり、呼び出し側から実行される（原典: `decomp/src/fallout/ai/actor_o2_variant.cpp:654,717`）。台帳 S18R-3。移植側は死亡アニメーション完了後に即時引き渡し（ブレンド区間なし）。

### U3. bhkConstraint（ヒンジ／リミテッドヒンジ／ラグドール拘束）のジョイント変換
- adapter（`rigid_body_data_to_rapier`）は剛体と形状しか変換せず、NIF の拘束データを Rapier のジョイントへ変換する経路が無い。`world_core.rs` 側には HingeConstraintData 等の台帳構造（L510、register_constraint L2218 等）はあるが、バックエンドのシミュレーションには接続されていない。
- 原典: `decomp/src/f3staging/f3blk_00920000_o2.cpp:2825-2837`（bhkHingeConstraint）、`decomp/src/havok/physics/dynamics/constraint/bilateral/limitedhinge/hkplimitedhingeconstraintdata.cpp`、`decomp/src/havok/physics/dynamics/constraint/bilateral/ragdoll/hkpragdollconstraintdata.cpp`。

### U4. bhkCharacterController 本体／キャラクタステートマシン
- Rust: `crates/fo3_physics/src/character_controller.rs`（全 26 行）は「定数 192 を返す仮想メンバ」だけが証明済みという空の状態クラス `BhkCharacterControllerState` のみ。本クレートの実コントローラは Rapier KCC のラッパ（rapier/character.rs）であり、原典のステートマシン（OnGround / InAir 等の状態遷移と各状態の process）は移植されていない。
- 原典: `decomp/src/havok/physics/utilities/charactercontrol/statemachine/hkpcharactercontext.cpp`、`decomp/src/havok/physics/utilities/charactercontrol/characterproxy/hkpcharacterproxy.cpp`（ファントム拘束解決による移動本体）。

### U5. ファントム／トリガーの重なり検知
- Rust: Trigger / AcousticSpace レイヤーのコライダーは通常の Rapier コライダーとして登録されるだけで、`.sensor` 指定も衝突イベントの購読も本クレートに存在しない（`RapierPhysicsWorld::step` はイベントハンドラとして `&()` を渡している、world.rs の step 実装）。したがって「トリガー体積に入った」こと自体を物理層が通知する経路が無い。
- 原典は hkpSimpleShapePhantom 系のファントムが重なりペアを保持しリスナーへ通知する（原典: `decomp/src/havok/physics/dynamics/phantom/hkpphantom.cpp`、`decomp/src/havok/physics/collide/shape/misc/phantomcallback/hkpphantomcallbackshape.cpp`）。world_core 側にも overlap_pairs 台帳はあるがバックエンドと未接続。

### U6. CCD / TOI（高速移動体のすり抜け防止）
- Rust: adapter はどの剛体にも `.ccd_enabled(true)` を設定しておらず（クレート全域に ccd_enabled の使用なし）、`RapierPhysicsWorld` は CCDSolver を保持するだけで剛体側が有効化されていないため、弾丸等の高速小物体は TOI 解決なしにすり抜けうる。
- 原典のワールドは連続シミュレーションと TOI 処理を前提に設定される（WorldSettings の TOI 系項目、原典: `decomp/src/havok/physics/dynamics/world/simulation/continuous/hkpcontinuoussimulation.cpp`、`decomp/src/f3staging/f3blk_00900000_o2.cpp:11661-11700` の cinfo 既定値）。

---

# 07 fo3_render + fo3_nif 監査 (2026-12-24)

対象: `crates/fo3_render/` (src 約 71 ファイル) + `crates/fo3_nif/` (src 19 ファイル)、PC ローカルスナップショット (HEAD fc16db6 + 未コミット変更)。
正典: `~/workspace/openfallout3/decomp/` (gamebryo2.2 corelibs / bsshader / bsmain / fallout_shared/facegen)。
現代化除外: wgpu バックエンド自体は相違に数えない。判定対象は走査/カリング、マテリアル/照明式、imagespace/HDR/bloom、シェーダ選択、alpha/blend、NIF ブロック解析、KF 評価。
照合方式: 中核経路 (file.rs ディスパッチ、traversal、shader.wgsl、post.rs、lighting.rs、animation.rs) を原典・SEAMS.md の Step 18D 台帳と読み比べ。fo3_render 内の大型「原典写し」モジュール群 (controller_manager.rs 1,501 行 / controller_sequence.rs 2,685 行 / geom_morpher.rs 1,442 行 / shadow_scene.rs 3,337 行 / image_space_manager.rs 2,235 行) は **fo3_game の実行経路から一切参照されていない** (lib.rs の re-export のみ) ことを grep で確認した。これらは「写しは存在するが製品のふるまいには存在しない」ため、本節では配線済み経路の判定を優先し、未配線写しは個別にその旨を明記する。

## カバレッジ

- NIF ブロック: `crates/fo3_nif/src/file.rs` のディスパッチで型付きパースされるのは **108 種** (文字列リテラル数え上げ)。残りは全て `NifBlock::Unknown` (生バイト保持のみ、内容は解釈されない) に落ちる (`crates/fo3_nif/src/blocks/mod.rs: NifBlock::Unknown (L228-231)`)。
- 分母 (実測): 出荷 `Fallout - Meshes.bsa` の全 14,167 ファイル中 Gamebryo 形式 13,750 件のヘッダブロック型テーブルを全数センサスした結果、出現するブロック型は **150 種**。そのうち型付きパースされるのは **103 種**、**47 種が Unknown 落ち** (内訳は U6)。niftools nif.xml 上の FO3 有効型 396 種は他タイトル専用型を含むため分母には使わない。なお NiBSplineCompTransformInterpolator 等 5 種はパース対応だが Meshes BSA 内のヘッダ表には現れなかった (KF は別経路/他 BSA 側)。
- レンダリング: シーン構築/走査、単一 WGSL ライティング、ポストチェーン、パーティクル変換、顔 (FaceGen/TRI/EGT)、草・LOD・影の周辺まで。menu_tile / ui_xml は UI レーン (09) と重なるため本節では数えない。

## 件数表

| 分類 | 件数 |
|---|---|
| 原典と同じ | 12 |
| 原典と違う・モック | 3 |
| 原典と違う・実装ミス | 8 |
| 未実装 | 11 (うち U6 は未パースブロック 47 種のクラスタ) |

NIF ブロックカバレッジ: 出荷データ出現 150 種中 103 種を型付きパース (68.7%)、47 種が Unknown。

## 原典と同じ (compact)

- NiAlphaProperty ブレンド係数表とブレンド状態構築: 係数番号→係数の対応が原典 `NiAlphaProperty::GetAlphaBlendFuncName` 系と一致し回帰テストで固定。`crates/fo3_render/src/blend.rs: alpha_function_factor (L43-59)`, `blend_state_from_alpha (L67-)`。正典: `decomp/src/gamebryo2.2/corelibs/nimain/nialphaproperty.cpp`。
- アルファテスト関数表 (TEST_LESS/EQUAL/... の 8 種判定): `crates/fo3_render/src/shader.wgsl: fs_main (L138-160)`。
- 透明メッシュの後方→前方ソート (alpha_sort 対象のみ、占有スロット内での安定ソート): NiAlphaAccumulator の並べ替えに相当。`crates/fo3_render/src/scene/mod.rs (L520-556)`。正典: `decomp/src/gamebryo2.2/corelibs/nimain/nialphaaccumulator.cpp:1-899`。
- ティント式と適用位置 (HDR 空間・ブルーム加算後、目標 = NTSC 輝度 × Tint.rgb): 実シェーダ ISHDRBLENDINSHADERCIN / ISCinematic の命令列と一致 (S18D-2 解消済み)。`crates/fo3_render/src/post.rs: COMPOSITE_FS (L296-311)`。正典側対応: `decomp/src/bsshader/imagespaceeffect.cpp:1-374` の Cinematic 効果。
- テクスチャ sRGB 経路の対称化 (色データは Bc*/Rgba8 の sRGB 形式、法線は Unorm): S18D-5 解消済み。`crates/fo3_render/src/texture.rs: GpuTexture::from_dds_bytes`、判定規則は Meshes BSA 全数センサス (99.96%) 準拠で残差 11 件を明記。`crates/fo3_render/src/texture.rs (L14-30)`。
- IMAD の保持規則 (duration は寿命でなく最終キーを保持、rimod まで残る) と IAD スロットを仮説対応で適用しない fail-closed: `crates/fo3_render/src/post.rs: ImageSpaceState::update (L110-133)`, `evaluate (L134-186)`。
- 目のマテリアル解決 (ENAM → EYES.ICON 差し替え、目 NIF 8 バリアント実測と一致): S18-EYE-1 解消済み。`crates/fo3_render/tests/step18_eye_material_test.rs`。正典規則は exe 0x00559110 転写 (SEAMS.md Step 18 節)。
- TRI リップモーフの顔ジオメトリ適用 (コア頂点 = バインド + Σモーフデルタ + Σグループ加重代替): S18-LIP-GEOM 解消済み、実 BSA データで回帰固定。`crates/fo3_render/src/face_binding.rs`、`crates/fo3_render/src/scene/actor.rs: RenderActorInstance::update`。
- KF の B-Spline 圧縮変換評価 (NiBSplineCompTransformInterpolator、FO3 主流形式) と CycleType (Loop/Reverse/Clamp) の時刻正規化: `crates/fo3_render/src/animation.rs: sample_bspline_transform_interpolator (L453-)`, `evaluate_time (L754-773)`。
- .lip パーサ (ヘッダ/RLE/132 バイトフレーム、実データ 58,750 件で検証): `crates/fo3_render/src/lip.rs (L1-30 書誌)`。正典: exe FUN_0048c130 / FUN_0048c070 / FUN_0048be80 (同ファイル冒頭に転記)。
- .dlodsettings (24 バイト) のパース (全 28 ファイル実測): `crates/fo3_render/src/lod.rs (L1-16)`。
- NIF ヘッダ/ストリングプール/ブロックサイズ表を使う安全側パース (壊れたブロックは Unknown 化して継続): `crates/fo3_nif/src/file.rs: NifFile::parse (L38-908)`。

## 原典と違う・モック

### M1. 肌 (skin) シェーダの代用実装 — 発明定数の wrap lighting / SSS
- 単一 WGSL 内で `has_glow_map == 2` を肌マーカーに流用し、`wrap_ndotl = clamp((NdotL + 0.35) / 1.35)`、`sss = max(wrap − ndl, 0) * 0.45` という原典根拠の無い定数で「SSS っぽい」加算を行う。参照元としてコードが挙げるのは OpenMW であって原典 BS シェーダではない。
- Rust: `crates/fo3_render/src/shader.wgsl: fs_main (L181-208, L228-233)`。
- 正典: 肌は BSShaderType 別の専用シェーダで処理される。`decomp/src/bsshader/bsshaderpplightingproperty.cpp` / `decomp/src/bsshader/bsshadermanager.cpp:1-4799` (シェーダ選択機構全体)。

### M2. 全画面ブラーの近似 (係数 0.15 / 上限 0.85 は実装値)
- IMAD BNAM の全画面ブラーを「ブルームテクスチャとの中心混合」で代用。混合係数 `clamp(blur * 0.15, 0, 0.85)` は実装側の発明値 (推測監査 A6、未解消)。
- Rust: `crates/fo3_render/src/post.rs: COMPOSITE_FS (L266-270)`。
- 正典: `decomp/src/bsshader/imagespaceeffectblur.cpp` / `decomp/src/imagespaceshaderblur.h:1-350` (ImageSpaceShaderBlur の実パス構成)。

### M3. フォールバックの平坦テクスチャ (白/黒) と埋め込みフォント
- テクスチャ解決失敗時は白/黒の単色テクスチャへ落ちる (`crates/fo3_render/src/texture.rs` のフォールバック生成)。原典の BSTextureManager の失敗時ふるまい (エラー表示/欠落扱い) とは異なる代用表示であり、失敗が画面上では「白い面」として見える。
- UI フォントも埋め込みフォールバック経路を持つ: `crates/fo3_render/src/ui/font.rs: BitmapFont::create_embedded_fallback (L216-)`、`crates/fo3_render/src/ui/mod.rs (L34)`, `ui/pipeline.rs (L45)`。

## 原典と違う・実装ミス

### B1. 点光源がシーン全体で最大 16 灯に制限され、スポットライトが無指向化される
- `LightingUniform.point_lights: [GpuPointLight; 16]` に注視点+カメラ距離の重みで選んだ 16 灯だけを載せる。原典はオブジェクト単位で影響光源を集める。実測: Vault101d の配置光源 88 件 (+NIF 光源 3) の大半が描画に届かない。LIGH のスポットフラグ (0x200) と FOV は無視され全て無指向点光源になり、フリッカー/パルス (時間変化) も未再現 (S18D-8)。
- Rust: `crates/fo3_render/src/lighting.rs: LightingUniform (L46-58)`, `from_cell_lighting_with_focus (L81-172)`。
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/nilight.cpp` 系の DynamicEffect 状態収集 (オブジェクト単位)。

### B2. ライティングモデルの細部が原典 BS シェーダと未突合 (Blinn-Phong / 減衰曲線)
- スペキュラは OpenMW 由来の Blinn-Phong、点光源減衰は `pow(1.0 - dist/radius, falloff)`。どちらも原典のコンパイル済み BS ライティングシェーダとの突き合わせは未実施 (S18D-11)。falloff 指数自体は LIGH 実フィールドだが曲線形状は未検証。
- Rust: `crates/fo3_render/src/shader.wgsl: fs_main (L200-208, L214-243)`。
- 正典: `decomp/src/bsshader/bsshaderlightingproperty.cpp` / `decomp/src/bsshader/bsshaderpplightingproperty.cpp`。

### B3. フォグ式の形状が未検証の発明形
- `pow(clamp((dist − near)/(far − near)), power)` 形で XCLL 実値を使うが、原典 BS シェーダ側フォグ関数とは未突合 (S18D-10)。Gamebryo 側の FogFunction は FOG_Z_LINEAR / FOG_RANGE_SQ。
- Rust: `crates/fo3_render/src/shader.wgsl: fs_main (L257-270)`。
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/nifogproperty.cpp:1-517`。

### B4. HDR 合成の変換が原典と別物 (露出スケール+クランプへの置換はしたが HDRParam.x の fill が無い)
- 現行 COMPOSITE_FS は暫定 Reinhard を撤去し「露出スケール後に [0,1] クランプ」へ寄せたが、原典 ISHDRBLENDINSHADERCIN の変換は `0.5 / max(シーン alpha, HDRParam.x)` のスケールであり、HDRParam.x の供給 (fill) が S18D-3 と同根で未同定のため、変換式そのものはまだ原典と一致していない (S18D-6)。HDR ターゲットの alpha の意味も原典と異なる (本作はテクスチャ alpha × fade)。
- Rust: `crates/fo3_render/src/post.rs: COMPOSITE_FS (L253-315)`。
- 正典: `decomp/src/bsshader/imagespaceeffecthdr.cpp:1-108`。

### B5. ブルームの形状が原典と別物 (閾値が内装で不発)
- 本作は BRIGHT_FS の `smoothstep(閾値, 閾値+1.0, 最大チャンネル)` + 半解像度 9 タップガウス、合成は `bloom * bloom_scale` の素の乗算。原典は blur2 系 BRIGHTPASS/TEXTAP ダウンサンプル+ブラーで、加算係数は `0.5 / max(alpha, HDRParam.x)`。実測: VaultImageSpace01 の閾値仮説値 3.0 に対し CG01 視点と Vault101a では HDR 輝度 > 3.0 の画素が 0% で、本作ブルームは暗い内装で完全に不発になる (S18D-7、白飛び問題の裏側)。
- Rust: `crates/fo3_render/src/post.rs: BRIGHT_FS (L204-218)`, `BLUR_FS (L221-251)`, `COMPOSITE_FS (L272-273)`。
- 正典: `decomp/src/imagespaceshaderblur.h:1-350` (FUN_00b8e330 の BRIGHTPASS/TEXTAP)、`decomp/src/bsshader/imagespaceeffectbloom.cpp:1-23`。

### B6. EGM モーフが「名前に head を含む形状」にしか適用されない (パーツ別 EGM が無い)
- 走査側はコレクタが持つ単一の `head_geometry_morph` を、形状名に "head" を含むスキン形状にだけ適用する。髪・眉など頭部パーツは原典ではパーツごとの EGM で変形する (出荷データ 240 件実測、オーナー履歴 2026-12-18 の顔土台レーン指摘) が、本スナップショットの render 経路にはパーツ別 EGM の保持・適用が無い。
- Rust: `crates/fo3_render/src/scene/traversal.rs: traverse_block (L421-455)`、`crates/fo3_render/src/scene/actor.rs: ActorPartAnimCollector (head_geometry_morph 単一保持)`。
- 正典: `decomp/src/fallout_shared/facegen/bsfacegenninode.cpp` / `bsfacegenninode.h` (BSFaceGenNiNode のパーツ単位モーフ適用)。

### B7. クリアカラーの係数が発明値
- セルローダ側の背景色は fog 色 × 0.25 (fog 黒なら ambient × 0.4)、照明なし時は (0.12, 0.14, 0.18) 固定で、原典の背景色規則とは未突き合わせ (S18D-12、fo3_engine 側だが描画結果を決める値のため本節に記録)。

### B8. FaceGen (EGM/EGT) パーサの根拠が原典でなく外部参照実装
- `facegen.rs` の参照元は `references/bevyout` と OpenMW で、原典 BSFaceGen 系 (`decomp/src/fallout_shared/facegen/`) との突き合わせ記録が無い。フォーマット自体は実データで動作するが、係数適用の細部 (FGTS/FGGS/FGAS の合成規則) が原典一致かは未検証。
- Rust: `crates/fo3_render/src/facegen.rs (L1-16 書誌)`, `apply_geometry_morph (L136-176)`。
- 正典: `decomp/src/fallout_shared/facegen/bsfacegenmanager_o2_variant.cpp` / `bsfacegenninode.cpp`。

## 未実装

### U1. 目の順応 (HDR eye adaptation) — 露出は 1.0 固定
- 原典 ISHDRADAPT のシェーダ側動作は解読済み (順応済み輝度は係数 1 − HDRParam.z^TimingData.z で補間、HDRParam.w でクランプ) だが、IMGS DNAM → HDRParam/TimingData の fill が未同定のため、現行は発明式を撤去して露出 1.0 固定 (fail-closed、S18D-3)。明暗順応そのものがゲーム内に存在しない。
- Rust: `crates/fo3_render/src/post.rs: ImageSpaceState::update (L110-133)` (「露出順応は適用しない」)。
- 正典: `decomp/src/bsshader/imagespaceeffecthdr.cpp:1-108`、`decomp/src/bsshader/imagespacemanager.cpp:1-2804`。

### U2. ImageSpaceManager 本体の配線と名前付きスカラー効果 (ラジアルブラー / DoF / モーションブラー等)
- `image_space_manager.rs` (2,235 行) に修飾子蓄積・天候ブレンド・正規化の写しはあるが fo3_game から未参照で、製品経路は post.rs の `ImageSpaceState` (BNAM/TNAM/NAM3 のみ評価) のまま。IMAD の名前付きスカラープロパティ (RNAM ラジアルブラー、SNAM、XNAM/YNAM 等) は未実装: CG00BirthISFX は RNAM 41 キー (最大 1.0) 等を持つが出産シーンで全て無効 (S18D-9)。IAD の multiply→add fold (FUN_00b8cb30) も未適用で、パーサは 2 系統の IAD を 1 列にマージするデータ損失がある。
- Rust: `crates/fo3_render/src/post.rs: evaluate (L134-186)`、`crates/fo3_render/src/image_space_manager.rs` (未配線)。
- 正典: `decomp/src/bsshader/imagespacemanager.cpp:1-2804`、`decomp/src/bsshader/imagespaceeffectradialblur.cpp`。

### U3. イメージスペース効果の大半 (GPU パスとして存在しない)
- 本番ポストチェーンは bright / blur / composite (+ 全画面ブラー近似) のみ。原典の効果ファイル群のうち次は GPU 実装が無い: GetHit、Noise、Refraction、SunBeams、TV、VATSScan、VolumetricFog、WaterDisplacement、WaterFFT、MenuBG、Map、Depth 系 (DoF は U2 と同根)。
- 正典: `decomp/src/bsshader/imagespaceeffectgethit.cpp`、`imagespaceeffectnoise.cpp`、`imagespaceeffectrefraction.cpp`、`imagespaceeffectsunbeams.cpp`、`imagespaceeffecttv.cpp`、`imagespaceeffectvatsscan.cpp`、`imagespaceeffectvolumetricfog.cpp`、`imagespaceeffectwaterdisplacement.cpp`、`imagespaceeffectwaterfft.cpp`、`imagespaceeffectmenubg.cpp`、`imagespaceeffectmap.cpp` (いずれも bsshader 配下に実在)。

### U4. シェーダ選択機構 (BSShaderType 別シェーダ) が無い — 全メッシュ単一 WGSL
- 原典は BSShaderManager がプロパティの BSShaderType ごとに専用シェーダ (PPLighting / NoLighting / Lighting / Skin / TallGrass / DistantTree / Water / Sky 等) を選択する。本作は静的/スキン/影の 3 系統の固定 WGSL のみで、shader_type は「スロット 2 が skin sst か」の判定にしか使われない。帰結: BSShaderNoLightingProperty のメッシュも照明付きシェーダで描かれる (無照明にならない)、環境マップ/パララックス等のスロット 3 以降は読まれない (`find_texture_paths` はスロット 0/1/2 のみ返す)。
- Rust: `crates/fo3_render/src/pipeline.rs: RenderContext (パイプライン一式)`、`crates/fo3_render/src/scene/mesh.rs: find_texture_paths (L371-428)`。
- 正典: `decomp/src/bsshader/bsshadermanager.cpp:1-4799`、`decomp/src/bsshader/bsshadernolighting.cpp`、`decomp/src/bsshader/bsdistanttreeshader.cpp`、`decomp/src/bsshader/bsshaderpplightingproperty.cpp`。

### U5. 視錐カリング (frustum culling) が無い
- 走査は DFS で全メッシュを収集し、描画は `is_visible` フラグ (エンジン側のセル/距離管理) のみで選別する。NiFrustumCuller 相当の境界球×視錐平面テストは render 側に存在しない (grep: frustum の出現は UI/カメラ射影のみ)。セル内全配置が常時描画リストに入る。
- Rust: `crates/fo3_render/src/scene/traversal.rs: traverse_block (L101-)`、`crates/fo3_render/src/scene/mod.rs (L488-)`。
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/nicullingprocess.cpp:176-226` (A69400Frustum / A69400FrustumPlanes)、同ファイル全体 388 行。

### U6. NIF ブロック型の未パース群 — 出荷データ出現 150 種中 47 種が Unknown 落ち
- 実測 (Meshes BSA 全数センサス、本節カバレッジ参照)。Unknown は生バイト保持のみで、走査・描画・アニメーションのいずれにも効かない。47 種の内訳:
  - シェーダプロパティ (5): Lighting30ShaderProperty、SkyShaderProperty、WaterShaderProperty、TallGrassShaderProperty、TileShaderProperty — これらを持つメッシュ (空・水・草・地形タイル) はシェーダプロパティ自体を失う (U4 と直結)。
  - アニメーション/コントローラ (11): NiGeomMorpherController、NiMorphData、NiTextKeyExtraData (KF テキストキーは未配線の controller_sequence 側モデルでのみ扱う)、NiAlphaController、NiMaterialColorController、NiTextureTransformController、NiVisController、NiFloatExtraDataController、BSRefractionStrengthController、NiPathInterpolator、NiBoolTimelineInterpolator
  - BSpline 補間器 (2): NiBSplineCompFloatInterpolator、NiBSplineCompPoint3Interpolator (CompTransform のみ対応)
  - ノード/その他 (10): NiCamera、NiControllerManager、NiDefaultAVObjectPalette、NiAdditionalGeometryData、BSAnimNotes、BSDamageStage、BSFrustumFOVController、BSFurnitureMarker、BSTreadTransfInterpolator、BSWArray
  - マルチバウンド (3): BSMultiBound、BSMultiBoundAABB、BSMultiBoundSphere (BSMultiBoundNode 本体はパースされるが内包データが落ちる)
  - Havok (14): bhkHingeConstraint、bhkLimitedHingeConstraint、bhkRagdollConstraint、bhkMalleableConstraint、bhkBreakableConstraint、bhkPrismaticConstraint、bhkLiquidAction、bhkOrientHingedBodyAction、bhkBlendController、bhkAabbPhantom、bhkPCollisionObject、bhkPoseArray、bhkRagdollTemplate、bhkRagdollTemplateData (物理レーン 06 と重なるが NIF パースとしては本節)
  - その他 (2): NiBSBoneLODController、NiBinaryExtraData
  - 訂正: NiVertexColorProperty / NiShadeProperty / NiWireframeProperty / NiZBufferProperty / NiDirectionalLight / NiSpotLight / NiSwitchNode / NiLODNode 等は未パースだが、出荷 Meshes BSA のヘッダ表には出現しなかった (FO3 のデータでは使われていない) ため未実装には数えない。
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/nistream.cpp:1-8262` (NiStream の全クラス LoadBinary 登録が分母側の実体)。

### U7. KF 評価で変換以外の補間器チャンネルが評価されない
- 本番の `AnimationPlayer` 経路がボーン変換として評価するのは NiTransformInterpolator と NiBSplineCompTransformInterpolator の 2 種のみ。それ以外の補間器 (Float/Point3/Color/Bool、Blend 系) が ControlledBlock にある変換チャンネルは無評価で `None` を返す。NiControllerSequence の weight/ease ブレンド (NiBlendInterpolator) も本経路には無い (controller_sequence.rs の写しは未配線、U2 と同型)。
- Rust: `crates/fo3_render/src/animation.rs: sample_bone_transform (L775-800)`。
- 正典: `decomp/src/gamebryo2.2/corelibs/nianimation/` (NiInterpolator / NiBlendInterpolator / NiControllerSequence の各 .cpp)。

### U8. リップシンクの頭部回転チャンネル (generic[14..16]) がボーンへ適用されない
- .lip の HeadPitch/Roll/Yaw は生値の公開のみで頭ボーンへ適用されない。ロード時スケール定数 (exe VA 0x0106eac8/ead4/eae0) が BSS で静的値を持たず未同定 (S18-LIP-HEADROT)。
- Rust: `crates/fo3_render/src/lip.rs (L24-30)`。
- 正典: exe 名前表 @0xF65A58 (SEAMS.md S18-LIP-HEADROT 記録)。

### U9. 遠方 LOD (ベイク済み *_lod.nif) の描画と NiLODNode のレベル切替
- lod.rs は .dlodsettings のパースと XLOD フェード評価のみで、ベイク済み遠方スタティック (全 1,010 ファイル) の描画はストリーミング側の名前付きシーム (未実装)。
- Rust: `crates/fo3_render/src/lod.rs (L10-16)`。
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/nilodnode.cpp` 系 + `decomp/src/bsshader/bsdistanttreeshader.cpp`。

### U10. 天候イメージスペース連鎖 (WTHR の時刻帯 IMGS) が未配線
- 屋外セルは XCIM が無ければ DefaultImageSpaceExterior へ落ちるのみで、気候→天候の時刻帯イメージスペース (WTHR の IAD 群) への解決連鎖に消費者がいない (S18D-4、天候提示の配線待ち)。
- 正典: `decomp/src/bsshader/imagespacemanager.cpp:1-2804`、解決順は exe FUN_004d5690 (SEAMS.md S18D-4 記録)。

### U11. プレイヤーのキャラメイク目色の反映が未配線
- プレイヤー構築は原典既定の EyeDefault.dds 固定で、chargen の目色状態が永続化される経路が無い (S18-EYE-2)。また目テクスチャのロード失敗時に目ジオメトリを名前で隠す原典分岐 (NoTexture 経路) も未再現で、失敗時は NIF 側テクスチャへ落ちる (S18-EYE-3)。
- 正典: exe 0x00559110 の目差し替え規則 (SEAMS.md S18-EYE-2/3 記録)。

---

# 08-gamebryo 監査 — fo3_gamebryo_core（Gamebryo コア: Ni* クラス群）

- 対象: `crates/fo3_gamebryo_core/`（PC-local snapshot、監査対象。VM repo copy ではない）。src の .rs は 359 ファイル級・約 154,212 行（tests 含む wc 実測）。
- 正典: `decomp/src/gamebryo2.2/corelibs/`（nianimation 116 cpp / nicollision 28 cpp / niconsolerenderer 54 cpp / nimain 162 cpp / niparticle 69 cpp / nisystem 20 cpp、計 449 cpp ファイル。include/ は補助）。
- 照合方式: **部分照合（構造化サンプル）**。全数深追いはしていない。家族マップは全数（存在確認）、深追いは家族ごとに代表的なふるまい担持クラスを選定した（下記カバレッジ）。存在確認だけのクラスは「原典と同じ」に数えず **未照合** と明記する。クラスの存在 ≠ 同じ。

## カバレッジ（全数 / 部分 の明示）

| 家族 | 家族マップ（存在確認） | 深追い（ふるまい照合） |
|---|---|---|
| NiMain: シーングラフ NiAVObject/NiNode | 全数 | 部分: `scene_graph.rs` の update / downward / selected / rigid / transform-and-bounds / property downward / selective flags / SetParent を原典と対照 |
| NiMain: NiTransform/NiBound/数学 | 全数 | 部分: `lib.rs` の compose、`scene_graph.rs` の bound Update。NiBound::Merge は正典側の本体が decomp に無く未照合 |
| NiMain: プロパティ NiProperty 系 | 全数 | 部分: NiTexturingProperty の構造・Map の clamp/filter ビット抽出の存在のみ。NiMaterialProperty 等の値ふるまいは未照合 |
| NiMain: ジオメトリ NiGeometry/NiTriShape/NiSkin* | 全数 | 部分: `geometry.rs` の NiGeometry::UpdateWorldBound、`geometry_data.rs` の法線/境界球の構造。残りは未照合 |
| NiAnimation: NiTimeController/Interpolator/ControllerSequence | 全数 | 部分: `scene_graph.rs` の controller chain、`b058_point3_interp.rs` の NiPoint3Interpolator::Update 骨格、`nextwave_b007_e.rs` の補間器生成群 |
| NiParticle: NiPSys* / NiParticles | 全数 | 部分: `particle_info.rs`（記録の読み込み形のみ）、`b057_mesh_particle.rs`、`psys_field_modifier.rs`（フィールドのみ） |
| NiCollision: BV/intersector/NiPick/NiOBB | 全数 | 存在確認のみ（深追い未完） |
| NiStream / 直列化 | 全数 | 部分: `scene_graph.rs` の save_binary/register_streamables の形のみ |
| NiSystem: NiFile/NiBinaryStream 等 | 全数 | 存在確認のみ（rtti_objects / dtors 系の State 形） |
| NiRenderer / NiConsoleRenderer (D3D) | 全数 | 未照合（存在確認のみ） |

深追い比率: 手書き中核は `lib.rs`, `scene_graph.rs`（2,541 行）, `geometry.rs`, `geometry_data.rs`, `texturing_property.rs`, `skin_partition.rs`, `particle_info.rs`, `psys_field_modifier.rs`, `b058_point3_interp.rs`, `b057_mesh_particle.rs`, `nextwave_b007_e.rs` の 11 ファイルを精読し、うち関数単位で原典と対照したのはシーングラフ更新系＋bound＋NiGeometry::UpdateWorldBound＋NiPoint3Interpolator::Update 骨格に限る。生成系（`b001_*`〜`b137_*`, `reatk_*`, `wv_*`, `g1*`, `*_dtors.rs`, `rtti_objects.rs` 等、約 340 ファイル・大半の行数）は標識 grep と構造サンプル確認のみで、関数単位の全数照合はしていない。これらは大半が「State + TableWords + TeardownHooks」というデストラクタ / vtable 復元写しと RTTI 名表であり、ふるまい本体ではない（`grep 'pub fn destroy_'` は全 crate で 140 件級、RTTI 名は `rtti_objects.rs` に NiBlendInterpolator 等の名前だけが並ぶ）。モック標識 grep（TODO/FIXME/unimplemented!/todo!/placeholder/dummy/stub）は全 crate で 22 件のみで、実質的なモックは「stub」という語ではなく **seam（呼び出し側クロージャ）／イベントログ／カウンタ** の形で埋め込まれている（下記モック節）。

## 件数表

| 分類 | 件数 |
|---|---|
| 原典と同じ | 12 |
| 原典と違う・モック | 5 |
| 原典と違う・実装ミス | 1 |
| 未実装 | 9（家族単位） |

件数は本節に列挙した項目の数。未照合の存在確認済みクラスはどの分類にも数えていない。

## 家族マップ（Rust モジュール ⇔ 正典 Ni* 家族）

| 正典家族（代表ファイル） | Rust 側の対応 | 存在 |
|---|---|---|
| NiAVObject / NiNode / NiSwitchNode / NiLODNode / NiBillboardNode / NiSortAdjustNode / NiBSPNode（nimain/niavobject.cpp, ninode.cpp, niswitchnode.cpp, nilodnode.cpp, nibillboardnode_*.cpp, nisortadjustnode.cpp, nibspnode.cpp） | `scene_graph.rs` の単一型 `SceneObject`（`is_node` フラグで仮想 dispatch を分岐）＋ `SortAdjustNode`。NiSwitchNode/NiLODNode/NiBillboardNode/NiBSPNode の固有ふるまい（切替 index、LOD 距離判定、billboard 回転、BSP 平面分割）を持つ型は無い | 部分（基底＋Node のみ実体、派生ノードは未実装側） |
| NiTransform / NiBound / NiPoint3 / NiMatrix3 / NiQuaternion（nimain/nitransform.cpp, nibound.cpp, nibound.inl, nipoint3.cpp, niquaternion.cpp） | `lib.rs` の `NiTransform`/`NiBound`、`b050_matrix3.rs`, `b058_point3_*.rs`, `geometry.rs` の `RotationMatrix3` | あり（深追い部分） |
| NiProperty 系: NiMaterialProperty / NiTexturingProperty / NiAlphaProperty / NiVertexColorProperty / NiZBufferProperty / NiShadeProperty / NiFogProperty / NiStencilProperty / NiSpecularProperty / NiDitherProperty / NiCullingProperty（nimain/ni*property.cpp） | `texturing_property.rs` の `NiTexturingProperty` のみ実体のある型。他は `scene_graph.rs` の `SceneProperty`（type 番号＋data_value の汎用レコード）と RTTI 名のみ | 部分（Texturing のみ） |
| NiGeometry / NiGeometryData / NiTriShape / NiTriStrips / NiLines / NiSkinInstance / NiSkinData / NiSkinPartition（nimain/nigeometry.cpp, nigeometrydata.cpp, nitrishape*.cpp, niskin*.cpp） | `geometry.rs` の `NiGeometry`/`GeometryDataState`/`SkinInstanceState`、`geometry_data.rs`、`skin_partition.rs`、`b057_strip_data.rs` | あり（深追い部分） |
| NiCamera / NiLight 系（nimain/nicamera.cpp, nilight.cpp, ni*light.cpp） | 型としての実体は無し。RTTI 名（`lib.rs` の CAMERA_RUNTIME_TYPE 等）と生成系の断片のみ | 実質なし |
| NiTimeController 本体（nimain/nitimecontroller.cpp, nitimecontroller.h） | `scene_graph.rs` の `SceneController`（is_transform_controller / chain_test_result / next / **update_count / last_update_time のカウンタのみ**） | 形のみ（ふるまいはモック節） |
| NiAnimation: NiInterpolator 系・NiControllerSequence・NiControllerManager・NiActorManager・キー列（nianimation/ 全 116 cpp） | 実体のある評価クラスは無し。`b058_point3_interp.rs` の `Point3Interpolator`（Update 骨格のみ、補間は seam）、`nextwave_b007_e.rs` の生成イベントログ、dtors/RTTI の名前のみ | 実質なし（未実装節） |
| NiParticle: NiParticleSystem / NiPSys* modifier・emitter・collider（niparticle/ 全 69 cpp、nimain/niparticles*.cpp） | `particle_info.rs`（NiParticleInfo 記録）、`psys_field_modifier.rs`（NiPSysFieldModifier のフィールド保持のみ）、`b057_mesh_particle.rs`（NiMeshParticleSystem の分岐写し＋seam） | 形のみ |
| NiCollision: NiBoundingVolume 系・intersector 群・NiOBB*・NiPick・NiCollisionData（nicollision/ 全 28 cpp） | 対応する交差判定の実体は無し。`ni_runtime_dtors.rs` の `NiObbNodeState` はデストラクタ写しのみ。`box_distance.rs` は点‐箱距離の断片 | 実質なし（未実装節） |
| NiStream / NiObject::RegisterStreamables・LoadBinary・SaveBinary（nimain/nistream.cpp, niobjectnet.cpp） | `scene_graph.rs` の `BinarySink`/`StreamRegistry` トレイト（u32/f32/link のトークン列モデル）。バージョン管理・リンク解決・トップオブジェクト列を持つ NiStream 型は無い | 形のみ（未実装節） |
| NiSystem: NiFile / NiBinaryStream / NiMemStream / NiPath（nisystem/*.cpp） | `rtti_objects.rs` 系に `NiFileState`/`NiBinaryStream` の State 形のみ | 形のみ |
| NiRenderer / NiD3D* / NiConsoleRenderer（niconsolerenderer/ 全 54 cpp、nimain/nirenderer.cpp） | 対応型なし（描画は本 crate の外） | なし |
| NiExtraData 系（nimain/ni*extradata.cpp 群） | `extra_data.rs`（15,099 行）＋ `extra_data_net.rs` に多数の型と等値/読み書き | あり（未照合: 存在確認のみ） |
| デストラクタ / vtable 復元（正典全体に散在） | `ni_runtime_dtors.rs`（10,307 行）ほか `*_dtors.rs` 群、`rtti_objects.rs`（1,796 行）: `destroy_ni_*` 140 件級 | あり（ふるまいではない） |

## 原典と同じ（深追いで確認したもののみ、コンパクト）

1. NiBound::Update — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/nibound.inl:3-7`（center = translation + (orientation * center) * scale、radius *= scale）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: bound_updated_by_transform (L598-604)` および `crates/fo3_gamebryo_core/src/lib.rs: NiBound::transform`。式・順序とも一致。
2. NiTransform の親子合成 — Rust `crates/fo3_gamebryo_core/src/lib.rs: NiTransform::compose (L122-132)`（R_world = R_parent * R_local、S_world = 積、T_world = R_parent * (S_parent * T_local) + T_parent）。上記 NiBound::Update と同一の合成規則で、正典の UpdateWorldData 系が使う形と一致。
3. NiAVObject（葉）の UpdateDownwardPass — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/niavobject.cpp:327-340`（FUN_00a59f90: m_bUpdateEnabled のときだけ UpdateTimeControllers、その後 vslot46=UpdateWorldData、vslot47=UpdateWorldBound）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: update_downward_pass (L994-1015)` の非ノード分岐。
4. NiNode::UpdateDownwardPass — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/ninode.cpp:109-161`（updateControllers のとき自ノードの controller 更新→UpdateWorldData→flag bit0 を flags へ伝播→bound flag19/13 による第1子 Set＋残り Merge の二相）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: node_update_downward_pass (L1672-1695)`＋`bound_phase_one/bound_phase_two (L1599-/L1641-)`。
5. NiNode::UpdateSelectedDownwardPass — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/ninode.cpp:162-230`（updateControllers を自フラグ bit3 で一時置換→復元、TransformFlag かつ !forceUpdate のときだけ UpdateWorldData、選択子は rigid/selected へ振り分け、二相 bound は updateBounds でゲート）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: node_update_selected_downward_pass (L1702-1785)`。
6. NiNode::UpdateRigidDownwardPass — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/ninode.cpp:835-860`（FUN_00a5e1f0: bit3 で controller フラグ置換、bit2 のときだけ UpdateWorldData、bit0 伝播、子は bit1 のものだけ rigid 再帰）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: update_rigid_downward_pass (L1807-1840)`。
7. NiNode::UpdateTransformAndBounds — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/ninode.cpp:59-107` ⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: node_update_transform_and_bounds (L1841-1858)`。
8. NiNode::UpdatePropertiesDownwardPass — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/ninode.cpp:42-56`（基底処理→自状態を構築→全子へ伝播→一時状態を破棄）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: update_properties_downward_pass (L1171-1200)`（ノード分岐）。
9. NiAVObject::SetSelectiveUpdateFlags（基底） — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/niavobject.cpp:2222-2235`（FUN_00a5a450: rigid = !HasTransformController && !bit7、transforms が偽なら !rigid へ引き上げ、selective = propertyController || transforms || controller 列あり、SetBit を mask 2/4/8/0x10(true) へ）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: derive_selective_update_flags (L946-977)`。
10. NiAVObject::UpdateDownwardPassIfSelective — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/niavobject.cpp:1982-1993`（m_bUpdateEnabled を GetSelectiveUpdateTransforms で置換して controller 更新→復元、GetSelectiveUpdate かつ !m_bRender のとき Downward＋WorldBound）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: update_downward_pass_if_selective (L1017-1034)`。
11. NiAVObject::SetParent — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/niavobject.cpp:103-117`（FUN_00a59d00: 旧親がいれば旧親の detach 経由で外してから親フィールドを上書き）⇔ Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: set_parent (L718-726)`。
12. NiGeometry::UpdateWorldBound — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/nigeometry.cpp:103-145`（flag19 かつ !flag13 でない＆前回 radius≠0 なら早期復帰、world bound 確保、skin があれば UpdateScreenBound＋TransformPoint、無ければ model bound を NiBound::Update、flag22 のとき前回との一致で bit22 を立て/落とす）⇔ Rust `crates/fo3_gamebryo_core/src/geometry.rs: NiGeometry::update_world_bound (L1056-1098)`。

注: NiBound::Merge（球マージ）については Rust `crates/fo3_gamebryo_core/src/scene_graph.rs: merge_bounds (L606-626)` が標準的な球マージ式で、テスト期待値（中心0/r1 と中心4/r1 → 中心2/r3）とも整合するが、正典側の Merge 本体は今回の decomp 群（nibound.cpp / nibound.inl）に含まれておらず、照合できていないため「同じ」には数えない（未照合）。

## 原典と違う・モック

### M1. NiTimeController のふるまいがカウンタに置き換わっている（アニメーション駆動の中核）
- Rust: `crates/fo3_gamebryo_core/src/scene_graph.rs: SceneController (L136-171)` は `is_transform_controller: bool`、`chain_test_result: bool`、`next`、`update_count: u32`、`last_update_time: f32`、`root_update_count: u32` しか持たず、`update_time_controllers (L834-848)` は chain をたどって `update_count += 1` と `last_update_time = data.time` を書くだけ。frequency / phase / loKeyTime / hiKeyTime / cycle type / startTime / target への値適用は一切無い。
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/nitimecontroller.cpp:1186-1276` の ScaledTime（FUN_00a6cd60）は startTime の遅延初期化、frequency による weight-adjusted time の累積、phase 加算、cycle type 0=loop（剰余）/1=reverse（往復）/その他=clamp、lo/hi への clamp、bit4 の reverse を thread-local キャッシュ付きで計算する。同ファイル `nitimecontroller.cpp:20-57` の SetTarget は target の controller 列への登録と geometry の data consistency 変更まで行う。
- 帰結: シーングラフの update 順序自体は正典どおりでも（上記「同じ」3〜7）、controller が時刻を変換して対象へ値を書く部分が存在しないため、この crate 単体ではアニメーションは1フレームも進まない。

### M2. NiPoint3Interpolator のキー補間が呼び出し側クロージャ（seam）
- Rust: `crates/fo3_gamebryo_core/src/b058_point3_interp.rs: Point3Interpolator::update (L303-330 approx)` は前回同時刻の早期復帰と無効位置（-FLT_MAX 三成分）判定は正典どおりに写すが、実際のサンプリングは引数 `interpolate: &dyn Fn(f32, &PosData, &mut u32) -> [f32; 3]` に委ねる。crate 内に PositionKey の補間（線形/ベジェ/TCB/ステップ）実装は無い。
- 正典: `decomp/src/gamebryo2.2/corelibs/nianimation/nipoint3interpolator.cpp:7-41` の NiPoint3Interpolator::Update は `PositionKeyInterpolator::InterpolatePosition(time, keys, type, numKeys, m_uiLastKeyIndex, keySize)` を直接呼ぶ。その本体は niposkey.cpp / nianimationkey.cpp 側のキー種別ごとの補間であり、Rust 側に対応実装は存在しない。

### M3. 補間器の生成がイベントログ文字列に置き換わっている（nextwave_b007_e）
- Rust: `crates/fo3_gamebryo_core/src/nextwave_b007_e.rs: create_bool_interpolator (L82-95)`, `create_blend_interpolator (L99-112)`, `create_point_interpolator (L187-200)`, `construct_interpolator_shell (L159-172)` はいずれも実オブジェクトを作らず、`events: &mut Vec<String>` へ `"construct:..."` 等の文字列を push して `1`（成功）か `0` を返すだけ。`rebuild_interpolators (L139-157)` も `"delete_array"`/`"new_array"` の記録のみ。
- 正典: 対応する生成は NiBlendInterpolator 等の実クラスの構築であり、正典 `decomp/src/gamebryo2.2/corelibs/nianimation/niblendinterpolator.cpp`（1,608 行）が保持する InterpArrayItem の配列・weight・priority 管理を伴う。Rust 側に NiBlendInterpolator の評価可能な型は無い（名前は `rtti_objects.rs: NI_BLEND_INTERPOLATOR_RTTI (L520)` の RTTI 文字列のみ）。

### M4. NiMeshParticleSystem の更新が seam 回数の返却に置き換わっている
- Rust: `crates/fo3_gamebryo_core/src/b057_mesh_particle.rs: update_particle (L79-87)` は render 時は interpolate フラグを立てて 0 を返し、それ以外は `last_time` を記録して「粒子更新シームを呼んだ回数」として 1 を返すだけ（粒子の生成・移動・消滅は無い）。同ファイル `update_properties_downward (L197-199)` は無条件に `(1, 1)`（基底処理とメッシュノード処理を1回ずつ呼んだ、という回数）を返す定数関数。
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/niparticlemeshes.cpp` および `decomp/src/gamebryo2.2/corelibs/niparticle/niparticlesystem.cpp` の更新は emitter/modifier 列による実粒子の更新であり、回数の返却ではない。

### M5. NiStream がトークン列シンクに置き換わっている（scene_graph の save/register）
- Rust: `crates/fo3_gamebryo_core/src/scene_graph.rs: save_binary (L1449-1498)` は `BinarySink` トレイト（write_u32/write_f32/save_link_id）へ、name link の代わりにオブジェクト自身の id、extra_data の token 列、controller token、flags、local transform、property id を**逆順**に、collision link、ノードは子 id 列＋終端 0 を書く。`register_streamables (L1418-1447)` も token 登録の成否をたどるだけ。
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/nistream.cpp` の NiStream はファイルバージョン、リンクテーブルの解決（LinkObject）、トップレベルオブジェクト列、背景色等のヘッダ状態を持つ実直列化であり、NiAVObject::SaveBinary は NiTransform::SaveBinary（`decomp/src/gamebryo2.2/corelibs/nimain/nitransform.cpp:74-82`、orientation→translation→scale の順に NiBinaryStream へ書く）等の型付き書き出しの合成である。Rust の列はこの形式のバイト列とは互換でなく、読み戻し（LoadBinary 相当）も scene_graph 側に無い。

## 原典と違う・実装ミス

### B1. NiAVObject::Update の第2呼び出し先が「親」ではなく「衝突オブジェクト」に取り違えられている
- 正典: `decomp/src/gamebryo2.2/corelibs/nimain/niavobject.cpp:89-96`（FUN_00a59c90 = NiAVObject::Update）は vslot42（UpdateDownwardPass）の後、`this + 0x18` のオブジェクトがあればその vtable slot 63 を呼ぶ。同一ファイル `niavobject.cpp:103-117`（SetParent）が示すとおりオフセット 0x18 は **m_pkParent（親ノード）** である。つまり第2呼び出しは親への通知呼び出しである。
- Rust: `crates/fo3_gamebryo_core/src/scene_graph.rs: SceneGraph::update (L738-746)` は downward pass の後、`collision_object` スロットのオブジェクトの `collision_update_calls` カウンタを 1 増やす。対象オブジェクト（親ではなく衝突オブジェクト）も、効果（親の slot63 呼び出しではなくカウンタ加算）も正典と異なる。なお親通知に相当する処理は同ファイルの `update_world_bound_and_notify_parent (L1067-1075)` に別途あるが、`update` 本体からは呼ばれない。

## 未実装（正典に家族があり、Rust に実体が無い／形のみ）

1. **NiControllerSequence / NiControllerManager / NiActorManager（アニメーション再生の中核）** — 正典 `decomp/src/gamebryo2.2/corelibs/nianimation/nicontrollersequence.cpp`（5,272 行: sequence の activate/deactivate、text key イベント、累積変換）、`nicontrollermanager.cpp`、`niactormanager.cpp`。Rust 側に sequence の状態遷移・評価を行う型は無い（`ni_runtime_dtors.rs: destroy_ni_sequence (L7036-)` は NiSequence のデストラクタ写しのみ）。
2. **NiInterpolator 評価家族** — 正典 `decomp/src/gamebryo2.2/corelibs/nianimation/niblendinterpolator.cpp:1-1608`（weight/priority によるブレンド）、`niblendtransforminterpolator.cpp`、`nitransforminterpolator.cpp`、`nibspline*interpolator.cpp` 群、`nikeybasedinterpolator` 系（nianimation/ 内 約40ファイル）。Rust 側は RTTI 名と dtors と M2/M3 の seam/ログのみで、値を評価する実装は無い。NiBSplineData/NiBSplineBasisData（`nibsplinedata.cpp`, `nibsplinebasisdata.cpp`）のデータ型も無い。
3. **NiTimeController 派生コントローラ家族** — 正典 `decomp/src/gamebryo2.2/corelibs/nianimation/ni*controller.cpp` 群（NiTransformController, NiInterpController, NiSingleInterpController, NiFloatInterpController, NiPoint3InterpController, NiBoolInterpController, NiPathController, NiLookAtController, NiRollController, NiFlipController, NiAlphaController, NiUVController, NiTextureTransformController, NiMaterialColorController, NiLightColorController, NiLightDimmerController, NiVisController, NiGeomMorpherController, NiBoneLODController 等 約35ファイル）。Rust 側に target へ値を書く controller は1つも無い（M1 参照）。
4. **NiKeyframe データ家族（キー列そのもの）** — 正典 `decomp/src/gamebryo2.2/corelibs/nianimation/nitransformdata.cpp`, `nirotkey.cpp`, `niposkey.cpp`, `nifloatkey.cpp`, `nicolorkey.cpp`, `niboolkey.cpp`, `nieulerrotkey.cpp`, `nianimationkey.cpp`, `nitextkey.cpp`。Rust 側は `b058_point3_interp.rs` の `PosKey { time, pos }` のみで、回転キー（quaternion/TCB/ベジェ）、Euler キー、text key の型は無い。
5. **NiCollision 全家族** — 正典 `decomp/src/gamebryo2.2/corelibs/nicollision/niboundingvolume.cpp`, `nispherebv.cpp:20-90`, `niboxbv.cpp`, `nicapsulebv.cpp`, `niobbroot.cpp`/`niobbnode.cpp`/`niobbox.cpp`/`niobbleaf.cpp`, `ni*sphereintersector.cpp`・`ni*triintersector.cpp` 群（計10ファイル）、`nipick.cpp:25-41`（NiPick::PerformPick）、`nicollisiontraversals.cpp`。Rust 側に BV 階層、intersector、pick の実装は無い（NiOBBNode は dtors の State のみ）。
6. **NiPSys modifier/emitter/collider 家族** — 正典 `decomp/src/gamebryo2.2/corelibs/niparticle/nipsysemitter.cpp`, `nipsysboxemitter.cpp`, `nipsyssphereemitter.cpp`, `nipsyscylinderemitter.cpp`, `nipsysgravitymodifier.cpp`, `nipsysdragmodifier.cpp`, `nipsysgrowfademodifier.cpp`, `nipsyscolormodifier.cpp`, `nipsysspawnmodifier.cpp`, `nipsys*fieldmodifier.cpp` 群、`nipsyscollider*.cpp`, `niparticlesystem.cpp`（計69ファイル）。Rust 側は NiPSysFieldModifier のフィールド保持（`psys_field_modifier.rs`、力の適用計算は対象外として未照合ではなく不在を確認）と NiParticleInfo 記録（`particle_info.rs`）のみで、emitter による生成も modifier による粒子更新も無い。
7. **NiMaterialProperty ほかプロパティ値家族** — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/nimaterialproperty.cpp:420-435`（ambient/diffuse/specular/emissive 色、shine、alpha、emittance の保持と SaveBinary 順序）、`nialphaproperty.cpp`, `nizbufferproperty.cpp`, `nivertexcolorproperty.cpp`, `nifogproperty.cpp`, `nistencilproperty_o2_variant.cpp` 等。Rust 側は `SceneProperty` の汎用レコード（type 番号＋data_value）に潰れており、各プロパティの値フィールドと適用ふるまいを持つ型は NiTexturingProperty を除き無い。
8. **派生ノード家族** — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/niswitchnode.cpp`（子切替）、`nilodnode.cpp`＋`niloddata.cpp`/`nirangeloddata.cpp`/`niscreenloddata.cpp`（距離/画面 LOD）、`nibillboardnode_o2_variant.cpp`（カメラ向き回転）、`nibspnode.cpp`（平面分割走査）、`niaccumulator.cpp` 系（ソート/蓄積）。Rust の `SceneObject` は `is_node` の単一型で、これらの固有 update/on-visible ふるまいは無い（NiSortAdjustNode の定数保持のみ `scene_graph.rs: SortAdjustNode (L505-559)` にあるが未照合）。
9. **NiStream 本体と NiObject のロード経路** — 正典 `decomp/src/gamebryo2.2/corelibs/nimain/nistream.cpp`（バージョン判定、リンク解決、LoadBinary の合成）。Rust 側 scene_graph に LoadBinary 相当は無く（M5）、`geometry.rs` の `StreamState` も登録カウンタと loaded object の受け渡しのみで、NIF バイト列を読む NiStream は存在しない。

## 未照合（存在確認のみ、「同じ」に数えていない）

- `extra_data.rs`（15,099 行）の NiExtraData 系全般、`skin_partition.rs` の NiSkinPartition 計算、`geometry_data.rs` の法線計算・境界球計算（正典側の NiGeometryData::CalculateNormals 本体が今回の decomp 単位に含まれず照合不能）、`texturing_property.rs` の load/save 細部、生成系約340ファイル（b*/reatk*/wv*/g1*/dtors 群）の関数単位のふるまい、NiCamera/NiLight の断片、NiSystem 家族。
- 特に生成系は「台帳トレース」形式で関数ごとの入出力写しを謳うが、本監査では標識と構造のサンプル確認に留めた。これらを「同じ」とするには関数単位の再照合が必要である。

---

# 09 fo3_ui 監査（メニューシステム／HUD／会話・クエスト・Pip-Boy UI モデル）

監査対象: `crates/fo3_ui/`（PC-local snapshot、51,172 行、src 76 ファイル）
原典: `decomp/src/bsmenu/`、`decomp/src/fallout/interface/`（`interface.cpp` 8,948 行、`interfacemanager.cpp` 14,908 行、menus/ 4 本）
分類: 1. 原典と同じ / 2. 原典と違う・モック / 3. 原典と違う・実装ミス / 4. 未実装

## カバレッジ（分母つき）

- **決定的な構造事実**: fo3_ui は出荷メニュー XML の評価器を**一切含まない**。`crates/fo3_ui/src/lib.rs: lib.rs 冒頭 doc (L1-10)` が自ら「画面描画 (タイル XML 系) はビューア側の領分で、本クレートは挙動モデルに徹する」と宣言する。XML パース／trait 評価／演算子評価は `crates/fo3_render/src/menu_tile/`（本レーン外）＋提示器は `fo3_game` 側にある。よって本節の「タイル評価経路」 verdict は fo3_ui 内の断片（tile_state / tile_accessors / menu_accessors / 各 wv_b14・vv* の trait 書き込み写し）に限る。XML 評価器そのものの完全性は 09 の分母に入れない（他レーン領分として明記）。
- fo3_ui 内モジュール棚卸し: 行動モデル系（lockpick 1,588 行 / hacking 1,293 行 / barter 312 行 / container 234 行 / gamepad 252 行 / ini 341 行 / ini_registry 2,254 行 / settings 系）＋ decomp 写し系バッチ（b116_a-d、nw_b111_*、vv112_640000 m1-m6、vv123_660000、wv_b14 m01-m16、setting_collection 22,939 行、registered_float_settings 4,411 行）。
- 原典メニュークラス分母: `decomp/src/fallout/interface/menus/` に独立ファイルがあるのは CharGenMenu / ComputersMenu / ContainerMenu / LevelUpMenu の 4 本のみ。その他全メニュー（HUDMainMenu、DialogMenu、Pipboy 系 DataMenu、MessageMenu、BarterMenu、LockpickMenu、HackingMenu 等）は `interface.cpp` / `interfacemanager.cpp` 内に同居する（後述の列挙参照）。
- タイル trait 分母: 原典 Tile の trait ID は数値 ID 空間（例: 0xfa3〜0xff5）で、`decomp/src/bsmenu/tile3d.cpp: Tile::SetTraitValue (L32-53)` 等が入口。名前付き trait の完全な列挙テーブルは decomp 側にも単一表としては存在せず、fo3_ui 側も trait ID の名前表を持たない（menu_accessors は ID 定数を返す関数の羅列）。

## 件数表

| 分類 | 件数 |
|---|---|
| 1. 原典と同じ | 11 項目（下記コンパクト列挙、内訳は関数群単位） |
| 2. 原典と違う・モック | 5 |
| 3. 原典と違う・実装ミス | 3 |
| 4. 未実装 | 6（メニュー ID 欠落は 1 項目に 15 件を内包） |

## 総評（先に結論）

- **「GUI は仮組みか」への現在の答え（fo3_ui 限定）**: fo3_ui の中核モデル（lockpick / hacking / barter / INI・GMST）は仮組みではない。式・丸め順序・f32/f64 の格納幅まで原典リスティングに合わせて書き、未確定箇所は seam として名前と理由を明示している（lib.rs 台帳 S1〜S9）。これは 2026-12-16 時点の「仮組み」批判に対する実質的な前進である。
- ただし **タイル XML 評価そのものは fo3_ui には無い**（上記カバレッジ）。出荷 XML を評価して描く経路は `fo3_render::menu_tile`（eval.rs に add/round 等の演算子あり、S-GUI-28 の round 欠落は現 snapshot では解消済みを確認）＋ `fo3_game` の各 presenter にある。本節で「同じ」と言えるのは fo3_ui の数値モデルまでで、画面の見た目・可視条件の最終一致は本レーンでは判定できない。
- **最悪の塊は 2 つ**: (1) `container.rs` — 原典 FUN 引用ゼロの発明モデル（下記モック-1）。(2) `wv_b14` / `vv112_640000` / `vv123_660000` 群 — ファイル冒頭自ら「下書き群」と名乗り、実タイル操作の代わりに `events("add_item", ...)` のような文字列イベント列を吐くトレース写し。制御フローの分岐条件は原典アドレス付きで写されているが、副作用（実タイルへの値設定・リスト実体化）は存在しない。これらを呼ぶ消費者は他クレートに無い（grep で fo3_ui 外の使用ゼロを確認）。つまり Pip-Boy／マップ／RaceSex 等の「メニュー本体関数」は fo3_ui 内では**未接続のスケッチ**であり、本番の Pip-Boy 提示は fo3_game::pipboy_presenter 側が担う二重構造になっている。

## 1. 原典と同じ（コンパクト列挙、根拠つき）

1. **lockpick バンド／ゲート**: `crates/fo3_ui/src/lockpick.rs: lock_band (L22-36), menu_band, gate` — iLockLevelMax* GMST との比較順、menu_band の「1未満0・3超4（Impossible も Very Hard で開く）」クランプまで原典生成処理の写し。原典入口は lib.rs doc が引く `FUN_0065be50`（開始・ゲート）。
2. **lockpick 甘い位置・停止角・状態機械の定数群**: `crates/fo3_ui/src/lockpick.rs: PickMoveSeams::default (L584-599)` — 9 定数すべて .rdata 実測値（7849.0 / 32767.0 / 3.0 / 80.0 / 0.5 / 17.0 / 6.0 / 90.0 / 15.0、各フィールドに DAT アドレス併記）。SEAMS.md A2 の「仮置き」は解消済みという台帳記述と一致する。状態機械は `FUN_0065c280`、甘い位置は `FUN_0065b860`、停止角は `FUN_0065aef0` が根拠（lib.rs doc）。
3. **hacking ティア／単語長／単語数**: `crates/fo3_ui/src/hacking.rs: difficulty_tier (L32-56), word_length, word_count_with_seams` — `min(12, 2*tier+4+flag)`、単語数の float 内挿式は ratio の除算だけ拡張精度で計算して最後に f32 化する点、判別値（science=120,A=50→20）まで注記され、式の形が原典と一致。根拠 `FUN_004a8bb0` / `FUN_004a8c50` / `FUN_00642440`。
4. **hacking likeness と試行回数**: `crates/fo3_ui/src/hacking.rs: likeness, attempts_for` — 同位置一致数と likeness 行列上の distinct-count 再帰、`max(4, bound)` は呼び出し側クランプという層分けまで原典どおり。根拠 `FUN_0063f7b0` / `FUN_006404e0`。
5. **barter 価格式群**: `crates/fo3_ui/src/barter.rs: skill_factors (L27-32), merchant_buy_factor, merchant_sell_factor, condition_adjusted_value` — buy/sell 係数、sqrt(200−skill) 項、(disp−50)/10 の整数除算の位置、コンディション曲線の pow と結合順までリスティング再現。根拠 FUN_005854e0 / 00585530 / 005855b0 / 0047d610 / 005844d0 / 00585020 / 0044a250（同ファイル冒頭 doc）。
6. **INI 登録簿と既定値**: `crates/fo3_ui/src/ini_registry.rs: INI_DEFAULTS` — iSystemColor* 6 スロット（HUDMain 26/255/128、HUDAlt 255/67/42、Pipboy 26/255/128、System、Terminal 33/231/121、MainMenu 199/255/165）および sFontFile_1〜8 の .fnt 対応が exe INI 既定値の転写（L1486-1548）。SEAMS.md S-GUI-9/10 解消記述と一致。
7. **GMST 二層解決**: `crates/fo3_ui/src/settings.rs: UiSettings::from_gmst_map / with_static_defaults` — ESM GMST 優先・無ければ exe 静的デフォルトという原典の解決規則そのもの。静的値に実測注記（iSweetSpotLength* 等は .rdata ポインタ表 0x00f6aeb8〜から同定）がある。
8. **メニュー種別 ID の値そのもの**: `crates/fo3_ui/src/menu_accessors.rs` の 28 クラス＋ `tile_accessors.rs` の TileRect 901 / TileImage 902 / TileText 903 / Tile3D 904 / TileMenu 905 — 値は原典 enum と一致する。原典: `decomp/src/fallout/interface/interface.cpp:35-83`（eMessageMenu=1001 〜 eSPECIALBookMenu=1060）。ただし「ID を返すだけ」問題はモック-3 に別掲。
9. **タイル trait の数値 ID の一部**: `crates/fo3_ui/src/tile_state.rs: INDEX_TRAIT=0xfac, SCROLL_POS_TRAIT=0xfb0, ITEM_ID_TRAIT=0xfaa` — 原典の trait ID 空間（`decomp/src/bsmenu/tile3d.cpp:100-106` で 0xfa3/0xfa9/0xfb2-0xfb4/0xff5 の実使用を確認できる帯域）と整合する数値。名前→ID の完全表は無い（未実装-3）。
10. **setting_collection / registered_float_settings の登録データ**: `crates/fo3_ui/src/registered_float_settings.rs`（4,411 行）— 各 RegisteredFloatSetting に原典 VA と既定値ビットパターンを併記する転写形式で、名前・値のデータとしては原典転写。setting_collection.rs（22,939 行）も同型の大量転写。※これは「データが同じ」であって、それを消費する挙動まで同じとは本節では言わない。
11. **gamepad ボタンビットとデッドゾーン定数**: `crates/fo3_ui/src/gamepad.rs: buttons (L12-27), STICK_DEADZONE=8689.0` — XInput 公開定数と原典 `FUN_0065c280` の比較定数 _DAT_00e067fc の採用。ただしコード→物理対応表はモック-4。

## 2. 原典と違う・モック

### モック-1: container.rs 全体が原典引用ゼロの発明モデル
- Rust: `crates/fo3_ui/src/container.rs: Container / put (L157-169), take, take_all (L1-234 全体)`
- 原典側の裏付けがファイル内に**一切無い**: 他モデルが冒頭に FUN アドレス列挙を持つのに対し、本ファイルの doc は「画面遷移ではないため、モデルでは在庫操作として扱う」という自己判断のみ。特に `put` は「施錠中でも入れる」を許すが、これは原典 ContainerMenu の挙動として未確認の発明である。原典コンテナ処理は `decomp/src/fallout/interface/menus/containermenu.cpp:1-5137` に実在し、照合されていない。窃盗判定（owner あり＋非公共＋非所有者→crime）も単純化された発明式で、原典の所有権・ファクション・友人判定の写しではない。

### モック-2: wv_b14 / vv112 / vv123 群は「イベント文字列を吐く下書き」で、実タイル操作が無い
- Rust: `crates/fo3_ui/src/wv_b14/m11.rs: fill_quests_tab / fill_objectives_tab (冒頭 doc「マップメニュー系の下書き群」)`, `wv_b14/m12.rs: pip_items_update / pip_fill_page / pip_activate`、`vv112_640000/m2.rs:497` には dos 文 `placeholder slot marker; real id is the seam result` が残る。
- 原典では同関数は実 Tile へ SetInt/SetFloat/SetString しリストを実体化する（例: `decomp/src/fallout/interface/interface.cpp:341-367` の Tile::UpdateAll と GetTraitID("_LeftLineLength") 等への実設定）。Rust 側は `events("add_item", 0)` のような名前文字列をコールバックへ流すだけで、タイル・リスト・文字列の実体を持たない。分岐条件の写しとしては読めるが、**挙動としては未接続のモック**であり、他クレートからの消費者も無い（未接続）。

### モック-3: メニュークラス 28 件は「ID 定数を返すだけ」の空シェル
- Rust: `crates/fo3_ui/src/menu_accessors.rs: HudMainMenuState::constant_int_1004 (L203-210), DialogMenuState, MessageMenuState 等 28 クラス全て同型`
- 各クラスはフィールド無し・メソッドは自 ID の定数返し 1 本のみ（ファイル doc 自身が "Its proven member is a constant return, so no field is proven yet" と明記）。HUD 状態供給・会話トピック供給・MessageMenu のボタン処理といったクラス本体の挙動は fo3_ui 内のどこにも無い。ID 値が正しいこと（同じ-8）をもって「メニュークラス実装済み」とは言えない。

### モック-4: gamepad のコード→物理入力対応表は再構成（原典関数の写しではない）
- Rust: `crates/fo3_ui/src/gamepad.rs: PadSource::from_code (冒頭 doc L5-8, 台帳 S8)`
- ファイル自身が「原典のマッピング関数を分離できなかったため、オーナーの実 FalloutPrefs.ini の割当てと FO3 の 360 レイアウトから再構成した」と明記する推測表。実 INI 由来部分は実データだが、原典コードとの一致は未証明。

### モック-5: lockpick 必要スキル表の既定値が未証明のまま本番経路で使われる
- Rust: `crates/fo3_ui/src/lockpick.rs: required_skill (L64-76 の doc が「表のバイナリ値そのものは未確定…従来対応付けを使う (**未証明**)」と明記), LockMenuTables::from_settings`
- 既定では「必要スキル＝バンド最大レベル {0,25,50,75,100}」という対応付けを採用し、`fo3_engine` の gate 判定がこの値を実際に使う。式ではなく**値の発明**であり、原典の実行時テーブルが確定するまでゲートの合否が原典とずれ得る。seam として明示されている点は正直だが、分類はモック。

## 3. 原典と違う・実装ミス

### ミス-1: tile_state の FloatTile が原典 Tile の文字列 trait と action 機構を持たず、型が潰れている
- Rust: `crates/fo3_ui/src/tile_state.rs: FloatTile::get_float / set_float (L1-67)` — trait 値は f32 と bool の 2 種のみ。`set_float` の第 3 引数（原典の即時反映フラグ）は `_immediate` として破棄される。
- 原典: `decomp/src/fallout/interface/interface_rebase_types_Tile.h:101-111` の Tile は SetString(int, const char*, bool) / GetFloat / GetNamedChild / GetTraitID を持ち、文字列 trait と子タイル探索が中核。`decomp/src/bsmenu/tile3d.cpp:45-53` の SetTraitValue も (int, float, const char*) の 3 値型である。文字列 trait を保持できないモデルでは、名前・ファイル名・テキスト系 trait の評価が原理的に再現できない（評価器が fo3_render 側にある現構成では実害はそちらへ移るが、fo3_ui の FloatTile を「タイルモデル」と呼ぶのは過大）。

### ミス-2: tile_state の有効判定バリアントが全部同一実装への別名
- Rust: `crates/fo3_ui/src/tile_state.rs: list_enabled_a / list_view_enabled_a / list_box_enabled_a / list_box_enabled_b / list_view_enabled_b / list_view_enabled_c (L40-67)` — 6 バリアント全てが `tile_enabled` への素通し。原典で別関数として存在した以上、呼び出し側条件（対象タイル種別や trait の違い）が潰れており、少なくとも現時点では区別の喪失。原典側の個別本体との照合跡も無い。

### ミス-3: hacking ブラケットトリックが「ダッド除去のみ」で、アローワンス回復分岐を落としている
- Rust: `crates/fo3_ui/src/hacking.rs: bracket_trick (L645-703), TrickOutcome` — テスト名自体が `bracket_trick_removes_dud_only`（L1061）。台帳 S5 が認めるとおり、原典クリックハンドラの結果選択（ダッド除去／アローワンス回復の確率配分）は未分解で、現実装は除去側だけを返す。原典 HackingMenu のブラケット挙動の一部欠落を「実装済み関数」の形で提供している点がミス分類。

## 4. 未実装

### 未実装-1: タイル XML 評価器・演算子・可視条件評価（fo3_ui 内には存在しない）
- fo3_ui 全体を grep しても XML パーサ／演算子評価／visible 条件評価は無い（lib.rs doc が領分外と宣言）。原典の評価中核は `decomp/src/bsmenu/tile3d.cpp:672-760`（Tile3DCalc::LoadTile / CreateTileNode）および `decomp/src/fallout/interface/interfacemanager.cpp:1-14908` のメニュー管理側にある。本レーン外の fo3_render::menu_tile に後継実装があるため「プロジェクト全体で未実装」とは言わないが、**fo3_ui の分母としては未実装**であり、本節の「同じ」判定は画面提示に及ばない。

### 未実装-2: HUD 状態供給（HUDMainMenu 本体）
- 原典: `decomp/src/fallout/interface/interface_rebase_HUDMainMenu.h` および interface.cpp 内 HUDMainMenu 実装。Rust 側は `HudMainMenuState::constant_int_1004` のみで、HP/AP・コンパス・レティクル・字幕等の状態供給関数は fo3_ui に無い（SEAMS.md S-HUD-1 の供給は fo3_engine/fo3_game 側の担当として記録されている。fo3_ui 分母では未実装）。

### 未実装-3: trait 名→ID の完全対応表（GetTraitID 相当）
- 原典: `decomp/src/fallout/interface/interface_rebase_types_Tile.h:111` の `static int GetTraitID(const char* name)`。Rust 側にあるのは tile_state の 3 定数と、wv_b14/m11 がイベント名として流す "_Title" "_Value" "_CurrentTab" 等の文字列だけで、名前から ID を引く表・関数は fo3_ui に無い。

### 未実装-4: メニュー ID 欠落 15 件
- 原典 enum `decomp/src/fallout/interface/interface.cpp:53-83` に対し、menu_accessors に無いもの: eAudioMenu=1017 / eVideoMenu=1018 / eGameplayMenu=1020 / eBirthSignMenu=1029 / eItemModMenu=1061 / eLoveTesterMenu=1074 / eCompanionWheelMenu=1075 / eTraitSelectMenu=1076 / eRecipeMenu=1077 / eSlotMachineMenu=1080 / eBlackJackMenu=1081 / eRouletteMenu=1082 / eCaravanMenu=1083 / eTraitMenu=1084、および eConsoleMenu=3。うち 1074 以降は Fallout: New Vegas 残滓で FO3 実プレイでは到達しないものを含むが、1017/1018/1020（設定系メニュー）は実在画面であり、SEAMS.md S-GUI-24(b) の「Settings は項目表示のみで実行しても何も起きない」と対応する欠落である。

### 未実装-5: 会話メニュー／クエスト・Pip-Boy のデータ供給モデル（fo3_ui 内）
- DialogMenu のトピック列挙・会話条件、Pip-Boy の Stats/Items/Data 各ページの実データ供給は、fo3_ui では wv_b14 のイベント写し（モック-2）と ID シェル（モック-3）しか無く、実モデルが無い。原典の実体は `decomp/src/fallout/interface/interfacemanager.cpp` 全域と `interface.cpp:8499-8778` 付近の Display 系関数群（FUN_00645380 等の表示アイテム構築）。本番供給は fo3_engine::ui / fo3_game presenter 側に分散しており、fo3_ui 分母では未実装。

### 未実装-6: 原典メニューファイル 4 本のうち CharGen/LevelUp/Computers の本体モデル
- 原典: `decomp/src/fallout/interface/menus/chargenmenu.cpp:1-2178`、`levelupmenu.cpp:1-4214`、`computersmenu.cpp:1-3741`、`containermenu.cpp:1-5137`。fo3_ui に対応する本体モデルがあるのは実質 hacking（ComputersMenu の端末部分）と lockpick のみで、CharGenMenu 本体・LevelUpMenu 本体（スキル配分／パーク選択の状態機械）は fo3_ui に無い（LevelUp は ID シェルのみ）。ContainerMenu はモック-1 の発明モデルに置き換わっている。

## カバレッジ注記（正直さ）

- 全 76 ファイル・51,172 行を通読したわけではない。精読したのは lib.rs / lockpick.rs（冒頭〜seam 部）/ hacking.rs（冒頭・bracket 部）/ barter.rs（冒頭〜価格式）/ container.rs（全）/ tile_state.rs・tile_accessors.rs・menu_accessors.rs（全）/ settings.rs（冒頭）/ ini_registry.rs（該当行）/ gamepad.rs（冒頭）/ wv_b14 m11・m12（冒頭部）。setting_collection.rs（22,939 行）と registered_float_settings.rs（4,411 行）、b116_*、nw_b111_*、vv*/wv* の残りは構造・冒頭 doc・grep ベースの判定で、個別関数の計算トレース照合はしていない。よって「同じ-10」はデータ転写形式への判定に留まる。
- decomp 側も interface.cpp / interfacemanager.cpp（計 23,856 行）の全関数を照合したわけではない。分母として使ったのは enum 列挙・Tile クラス定義・menus/ 4 ファイルの存在と行数までで、個別メニュー関数の本体照合は lockpick/hacking/barter の Rust 側 doc が引く FUN アドレスへの信頼＋スポット確認に依存する。
- HUD／会話／Pip-Boy の「画面として原典と同じか」は fo3_render::menu_tile と fo3_game presenter の監査なしに判定できない。本節の結論は「fo3_ui の数値モデルは概ね原典準拠、タイル提示とメニュー本体は fo3_ui の外か、fo3_ui 内では下書き／シェル／発明のいずれか」までである。


---

# 10-data-save 監査 — fo3_bsa + fo3_vfs + fo3_save + fo3_testbed（アーカイブ形式とセーブ/ロード）

- 対象: `crates/fo3_bsa/`（2,966 行）、`crates/fo3_vfs/`（241 行）、`crates/fo3_save/`（3,442 行）、`crates/fo3_testbed/`（95 行）（PC-local snapshot、HEAD fc16db6 + 未コミット変更含む）。
- 正典: `~/workspace/openfallout3/decomp/`。BSA = `decomp/src/bssystem/archive.cpp`（8,976 行、Archive/ArchiveFile/CompressedArchiveFile の実体）。セーブ = `decomp/src/f3staging/f3blk_006c0000_o2.cpp` の `BGSSaveLoadGame::FUN_006ce8a0` / ヘッダ書込 `FUN_006d24d0` / ロード `FUN_006d08a0`、`f3blk_006c0000_o2_7.cpp` のグローバルデータ dispatch、`f3blk_006e0000_o2.cpp` のバッファ文法群。
- 照合方式: fo3_bsa / fo3_vfs / fo3_testbed は全ファイル読了し、BSA パース経路（ヘッダ→フォルダ記録→ファイル記録→名前表→抽出・解凍）を原典コンストラクタ `FUN_00af7eb0` と端から端まで照合。fo3_save は全モジュール読了し、ファイルレイアウト／ヘッダ／変更レコード／formID 配列／グローバルデータ タイプ 1 を原典関数とフィールド単位で照合。b069_zlib_* は構造と標準表・用途（未接続であること）を確認し、行単位の全数照合はしていない。原典側は 699 関数とされるセーブクラスタ全数ではなく、形式を決める中核関数群（下記引用分）を照合した。
- リード検証結果: SEAMS.md の「F5/F9 クイックセーブはプロジェクト独自形式」という前提は**現在のスナップショットでは誤り**。実経路（対象外クレートだが確認した `crates/fo3_engine/src/save.rs:1-30`）は `fo3_save` の実 `.fos` バイト列を `saves/quicksave.fos` へ書く。ただし往復する状態面は原典のごく一部（下記モック／未実装群）であり、保存先も原典の `My Games/Fallout3/Saves` ではなくカレントディレクトリ配下 `saves/`。S-SAVE-MILESTONE の未復元面は下記未実装 U2 と同根であることを原典・現行コード双方で確認した。

## 件数表

| 分類 | 件数 |
|---|---|
| 原典と同じ | 20 |
| 原典と違う・モック | 7 |
| 原典と違う・実装ミス | 6 |
| 未実装 | 8 |
| 合計 | 41 |

## カバレッジ（クレート別）

| クレート | 対象行数 | 照合範囲 |
|---|---|---|
| fo3_bsa | 2,966 | パース/抽出/ハッシュは全数。b069_zlib_*（約 2,600 行）は標準表と接続状態のみ（実経路未接続のため深追い対象外と判断し明記） |
| fo3_vfs | 241 | 全数 |
| fo3_save | 3,442 | 全モジュール。buffer.rs は文法中核部を照合、テスト専用部は除く |
| fo3_testbed | 95 | 全数 |

---

## 1. 原典と同じ（コンパクトリスト）

### fo3_bsa
1. **BSA ヘッダ 36 バイト解析**: マジック `BSA\0`、バージョン 104 必須、以降 8 × u32 を原典ヘッダ順で読む。`crates/fo3_bsa/src/header.rs: BsaHeader::read (L74-106)` ↔ `decomp/src/bssystem/archive.cpp:7339-7360`（0x24 バイトヘッダ読込・VersionValid 判定）。
2. **フォルダ記録→名前→ファイル記録の逐次読込**: フォルダ記録の offset フィールドを読まず捨て、記録列の直後からフォルダ名（長さ 1 バイト + 文字列）とファイル記録（hash/size/offset 各）を順に読む方式まで原典と一致（原典も offset を使わない）。`crates/fo3_bsa/src/reader.rs: BsaArchive::open (L51-213)` ↔ `decomp/src/bssystem/archive.cpp:7361-7430`。
3. **ファイル名表の読込**: フラグ 0x0002 時に名前表を NUL 終端文字列列として読み、フォルダ名と結合してフルパス化。`reader.rs: open (L51-213)` ↔ `archive.cpp:7431-7450`。
4. **名前ハッシュ ComputeNameHash**: 先頭/末尾/末尾2文字/文字数/中間文字乗算ハッシュ（`c + (h<<6) + (h<<16) - h`）、拡張子コード表 6 件（"", .nif, .kf, .dds, .wav, .adp）と `(i<<5)&0x80` 等のフラグビット加算、バイト配置まで一致。`crates/fo3_bsa/src/hash.rs: name_hash (L52-137)` ↔ `decomp/src/bssystem/archive.cpp:6300-6380`。
5. **パス分割 HashPathComponents**: ドライブ+ディレクトリを対象にし、空なら `"."`、末尾 `\` を 1 つ除去、ファイル側は名前+拡張子。`hash.rs: hash_directory_and_file (L218-225)` ↔ `archive.cpp:921-955`。
6. **圧縮トグル判定**: 実圧縮 = アーカイブフラグ 0x0004 とエントリ size の 0x40000000 ビットの XOR。`reader.rs: extract_file (L214-269)` ↔ `archive.cpp:2461-2480`（`ArchiveStand::CreateArchiveFile`: `IsCompressed() == IsCompressionToggled()` で非圧縮側を選ぶ）。
7. **埋め込み名スキップと zlib 前置サイズ**: フラグ 0x0100 時は先頭の長さ付き名前を読み飛ばし、圧縮時は先頭 4 バイト = 展開後サイズ、残りを zlib 解凍。`reader.rs: extract_file (L214-269)` ↔ `archive.cpp:7751-7790`（`FUN_00afb300` の名前コピー処理）および `archive.cpp:8827-8890`（`FUN_00afc0e0` の inflate 読込）。
8. **アーカイブ検索手順モデル**: 前回ヒットのアーカイブを合体検索で先に試し、失敗したら一覧を順に歩いてフォルダ検索+ファイル検索、ヒットをキャッシュ。`crates/fo3_bsa/src/canon_archive.rs: find_archive (L31-73)` ↔ `archive.cpp:3843-3932`（一覧走査・先頭ヒット方式）。
9. **CRC32 ビットステップ**: 多項式 0xEDB88320 の 8 回展開形。`crates/fo3_bsa/src/crc32.rs: crc32_shift_right_8 (L13-60)`。原典アーカイブ経路では未使用の単体関数として一致（同ファイル冒頭の自認どおり）。

### fo3_vfs
10. **ルーズファイル最優先**: ディスク上のルーズファイルを BSA より先に探す。`crates/fo3_vfs/src/manager.rs: VfsManager::read (L121-141)` ↔ 原典の ArchiveInvalidation による一致エントリ除去 `decomp/src/bssystem/archive.cpp:5135-5200`（`ClearMatchedEntries`）の結果として得られる優先関係と同方向。
11. **パス正規化**: `/`→`\` 置換と小文字化。`manager.rs: normalize_path (L14-16)` ↔ `archive.cpp:9-36`（`GetPathHash` / `CleanPath` の正規化前提）。

### fo3_save
12. **ファイル全体レイアウト**: ヘッダブロック → u8 ボディバージョン → プラグインリスト（セクション） → ディレクトリ 110 バイト → グローバルデータ表 1 → 変更レコード列 → タイプ 1000 表 → formID 配列 1/2 → 末尾文字列表。ディレクトリ 8 フィールド（+0x00 配列開始、+0x04 配列直後、+0x08 表1開始、+0x0C 表1直後、+0x10 レコード直後、+0x14/+0x18/+0x1C 件数）の意味と後方パッチ方式まで一致。`crates/fo3_save/src/file.rs: SaveFile::write/read (L115-276)` ↔ `decomp/src/f3staging/f3blk_006c0000_o2.cpp:13102-13180`（`FUN_006ce8a0`: ヘッダ位置を記録し最後に 0x6e バイトを書き戻す）。
13. **ヘッダセクション**: マジック `FO3SAVEGAME`、バージョン 48、スクリーンショット寸法 2 × u32、セーブカウンタ、プレイヤー名／カルマ称号／レベル（16 ビットマスク）／現在地名／プレイ時間文字列の順序、続く raw 画素（幅×高さ×3）。`crates/fo3_save/src/header.rs: SaveHeader::write/read (L64-118)` ↔ `f3blk_006c0000_o2.cpp:23767-23830`（`FUN_006d24d0`）。
14. **spacer 文法**: セクション・バッファの全原始書込の直後に 0x7C、ファイルへは `[u32 全長][本体]` でフラッシュ。`crates/fo3_save/src/buffer.rs: SaveBuffer (L116-)`、`payload.rs: SpacerReader/SpacerWriter (L27-165)` ↔ `decomp/src/f3staging/f3blk_006e0000_o2.cpp:3656-3670`（`FUN_006e1590`）および同ファイル 7224（spacer 照合）。
15. **変更レコードのフレーミング**: refID は 3 バイト BE 24 ビット、u32 changeFlags、packed バイト = (sizeClass<<6)|formTypeIndex、u8 バージョン 21、サイズクラス別可変長（u8/u16/u32）。`crates/fo3_save/src/record.rs: ChangeRecord::write/read (L145-190)` ↔ `f3blk_006c0000_o2.cpp:13130-13165`（`FUN_006e13b0` でヘッダ組み立て→ `form->SaveGame` → `FUN_006e1360` で書出）。
16. **サイズクラス閾値**: `len<=0xFF→0, <=0xFFFF→1, それ以外→2`。`record.rs: size_class (L120-128)` ↔ `f3blk_006c0000_o2.cpp:2942`（`FUN_006cd5d0`）。
17. **フォームタイプ表 42 件**: index→タイプ ID 表が原典 `DAT_00f6d1d0` と一致し、表に無いタイプはセーブ不可。`record.rs: FORM_TYPE_BY_INDEX (L13-16)` ↔ `f3blk_006c0000_o2.cpp:3172`（`FUN_006d6d50` が同表から前方表を構築、件数 42）。
18. **refID 符号化**: 生成フォーム（0xFF......）は 0x800000 マーカー付きで格納し復号時は表を引かない、それ以外は表引きでミス時 0。保存側は formID 配列 1 へ登録して index を格納値とする。`record.rs: encode_ref_id/decode_ref_id/register_ref_id (L45-118)` ↔ `FUN_006d6d10`/`FUN_006cdf40` の規則（`f3blk_006c0000_o2.cpp:13130-13165` の保存経路および実セーブ Save 34 の 9,746 件分類で裏取り、後述 20）。
19. **グローバルデータ タイプ 1 のフィールド列**: DataHandler+0x194、worldspace（u24be）、グリッド X/Y、親セル（u24be）、位置 12 バイト一括、末尾ブロック（formID/u32/f32/u32/u8）。回転を含まない点まで原典どおり（原典の読込も現在回転を使う）。`crates/fo3_save/src/global_data.rs: PlayerWorldState::encode/decode (L80-160)` ↔ `f3blk_006c0000_o2.cpp:9333`（`FUN_006d13c0` の書込順そのまま）。
20. **実セーブのパース+書き戻しバイト完全一致（パーサ層）**: Save 34（2,691,457 バイト、変更レコード 9,746 件、formID 配列 1 は 16,261 要素）を含む実 `.fos` で全バイト往復が一致する。`crates/fo3_save/tests/save34_real_save.rs: parse_and_byte_roundtrip (L88-92)`。ただしこれは「読んでそのまま書く」層の一致であり、エンジン状態の保存/復元範囲は下記モック・未実装群のとおり別問題。

---

## 2. 原典と違う・モック

### M1. fo3_bsa の「原典写し」群は実経路に接続されていない代物
- `crates/fo3_bsa/src/canon_archive.rs`（`find_archive` / `construct_archive`）、`archive_accessors.rs`、`b069_zlib_*.rs`（計 約 2,900 行）は、外部効果をクロージャ seam に分離した「手順モデル」であり、ツリー内
...[truncated 7899 chars]
---

# 11 SHADERS 監査 (2026-12-24) — シェーダプログラムとシェーディング式

## 対象スナップショット（本節のみ最新版、他節と異なる）

- **本節の対象は新規取得した最新スナップショット** `~/workspace/openfallout3/audit-20261224/pc-local-tree-shaders/`（PC ローカルツリー `A:\Project\open-fallout3-rust`、2026-12-24 12:39–12:40 JST 取得、`make-snapshot-shaders.ps1` 経由、対象クレート: fo3_render / fo3_engine / fo3_game / fo3_nif / fo3_gamebryo_core / fo3_ui、target\ 除外）。主節（01–10）が使う最初のスナップショット（`pc-local-tree/`、12:2x 状態）とは対象状態が異なる。差分はデルタ文書が担う。
- **HEAD**: `fc16db6ebea275e29b7995a7753894aa45926d60`（`fc16db6eb Test-literal follow-ups: ref_vars, script_sources, linked_ref, RefEntry`）
- **git status --porcelain**: 63 行（modified 61 件、untracked 2 件: `check-game.cmd`、`saves/`）。シェーダ関連の未コミット変更: `crates/fo3_render/src/{blend.rs, pipeline.rs, post.rs, rendered_view.rs, shader.wgsl, skinned_shader.wgsl, scene/actor.rs, scene/cell.rs, scene/mesh.rs, scene/mod.rs, scene/traversal.rs, menu_tile/eval.rs}`、`crates/fo3_esm/src/records/image_space.rs`（fo3_esm は本スナップショット未取得のため旧スナップショットで参照）、`crates/fo3_game/src/app/{handler.rs, init.rs, mod.rs, render.rs, state.rs, update.rs}`。
- 原始記録: `~/workspace/openfallout3/audit-20261224/pc-local-tree-shaders/SNAPSHOT-STATE.txt`（HEAD・status 全文・件数・取得時刻）。**本スナップショットはデルタ再監査の共有 to-state として保持する（削除・上書き禁止）。**
- なお実測: 本スナップショットの `fo3_render` は旧スナップショットと**バイト同一**だった（差分が出たのは fo3_engine の 3 ファイルと fo3_game の `ui/mod.rs` のみ）。つまり真っ黒問題は旧スナップショット時点のシェーダコードにも既に存在する形であり、「最新で新たに入った差分」ではない。
- 正典: `~/workspace/openfallout3/decomp/`（`src/bsshader/`、`src/gamebryo2.2/`、`include/`、`src/staging/`）。

## 分担（07 との境界）

- **07-render-nif レーン（`sections/07-render-nif.md`）が所有**: パイプライン生成・ジオメトリ・テクスチャ読込・シーン走査・NIF ブロック解析そのもの。
- **本レーン（11）が所有**: シェーダプログラムそのもの（WGSL 資産・埋め込み文字列）、ライティング／フォグ／スペキュラ等のシェーディング式、ポストプロセス／イメージスペース・チェーンの式と評価順、NIF マテリアル／テクスチャリング・プロパティのうち「どのフィールドがシェーダに届くか／捨てられるか」。
- 重なる箇所（肌 SSS・全画面ブラー・点光源 16 灯）は 07 にも記載があるが、本節では式の項ごとの照合として扱う。

---

# ★ 見出し: ゲーム画面が真っ黒になる原因の追跡（色経路の端から端まで）

オーナー報告: 「いまゲーム画面真っ黒のシェーダーになってしまってる」。本スナップショットで色経路（シーン描画 → マテリアル／ライティング → HDR RT → ポスト／イメージスペース合成 → present）を全段読み、候補を「真っ黒（全画素 0）を完全に説明できる度合い」で順位付けした。**実機実行はしていない（コード読み監査）ため、単独で「これが原因」と確定できる候補は無かった。** 以下、各候補に「コード読みで確定」／「可能性」を明記する。可能性を確定と書くことはしない。

## 経路の確認結果（正常とコード読みで確定した段）

- present 段: `crates/fo3_game/src/app/render.rs: render (L896-897)` — `queue.submit(encoder.finish())` → `output.present()` は存在する。RT ハンドオフ欠落ではない。
- RT 形式段: `crates/fo3_game/src/app/init.rs: GameSession::new_with_preloaded (L131-137, L313-315)` — シーンパイプラインは HDR 形式 `Rgba16Float` で生成され、HUD も同形式、UI はサーフェス形式で合成後に描く。コメント自身が記録する通り「サーフェス形式で作ると初回フレームが wgpu バリデーションで毎回失敗した」形状は**現行コードでは修正済み**（下記候補 4 の否定材料）。
- クリア色段: `crates/fo3_engine/src/loader/cell.rs: clear_color (L692-714)` — フォグ色×0.25／環境色×0.4／既定 (0.12, 0.14, 0.18) のいずれかで、**黒ではない**。よって「シーンが何も描けていない」だけでは画面は暗色になるが純黒にはならない。純黒になるには、その後の合成段が HDR 内容を黒で上書きするか、合成段自体が黒を出す必要がある。
- ライティング段: `crates/fo3_render/src/lighting.rs: LightingUniform::default (L58-68)` — セルライティングが無い場合でも ambient 0.35／dir 0.65 が入る。ライティング式単独では全画素 0 にならない（候補 5 参照）。

## 候補 1（最有力）— ポスト合成のフェード項が全画素を黒に置換しうる構造【構造はコード読みで確定／発火条件は可能性】分類: 原典と違う・実装ミス

- 合成 FS は最終段で無条件に `c = mix(c, params.fade.rgb, clamp(params.fade.a, 0.0, 1.0))` を行う: `crates/fo3_render/src/post.rs: COMPOSITE_FS (L336-340 付近)`。fade 量が 1 で fade 色が黒なら、**シーン・ライティング・露出が何であっても出力は全画素 (0,0,0)** になる。真っ黒を完全に説明できるのは経路上でこの項と候補 2 だけである。
- fade の供給源はアクティブ IMAD の NAM3 のみ: `crates/fo3_render/src/post.rs: ImageSpaceState::evaluate (L148-186)`。そして保持規則は「duration は寿命ではなく、rimod で外されるまで最終キーを保持する」: `post.rs: ImageSpaceState::update (L110-133)`。つまり黒フェード最終キー（量 1）を持つ IMAD が一度積まれ、スクリプト側の RemoveImageSpaceModifier が届かない／EDID 解決がずれる場合、**恒久的に真っ黒**になる設計上の経路が実在する。
- 同期段: `crates/fo3_engine/src/update.rs: GameState::update (L536-563)` — VM の `active_imods`（EDID 文字列）と `ImageSpaceState.active` を EDID 大文字小文字無視で突合し、残ったものだけ保持する。VM 側の除去は `crates/fo3_script/src/functions/magic.rs: (L277-291)` と `scda.rs: (L2224-2235)` に実装があるため、「除去機構が無い」とは言えない。**どの IMAD が・どの場面で残るかは実機ログ無しでは特定できない（可能性）。**
- 原典ではフェードを含むイメージスペース修飾は ImageSpaceManager が効果ごとに Setup／適用し、修飾の適用と解除は TESImageSpaceModifier のアニメーション評価に従う: `decomp/src/bsshader/imagespacemanager.cpp:162-199`（SetupEffects / PrepareEndOfFrameEffects）、`decomp/src/bsshader/imagespacemanager_types_ImageSpaceManager.h:28-87`（効果列挙）。原典に「最終キーを無期限保持する」規則はこの形では存在せず、保持規則は本作が CG00 暗転ループ対策として導入した独自規則である（post.rs コメント自身が経緯を記録）。

## 候補 2 — 合成段そのものが黒クリアで始まり、合成パイプラインが失敗すると純黒が残る【構造はコード読みで確定／失敗の有無は可能性】分類: 原典と違う・実装ミス（候補）

- 合成パスは出力先を `LoadOp::Clear(BLACK)` で始める: `crates/fo3_render/src/post.rs: PostChain::composite (L596-625 付近、合成パス)`。ブライト／ブラー／合成のいずれかのパイプラインが wgpu バリデーションで無効な場合、そのパスは描かれず、最終出力はこの黒クリアのまま present される。UI パスは合成後に `LoadOp::Load` で重なるため（`crates/fo3_game/src/app/render.rs: 2D UI Render Pass (L880-895)`）、「3D 画面だけ真っ黒で UI は出る」症状と整合する。
- 検証可能性: post.rs の埋め込み WGSL 5 本（FULLSCREEN_VS／BRIGHT_FS／BLUR_FS／COMPOSITE_FS／PASSTHROUGH_FS）には、4 WGSL 資産に対する `pipeline.rs` の構文バリデーションテスト（`crates/fo3_render/src/pipeline.rs: (L901-949)`）に相当する**コンパイル検証テストが無い**。COMPOSITE_FS 等が naga で落ちても単体テストは緑のままになる構造である（コード読みで確定）。
- ただし現行の式を目視する限り明白な WGSL 構文エラーは見つからなかった。**「実際に落ちている」ことは可能性の域を出ない。** 実機の wgpu エラーログ確認が最短の切り分けである。

## 候補 3 — IMGS 基礎パラメータの索引付け替えによるグレーディング崩壊【コード読みで確定（索引の不整合）／真っ黒への寄与は可能性】分類: 原典と違う・実装ミス

- `evaluate()` は本番経路で `imgs.bloom_threshold() / bloom_scale() / white() / saturation() / brightness() / contrast()` を使う: `crates/fo3_render/src/post.rs: ImageSpaceState::evaluate (L141-152)`。このうち saturation／brightness／contrast は colour ブロック索引 (25/28/27) に付け替えられた: `crates/fo3_esm/src/records/image_space.rs: IMGS_SATURATION/BRIGHTNESS/CONTRAST (L83-95 付近)`（根拠は原典マネージャの既定ブロック `decomp/src/bsshader/imagespacemanager.cpp:949-989` の colour 既定値）。一方で bloom 系 (2/3/4) と white (6) は、同ファイル自身が「first 集合の個別名は未同定」と宣言する仮説索引のまま本番で消費されている（同ファイル冒頭コメント L29-48）。**同定済みと未同定が混在したまま本番グレーディングに使われていることは確定。**
- 崩壊の形: 合成式 `(c * brightness − 0.5) * contrast + 0.5`（`post.rs: COMPOSITE_FS`）は brightness／contrast の供給値次第で全画素を 0.5 グレーや 0 方向へ潰しうる。ただし既定レコード実測（`crates/fo3_engine/src/image_space.rs: (L22-30)` の DNAM 実測値）では colour 既定が (1.0, 0.5, 1.0, 1.0) 系で、通常セルでは黒にはならない見込み。**真っ黒の単独原因としては弱い（可能性・低）。**
- 付随する確定事実: `post.rs` の単体テスト `imgs()` は旧索引 (11=彩度, 12=明度, 13=コントラスト) でフィールドを組み立てており（`post.rs: tests (L690-700 付近)`）、新索引のアクセサとは食い違う。テストと本番の前提が分裂している。

## 候補 4 — パイプライン形式不一致によるバリデーション失敗【現行コードでは否定材料あり・可能性（低）】

- 歴史的には実在した形状（init.rs コメント L131-137 が記録）。現行では RenderContext／HUD は `Rgba16Float`、PostChain 合成は `config.format`、UI はサーフェス形式と揃っている: `crates/fo3_game/src/app/init.rs: (L137, L314-315)`、`crates/fo3_game/src/app/render.rs: PostChain::new (L91-96)`。残る例外は検証用プローブ類（`playercam_probe.rs`／`streaming_bench.rs` の `Bgra8UnormSrgb`）で本番経路ではない。**本番の真っ黒原因としては否定寄り。**

## 候補 5 — ライティング／フォグ／シャドウの崩壊【いずれも単独では純黒を説明できない・可能性（低）】分類: 原典と違う・実装ミス（各論は後段）

- フォグ: `crates/fo3_render/src/shader.wgsl: fs_main (L255-268)` — fog_far を超えた画素は fog_color へ寄るが、近距離画素は残る。全画面一様な黒にはならない。
- シャドウ: `shader.wgsl: shadow_factor (L70-90)` — 最悪でも指向性光項が 0 になり、環境光項は残る。
- 点光源 0 灯・指向性光 0 のセルでも環境光（XCLL ambient）が残る。**いずれも「暗い」止まりで「真っ黒」の説明にはならない。**

## 切り分け提案（監査の範囲外・実行はしない）

1. 実機ログで wgpu バリデーションエラーの有無を見る（候補 2 の確定／否定が一発で付く）。
2. フレーム時点の `PostParams`（特に `fade[3]` と fade RGB、brightness/contrast）をダンプする（候補 1・3 の確定／否定）。
3. PostChain を迂回して HDR を PASSTHROUGH で出す（合成段かシーン段かの分離）。

---

## カバレッジ（正直申告）

| サブ領域 | 覆盖 |
|---|---|
| WGSL/GLSL 資産＋埋め込みシェーダ文字列 | **全数**（下記列挙 13 プログラム） |
| ポスト／イメージスペース・チェーン（`post.rs`、`ImageSpaceState`） | **全数**（全パス・全 FS を読了） |
| ライティング式（静的／スキニング 2 本の FS） | **全数**（項ごと照合） |
| 空／水／特殊シェーダの有無 | **全数**（対象 6 クレートを sky/water/shader_type で grep） |
| NIF プロパティ→シェーダ変換 | **部分**（`pipeline.rs: ModelUniform`、`scene/mesh.rs: find_texture_paths` 等の主経路のみ） |
| 原典 HLSL 式そのもの | **部分**（出荷 `.pso/.vso` バイナリは decomp に無く、式は逆コンパイル側の定数マップ／マネージャ／記述子からの間接証拠のみ） |
| `image_space_manager.rs`（2,235 行の原典写し） | **部分**（構造と配線有無のみ） |
| 真っ黒原因 | **コード読みのみ**（実機実行・ログ確認はしていない。上記の通り未確定） |

## 列挙（分母）— シェーダユニット 42 件

### WGSL 資産（4 ファイル）
1. `crates/fo3_render/src/shader.wgsl`（273 行）／2. `skinned_shader.wgsl`（286 行）／3. `shadow_shader.wgsl`（21 行）／4. `collision_shader.wgsl`（40 行）

### 埋め込み WGSL 文字列（9 プログラム）
5. `post.rs: FULLSCREEN_VS (L193-204)`／6. `BRIGHT_FS (L211-223)`／7. `BLUR_FS (L225-259)`／8. `COMPOSITE_FS (L261-340)`／9. `PASSTHROUGH_FS (L320-330)`／10. `particle_gpu.rs: PARTICLE_SHADER (L61-83)`／11. `ui/pipeline.rs: shader_source (L238-256 付近)`／12. `fo3_game/src/hud/pipeline.rs: HUD Shader (L31-80 付近)`／13. `Bink Video Shader (L169-218 付近)`

### Rust 側シェーダ関連モジュール／式（17 ユニット）
14. 静的 FS ライティング／15. 静的 FS 点光源＋スペキュラ／16. スキニング VS／17. スキニング FS ライティング／18. スキニング FS 点光源＋スペキュラ／19. `shadow_factor` PCF／20. フォグ式／21. エミッシブ＋グローマップ／22. 肌 wrap/SSS／23. アルファテスト／24. `pipeline.rs: ModelUniform::new_with_tint`／25. `lighting.rs: LightingUniform`／26. `blend.rs`／27. `post.rs: ImageSpaceState::evaluate`／28. `ImageSpaceState::update`（露出順応）／29. `image_space_manager.rs: ImageSpaceManager`（GPU 未配線）／30. `scene/mesh.rs: find_texture_paths / is_skin_subsurface_slot2`

### 原典に存在し対応物を探したもの（12 ユニット）
31. SkyShader／32. WaterShader／33. Lighting30Shader＋BSShaderType ディスパッチ／34. 環境マップ・パララックス・屈折／35. NiTexturingProperty の base 以外のスロット／36. BSShaderTextureSet スロット 3 以降／37. IS 効果群（DOF 等）／38. 目の順応 ISHDRADAPT／39. SpeedTree・TallGrass・DistantTree/LOD シェーダ／40. Precipitation・Beam・Bolt・BloodSplatter・GeometryDecal／41. ShadowSceneNode 系複数光源シャドウ／42. BSShaderNoLightingProperty の無照明＋フォールオフ

## 件数表

| 分類 | 件数 |
|---|---|
| 原典と同じ | 7 |
| 原典と違う・モック | 9 |
| 原典と違う・実装ミス | 11 |
| 未実装 | 15 |
| **合計** | **42** |

## 原典と同じ（compact）

- **アルファテスト 8 関数表**: `crates/fo3_render/src/shader.wgsl: fs_main (L138-160)`、`skinned_shader.wgsl: fs_main (L161-182)`。TEST_ALWAYS/LESS/EQUAL(1/256)/LESS_EQUAL/GREATER/NOT_EQUAL/GREATER_EQUAL/NEVER が両シェーダで一致。
- **ブレンド係数変換**: `crates/fo3_render/src/blend.rs: alpha_function_factor (L43-59), blend_state_from_alpha (L67-83)`。係数番号→係数は Gamebryo `NiAlphaProperty::GetAlphaBlendFuncName (0x00a5cb90)` の名前テーブル順と一致しテストで固定。
- **コリジョンシェーダ**: `crates/fo3_render/src/collision_shader.wgsl: vs_main/fs_main (L27-40)`。頂点色をそのまま出すデバッグ表示で、式の改変なし。
- **シャドウ深度 VS の形**: `crates/fo3_render/src/shadow_shader.wgsl: vs_main (L19-21)`。光源 view_proj × world で深度のみという深度専用パスの形は原典シャドウマップパスと同型（スキニング／アルファテスト欠落は B8）。
- **シネマティック項の順序とティント式**: `crates/fo3_render/src/post.rs: COMPOSITE_FS (L296-340)`。ブルーム加算後 HDR 空間で NTSC 輝度 → 彩度 lerp → ティント lerp（目標 = 輝度 × Tint.rgb）→ `(c*brightness − 0.5)*contrast + 0.5` の順序は、実シェーダ ISHDRBLENDINSHADERCIN.pso / ISCinematic.pso 命令列および原典記述子（post.rs コメントが引く FUN_00b8ee90、入力順 TINT/SATURATION/BRIGHT/CONTRAST）と一致。旧「トーンマップ後 LDR 明度乗算」の白飛び経路は撤廃済み。
- **IMAD キーサンプリング**: `crates/fo3_render/src/post.rs: ImageSpaceState::evaluate (L148-186)` の BNAM/TNAM/NAM3 のキー補間と正規化時刻クランプ自体は原典のキー評価と同型（保持規則の問題は候補 1／B4）。
- **映画提示パススルー**: `crates/fo3_render/src/post.rs: PASSTHROUGH_FS (L320-330), composite_movie (L652-686)`。映画フレームに基礎 IMGS を掛けないのは原典の映画提示が TESImageSpace と結び付かないという調査根拠に基づく是正。

## 原典と違う・モック

### K1. 肌 wrap/SSS の発明定数
- 両主シェーダで `wrap = clamp((NdotL + 0.35) / 1.35)`, `sss = max(wrap − NdotL, 0) * 0.45` という原典根拠の無い定数で肌の散乱を代用。マーカーも `has_glow_map == 2` の流用。
- Rust: `crates/fo3_render/src/shader.wgsl: fs_main (L181-208)`, `skinned_shader.wgsl: fs_main (L190-215 付近)`。
- 正典: 肌は BSShaderType 別の専用シェーダ処理。`decomp/src/bsshader/bsshaderpplightingproperty.cpp:1-3879`、`decomp/src/bsshader/bsshadermanager.cpp`（シェーダ選択機構）。

### K2. LightingUniform 既定値の固定色・固定方向
- セルライティングが無い場合に ambient (0.35,0.35,0.35)、dir 色 0.65、dir 方向 (0.5,0.5,0.8) という固定値で照らす。原典はセル／ワールドのライティングデータが常に供給側にあり、この既定値の出所は無い。
- Rust: `crates/fo3_render/src/lighting.rs: LightingUniform::default (L58-68)`。正典: `decomp/src/bsshader/lighting30shader.cpp:1-6613`（ライティング定数はシーン側から定数マップへ供給される構造）。

### K3. 点光源選定の発明重み（注視点 0.7／カメラ 0.3）
- 16 灯への選定スコアに `focus 距離² × 0.7 + camera 距離² × 0.3` という発明重みを使う（07 の B1 と重なる式側の指摘）。
- Rust: `crates/fo3_render/src/lighting.rs: from_cell_lighting_with_focus (L130-155 付近)`。正典: 光源収集はオブジェクト単位の DynamicEffect 状態による。`decomp/src/bsshader/bsshaderaccumulator.cpp:175-231 付近`（BSShaderLightingProperty のライト管理）。

### K4. 全画面ブラーの中心混合近似（係数 0.15／上限 0.85）
- IMAD BNAM の全画面ブラーをブルームテクスチャとの混合で代用し、係数は実装値。
- Rust: `crates/fo3_render/src/post.rs: COMPOSITE_FS (L266-275 付近)`。正典: `decomp/src/bsshader/imagespaceeffectblur.cpp:1-34`、`decomp/src/imagespaceshaderblur.h`（実ブラーパス構成）。

### K5. ブライトパスの発明式（max チャンネル＋smoothstep 幅 1.0、二重露出）
- `l = max(r,g,b)`, `w = smoothstep(threshold, threshold + 1.0, l)` という形は原典ブルームのブライトパスとの突合なし。さらに BRIGHT_FS で露出を掛け、COMPOSITE_FS でも露出を掛ける二重適用になっている。
- Rust: `crates/fo3_render/src/post.rs: BRIGHT_FS (L211-223), COMPOSITE_FS (L276-285 付近)`。正典: `decomp/src/bsshader/imagespaceeffectbloom.cpp:1-23`、`decomp/src/bsshader/imagespacemanager_types_ImageSpaceManager.h:56-62`（BRIGHTPASS_BLUR3..15 の複数段ブライトパス＋ブラー効果群）。

### K6. スキニング側スペキュラの発明式 `32.0 * gloss`
- 静的側は `pow(NdotH, glossiness)`（glossiness = NiMaterialProperty の値）なのに、スキニング側は `spec_power = max(1.0, 32.0 * gloss)`（法線マップ alpha から線形変換）で全く別の式。どちらかが原典ではなく、少なくともスキニング側は根拠の無い変換。
- Rust: `crates/fo3_render/src/skinned_shader.wgsl: fs_main (L185-190 付近)` vs `shader.wgsl: fs_main (L200-208)`。正典: `decomp/src/bsshader/bsshaderpplightingproperty.cpp`（スペキュラはマテリアル側パラメータで供給）。

### K7. HUD シェーダがテクスチャ色を捨てる
- HUD FS はテクスチャの alpha だけを使い、RGB は uniform 色で置換する。原典 HUD タイルはテクスチャ色そのものを出す。
- Rust: `crates/fo3_game/src/hud/pipeline.rs: HUD Shader fs_main (L65-80 付近)`。正典: `decomp/src/bsshader/tileshader.cpp`（タイルシェーダ）。

### K8. コントラストピボット 0.5 のシーム固定
- COMPOSITE_FS の `(c*brightness − 0.5)*contrast + 0.5` のピボット 0.5 は、コード自身が「供給源未同定のシーム (S18D-1)」と明記する固定値。
- Rust: `crates/fo3_render/src/post.rs: COMPOSITE_FS (L312-340 付近のコメントと式)`。正典: `decomp/src/bsshader/imagespaceeffect.cpp:1-374`（Cinematic 効果のパラメータ供給）。

### K9. パーティクルシェーダの単色乗算のみ
- `tex * vertex_color` だけで、原典パーティクルシェーダが持つライティング／フォグ／ソフト粒子等の項が無い代用シェーダ。
- Rust: `crates/fo3_render/src/particle_gpu.rs: PARTICLE_SHADER fs_main (L69-83)`。正典: `decomp/src/bsshader/particleshader.cpp:1-1388`。

## 原典と違う・実装ミス

### B1. 静的／スキニング間の式分裂（法線 Y・点光源減衰・フォグガード）
- 法線マップ復元: 静的は `normal_sample.rgb * 2 − 1` をそのまま TBN 適用、スキニングは `n_local.y` を反転してから合成する。同一データに対する解釈が逆であり、どちらか一方は必ず違う。
- 点光源減衰: 静的は `pow(1 − d/r, falloff)`（LIGH falloff 指数を使用）、スキニングは `(1 − d/r)²` 固定で falloff を無視する。
- フォグ: 静的はガード無し、スキニングは `cam_dist > fog_near` ガード付き（結果は近距離で一致するが、式の管理が分裂している証拠）。
- Rust: `crates/fo3_render/src/shader.wgsl: fs_main (L163-268)` vs `skinned_shader.wgsl: fs_main (L155-286)`。正典: 両者は同一の BS ライティングシェーダ系（静的／スキニングは頂点段だけが違う）。`decomp/src/bsshader/lighting30shader.cpp:9`（Lighting30Shader::CreateShader）、`decomp/src/bsshader/bsshaderpplightingproperty.cpp`。

### B2. PostParams.white が計算だけされてシェーダで未使用（トーンマップ不在）
- `white` は IMGS から読み、PostParams に載せ、テストでも検証するが、BRIGHT_FS／COMPOSITE_FS のどこからも参照されない。現行合成はトーンマップ無しで `clamp(0,1)` するだけであり、HDR→LDR 変換は原典 HDR 効果の式と一致しない。**白飛び問題の土台（HDR／ブルーム／露出経路）はこの形で未解決のままである**（露出順応の未実装は U1）。
- Rust: `crates/fo3_render/src/post.rs: PostParams::white (L30, L53), ImageSpaceState::evaluate (L143), COMPOSITE_FS (L261-340)`。正典: `decomp/src/bsshader/imagespaceeffecthdr.cpp:1-108`、`decomp/src/bsshader/imagespaceshaderhdr.h`。

### B3. ブラー方向バッファの二重書き（H/V 両パスが最終値で実行される）
- `composite()` は同一エンコーダ記録中に `queue.write_buffer(blur_buffer)` を H 用・V 用と 2 回呼ぶが、queue 書き込みは submit 前に実行されるため、両ブラーパスとも最後に書かれた V 方向の値を読む。分離ブラーになっていない。
- Rust: `crates/fo3_render/src/post.rs: PostChain::composite (L540-595 付近)`。正典: `decomp/src/bsshader/imagespaceeffectblur.cpp:1-34`（方向ごとに独立したパス）。

### B4. IMAD 保持規則とフェード恒久化の経路
- 候補 1 の本体。duration 経過後も最終キーを無期限保持する規則は原典に無く、黒フェード IMAD が残留すると画面が恒久的に黒くなる。
- Rust: `crates/fo3_render/src/post.rs: ImageSpaceState::update/evaluate (L110-186)`、`crates/fo3_engine/src/update.rs: (L536-563)`。正典: `decomp/src/bsshader/imagespacemanager.cpp:240-303`（BeginParamModifiers と修飾の初期化）、`imagespacemanager.cpp:2417-2470`（FUN_00b8cb30: 修飾パラメータへの multiply/add 演算＋重みブレンド — 原典の修飾適用はこの演算型であり、絶対値でのキー保持ではない）。

### B5. NiMaterialProperty.alpha がシェーダに届かない
- パースされるのに ModelUniform へ載らず、出力 alpha は `base_color.a * fade_alpha` のみ。マテリアルの不透明度が描画に反映されない。
- Rust: `crates/fo3_nif/src/blocks/shader.rs: NiMaterialProperty (L97-104, alpha は L102)`、`crates/fo3_render/src/pipeline.rs: ModelUniform::new_with_tint (L56-115)`（alpha を読まない）。正典: `decomp/src/bsshader/bsshaderlightingproperty.cpp`（マテリアルパラメータのシェーダ定数供給）。

### B6. BSShaderNoLightingProperty のメッシュが通常ライティングで描かれる
- テクスチャパスだけ解決され、無照明プロパティのメッシュも主シェーダの全ライティングを受ける。falloff_start/stop_angle、opacity 系フィールドもシェーダに届かない。
- Rust: `crates/fo3_render/src/scene/mesh.rs: find_texture_paths (L379-390 付近)`、`crates/fo3_nif/src/blocks/shader.rs: BSShaderNoLightingProperty (L207-222)`。正典: `decomp/src/bsshader/bsshadernolighting.cpp:1-1722`（専用シェーダが存在する）。

### B7. フォグ式の出所が原典でなく OpenMW で、平面フォグを扱わない
- `pow(clamp((d − near)/(far − near)), power)` はコード自身が OpenMW 由来と書く式。原典側は BSFogProperty が開始距離 `(1 − depth * DAT_010b9e30) * DAT_0103a480`・終了 163840・フォグ平面を持つ構造で、セル XCLL の単純な near/far/power とは供給経路が違う。
- Rust: `crates/fo3_render/src/shader.wgsl: fs_main (L255-268)`、`lighting.rs: from_cell_lighting_with_focus (L100-125 付近)`。正典: `decomp/src/bsshader/bsfogproperty.cpp:5-31`。

### B8. シャドウ深度パスがスキニングとアルファテストを無視する
- 深度シェーダは位置のみで、スキンメッシュはキャスター対象外（scene 側コメントがシームと明記）、アルファテスト付きメッシュ（髪・葉）は実形で深度を書き、主シェーダ側の shadow_factor がその深度と比較する。原典のシャドウは ShadowSceneNode がライトごとに管理する。
- Rust: `crates/fo3_render/src/shadow_shader.wgsl: vs_main (L19-21)`、`crates/fo3_render/src/scene/mod.rs: render_shadow (L800-855)`、`shader.wgsl: shadow_factor (L70-90)`（bias 0.0008・PCF 9 タップ・2048 固定も原典突合なし）。正典: `decomp/src/bsshader/shadowscenenode.cpp`、`decomp/src/bsshader/shadowscenelight.cpp`。

### B9. 埋め込みポスト WGSL にコンパイル検証が無い
- 候補 2 の本体。4 WGSL 資産にはバリデーションテストがあるが post.rs の 5 本には無い。
- Rust: `crates/fo3_render/src/pipeline.rs: (L901-949)`（資産側テスト）に対し `post.rs` 側に相当テスト無し。正典対応なし（工程上の欠陥として記録）。

### B10. IMGS 索引の混在消費（仮説索引の本番使用）
- 候補 3 の本体。bloom/white は未同定の仮説索引、saturation 等は colour 索引という混在が本番 evaluate で使われ、post.rs テストは旧索引前提のまま分裂している。
- Rust: `crates/fo3_render/src/post.rs: ImageSpaceState::evaluate (L141-152), tests (L690-760 付近)`、`crates/fo3_esm/src/records/image_space.rs: (冒頭コメント L29-48, 索引定数 L83-110 付近)`。正典: `decomp/src/bsshader/imagespacemanager.cpp:949-989`。

### B11. エミッシブ／グローの合成条件
- グローマップは `emissive_light = glow_sample.rgb * emissive_color.rgb * emissive_mult` とされ、エミッシブ色が黒のマテリアルではグローマップがあっても発光しない。原典のグローはテクスチャセットのスロットとして独立に加算される経路を持つ。
- Rust: `crates/fo3_render/src/shader.wgsl: fs_main (L245-252)`、`skinned_shader.wgsl: fs_main (同付近)`。正典: `decomp/src/bsshader/bsshadertextureset.cpp`、`decomp/src/bsshader/bsshaderpplightingproperty_passes_1x.cpp`。

## 未実装

### U1. 目の順応 ISHDRADAPT（露出は 1.0 固定）
- 露出は初期値 1.0 から一切動かない（シーム S18D-3 としてコードが明記。これは発明式を避けた fail-closed でありモックではないが、機能としては未実装）。
- Rust: `crates/fo3_render/src/post.rs: ImageSpaceState::update (L110-140)`。正典: `decomp/src/bsshader/imagespaceeffecthdr.cpp:1-108`、`decomp/src/bsshader/imagespaceshaderhdr.h`（ISHDRADAPT の実測輝度駆動）。

### U2. IMAD の IAD 21 スロット＋名前付きスカラープロパティ
- 評価へ混ぜない fail-closed のまま未実装（絶対値代入の旧実装が否定された経緯は post.rs コメントに記録）。
- Rust: `crates/fo3_render/src/post.rs: ImageSpaceState::evaluate (L165-186)`。正典: `decomp/src/bsshader/imagespacemanager.cpp:2417-2470`（FUN_00b8cb30 の演算型が本来の適用形）、`decomp/src/bsshader/imagespaceshaderparam.cpp`。

### U3. IS 効果群の大部分（DOF／RadialBlur／Refraction／SunBeams／GetHit／VATSScan／MotionBlur／VolumetricFog／WaterDisplacement／WaterFFT／Noise／TV／DoubleVision／MenuBG／Map／Interface）
- 原典の効果列挙 34 枠のうち本作の PostChain が持つのは Bloom／HDR（部分）／Cinematic／FullscreenBlur（近似）だけ。残りはシェーダ自体が無い。`image_space_manager.rs` には RadialBlur／DOF 等のパラメータ構造の写しがあるが GPU 経路に配線されていない（U13 と同根）。
- 正典: `decomp/src/bsshader/imagespacemanager_types_ImageSpaceManager.h:28-87`、`decomp/src/bsshader/imagespaceeffectradialblur.cpp:1-359`、`imagespaceeffectsunbeams.cpp:1-371`、`imagespaceeffectvatsscan.cpp:1-70`、`imagespaceeffectwaterdisplacement.cpp:1-1330`、`imagespaceeffecttv.cpp:1-346`、`imagespaceeffectgethit.cpp:1-104`、`imagespaceeffectvolumetricfog.cpp:1-85`、`imagespaceeffectnoise.cpp:1-33`、`imagespaceeffectrefraction.cpp:1-59`。
- Rust: 対応物なし（`crates/fo3_render/src/post.rs` 全体が唯一のポスト経路）。

### U4. SkyShader（空・太陽・月・星）
- シェーダプログラムが存在しない。空はクリア色のみ。
- 正典: `decomp/src/bsshader/skyshader.cpp:2392-2805`（`sky\v\sky.v.hlsl` 等のバリアント要求）。Rust: 対応物なし（6 クレートに sky シェーダ無し）。

### U5. WaterShader（水面）
- 正典: `decomp/src/bsshader/watershader.cpp:467`（WaterShader::CreateShader）、同ファイル全体 1-2524。Rust: 対応物なし。水面メッシュも主シェーダで描かれる。

### U6. BSShaderType ディスパッチ（Lighting30Shader 系の種別別シェーダ）
- 全メッシュが単一の PPLighting 風 WGSL で描かれ、shader_type（Skin 以外）は分岐に使われない。
- Rust: `crates/fo3_render/src/scene/mesh.rs: is_skin_subsurface_slot2 (L471-500 付近)` が唯一の種別利用（14=Skin の判定のみ）。正典: `decomp/src/bsshader/lighting30shader.cpp:9`、`decomp/src/bsshader/bsshadermanager.cpp`。

### U7. 環境マップ／パララックス／屈折（BSShaderPPLightingProperty フィールド）
- `env_map_scale`、`refraction_strength`、`refraction_fire_period`、`parallax_max_passes`、`parallax_scale` はパースされるがシェーダに届かない。
- Rust: `crates/fo3_nif/src/blocks/shader.rs: BSShaderPPLightingProperty (L43-58)`、`crates/fo3_render/src/pipeline.rs: ModelUniform (L16-38)`（該当フィールド無し）。正典: `decomp/src/bsshader/bsshaderpplightingproperty.cpp`、`bsshaderpplightingproperty_passes_1x.cpp`。

### U8. NiTexturingProperty の base 以外のスロット
- dark／detail／gloss／bump／parallax／decal 0-3／shader textures は解決されず、base／normal／glow のみがシェーダへ届く。TexDesc の変換・クランプ・フィルタ指定も届かない。
- Rust: `crates/fo3_nif/src/blocks/texturing.rs: NiTexturingProperty (L134-149)`、`crates/fo3_render/src/scene/mesh.rs: find_texture_paths (L429-470 付近)`。正典: `decomp/src/gamebryo2.2/corelibs/nimain/` の NiTexturingProperty 系および `decomp/src/bsshader/bsshaderutil.cpp`。

### U9. BSShaderTextureSet スロット 3 以降
- スロット 0/1/2 のみ消費。3 以降（環境マップ等）は捨てられる。
- Rust: `crates/fo3_render/src/scene/mesh.rs: find_texture_paths (L393-428 付近)`。正典: `decomp/src/bsshader/bsshadertextureset.cpp`、`bsshadertextureset_types_BSShaderTextureSet.h`。

### U10. SpeedTree（Leaf/Frond/Billboard）・TallGrass・DistantTree/DistantLOD シェーダ
- 正典: `decomp/src/bsshader/speedtreeleafshader.cpp`、`speedtreeshader.cpp:1-10`、`tallgrassshader.cpp:1-2939`、`bsdistanttreeshader.cpp:1-1639`、`distantlodshader.cpp`。Rust: 専用シェーダ無し（草のグループ管理 `crates/fo3_render/src/b022_grass.rs` はシェーダではない）。

### U11. Precipitation・Beam・Bolt・BloodSplatter・GeometryDecal シェーダ
- 正典: `decomp/src/bsshader/precipitationshader.cpp:1-748`、`beamshader.cpp:50-60 付近`、`boltshader.cpp:7`、`bsshaderbloodsplatter.cpp:1-17 関数分`、`geometrydecalshader.cpp`。Rust: 対応物なし。

### U12. ShadowSceneNode 系の複数光源シャドウ
- 現行は指向性光 1 枚・2048 固定のみ。原典のシーンライト単位のシャドウ管理は無い（`shadow_scene.rs` の写しは GPU 描画に配線されていない）。
- 正典: `decomp/src/bsshader/shadowscenenode.cpp`、`shadowscenelight.cpp`。Rust: `crates/fo3_render/src/shadow_scene.rs`（写しのみ）、実描画は `scene/mod.rs: render_shadow`。

### U13. ImageSpaceManager 写しの GPU 未配線
- 原典マネージャのパラメータ修飾・効果管理の写し（2,235 行）は存在するが、本番の提示は別の `ImageSpaceState`＋PostChain であり、写しの SetupEffects 等が画面に効く経路は無い。
- Rust: `crates/fo3_render/src/image_space_manager.rs: ImageSpaceManager (L841-2235)`、`crates/fo3_render/src/lib.rs: (L73-77)`（re-export のみ）。正典: `decomp/src/bsshader/imagespacemanager.cpp:162-199`。

### U14. 天候イメージスペース連鎖（WTHR → IS）のシェーダ側消費
- 屋外の基礎 IS は DefaultImageSpaceExterior へのフォールバック止まりで、気候→天候の時刻帯 IS はシェーダパラメータに届かない（シーム S18D-4）。
- Rust: `crates/fo3_engine/src/image_space.rs: (L1-40)`。正典: `decomp/src/bsshader/imagespacemanager.cpp:570-615 付近`（基礎パラメータブロックのロード）。

### U15. 頂点シェーダ側の原典バリアント群（Beam/Bolt 等の専用 VS、TileShader の本格形）
- U11 と重なるが頂点段として別数え: 本作の VS は主 2 本＋深度＋コリジョン＋フルスクリーンのみで、原典がシェーダ種別ごとに持つ VS バリアント（`decomp/src/bsshader/skyshader.cpp:2392-2500` の SKY.vso/SKYT.vso 等の要求列に代表される種別別プログラム群）に対応物が無い。
- Rust: 列挙 1-13 が全プログラム。正典: `decomp/src/bsshader/bsshader.cpp:7`（BSShader 基底）、`decomp/src/bsshader/bsshadersdm.cpp`。

---

## 総括（本節）

- 件数: 原典と同じ 7／モック 9／実装ミス 11／未実装 15（分母 42）。
- 最悪のクラスタ: (1) ポスト／IS チェーン — 真っ黒候補 1・2 の発生段であり、トーンマップ不在（B2）・露出順応未実装（U1）・IS 効果の大半未実装（U3）が同居する。(2) 単一シェーダへの集約 — 原典の種別別シェーダ群（U4-U7, U10, U11）に対し主シェーダ 2 本で全表面を描き、静的／スキニング間でも式が分裂している（B1）。
- 白飛びの現在状態: 旧「トーンマップ後 LDR 明度乗算」の白飛び経路は撤廃されたが、代わりにトーンマップ自体が無く clamp のみ（B2）＋露出 1.0 固定（U1）であり、HDR 経路は「直った」のではなく「未完成のまま単純化された」状態。
