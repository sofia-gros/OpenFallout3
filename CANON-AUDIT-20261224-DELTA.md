# OpenFallout3 原典照合棚卸し — 差分再監査 CANON-AUDIT-20261224-DELTA

監査日: 2026-12-24
本書は本編 `CANON-AUDIT-20261224.md` の差分文書である。本編の本体（第01〜10節）は第1スナップショットの監査のままであり、全量の再監査はしていない。本書は (1) スナップショット間の変更単位だけの再監査と、(2) オーナー報告の症状3件（最新コードで診断）の headline を収める。

## 状態 (from / to)

- **from = 第1スナップショット**: PC ローカルツリー `A:\Project\open-fallout3-rust`、2026-12-24 12:1x〜12:2x JST 取得。HEAD `fc16db6ebea275e29b7995a7753894aa45926d60`、未コミット変更 修正57件＋未追跡2件。
- **to = 最新スナップショット**: 同ツリー、2026-12-24 12:39〜12:40 JST 取得（`pc-local-tree-shaders/`、SNAPSHOT-STATE.txt）。HEAD 同一、未コミット変更 modified 61件＋untracked 2件。
- 両スナップショットともコミットは進んでおらず、差分は全て作業ツリー内の未コミット変更の進展である。

## 変更ファイル一覧（実測）

内容が変わったファイルは、取得した6クレート（fo3_render / fo3_engine / fo3_game / fo3_nif / fo3_gamebryo_core / fo3_ui）の `diff -rq` 全走査で次の4件のみ:

| ファイル | 変更単位 | 再監査 |
|---|---:|---|
| `crates/fo3_engine/src/action/interact.rs` | 3 | 第3部 |
| `crates/fo3_engine/src/ui/dialog.rs` | 4 | 第3部 |
| `crates/fo3_engine/src/update.rs` | 1 | 第3部 |
| `crates/fo3_game/src/ui/mod.rs` | 1 | 第3部 |

- fo3_render / fo3_nif / fo3_gamebryo_core / fo3_ui は全ファイルがバイト同一。
- git status 上だけ変化した3件（`crates/fo3_game/src/dialog_presenter.rs`、`crates/fo3_game/src/menu_presenter.rs`、`crates/fo3_render/src/rendered_view.rs`）は内容がバイト同一であり、再監査対象外（第3部に確認記録）。
- 最新スナップショットに収録されていない9クレート（fo3_bsa / fo3_combat / fo3_esm / fo3_navigation / fo3_physics / fo3_save / fo3_script / fo3_testbed / fo3_vfs）は、git status の一覧が両時点で同一であることだけが確認でき、内容差分は検証不能である（推測はしていない）。

## 症状診断の置き場

症状3件はいずれも最新スナップショット（to 状態）で診断した。
- 症状#1（画面真っ黒・シェーダー）: シェーダー全数監査は本編第11節（対象は to 状態）。本書第1部はその headline の要約。
- 症状#2（顔が前にぐるぐる回る）: 本書第2部その1（全文）。
- 症状#3（CG01 の Dad/Amata 会話が終わらない）: 本書第2部その2（全文）。
- 各症状について、第1スナップショット（from 状態）にも同一の乖離コードが存在するかを併記した。

---

# 第1部 症状#1: ゲーム画面が真っ黒（シェーダー）— headline 要約

全文は本編 `CANON-AUDIT-20261224.md` 第11節（対象: 最新スナップショット）。件数: 原典と同じ 7 / モック 9 / 実装ミス 11 / 未実装 15（分母42）。

コード読みの範囲では単独で確定できる原因は無く、候補を「真っ黒をどれだけ完全に説明できるか」で順位付けした（各候補に確定度を明記）:

1. **最有力【構造は確定／発火は可能性】実装ミス** — 合成 FS のフェード項 `mix(c, fade.rgb, fade.a)`（`crates/fo3_render/src/post.rs` の COMPOSITE_FS）が、量1・黒で全画素を黒へ置換できる唯一級の項。移植独自の IMAD 保持規則（duration 経過後も次の rimod まで最終キーを保持。原典 `decomp/src/.../imagespacemanager.cpp:2417-2470` の演算型には無い）と組み合わさると、黒フェード IMAD の残留で恒久的に真っ黒になる経路が実在する。
2. **【構造は確定／失敗有無は可能性】実装ミス候補** — 合成パスは黒クリアで開始され、合成パイプラインがバリデーションで落ちれば純黒が present される。埋め込みポスト WGSL 5本にはコンパイル検証テストが無い。
3. **【不整合は確定／寄与は可能性・低】** — IMGS 索引の混在消費（一部パラメータは付け替え済み、bloom/white は未同定の仮説索引のまま本番使用）。
4. 形式不一致（Rgba16Float 化）は現行で修正済み＝否定寄り。フォグ／シャドウ／ライティングの崩壊はいずれも「暗い」止まりで純黒を説明できない。

なお実測として、最新スナップショットの fo3_render は第1スナップショットとバイト同一であり、真っ黒問題は「最新の差分で入った」ものではなく旧状態から存在する形である。切り分け提案（実機ログの wgpu エラー確認、PostParams ダンプ、PASSTHROUGH 迂回）は本編第11節に記載。

シェーダー全体の最悪クラスタはポスト/イメージスペースチェーン: トーンマップ不在（PostParams.white は計算のみでシェーダ未使用、合成は clamp のみ）、露出順応 ISHDRADAPT 未実装（1.0固定）、IS 効果の大半が未実装。白飛びは「直った」のではなく HDR 経路が未完成のまま単純化された状態にある。

---

# 第2部その1 症状#2: 顔が前にぐるぐる回る（全文）

# 症状 #2: 顔が前にぐるぐる回る — 監査セクション 12

## 監査したスナップショット状態

- 最新スナップショット `pc-local-tree-shaders/` を監査した。監査開始時点では構築中だったが、監査中に完成し、`SNAPSHOT-STATE.txt` が存在することを確認した。その内容: スナップショット時刻 2026-12-24 12:39–12:40 JST、取得元 PC ローカルツリー `A:\Project\open-fallout3-rust`、HEAD `fc16db6ebea275e29b7995a7753894aa45926d60`、git status は modified 61 件 + untracked 2 件。本節の全判定はこの最新スナップショットに基づく（`fo3_game` は到着した `parts/crate-fo3_game.tar.gz` の内容と、展開後のツリーの両方で確認し一致）。
- 第1スナップショット `pc-local-tree/open-fallout3-rust/` はコード配置の棚卸しに使った。

## HEADLINE

**原因は `fo3_engine::look_at::apply_head_tracking` の頭部追従が、誤差を「現在の頭の向き」ではなく「体の向き」から計算しながら、補正回転を現在の頭ワールド回転へ毎フレーム乗算合成することによる回転の蓄積（フィードバックループ）である。分類: 原典と違う・実装ミス。「コード読みで確定」。**

特に pitch（前後回転）成分は構造的に永遠に収束しない: 体は pitch を持たないため、目標の高さ方向の角度差は頭がどれだけ回っても減らず、毎フレーム同じ pitch 補正が頭へ加算され続ける。目標が頭より低ければ頭は前方へ、高ければ後方へ、フレームレート比例の速度で回り続ける — 症状「顔が前にぐるぐる回る」と一致する。

### 蓄積ループの実証（最新スナップショット、1フレームの流れ）

1. 呼び出し: `crates/fo3_engine/src/update_actors.rs:323` で `actor.update(dt, ...)` がポーズを評価し、その直後 `:330` で `crate::look_at::apply_head_tracking(actor, tp)` が毎フレーム呼ばれる（目標がある限り。目標が無い場合のみ `:331` で `clear_head_tracking`）。
2. ポーズ評価時に前フレームの上書きが再投入される: `crates/fo3_render/src/scene/actor.rs:167-176`（`RenderActorInstance::update`）— `self.post_head_override` があれば `anim_pose.overrides["Bip01 Head"]` へ再挿入する。コメント自体が「アニメーション更新の後に頭部視線追従を合成する」ための保持と明記している。
3. 現在の頭ワールド回転の読み取りは上書き込み: `crates/fo3_engine/src/look_at.rs:157-163`（`apply_head_tracking`）が `camera_node_pose(..., "Bip01 Head")` で頭ワールド回転を読む。これは `crates/fo3_engine/src/player/pose.rs:20-38`（`camera_node_pose`）→ `recompute_bone_world_maps_with_pose` 経由で、`crates/fo3_render/src/scene/bones.rs:189-198`（`lookup_override`）が `pose.overrides` をローカル変換へ適用する。つまり読み取る `head.world_rotation` には前フレームの補正 `q` が既に含まれている。
4. ところが誤差は頭ではなく体から計算する: `look_at.rs:182` の正面ベクトル `f = actor.world_transform.rotation * Vec3::Y`（体の向き）に対し、`:185-196` で yaw 誤差、`:198-203` で pitch 誤差（`pd - pf`）を計算する。頭が既に補正済みでも誤差は減らない。早期リターン（`:214`、`yaw/pitch` 共に `1e-4` 未満）は誤差が体基準であるため、目標が体の正面・水平に来ない限り発火しない。
5. 補正を現在値へ乗算して絶対値のように書き戻す: `look_at.rs:217-221` — `delta = Quat::from_axis_angle(right, pitch) * Quat::from_rotation_z(yaw)`、`desired_world = Mat3::from_quat(delta) * head.world_rotation`（前フレーム補正込みの現在値へさらに `delta` を掛ける）、`local = neck.world_rotation.inverse() * desired_world` を新しい `post_head_override` とし、`:222-229` で `anim_pose.overrides["Bip01 Head"]` へも直接挿入する。

結果として `q_N ≈ delta_local × q_{N-1}` となり、静止した目標・静止したアクターでも頭は毎フレーム `delta` 分ずつ回転し続ける。クランプ（`look_at.rs:44-46`、`HEAD_YAW_LIMIT = 1.15` / `HEAD_PITCH_LIMIT = 0.55` rad）は1フレームあたりの加算量を制限するだけで、蓄積そのものは止めない（最大で pitch 0.55 rad/フレーム ≈ 60fps で 33 rad/s）。

### なぜ「前へ」回るのか（pitch 成分）

- 体の回転は Z 軸 yaw のみ（`look_at.rs:134-149` の `apply_body_facing` も `Mat3::from_rotation_z(yaw)` の絶対設定）で、`f.z = 0`、すなわち `pf ≈ 0`。よって `pitch_err = pd`（目標への仰角そのもの）が毎フレームそのまま加算される。
- 目標位置は `look_at.rs:124-145`（`look_target_position`）: プレイヤーは `player_camera.current_eye`、NPC は足元 + `NPC_EYE_HEIGHT = 108.0`。`Bip01 Head` ボーンのワールド Z はこれらと一般に一致しないため、会話・注視が発生した時点で高さ差が残り、符号に応じた方向へ頭が転がり続ける。目標が頭より低い配置では前方回転になる。
- yaw 成分も同じ欠陥を持つが、経路が無く着席でもない場合は `apply_body_facing`（`update_actors.rs:276-281`）が体ごと目標へ向けるため yaw 誤差は消えやすい。一方、経路追従中・家具着席中は体が回らないので yaw も蓄積し、横回転のぐるぐるも起こり得る。

### 供給源（いつ発火するか）

`AiManager::look_targets`（`crates/fo3_engine/src/ai.rs:168`）が供給源で、会話相手の相互登録（`ai.rs:965`, `:986-1000`）とスクリプト `Look` の消費で立つ。死んでいない・プレイヤー所有でないアクターに目標がある全フレームで発火する（`update_actors.rs:216`, `:328-332`）。

## 正典側（原典は蓄積しない）

- アニメーション評価は絶対値設定: `decomp/src/gamebryo2.2/corelibs/nianimation/nitransforminterpolator.cpp:20-55`（`NiTransformInterpolator::Update`）は時刻に対する補間結果を `value = m_kDefaultTransform` と代入で返す。前フレームの出力へ差分を加算する構造は無い。
- ヘッドトラッキングはプロセスが「目標参照」を管理する方式: `decomp/src/fallout/ai/processlists_private/processlists_BaseProcess.h:124-137`（`HeadTrackType`: DEFAULT / ACTION / COMBAT / DIALOG / SCRIPT / PROCEDURE）と `:567-581`（`SetTargetReferenceByIndex(HeadTrackType, TESObjectREFR*)`、`ResetHeadTrackingTarget()`、`GetCurrentHeadTrackTargetByType()`）。頭の向きは目標から決まる状態であり、ボーン回転をフレームごとに加算していく方式ではない。
- FaceGen 側の頭部追従もフラグ管理: `decomp/src/fallout_shared/facegen/bsfacegenninode.cpp:47-49`（`FUN_00663a10(bool abShouldHeadTrack)` は `this + 0x189` へ bool を書くだけ）。
- なお decomp 内に「頭ボーンの現在回転へ目標との差分回転を毎フレーム乗算する」実装は見つからなかった（`HeadTrack` / `Bip01 Head` の全数検索で確認した範囲）。

対比すると、ポート側の欠陥は2点の複合である: (1) 誤差の基準が頭ではなく体であること、(2) その誤差を「絶対的な目標回転」としてではなく現在回転への乗算差分として書き戻し、しかも書き戻した値を次フレームの現在値として読み直すこと。どちらか一方だけでも（誤差を頭基準にする、または補正をバインド/クリップポーズ基準の絶対値にする）蓄積は止まる。

## 候補の順位付け

### 候補1（確定）: `apply_head_tracking` の蓄積フィードバック — 分類: 原典と違う・実装ミス

- 根拠は上記 HEADLINE の1〜5の連鎖で、関係ファイル全てをコード読みで確認済み。「コード読みで確定」。
- 症状の全特徴（連続回転・前方回転・静止目標でも止まらない・フレームレート比例の速さ）を単独で完全に説明する。

### 候補2（否定）: chargen / 顔プレビューの回転蓄積 — 該当なし

- `crates/fo3_game/src/face_presenter.rs:221-222` の顔ビューカメラは `camera.yaw = FRAC_PI_2 - 0.24`、`camera.pitch = 0.04` の定数を毎回絶対設定するのみ。`crates/fo3_game/src/face_presenter/projector.rs:131-132` も `camera.yaw = FRAC_PI_2`、`camera.pitch = 0.0` の定数設定のみ。
- `crates/fo3_game/src/face_presenter/head_scene.rs` 全体（`build_head_scene`）に回転の加算・時刻依存の更新は無い（シーン構築は静的で、`NiTransform::default()` でアクターを1回置くだけ、同ファイル `:246-269` の `scene.add_actor`）。
- よって顔プレビュー側に「ぐるぐる回る」原因は無い。症状の発生箇所がキャラメイク画面ではなくワールド内の NPC の頭であれば候補1で確定する。発生箇所がキャラメイク画面のプレビューそのものだった場合は、本監査の範囲では原因を特定できていない（その場合の切り分けは実機での発生箇所確認が要る）— これは「可能性」の留保であり、候補1の確定度を下げるものではない（候補1はワールド内 NPC 頭部で無条件に発火する）。

### 候補3（否定）: アニメーション評価側の汎用的な回転蓄積

- `crates/fo3_render/src/scene/actor.rs:139-165`（`RenderActorInstance::update`）: シーケンスマネージャ／プレイヤーは毎回新しい `anim_pose` を評価し直す（`seq_mgr.update(dt)` の戻り値で置換、ブレンド時も新規ポーズ同士の合成）。クリップ評価自体に前フレーム姿勢への加算は無い。蓄積が入るのは同関数 `:167-176` の `post_head_override` 再投入だけであり、それは候補1の経路の一部である。
- `fo3_gamebryo_core` の NiNode/変換合成にも回転の加算蓄積は見つからなかった（`rotation` の加算パターン検索で該当なし）。

## 第1スナップショットにも同じコードがあるか

**ある。完全に同じである。**

最新スナップショット（`pc-local-tree-shaders/`）と第1スナップショット（`pc-local-tree/open-fallout3-rust/`）の間で、関係ファイル8件全てを `diff` し、全て IDENTICAL だった:

- `crates/fo3_engine/src/look_at.rs`（欠陥本体 `apply_head_tracking` を含む）
- `crates/fo3_engine/src/update_actors.rs`（呼び出し側）
- `crates/fo3_engine/src/player/pose.rs`（`camera_node_pose`）
- `crates/fo3_render/src/scene/actor.rs`（`post_head_override` 再投入）
- `crates/fo3_render/src/scene/bones.rs`（`lookup_override`）
- `crates/fo3_game/src/face_presenter.rs`
- `crates/fo3_game/src/face_presenter/head_scene.rs`
- `crates/fo3_game/src/face_presenter/projector.rs`

つまりこの欠陥は最新スナップショットで新規に入ったものではなく、第1スナップショットの時点から存在する既存の実装ミスである。

## 分類サマリ

| 対象 | 分類 | 確度 |
|---|---|---|
| `fo3_engine::look_at::apply_head_tracking` の頭部追従（蓄積フィードバック） | 原典と違う・実装ミス | コード読みで確定 |
| chargen 顔プレビュー（`face_presenter` / `projector`）の回転 | 原典と同じ（回転蓄積なし、定数の絶対設定のみ） | コード読みで確定 |
| クリップ評価（`RenderActorInstance::update` のポーズ再評価） | 原典と同じ（毎フレーム絶対評価） | コード読みで確定 |

---

# 第2部その2 症状#3: CG01 の Dad/Amata 会話が終わらない（全文）

# 13. 症状監査 #3 — CG01（誕生日）の Dad / Amata 会話がどの選択肢を選んでも終わらない

- 症状（本人報告）: CG01 の Dad・Amata との会話で「どの選択肢を選んでも終わる選択肢がない」。一覧がループし続ける。
- 監査したスナップショット状態: **最新スナップショット `pc-local-tree-shaders/`（2026-12-24 12:39–12:40 JST、HEAD `fc16db6`＋未コミット変更61件）を正とする**。ただしこのスナップショットは fo3_render / fo3_engine / fo3_game / fo3_nif / fo3_gamebryo_core / fo3_ui の6クレートのみで、**fo3_esm は含まれない**（`SNAPSHOT-STATE.txt` 記載どおり）。fo3_esm 側（INFO パーサ `records/dial.rs`、`query.rs: find_npc_dialogue`）のコード読みは第1スナップショット `pc-local-tree/` の同ファイルで代用し、その旨を各所に明記する。消費側（fo3_engine / fo3_game）は最新スナップショットで直接確認した。
- 実データ検証: VM 常駐の出荷データ `~/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm` を自作パーサで線形走査し、DIAL/INFO の DATA バイトを実測した（718,952 レコード走査）。
- 分類: 1. 原典と同じ / 2. 原典と違う・モック / 3. 原典と違う・実装ミス / 4. 未実装

---

## HEADLINE — 終了経路は3箇所で同時に断たれている（いずれも最新版で確定）

会話を終わらせる正典の出口は「GOODBYE 選択肢を選ぶ」ことだが、最新版では **(A) GOODBYE トピックが一覧に一切入らない**、**(B) 入ったとしても Goodbye フラグが誤読で立たない経路がある**、**(C) 旧版で症状を隠していたモック自動付加＋Escape 離脱が最新版で両方とも撤去された**。残る唯一の出口（トピック0件での自動終了）も、応答後に TopLevel 一覧へ復帰する実装のため到達不能。結果として CG01 の Dad / Amata 会話は構造的に無限ループする。

### 正典側の終了機構

- INFO の DATA は4バイトで、**byte2 が flags**（byte0=type、byte1=nextSpeaker、byte2=flags、byte3=DialogueMetadata）。`decomp/include/TopicInfoData.h:7-11`（`char type +0x0 / nextSpeaker +0x1 / flags +0x2 / DialogueMetadata +0x3`、sizeof 0x4）。実体側の再構成でも同じ並び: `decomp/src/f3staging/f3blk_00560000_o2.cpp:29733-29735`（`struct TopicInfoData { unsigned char type, nextSpeaker, flags, flags2; }`）、`TESTopicInfo` では `m_bGoodbye`（+0x22）という専用 bool と `m_Data`（+0x23）が別に存在する: `decomp/include/TESTopicInfo.h:15,55`。
- メニュー項目構築は Goodbye を特別扱いする: `decomp/src/f3staging/f3blk_006c0000_o2.cpp:26806`（`IsGoodbye(data) = data[0x25] & 0x10` ※メモリ内 `m_Data.flags` 位置）、同 `:26859-26871`（汎用トピックでは Goodbye でない INFO を汎用 GOODBYE トピックへ差し替え、そうでなければ `unk09 = IsGoodbye(...)` として項目に Goodbye 性を持たせる）。DialogMenu 側には `goodbyeState` があり（`f3blk_00620000_o2.cpp:4239,4313`）、応答終了後のトピック再構築は `MenuTopicManager::FUN_006c93d0`（`f3blk_006c0000_o2.cpp:3485-3514`）、有効トピック有無の判定は `FUN_006c83c0`（同 `:6171-6184`）、メニュー teardown は `FUN_0063d0a0`（`f3blk_00620000_o2.cpp:29932-`）。
- 実データ: 終了専用トピック **DIAL `GOODBYE`（FormID `0x000000D4`）の DATA は `01 02`＝type 1（Conversation）、flags 0x02（TopLevel）**。その INFO 群の DATA byte2 は `0x01 / 0x03 / 0x05 / 0x23` 等で**全件 bit0=1**（例: INFO `0x00067956` DATA `01 00 03 00`、INFO `0x00028542` DATA `01 00 01 00`＝CG04 の Goodbye）。つまりファイル形式では **byte2 bit0 が Goodbye** であり、GOODBYE トピック配下の INFO は全てこれを持つ。逆に byte2 bit0 を持ちながら byte0 が偶数の実例もある（INFO `0x0003A798` DATA `00 00 01 00`、DIAL `FFRHSgoodbyeStartCombat` 配下）。

---

## 候補原因の順位（説明力順）

### 原因1【コード読み＋実データで確定】GOODBYE トピック（DIAL 0x000000D4）がトピック収集から二重に除外される — 分類3・実装ミス

- 収集側: `find_npc_dialogue` は `dial.is_topic()`（＝`dial_type == 0`）を満たす DIAL だけを `topics` に入れる。Rust: `crates/fo3_esm/src/query.rs: find_npc_dialogue (L684-, is_topic による振り分けは L730/L749 付近)`、`crates/fo3_esm/src/records/dial.rs: DialRecord::is_topic (L62-64)`（※fo3_esm は最新スナップショットに無いため第1スナップショットのコード。最新版の消費側はこの収集結果に依存する）。
- 構築側: TopLevel 一覧も再度 `dial_type == 0 && (dial_flags & 0x02) != 0` で絞る。Rust（最新）: `crates/fo3_engine/src/action/interact.rs: build_npc_dialog_state (L302-317)`。
- GOODBYE DIAL は type=1（Conversation）のため、**両段とも通過できない**。汎用 NPC（Dad / Amata を含む）の会話でプレイヤーが選べる終了選択肢は、正典ではこの GOODBYE トピック（話者・クエスト条件に合う INFO を1件選ぶ）から供給されるもので、移植には GOODBYE を一覧へ合成する経路が**どこにも無い**（`0x000000D4` / GOODBYE DIAL への参照は fo3_engine / fo3_game 全体で0件、grep 実測）。
- CG01 固有事情: クエスト CG01（FormID `0x00014E83`）に属する DIAL は実データ上 `CG01DadSpeech`（`0x0001F3D8`、DATA `01 00`＝Conversation 型・非 TopLevel、INFO の byte2 は 0x02/0x04 のみで Goodbye bit0 無し）のみ。つまり CG01 の Dad / Amata 会話の終了はクエスト固有トピックではなく汎用 GOODBYE に依存しており、原因1がそのまま CG01 の症状になる。

### 原因2【コード読み＋実データで確定】INFO DATA フラグの誤読（04-esm B-1 の LEAD は最新版の消費側でも有効）

- パーサ: `flags` を DATA 先頭2バイトの u16（＝type＋nextSpeaker）として読み、bit0/1/2 を GOODBYE / RANDOM / SAY_ONCE と判定する。Rust: `crates/fo3_esm/src/records/dial.rs: info_flags (L18-30)`、`InfoRecord::parse の DATA 処理 (L505-515)`（`flags = u16::from_le_bytes(sub.data[..2])`）、`is_goodbye / is_say_once / is_random (L689-702)`、フィールド定義 `InfoRecord.flags (L329-333)`（※第1スナップショット。最新スナップショットに fo3_esm が無いためパーサ自体の最新版直接確認は不能。ただし最新版の消費側は同じ `info_flags::GOODBYE` / `info.is_goodbye()` をそのまま使っている: `crates/fo3_engine/src/action/interact.rs (L356, L1247)`）。
- 実データでの帰結: Rust の `is_goodbye` は実質「INFO の type byte0 が奇数か」になる。GOODBYE DIAL 配下 INFO は byte0=1 のため**偶然** true になるが、byte0=0 で byte2 bit0=1 の本物の Goodbye INFO（例: INFO `0x0003A798`）は false になる。クエスト固有の TopLevel Goodbye トピック（例: DIAL `MQ05DadGoodbye 0x0001D742` DATA `00 02`、`MS05TLGoodbyes 0x00038B80` DATA `00 02` のような type=0・TopLevel のもの）は一覧に入り得るが、その INFO の Goodbye 判定はこの誤読に左右される。
- 波及: `is_say_once`（byte0 bit2）と `is_random`（byte0 bit1）も同時に誤る。byte0 は実データで 0/1/7 の値しか取らないため（GOODBYE 系サブセット実測: 0 が78件、1 が1,312件、7 が21件）、**SayOnce は実質常時 false** → 最新版 `DialogState` の SayOnce 消費（`consumed_say_once`）が働かず、一度限りのトピックも何度でも再提示される（ループの増幅因）。`pick_dialogue_info` の Random 選択（`crates/fo3_engine/src/action/interact.rs: pick_dialogue_info (L1012-1030)`）も誤動作する。
- 検証項目 (b) への回答: トピック一覧構築はこの flags を実際に消費している。`build_dialog_choice` が `is_goodbye: info.is_goodbye()` / `say_once: info.is_say_once()` を `DialogChoice` に写し（最新 `interact.rs: L1242-1258`）、挨拶 INFO については `greeting_info.flags & info_flags::GOODBYE` を直接見る（同 `L356-358`）。したがって誤読は一覧と終了判定の両方に効く。
- 分類3・実装ミス（04-esm B-1 と同一件。本節はその会話症状への波及を確定させたもの）。

### 原因3【コード読みで確定・最新版でのみ発生】症状を隠していた2つのモック出口が最新版で撤去され、代替の正典経路が無いまま露出した

第1スナップショット → 最新スナップショットの diff で確認:

- (a) `DialogState::new` の偽 Goodbye 自動付加の撤去。旧: 終了選択肢が無ければ `DialogChoice::simple("さようなら。", "またな。", is_goodbye=true, ...)` を末尾に自動追加していた（旧 `crates/fo3_engine/src/ui/dialog.rs: L120-132`）。新: 「偽の『さようなら。』モック選択肢は一切追加しない」と明記して撤去（最新 `crates/fo3_engine/src/ui/dialog.rs: DialogState::new (L125-152)`、コメント L129-131）。撤去自体はモック排除として正しいが、原因1・2を直さずに撤去したため終了手段が消えた。
- (b) Escape / Tab 離脱の撤去。旧: `KeyCode::KeyT | KeyCode::Escape` で未実行スクリプトを消化して `PlayMode::Exploring` へ戻れた（旧 `crates/fo3_game/src/ui/mod.rs: L92-99`）。新: 「Escape / Tab での強制離脱は存在しない」と明記し、全キーを吸収するだけになった（最新 `crates/fo3_game/src/ui/mod.rs: handle_key_with_vm (L93-97)`）。
- 現在の唯一の teardown 経路: `advance_with_vm` が true を返したときだけ `PlayMode::Exploring` へ戻る（最新 `fo3_game/src/ui/mod.rs: L86-91`）。true になる条件は `is_goodbye_pending` か再構築後の `choices.is_empty()` のみ（最新 `fo3_engine/src/ui/dialog.rs: advance_with_vm (L253-295)`）。
- 分類: 撤去された旧挙動は分類2・モックだったが、**最新版の不具合としての分類は分類3・実装ミス**（正典経路を実装せずにモックだけを外した不完全な置換）。

### 原因4【コード読みで確定】応答後のリスト再構築が「同じ TopLevel 一覧への復帰」であり、終了条件（0件）に構造的に到達しない

- 最新 `crates/fo3_engine/src/ui/dialog.rs: advance_with_vm (L261-295)`: 非 Goodbye 応答の終了時は、TCLT があればそのリストへ置換、無ければ `top_level_choices`（SayOnce 消費済みのみ除外）へ復帰する。これは形の上では正典 `FUN_006c93d0` の復帰意味論に倣ったものだが、TopLevel 一覧が会話開始時点で空でない限り `choices.is_empty()` にならず、初期挨拶に TCLT/TCLF リンクがある場合もリンク先応答後は同じ TopLevel へ戻る。**Goodbye が一覧に無い状態では、どの選択肢を何回選んでも状態は一覧表示へ戻るだけ**で、これが「終わる選択肢がない」の直接のループ機構。
- 傍証: ヘッドレス駆動テストはこの無限ループを `None => break`（Goodbye 選択肢が無ければ黙って打ち切り）で回避している。Rust: `crates/fo3_engine/tests/step19_vault_escape_drive_test.rs: converse_inner (L1255-1300 付近)`、`talk_to (L1205-1213)` のコメント「それ以外は Goodbye で閉じる」。実シェルのプレイヤーにはこの打ち切りが無い。
- 分類3・実装ミス（原因1〜3と複合。単独では正典準拠の形）。

### 原因5【可能性】GOODBYE INFO の CTDA が Dad / Amata 向けに通らない可能性

- GOODBYE DIAL 配下の INFO は全件 CTDA を持ち（実測で1〜14件/INFO、話者 GetIsID やクエストステージ条件を含む）、`build_dialog_choice` は DIAL ごとに条件を通った INFO を1件だけ選ぶ（最新 `interact.rs: build_dialog_choice (L1184-1192)`、`pick_dialogue_info (L1012-1030)`）。仮に原因1を直して GOODBYE を一覧へ入れても、CG01 の進行ステージ・話者条件の評価（01-script / 02-engine 節の条件評価の既知の問題群）が外れれば Dad / Amata 向けの Goodbye INFO が選ばれず、症状が残る可能性がある。本レーンでは CG01 各ステージ時点の Dad / Amata 向け GOODBYE INFO の CTDA 全件評価までは行っていないため「可能性」に留める。
- 分類: 未分類（要追加検証）。

### 原因6【可能性・症状の主因ではない】CG01 クエストステージ連動

- CG01 の進行自体は INFO の begin/end スクリプトと Dialogue パッケージ完了で進む設計で、会話が閉じないことはステージ前進の前提（パッケージ完了通知）を遅らせるが、トピック一覧の内容そのものはステージに依存しない汎用 TopLevel であるため、「終わる選択肢がない」ことの説明にはならない。主因からは外す。

---

## トレース結果（依頼項目への対応）

1. **トピック一覧の構築**: 挨拶＝GREETING DIAL の INFO から CTDA 通過分を `pick_dialogue_info` で1件選択（最新 `interact.rs: build_npc_dialog_state (L275-289)`）。初期一覧＝挨拶 INFO の TCLT/TCLF リンク先のみ、リンクが無ければ TopLevel（type=0 かつ TopLevel flag）一覧（同 L302-348）。**Goodbye が入る経路は存在しない**（原因1）。
2. **INFO flags の扱い**: パーサが byte0-1 を flags と誤読し、Goodbye / Random / SayOnce の全判定が type byte で決まる（原因2）。消費側は `build_dialog_choice`（is_goodbye / say_once）と挨拶の GOODBYE 直接判定の2箇所。
3. **終了 INFO の CTDA**: GOODBYE INFO は話者・クエスト条件付き。移植の条件評価自体は `build_dialog_choice` の `evaluate_conditions` で行われるが、GOODBYE DIAL 自体が収集対象外のため評価以前に到達しない（原因5は残留リスクとして記録）。
4. **選択後の再構築**: TCLT 置換／TopLevel 復帰／SayOnce 除外は実装済みだが、SayOnce フラグ誤読で除外が働かず、Goodbye 不在と合わせて同一一覧を無限に回る（原因2・4）。
5. **会話モードの teardown**: `fo3_game/src/ui/mod.rs` の `advance_with_vm == true` → `PlayMode::Exploring` が唯一の経路で、その条件（goodbye_pending / 一覧0件）は現行データ・運用では到達不能（原因3・4）。MenuMode 側の汎用脱出は無い。
6. **fo3_ui 側**: 会話の実モデルは fo3_ui には無く（09-ui 節の未実装-5 と一致）、提示は `fo3_game/src/dialog_presenter.rs` が `DialogState` を描くだけで、終了判定には関与しない。

## 第1スナップショットとの差分（同一コードの有無）

- 原因1（GOODBYE 除外）: **第1スナップショットにも同一コードが存在**（`query.rs` の `is_topic` 収集、`interact.rs` の TopLevel フィルタは旧版にも同じ形）。ただし旧版は原因3(a) のモック自動付加が症状を隠していた。
- 原因2（flags 誤読）: **第1スナップショットに存在**（04-esm B-1）。最新スナップショットに fo3_esm が含まれないため最新版での直接再確認は不能だが、最新版の消費側コードは同じ誤読前提の API を使い続けている。
- 原因3（モック出口の撤去）: **最新版でのみ発生**（diff で確定）。これが「最新版で症状が顕在化した」直接の引き金。
- 原因4（TopLevel 復帰ループ）: 復帰機構自体は最新版で新設（旧版は選択肢を一覧から削除していく方式）。最新版でのみこの形。

## 結論

- 主因は原因1（GOODBYE トピックの二重除外）＋原因2（INFO flags 誤読）の複合で、分類は **3. 原典と違う・実装ミス**。最新版で症状が全面的に出た引き金は原因3（モック出口2件の先行撤去）。
- 直し方の方向（本節は監査であり実装はしない）: ① INFO DATA を byte2=flags で読み直す（04-esm B-1 と同一修正）、② GOODBYE DIAL（0x000000D4）を正典どおり会話一覧へ合成する経路（話者・条件に合う INFO を終了選択肢として提示）を `find_npc_dialogue` / `build_npc_dialog_state` に作る、の2点が揃わない限り、モック自動付加を戻さない前提では CG01 に限らず全会話が終了不能のままになる。

---

# 第3部 差分再監査（変更4ファイル・9単位）

# 14. DELTA 再監査 — 第1スナップショット → 最新スナップショットの変更単位のみ

- From 状態: `pc-local-tree/`（HEAD `fc16db6`＋modified 57＋untracked 2、2026-12-24 12:1x–12:2x JST 取得）
- To 状態: `pc-local-tree-shaders/`（HEAD `fc16db6`＋modified 61＋untracked 2、2026-12-24 12:39–12:40 JST 取得、`../pc-local-tree-shaders/SNAPSHOT-STATE.txt`）
- 方法: 変更ファイル集合は支給された実測を `diff -rq` で再検証してから使用した（本レーンでも再確認済み）。単位ごとに主監査（02-engine / 03-game / 13-dialog-loop）の前回判定を引き、新コードを正典（`~/workspace/openfallout3/decomp/`）と照合した。
- 分類: 1. 原典と同じ / 2. 原典と違う・モック / 3. 原典と違う・実装ミス / 4. 未実装

## 変更ファイル集合（再検証結果）

内容変更あり（`diff -rq` で差分を確認した6クレート中、差分はこの4ファイルのみ）:

1. `crates/fo3_engine/src/action/interact.rs`
2. `crates/fo3_engine/src/ui/dialog.rs`
3. `crates/fo3_engine/src/update.rs`
4. `crates/fo3_game/src/ui/mod.rs`

バイト同一: `fo3_render` / `fo3_nif` / `fo3_gamebryo_core` / `fo3_ui` の全ファイル（`diff -rq` で確認）。

Status-only 差異（git status は clean→modified に変わったが両スナップショット間で内容バイト同一、`diff` 空を確認。再監査対象外）: `crates/fo3_game/src/dialog_presenter.rs`、`crates/fo3_game/src/menu_presenter.rs`、`crates/fo3_render/src/rendered_view.rs`。

最新スナップショットに未収録のクレート（`fo3_bsa` / `fo3_combat` / `fo3_esm` / `fo3_navigation` / `fo3_physics` / `fo3_save` / `fo3_script` / `fo3_testbed` / `fo3_vfs`）: 両取得間の git status 一覧は同一だが、内容差分は検証不能である。本節では推測しない（下記 update.rs 単位で fo3_esm のフィールド定義を参照する箇所は、第1スナップショット収録分で確認した旨を明記する）。

---

## 1. `crates/fo3_engine/src/action/interact.rs`

### 単位 1-A: 挨拶候補が無い場合に会話を開かない（偽デフォルト挨拶の撤去）

- Diff 要約: `pick_dialogue_info(&passing_greetings, &mut rng)` の結果を `.map(...).unwrap_or("何か用か？")` で受けていたのを `?` 伝播に変更。CTDA 通過挨拶が0件なら `build_npc_dialog_state` 自体が `None` を返し、会話メニューは開かれない。挨拶文は選択された INFO の `response_text` そのものになった（新 L286–289）。
- 前回判定: 前回未監査（02-engine の「原典と同じ」一覧に無く、13-dialog-loop は固定文「何か用か？」をテストフィクスチャ文として触れるのみで、このフォールバック自体への判定は無い）。
- 新判定: **1. 原典と同じ**（モック解消）。前回 → 新規監査で改善。
- 根拠: 挨拶は GREETING DIAL の INFO から CTDA 通過分を選ぶのが正典経路（13-dialog-loop トレース項目1）。実在しない INFO の応答文を捏造する根拠は正典側に無い。Rust: `crates/fo3_engine/src/action/interact.rs: build_npc_dialog_state (L286-289)`。
- 留意: 「挨拶 INFO が無い場合に正典がメニュー自体を開かないか」までは decomp で直接確認していない。捏造文を出さない点は確定、早期リターンの是非は未確認として残す。

### 単位 1-B: TopLevel 一覧の事前構築と `set_top_level_choices` 供給

- Diff 要約: 従来は挨拶リンクが無い場合にだけ TopLevel（`dial_type == 0 && dial_flags & 0x02`）一覧を構築していたのを、常時 `top_level_choices` として先に構築し（新 L302–320）、リンク有りの場合は初期一覧に従来どおりリンク先のみ、リンク無しの場合はその clone を初期一覧にし（新 L322–348）、構築後に `dialog_state.set_top_level_choices(top_level_choices)` で復帰先として登録する（新 L350–351）。
- 前回判定: 前回未監査（この復帰先の保持機構自体が新設。13-dialog-loop 原因4は最新版のこの形を前提に別途判定している）。
- 新判定: **1. 原典と同じ**（形の上では）。新規。
- 根拠: 正典は応答終了後に `MenuTopicManager::FUN_006c93d0`（`decomp/src/f3staging/f3blk_006c0000_o2.cpp:3485-3514`）でトピック一覧を再構築し、TCLT を持たない応答では通常一覧へ戻る。再構築の材料を会話開始時に保持する本実装はその意味論と矛盾しない。ただし TopLevel フィルタ自体が GOODBYE DIAL（type=1）を除外する問題（13-dialog-loop 原因1）は本差分では不変であり、本単位の「同じ」は復帰機構の形に限る。

### 単位 1-C: 挨拶スクリプト登録の無条件化と begin の即時実行（`start_with_vm`）

- Diff 要約: 従来は `greeting_info: Option` の `if let Some(g)` 内で登録していた挨拶 begin/end スクリプトと GOODBYE フラグ反映を、1-A で `greeting_info` が必須値になったことに伴い無条件化（新 L352–359）。追加で構築直後に `dialog_state.start_with_vm(&mut game.vm)` を呼び、挨拶 begin スクリプトを会話開始時点で即時実行する（新 L360–361）。従来は最初の `advance` 時に遅延実行されていた。
- 前回判定: **1. 原典と同じ**（02-engine「INFO begin/end スクリプトの分離実行（選択時 begin、表示終了時 end、二重実行なし）」、正典 `decomp/src/fallout/ai/processlists.cpp:92-109`、対象は旧 `dialog.rs: advance_with_vm`）。
- 新判定: **1. 原典と同じ**。判定不変、ただし実行タイミングは原典寄りに改善。
- 根拠: 挨拶も通常応答と同じく INFO の result script を実行する対象であり（例: CG04Amata 挨拶 INFO の begin が `setstage CG04 4` を担う、という従来コメント自体は差分で保持）、開始時点実行は `DialogMenu::FUN_0063e730`（`decomp/src/f3staging/f3blk_00620000_o2.cpp:34028-`、応答表示経路で `SayResponse` を呼ぶ）側のタイミングに近い。二重実行は `start_with_vm` / `advance_with_vm` 双方が `greeting_begin_script.take()` で消費するため起きない（新 `dialog.rs: start_with_vm (L162-166)`、advance 側の保護も残置）。

---

## 2. `crates/fo3_engine/src/ui/dialog.rs`

### 単位 2-A: `DialogState::new` の偽「さようなら。」自動付加の撤去

- Diff 要約: 終了選択肢が無ければ `DialogChoice::simple("さようなら。", "またな。", is_goodbye=true, ...)` を末尾へ自動追加していた処理（旧 L120–132）を撤去（新 `DialogState::new (L131-152)`、コメント L129–131 で明記）。
- 前回判定: **2. 原典と違う・モック**（13-dialog-loop 原因3(a): 旧挙動はモック。その撤去自体は正しいが、正典の終了経路を実装せずに外した不完全な置換として、最新版の不具合としては分類3とされた）。
- 新判定: **1. 原典と同じ**（撤去行為自体）。改善（モック1件解消）。
- 根拠: 正典の終了は GOODBYE トピック（DIAL `0x000000D4`）配下の INFO を選ぶ経路で供給されるもので、固定文の自動付加は正典に無い（13-dialog-loop「正典側の終了機構」、`decomp/src/f3staging/f3blk_006c0000_o2.cpp:26859-26871` の Goodbye 特別扱い）。
- 留意（不変の残件）: GOODBYE が一覧に入る経路自体は本差分でも実装されていない（13-dialog-loop 原因1）。本単位は「モックを消した」点で改善であり、「会話が終わらない」症状の解消ではない。

### 単位 2-B: 新フィールド群（`top_level_choices` / `pending_next_choices` / `consumed_say_once`）と `set_top_level_choices` / `start_with_vm`

- Diff 要約: 状態に3フィールドを追加（新 L109–117）。`DialogState::new` は `top_level_choices = raw_choices.clone()` で初期化し（新 L140）、`set_top_level_choices`（L157–159）で呼出側が上書きする。`start_with_vm`（L162–166）は単位 1-C 参照。
- 前回判定: 前回未監査（新設機構）。
- 新判定: **1. 原典と同じ**（機構の形として）。新規。
- 根拠: 復帰先保持・TCLT 置換候補の保留・SayOnce 消費集合はいずれも `FUN_006c93d0` の一覧再構築（`f3blk_006c0000_o2.cpp:3485-3514`）を状態機械として写したもので、発明された代替機構ではない。
- 留意: `set_top_level_choices` を呼ばない呼出元では「初期一覧＝TopLevel 復帰先」という近似になる（本番の会話構築経路である単位 1-B は呼んでいる）。また SayOnce 消費の実効性は INFO flags の読み（fo3_esm 側、13-dialog-loop 原因2）に依存し、本差分では不変。

### 単位 2-C: `advance_with_vm` の応答後再構築の書き換え（TCLT 置換／TopLevel 復帰／SayOnce 除外の遅延適用）

- Diff 要約: 旧実装は選択時点で TCLT/TCLF を現在一覧へ**追記**（`push_new_choices`）し、SayOnce 選択肢とチャレンジ失敗選択肢をその場で一覧から削除していた。新実装は選択時点では `pending_next_choices = Some(added_choices / failure_choices)` と消費済み INFO の記録（`consumed_say_once.insert`）だけを行い、セリフ表示終了時（`ShowingSpeech` の advance）に初めて一覧を置換する: TCLT 非空なら置換、空なら SayOnce 消費済みを除いた `top_level_choices` へ復帰（新 `advance_with_vm (L250-345)`、再構築部 L269–295）。あわせて終了判定が `is_goodbye_pending || choices.is_empty()` の合体条件から、goodbye 優先→再構築→空なら終了、へ分離された。旧コードにあった説明コメント群（好感度適用理由、S-PD-1 の経緯等）は削除され、正典関数名を引くコメントに置換されている（挙動変更ではない）。
- 前回判定: **1. 原典と同じ**（02-engine、INFO begin/end 分離実行として。対象は旧 `advance_with_vm (L232-332)`）。なお 13-dialog-loop 原因4は最新版のこの復帰形について「形は正典準拠だが Goodbye 不在と複合して終了条件へ到達しない」と別途指摘している。
- 新判定: **1. 原典と同じ**（再構築意味論として）。判定不変（begin/end 分離は保持され、追記→置換への是正は原典寄り）。
- 根拠: 正典 `FUN_0063e730`（`f3blk_00620000_o2.cpp:34028-34101`）は応答が無い段階で `controller->FUN_006c93d0()` を呼び一覧を再構築し、`!controller->FUN_006c83c0(1)`（`f3blk_006c0000_o2.cpp:6171-6184`、有効項目有無）なら transition=3 で `FUN_0063d0a0()` へ進む。新実装の「応答終了時に再構築し、結果が空なら閉じる」はこの順序と一致する。TCLT は正典でも現在一覧の置換であり、旧実装の追記は原典と違う形だったものが是正された。
- 留意（不変の残件）: TopLevel 一覧が空でない限り終了条件に到達しない構造自体は変わらず、終了不能の主因は単位 2-A 留意の GOODBYE 経路欠落（原因1）と flags 誤読（原因2）側にある。本差分はそれらを直していない。

### 単位 2-D: テストフィクスチャの変更（明示 Goodbye 選択肢の追加）

- Diff 要約: `test_dialog_two_phase_navigation_and_selection` の選択肢ベクタに `DialogChoice::simple("また後でな。", "またな。", is_goodbye=true, ...)` を明示追加し、`choices.len() == 3` の根拠コメント「Goodbye 自動付加で3個」を削除（新テスト L358-）。自動付加撤去（単位 2-A）に追随するテスト側の追随であり、本番挙動の変更ではない。
- 前回判定: 前回未監査（テストコード）。
- 新判定: 判定対象外（テスト追随）。不変（中立）。

---

## 3. `crates/fo3_engine/src/update.rs`（新規 modified）

### 単位 3-A: PlayIdle 消化経路の IDLE レコード参照フィールド是正（`edid`/`model` → `editor_id`/`model_path`）

- Diff 要約: スクリプト `PlayIdle` 要求（`vm.idle_play_requests`）の消化で `idle_map` を引く際、旧コードは `idle.edid`（文字列の直接比較）と `idle.model.trim()` を参照していた。新コードは `idle.editor_id.as_deref()` の `Option` 比較（`None` は不一致）と `idle.model_path.as_deref()?`（`None` は経路なし）に変更（新 `update.rs (L418-427)` 付近）。
- 前回判定: 前回未監査（02-engine は `GameState::update` の処理順を深追いしたが、この PlayIdle 消化単位への個別判定は無い）。
- 新判定: **1. 原典と同じ**（実レコード構造への準拠）。新規監査で、旧形の実装ミスが解消されたことを確認。
- 根拠: IDLE レコードの実定義は EDID を `editor_id: Option<String>`、MODL を `model_path: Option<String>` として保持する（第1スナップショット収録 `crates/fo3_esm/src/records/idle.rs: IdleRecord (L23-26)`、パースは EDID→`editor_id` / MODL→`model_path`、同 L65/L68）。旧コードの `edid` / `model` というフィールドはこの定義に存在せず、第1スナップショット時点の当該経路は実構造と食い違う参照だった（コンパイル可否自体は本レーンでは未検証）。新コードは実フィールドと `Option` 意味論（EDID/MODL を持たない IDLE は一致しない／経路を出さない）に一致する。
- 留意: fo3_esm は最新スナップショット未収録のため、フィールド定義の確認は第1スナップショット収録分による。最新側で定義が変わっていないことは本レーンでは検証不能（git status 一覧は両取得で同一）。

---

## 4. `crates/fo3_game/src/ui/mod.rs`

### 単位 4-A: 会話中の Escape / Tab（`KeyT`）強制離脱の撤去

- Diff 要約: `PlayMode::Dialog` のキー処理から `KeyCode::KeyT | KeyCode::Escape` 分岐（未実行の挨拶 begin/end を `flush_pending_scripts` で消化して `PlayMode::Exploring` へ戻る、旧 L92–99）を削除。Escape/Tab は他のキー同様に吸収されるだけになった（新 `handle_key_with_vm` の Dialog 分岐 L86–97、コメントで正典準拠を明記）。副次効果として `DialogState::flush_pending_scripts` はこの経路からは到達不能になった（関数自体は dialog.rs に残置、本差分では不変）。
- 前回判定: **2. 原典と違う・モック**（13-dialog-loop 原因3(b): 旧離脱は症状を隠していたモック出口。撤去自体は正しいが代替の正典経路が無いまま露出した点は最新版の不具合として分類3とされた）。
- 新判定: **1. 原典と同じ**（撤去行為自体）。改善（モック1件解消）。
- 根拠: 正典 `DialogMenu`（`decomp/src/f3staging/f3blk_00620000_o2.cpp`、`FUN_0063e730:34028-34101` および teardown `FUN_0063d0a0`）の終了は GOODBYE 選択または有効トピック0件（`!FUN_006c83c0(1)`）によるもので、Escape/Tab での強制離脱に相当する経路は無い。現行の唯一の teardown は `advance_with_vm == true` → `PlayMode::Exploring`（新 L86–91）で、正典側の終了条件と対応する。
- 留意（不変の残件）: 単位 2-A と同じく、GOODBYE 経路欠落（13-dialog-loop 原因1）が残るため、実プレイでは終了手段が依然として到達不能になり得る。本単位の改善は「モック出口の撤去」であって症状の解消ではない。

---

## まとめ

| 項目 | 件数 |
|---|---|
| 再監査した変更単位 | 9（interact.rs 3、dialog.rs 4、update.rs 1、ui/mod.rs 1） |
| 改善 | 3（単位 2-A: 偽「さようなら。」モック解消、単位 4-A: Escape/Tab モック出口解消、単位 1-C: 挨拶 begin の開始時実行化＝判定は「同じ」のまま原典寄りに前進） |
| 悪化 | 0 |
| 不変 | 3（単位 1-C の判定区分、単位 2-C: begin/end 分離＋再構築意味論は「原典と同じ」を維持、単位 2-D: テスト追随で中立） |
| 新規（前回未監査→今回判定） | 3（単位 1-A: 偽デフォルト挨拶モック解消を確認、単位 2-B: 復帰機構の新設を「原典と同じ（形）」と判定、単位 3-A: 存在しないフィールド参照の是正を確認） |

- 解消されたモック: 2件 — `DialogState::new` の「さようなら。」自動付加（単位 2-A）、`fo3_game/src/ui/mod.rs` の Escape/Tab 強制離脱（単位 4-A）。加えて単位 1-A で固定文「何か用か？」のデフォルト挨拶捏造も解消。
- 解消された実装ミス: 1件 — update.rs の IDLE 参照が実在しないフィールド名（`edid` / `model`）を指していたもの（単位 3-A）。また単位 2-C で TCLT の「追記」から正典どおり「置換」への是正が行われた。
- 新規に導入されたモック／実装ミス: 0件。本差分範囲では悪化した単位は無い。
- 本差分で直っていない既知の複合問題（13-dialog-loop の判定を維持）: GOODBYE トピック（DIAL `0x000000D4`）が一覧へ入る経路の欠落（原因1）と INFO DATA flags の誤読（原因2、fo3_esm 側で最新スナップショット未収録のため本レーンでは再検証不能）が残るため、モック出口2件の撤去によって会話終了不能の症状はむしろ露出している。DELTA の各単位は原典方向への前進だが、症状単位では未解消である。
