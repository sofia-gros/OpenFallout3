# S2-VV-91 STATUS — f3blk_00680000_o2 不一致62行の修正

開始: 2026-12-07 23:09 JST / 完了: 2026-12-07 23:31 JST
仕様出典: vv-78/classification.tsv（不一致62行）。各行とも正典本文
(f3_decomp/src/f3staging/f3blk_00680000_o2*.cpp) または仕様内の本文確認記録と
突き合わせて適用。テストログ: ~/workspace/openfallout3/vv-91/cargo-test.log
（全クレート exit=0、件数は下記「テスト結果」参照。ログ裏付けあり）

## 結果サマリ
- **62/62 行に修正を適用**。内訳: 小〜中規模の seam 修正 46件、本体未実装の
  部分下書きへの本体実装 11件 (00686ee0/006908e0/00691390/006931c0/00694950/
  006954a0/0069c6f0/0069d980/0069ecb0/00693aa0/0068f9a0第1段)、pipboy 開閉 2件、
  残りは 0068f9a0 の符号反転等を含む複合修正。
- スクラッチ群 (step2-scratch-*) は git 管理外のためその場で編集し、変更一覧を
  本ファイルに記録。vm-drafts/BASE は git クローンのためローカルコミット
  5450799 (push していない)。PC 側ツリー・MG 凍結ペイロードには触っていない。

## テスト結果 (cargo-test.log 裏付け、全て flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除)
- reatk_b1_680000: 32+21 = 53 passed, 0 failed
- reatk_b1_680000a: 11 (単体) + 19+19+29 = 78 passed, 0 failed
- reatk_b1_680000b: 7 (単体) + 24+24+19 = 74 passed, 0 failed
- reatk_b1_680000c: 12 (単体) + 12+8 = 32 passed, 0 failed
- reatk_b1_680000d: 29 passed, 0 failed
- reatk_b1_680000d2: 18 passed, 0 failed
- b116draft: 1 (単体) + 17+14+9 = 41 passed, 0 failed
- fo3_viewer (vm-drafts/BASE, pipboy フィルタ): 6 passed, 0 failed (新規3件含む)
- 合計 331 passed / 0 failed

## 行別記録 (適用した仕様 / 自己確認 / テスト)
### 680000a (11件)
- 00680ee0: >=count 分岐は tile==cur のときだけ範囲設定+return、他は減算へ fall-through。
- 00683780: set_depth/open_menu/return true を root_float==6006||102 の内側へ。不一致時は delete_menu 経て false。
- 006843b0: half/angle_factor/angle_base を f64 化し period/random/offset/angle を f64 計算・格納点で f32 化。Maximum は正典式 (0.0>clock?0:clock) で NaN を保持。判別テスト: NaN 時刻。
- 006845f0: (diff as i32) → diff.round_ties_even() as i32。戻り値で delta を露出。判別テスト: 3.5→4 / 2.5→2 / -3.5→-4。
- 006855e0: tab_enabled を 7→5 回。
- 00685c60: group/named_defs を末尾 push から比較子順挿入へ (GroupMsg に名前を保持、named_defs は (値,名前) 化)。既存テスト trace_expectations_a の呼び出しも追随。
- 00693950: 選択分岐を Option 同士の直接比較へ (両方 None でも付け替え)。判別テストあり。
- 006995d0: chance = ((rand as f32) as f64 * 2.3283064365386963e-10) as f32、f32 比較。判別テスト: 2^24+1。
- 00699d80: 全処理を tile_present の内側へ。
- 00699dc0: 宛先適用を related が Some の内側へ。
- 0069e4e0: 末尾ブロック全体を flag の内側へ。

### 680000 (3件)
- 00684530: update_stat_tile に id: i32 を追加し base_of(id)/current_of(id) へ。
- 00684cd0: scan_kind_ratio の current を f64 seam 化し difference=((maximum as f64)-current) as f32。
- 00697410: r = ((rnd as f32) as f64 * 2.3283064365386963e-10) as f32。
- 00698310: call17/move/follow を play と同じ条件の内側へ。既存テスト anim_update_gates は旧挙動 (無条件) を期待していたため正典側へ修正。

### b116 (2件)
- 006859c0: stricmp_names を _stricmp 互換へ (折り畳み後バイト列の最初の相違位置の差、終端 0 との差を含む)。判別テスト: 'c' vs 'a' = 2。
- 0069ba80: stamp = ((rand%1000) as f64 * scale_f64) as f32、scale を f64 入力へ。

### 680000b (11件)
- 006811b0: カウンタ零化を d710 && m54<255 の内側へ。判別テストあり。
- 00681540: (1) root_alpha<alpha_limit で bf05a0_alpha を追加 (配置は fa9 設定相当の main_fades 直後)、(2) iface_flags を出力状態に追加し bit2 で &=!8・elapsed で |=0x10000、(3) iface 不在でも call_66a3a0 を記録。
- 006849e0: 戻り/書込値を ((result as f64)+1.0) as f32 へ。既存テスト期待値を 10→11 へ修正。
- 006862f0: deadline = ((ticks as f64)+(tile_secs as f64)*1000.0) as u64。判別テスト: 2^24+1 ticks。
- 00688e30: 書込を 5タブ+2副タブ+root2+子7 (Text/Title×4/Text/Text) へ。既存テスト件数を修正。
- 0068a510: angle = (((rng as u32) as f32) as f64 * 1.462918119976564e-09) as f32。判別テストあり。
- 0068cc10: set_accept を set_enabled と set_callback の間に追加。削除を menu_has_tile でゲート (引数追加、テスト追随)。
- 0068d080: flag 分岐に set_unk2c_text/set_unk30_text を追加。
- 00697b20: factor/scale を f32 入力にし f32 乗算へ。
- 0069a230: EffectIn に context を追加し render_call 直前に m756c = context。
- 0069c470 (m09): detach_root と attach_model の間に detach_scene_child を追加。
- 0069eab0: m7578 を Option<bool> 化し else 側は None (変更なし)。

### 680000c (17件)
- 00683fc0: 後段ゲート専用入力 handler_ok を追加。fader_zero を fader_present で条件化。
- 00685860: old/new の next 存在入力を追加し各ログを条件化。
- 006869d0: キー9/0xb を v==0 の外へ。スクロール節は戻り値 false のまま。繰り返し期限 (repeat_deadline) を KeyState に追加し更新/0リセットをモデル化 (加算量は期限有無で tile 0x1004/0x1005 の整数化)。
- 0068afb0: 適用ループと host_update を has_manager の内側へ。
- 0068beb0: place:true を holder_present でゲート。タイマー停止と since_found クリアを timer_a_running でゲート (引数追加)。
- 0068c840: 座標代入を mouse_down_edge のみへ分離。下限に曲線 seam (min_curve) を適用。
- 0068dfe0: kind9 の loaded = fmin(upper, available)。表示時に gauge = clamp(health / (w!=0?w:1), lo, hi) を計算し AmmoState.gauge へ。
- 0068e980: cycle_target_by_heading の冒頭に音イベント (log 引数追加、テスト追随)。
- 0068ed00: 分岐Aに target_entry_present を追加。
- 006908e0 (部分): 本体 vats_limb_select を新規実装 — (a)早期リターン経路 (種別2で -1、他は種族印で 25/-1)、(b)スティック経路 (軸 32767/4・3/4 閾値、角度45未満・距離非0・重複自己の最小距離、失敗時は最小角度パス)、(c)ホイール経路は各段で選択値を代入する tracked 版 + 末尾ハイライト更新。
- 00692c70: 最上位ゲートを反転 (本体 = mode!=1 && mode!=3 && (mode!=2 || flag_f0)、他は消灯)。第2走査のゲートを再取得条件 (種別を含まない) へ分離。フェード else 側を current==value && value!=255 ではアニメーション中のみ fade_in、それ以外は tile_state!=1 で goto visibility 相当 (無記録) / ==1 で fade_to_value へ再構成。判別テスト: mode 0/1/2 の経路。
- 00694950 (部分): 本体 ray_pick_full を新規実装 — 早期 false、レイ生成、マスク設定、原点スケール、方向係数、セル印でのワールド選択、キャスト、ヒット時のメニュー印クリア・可視性更新・対象切替 (切替先は base キー)。既存 pick_filter/ray_pick を部品として使用。
- 006969b0: value0f8 は種別1+頭部エントリ有でその値、他は先頭部位 (head_value 入力追加)。action2 で前対象が見つからない場合は対象だけ末尾へ移し値不更新。action3 は次の object 有+有効時のみ前進、他は先頭へ。現在対象が一覧に無い場合は選択不変。判別テストあり。
- 00697f00: knob3 回転を knob2 ブロックの内側へ。angle は c1 - ((v/denom) as f64) * c2 (v は f32 化)。判別テストあり。
- 00698b40: PipboyNodes に unk28_set を追加しカリングを条件化 (テスト追随)。
- 0069f540: EffectCtor にテクスチャ保持 f2c4 を追加 (引数 texture_ref、テスト追随)。

### 680000d (13件)
- 00686ee0 (部分): 本体 status_effects_build を新規実装 — pending ゲート、一覧クリア、放射線ステージ (値>0 で生成+蓄積)、タイル32件構築ループ、メイン一覧ループ (ポーションは専用値、他は全名、名前付き効果の連結)、ptile 無しで tile33 高さ0・有りで 0x1006=0、末尾再配置。既存2ヘルパを部品として使用。
- 006880d0: refresh_header イベント追加 (tutorial_notify と days の間)。レベル入力 (level/threshold/タイル値3件) を追加し書式分岐+ tile_1009/100a/100b/100c 書込をモデル化。add_head 13件を個別イベント化。misc ループを固定26回へ。
- 0068f0d0: count を項目ごとの queued_count へ (LimbChance に追加)。マージ段のタイル副作用 (相手タイル無しで生成、種別1は自タイルへ・他は相手タイルへ trait 0 書込) と末尾の項目タイル生成を log でモデル化 (log 引数追加、テスト追随)。
- 0068f570: bound_x>=1.0 で副作用なし・result 0.0 の早期 return。maximum_after_call 入力で最大値の書換えをモデル化。
- 0068f9a0 (部分+符号反転): marker_offset の符号を正典どおりへ入替え (3..12/14: x は >半幅で +100 他は -100、y は +50/-50。1/2 の y は +100/-100)。比較を float 対 int 半幅へ。既存テスト期待値を正典側へ修正。marker_visibility_fx を追加 (画面外で tile_fade_out、可視で trait 書込値 4.0/1.0 を返す)。第1段ループ marker_stage1 を新規実装 (場面解決3経路、投影、画面座標変換、方向、印、名前/割合3分岐)。
- 006931c0 (部分): 本体 vats_main_update を新規実装 — 状態1点灯経路、lit 解除経路、未完了時の状態3遷移、肢値取得、印位置でのマーカー更新、開始失敗処理、命中率再計算、末尾呼び出し2件、完了ブロックの現在対象選択 (ヘッダー<300 かつ前回対象でない→25、前回対象→前回選択、torso→26、他→部位値)、状態2遷移、可視性更新、状態3の戻り。既存2ヘルパは部品。
- 00694f20: queue_cancel の1回目の除去を末尾文字列一致 (last_text_matches 引数) でのみへ (テスト追随)。queue_add にテキスト構築を実装 (QueueAddText: 部位名経路の条件群、引けない場合は即 return、種別!=2 で戦闘対象名連結)。型付き+追加エントリで queue_count += 2。
- 006954a0 (部分): 本体 vats_update を新規実装 — ゲート (既存 vats_update_gate を使用)、スティック軸7/8/9/10 (閾値印・時刻、離脱で選択処理)、体力タイル (検出印2件書込)、APタイル、入力状態機械 (確定キーで遷移+キュー確定+命中率再計算)、部位選択呼び出し (false で return)、コスト計算、攻撃コマンド構築 (近接ランダム部位 100/件数、アクションコード、第2アクションロール、登録後の部位値補正、成功判定、キュー振分)、失敗分岐 (AP不足音+タイル、弾薬ゼロ文)。比率2ヘルパは部品のまま。
- 0069a8a0: IfacePassIn に renderer_mode200_zero を追加し setup_group を条件化 (テスト追随)。
- 0069bde0: char_setup_events に menu_node_present を追加し uncull_menu を条件化 (テスト追随)。fov_angle を double 計算へ (下記 0069c6f0/0069d980 と共通ヘルパ)。
- 0069c6f0 (部分): 本体 race_preview_setup を新規実装 — 印クリア、時刻+乱数印、矩形、モデル読込とスケール絶対値、ボタン/グロー8件、回転合成、カメラ+frustum、形状分岐、ZBuffer 付与、登録失敗時の点光源一式、末尾呼び出し。共有ヘルパ使用。
- 0069d980 (部分): 本体 power_menu_setup を新規実装 — 印2件、ルート読込/生成、名前取得と形状解決、回転合成、移動と更新、カメラ (ポート/回転/lod/frustum)、形状処理とプロパティ、末尾呼び出し、保持対象の退避と遠方移動、登録失敗時のフォールバック2件、印解除、矩形取得。
- 0069ecb0 (部分): 本体 controller_body を新規実装 — 子走査 (素材変換成功で part_enables 駆動、特殊でない子へ印)、mode 0 の部位名ブロック15回 (一致で印を落とし他は立てる)。既存3ヘルパを部品として使用。

### 680000d2 (2件)
- 00691390 (部分): center_panel_x を ((width/2) as f32) - ... へ (整数除算)。本体 vats_menu_init を新規実装 — メニュー取得分岐 (ID不一致は tile 有で削除し false)、効果スポーン、全対象適用2種、音、構築列20段 (段失敗で false)、テクスチャ生成と有効化、出力失敗時の後始末+false、最終ブロック (印初期化、選択、入場音、フラグクリア、時刻印、コスト、文字列群ゲート、末尾呼び出し) で true。既存ヘルパ群は部品。
- 00693aa0 (部分): 本体 collect_targets_full を新規実装 — ready 印で即 true、カメラ変換、リスト初期化、第1パス生成記録 (種別1: 武器パーツは部位14・骨パーツは走査位置、パーツ空は種別2で部位-1)、第2パスの種別2生成、未発見時の射線クエリ2ブロック、フォールバック、found 合成。既存ヘルパ (collect_first_pass/second_pass_accepted/ray_found) を部品として使用。

### pipboy 開閉 (2件) — vm-drafts/BASE crates/fo3_viewer/src/pipboy.rs、コミット 5450799
- 正典本文で自己確認: 006988b0 は f3blk_00680000_o2.cpp 10777行〜、006989d0 は 17628行〜 (入れ子の anim 第2呼び出し・m_28 内の再入れ子 if まで確認)。
- 006988b0 (閉側): PipBoyState::toggle の閉経路として実装 — menu_present (unk28 相当) が無ければ無動作、両ノード有で両 flags &= ~1、cleanup、大域フラグ2件立て、入力通知、効果音の停止/リセット/差替/再生、ランダム効果開始、タイル有効化、イメージ空間モディファイア解決 (フラグ無で None、有で保持済み/生成) と適用、係数 0.0 化、係数フラグ解除。順序を fx_events に記録。
- 006989d0 (開側): toggle の開経路として実装 — player_raised で両ノード flags |=1 / &=~1、anim 有で (再生中でなければ準備) グループ再生2件+三人称で追加再生、menu 有で効果音取得・再生、保持音の停止/リセット、追加ノード3件の flags |=1、後処理2件、大域フラグ解除、係数フラグ立て。
- 判別テスト3件: 閉側の順序と値、メニュー無しで副作用ゼロ、開側の順序と値。全て通過 (上記 6 passed に含む)。

## 仕様との差異・注記
- 006989d0 の追加ノード3件の flags 操作は正典では m_28 ブロック内の再入れ子 if(m_28) 配下だが、同条件のため単一ブロックで実装した (観測差なし)。
- 本体実装 (部分下書き11件+pipboy) は各下書きの既存様式 (seam 入力 + イベント列モデル) に合わせた実装であり、実エンジン接続は統合フェーズの作業として残る。これは下書きの性質そのもので、要素列・順序・条件は仕様と正典本文に合わせた。
- 006869d0 の繰り返し期限: 仕様の「値が変化したら」をスクロール適用節で解釈した (期限加算量の選択規則と 0 リセットは仕様どおり)。
- 0068f570 の早期 return 時 limb は -1 とした (後段全体が bound_x<1.0 の内側にあるため)。
- 精度行は全て型宣言と格納点の両方で確認した (f64 化は格納点でのみ f32 化、fistp 行は round_ties_even)。
