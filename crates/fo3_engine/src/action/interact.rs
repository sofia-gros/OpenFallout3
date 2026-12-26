//! # インタラクション & オブジェクト操作アクション
//!
//! ドア遷移、コンテナ開閉、アイテム拾得、NPC 会話開始、ターミナル起動アクション。
//!
//! 殻側への要求 (UI モード遷移・ドア遷移) は [`InteractRequest`] として
//! 戻り値で返し、実際のモード適用とシーン再構築は殻が行う。描画シーンと
//! GPU キューは列挙済みの継ぎ目として明示引数で受け取る (Phase 3
//! Step 8 S8-7 で `fo3_viewer` から移送。UI 状態モデルの中核移送により
//! 移送可能になった)。
//!
//! 参照元:
//! - Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`
//! - `menus/dialog/dialog_menu.xml`, `menus/terminal/terminal_menu.xml`

use fo3_esm::records::refr::{LockData, TeleportDoor};
use fo3_esm::{DialRecord, EsmMasterContext, FormId, InfoRecord, TermRecord};
use fo3_script::{evaluate_conditions, ConditionContext, ScriptVm};
use std::collections::HashMap;

use crate::interact::{InteractableKind, InteractableObject};
use crate::renderer_backend::RendererBackend;
use crate::interactive_anim::InteractiveAnimator;
use crate::ui::{DialogChoice, DialogState, HackingUiState, LockpickUiState, TerminalState};
use crate::GameState;

/// フォーカス作動の結果として殻側へ要求する遷移。
///
/// 中核は UI モードの適用 (RTT バインドを含む) とドア遷移に伴う
/// シーン再構築を持たないため、構築した状態を要求として返し、
/// 殻が従来どおりの適用方法 (会話は直接代入、それ以外は
/// `set_viewer_mode` 経由) で実行する。
pub enum InteractRequest {
    /// 遷移なし。
    None,
    /// ドア (XTEL) 遷移。殻がシーンを再構築する。
    DoorTransition(TeleportDoor),
    /// 会話モードへ遷移する。
    OpenDialog(DialogState),
    /// ターミナルモードへ遷移する (対象 REFR へ UI をバインドする)。
    OpenTerminal { state: TerminalState, form_id: u32 },
    /// ロックピックモードへ遷移する。
    OpenLockpick(LockpickUiState),
    /// ハッキングモードへ遷移する (対象 REFR へ UI をバインドする)。
    OpenHacking { state: HackingUiState, form_id: u32 },
    /// コンテナメニューへ遷移する (S-GUI-22)。状態はベース CONT の
    /// CNTO から種付け済み。開閉アニメーションは従来どおり
    /// perform_interact 側で起動する。
    OpenContainer(crate::ui::ContainerUiState),
}

/// 施錠対象に対するプレイヤーのアクセス結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LockAccess {
    /// そのまま作動を続行できる (解錠済み、または鍵で解錠した)。
    Proceed,
    /// 作動を中止する (施錠中。ロックピック画面へ遷移した場合を含む)。
    Blocked,
}

/// 施錠されたドア・コンテナへのプレイヤー作動を、原典のドアアクセス
/// 判定の構造で処理する: 既に解錠済みなら通過し、錠前の鍵を所持して
/// いればその場で解錠して通過する。鍵が無くても、開錠可能な錠前
/// (Impossible バンド以外) かつボビーピンを所持していれば、スキル
/// ゲートを経てロックピック画面へ遷移する。どれにも当てはまらなけ
/// れば施錠されたまま作動できない。
fn player_lock_access(
    game: &mut GameState,
    target_form_id: u32,
    lock: &LockData,
    target_name: &str,
    request: &mut InteractRequest,
) -> LockAccess {
    let target = FormId(target_form_id);
    if game.vm.is_unlocked(target) {
        return LockAccess::Proceed;
    }
    if let Some(key) = lock.key {
        if game.vm.get_item_count(key) > 0 {
            game.vm.unlock(target);
            println!("  - 鍵を使って解錠しました。");
            return LockAccess::Proceed;
        }
    }
    let settings = fo3_ui::UiSettings::from_gmst_map(&game.master_context.gmst_map);
    let band = fo3_ui::lock_band(lock.lock_level as i32, &settings);
    if band >= 5 {
        println!(
            "  - この錠前は鍵でしか開きません (難易度: {})。",
            lock.lock_level
        );
        return LockAccess::Blocked;
    }
    let pins = game.vm
        .get_item_count(FormId(crate::ui::lockpick::BOBBY_PIN_FORM_ID));
    if pins == 0 {
        println!("  - 開錠にはボビーピンが必要です。");
        return LockAccess::Blocked;
    }
    let skill = player_actor_value(&game.vm, "Lockpick") as i32;
    match fo3_ui::gate(lock.lock_level as i32, skill, &settings) {
        fo3_ui::LockGate::SkillTooLow { required, .. } => {
            // 原典のスキル不足メッセージ (ゲーム内では英語原文で表示される)
            println!(
                "  - You need a lockpick skill of {} to pick this lock.",
                required
            );
            LockAccess::Blocked
        }
        fo3_ui::LockGate::Allowed { .. } => {
            let mut rng = fo3_ui::XorShiftRng::new(seed_rng());
            let state = LockpickUiState::new(
                target_form_id,
                target_name.to_string(),
                lock.lock_level,
                skill,
                settings,
                pins,
                &mut rng,
            );
            println!("  - ロックピック画面へ遷移します。");
            *request = InteractRequest::OpenLockpick(state);
            LockAccess::Blocked
        }
    }
}

/// フォーカス中オブジェクトに対するインタラクトアクション (`E` キー) を実行する。
/// 殻側への遷移要求は戻り値の [`InteractRequest`] で返す。
/// ドア/コンテナの開閉を、配置物自身のシーングラフ上で再生する。
///
/// 原典では開閉は配置物の NIF に内蔵された `NiControllerSequence`
/// ("Open" / "Close") を `NiControllerManager` が起動する。スクリプトの
/// PlayGroup と同一機構であり、本ポートではアニメーション静的物として
/// 登録されたアクターがその所有者になる (PlayGroup の埋め込み
/// シーケンス経路と同じ手順)。
///
/// 実測 (出荷データ `Fallout - Meshes.bsa`):
/// - `vdoor01.nif` (標準 Vault 室内ドア): Open 2.667 秒 / Close 2.633 秒、
///   13 チャンネル (ヒンジ・ドア板・ギア・ロック・ボルト・ハンドル)
/// - `vdoorsliding01.nif`: Open 1.333 秒 / Close 1.300 秒、2 チャンネル
/// - `vgeardoor01.nif` (Vault ギアドア): Open 25 秒 / Close 24.967 秒
///
/// 対象アクターが存在し、対象シーケンスが引けた場合のみ `true` を返す。
/// その場合の見た目はこの経路が所有し、`InteractiveAnimator` は
/// 物理専用 (剛体追従のみ) で併走する。シーケンスを持たない
/// 配置物では `false` を返し、アニメーター経路が見た目と
/// 物理の両方を担う。
pub(crate) fn play_open_close_on_actor(
    scene: &mut dyn RendererBackend,
    form_id: u32,
    opening: bool,
) -> bool {
    let seq_name = if opening { "Open" } else { "Close" };
    let Some(actor) = scene
        .actors_mut()
        .iter_mut()
        .find(|a| a.form_id == form_id)
    else {
        return false;
    };
    let Some(clip) = fo3_render::animation::AnimationClip::from_nif_sequence(
        &actor.skeleton_nif,
        seq_name,
    ) else {
        return false;
    };
    // 切替時点の開度合いを現在のプレイヤーから求める。対シーケンスは
    // 鏡像に作られているため、Open の進行割合がそのまま開度合いに、
    // Close の進行割合はその補数が開度合いになる。プレイヤーが無い
    // (未起動) 場合はバインドポーズ = 全閉として扱う。開閉と無関係な
    // クリップが再生中の場合は、目標と反対の端状態から開始する
    // (従来どおりの端からの再生)。
    // 参照元: 原典の開閉駆動 `FUN_0044dc70` は目標シーケンスを
    // 先頭から再開始しない (Activate は全て startOver=false)。
    let openness = match actor.anim_player.as_ref() {
        Some(player) if player.clip.name.eq_ignore_ascii_case("Open") => player.fraction(),
        Some(player) if player.clip.name.eq_ignore_ascii_case("Close") => {
            1.0 - player.fraction()
        }
        Some(_) => {
            if opening {
                0.0
            } else {
                1.0
            }
        }
        None => 0.0,
    };
    let kf = actor.skeleton_nif.clone();
    actor.set_animation_mirrored(kf, std::sync::Arc::new(clip), openness, opening);
    println!(
        "  - 開閉シーケンス '{seq_name}' をアクター上で再生します (FormID: 0x{form_id:08X})"
    );
    true
}

/// PACK 種別を CTDA のパッケージ種別 enum 値へ写す
/// (PKDT の種別バイトと同値)。
fn pack_type_code(pack_type: &fo3_esm::records::PackType) -> u32 {
    use fo3_esm::records::PackType;
    match pack_type {
        PackType::Find => 0,
        PackType::Follow => 1,
        PackType::Escort => 2,
        PackType::Eat => 3,
        PackType::Sleep => 4,
        PackType::Wander => 5,
        PackType::Travel => 6,
        PackType::Accompany => 7,
        PackType::UseItemAt => 8,
        PackType::Ambush => 9,
        PackType::FleeNotCombat => 10,
        PackType::CastMagic => 11,
        PackType::Sandbox => 12,
        PackType::Patrol => 13,
        PackType::Guard => 14,
        PackType::Dialogue => 15,
        PackType::UseWeapon => 16,
        PackType::Unknown(v) => *v as u32,
    }
}

/// NPC との会話状態を構築する (プレイヤー作動の会話入口と、
/// Dialogue パッケージの強制挨拶 S-NPC-12 で共有)。
///
/// 挨拶 INFO は CTDA を満たす候補から選び、トピック選択肢は
/// マスターコンテキストの TCLT / TCLF リンクで構築する。挨拶の
/// begin / end スクリプトも会話状態へ登録する (S-PD-1 の分離規則)。
/// 会話データが引けない場合は None。
pub fn build_npc_dialog_state(
    game: &mut GameState,
    speaker_name: &str,
    speaker_base: FormId,
    speaker_ref: Option<FormId>,
    speaker_pos: glam::Vec3,
    player_pos: glam::Vec3,
) -> Option<DialogState> {
    if let Some(sref) = speaker_ref {
        game.vm.world_state.talked_to_pc.insert(sref);
    }
    game.vm.world_state.talked_to_pc.insert(speaker_base);
    let mut cond_ctx = ConditionContext {
        speaker: Some(speaker_base),
        target: Some(FormId(0x00000014)), // Player FormID
        speaker_pos,
        player_pos,
        quest_stages: game.vm.quest_stages.clone(),
        dead_counts: game.vm.dead_counts.clone(),
        quest_stage_history: game.vm.quest_manager.get_stage_history_u32(),
        inventory: game.vm.inventory.clone(),
        is_female: game.vm.player_is_female,
        speaker_voice_type: game.master_context
            .npc_map
            .get(&speaker_base)
            .and_then(|npc| npc.voice_type),
        script_vars: Default::default(),
        ..Default::default()
    };
    // 話者の現在の AI パッケージを条件 subject へ供給する。
    // GetIsCurrentPackage (CTDA 関数 161) は subject の
    // current_package を読むが、従来はどの構築側も埋めて
    // おらず、同条件を持つ挨拶 INFO が常時不適格だった
    // (実測: CG02Butch の GREETING 0x00030A1E は
    // CG02ButchFindPlayer 実行中のみ適格で、その終了
    // スクリプトが CG02 ステージ 30 を立てる)。
    if let Some(state) = speaker_ref.and_then(|r| game.ai.actors.get(&r)) {
        cond_ctx.subject.current_package = state.current_package;
        cond_ctx.subject.current_package_type = state
            .current_package
            .and_then(|p| game.master_context.pack_map.get(&p))
            .map(|p| pack_type_code(&p.pack_type))
            .unwrap_or(0);
    }

    let esm_path = std::path::Path::new(&game.data_dir).join("Fallout3.esm");
    if let Ok(mut reader) = fo3_esm::EsmReader::open(&esm_path) {
        match reader.find_npc_dialogue(speaker_base) {
            Ok((greeting_candidates, topics)) => {
                // 挨拶: CTDA を満たす候補から原典 TESTopic::GetDialogResponse 準拠で
                // (1) 所属クエストの QUST.CTDA が通ること (FFWaterBeggar 等の誤混入を除外)
                // (2) INFO.CTDA が通ること
                // (3) 実行中クエスト優先・QUST.priority 降順・個別条件付き優先
                // で選択する。これにより CG02 (priority=80) の Dad 挨拶 INFO 0x1F9C2
                // (setstage CG02 12 -> EnablePlayerControls) が確実に選ばれる。
                let mut rng = seed_rng();
                let mut passing_greetings: Vec<&InfoRecord> = greeting_candidates
                    .iter()
                    .filter(|info| {
                        if info.is_say_once()
                            && game.vm.world_state.said_once_infos.contains(&info.form_id)
                        {
                            return false;
                        }
                        let quest_ok = info
                            .quest_id
                            .and_then(|qid| game.master_context.quest_map.get(&qid))
                            .map(|q| {
                                q.conditions.is_empty()
                                    || evaluate_conditions(&q.conditions, &cond_ctx, &game.vm)
                            })
                            .unwrap_or(true);
                        if !quest_ok {
                            return false;
                        }
                        info.conditions.is_empty()
                            || evaluate_conditions(&info.conditions, &cond_ctx, &game.vm)
                    })
                    .collect();
                let quest_rank = |info: &InfoRecord| -> (u8, u8, u8) {
                    let Some(qid) = info.quest_id else {
                        return (0, 0, 0);
                    };
                    let prio = game
                        .master_context
                        .quest_map
                        .get(&qid)
                        .map(|q| q.priority)
                        .unwrap_or(0);
                    let running = if game.vm.quest_manager.get_stage(qid) > 0
                        || game
                            .master_context
                            .quest_map
                            .get(&qid)
                            .map(|q| (q.flags & 0x01) != 0)
                            .unwrap_or(false)
                    {
                        1u8
                    } else {
                        0u8
                    };
                    let has_specific_cond = if info.conditions.is_empty() { 0u8 } else { 1u8 };
                    (running, prio, has_specific_cond)
                };
                if let Some(best_rank) = passing_greetings.iter().map(|i| quest_rank(i)).max() {
                    passing_greetings.retain(|i| quest_rank(i) == best_rank);
                }
                // 挨拶: CTDA を満たす候補が無ければ原典どおり会話メニューを開かない
                // (偽のデフォルト挨拶モックは出さない)。
                // 原典 TESTopic::GetDialogResponse 準拠: 同一優先度内は ESM 記述順の先頭候補が
                // RANDOM フラグ無しなら即座に採用する (例: CG02Amata の INFO 0x319BD
                // "Happy birthday! We really surprised you..." が 0x784E0 "Go on, mingle!" より優先)。
                let greeting_info = match passing_greetings.first() {
                    Some(&first)
                        if (first.flags & fo3_esm::records::dial::info_flags::RANDOM) == 0 =>
                    {
                        first
                    }
                    _ => pick_dialogue_info(&passing_greetings, &mut rng)?,
                };
                let greeting = greeting_info.response_text.as_str();
                if greeting_info.is_say_once() {
                    game.vm
                        .world_state
                        .said_once_infos
                        .insert(greeting_info.form_id);
                }

                // TCLT / TCLF のリンク先はマスターコンテキスト (全 ESM)
                // から FormID で解決する。
                let master_topics: HashMap<FormId, (&DialRecord, &Vec<InfoRecord>)> =
                    game.master_context
                        .topic_map
                        .values()
                        .map(|(d, infos)| (d.form_id, (d, infos)))
                        .collect();

                // 話者の通常 TopLevel トピック一覧 (Topic 種別 0 かつ TopLevel 0x02) +
                // 原典 GOODBYE DIAL (0x000000D4, type=1, TopLevel 0x02)。
                // 原典 MenuTopicManager::FUN_006c93d0 が TCLT 無し応答の終了後に復帰する先であり、
                // GOODBYE は末尾に配置して会話終了選択肢を供給する (13節 原因1)。
                let mut top_level_choices: Vec<DialogChoice> = topics
                    .iter()
                    .filter(|(dial, _)| dial.dial_type == 0 && (dial.dial_flags & 0x02) != 0)
                    .filter_map(|(dial, infos)| {
                        build_dialog_choice(
                            dial,
                            infos,
                            &cond_ctx,
                            &game.vm,
                            &game.master_context,
                            &master_topics,
                            0,
                            &mut rng,
                        )
                    })
                    .collect();
                for (dial, infos) in topics
                    .iter()
                    .filter(|(dial, _)| dial.edid.eq_ignore_ascii_case("GOODBYE"))
                {
                    if let Some(mut c) = build_dialog_choice(
                        dial,
                        infos,
                        &cond_ctx,
                        &game.vm,
                        &game.master_context,
                        &master_topics,
                        0,
                        &mut rng,
                    ) {
                        c.is_goodbye = true;
                        top_level_choices.push(c);
                    }
                }

                // 挨拶 INFO に TCLT / TCLF がある場合は原典どおりそのリンク先のみを提示する。
                let mut greeting_links: Vec<FormId> =
                    Vec::with_capacity(greeting_info.choices.len() + greeting_info.forced_choices.len());
                greeting_links.extend_from_slice(&greeting_info.choices);
                for &fc in &greeting_info.forced_choices {
                    if !greeting_links.contains(&fc) {
                        greeting_links.push(fc);
                    }
                }
                let initial_choices: Vec<DialogChoice> = if !greeting_links.is_empty() {
                    greeting_links
                        .iter()
                        .filter_map(|tid| master_topics.get(tid))
                        .filter_map(|(dial, infos)| {
                            build_dialog_choice(
                                dial,
                                infos,
                                &cond_ctx,
                                &game.vm,
                                &game.master_context,
                                &master_topics,
                                0,
                                &mut rng,
                            )
                        })
                        .collect()
                } else {
                    top_level_choices.clone()
                };

                let mut dialog_state = DialogState::new(speaker_name, greeting, initial_choices);
                dialog_state.set_top_level_choices(top_level_choices);
                dialog_state.set_greeting_scripts(
                    crate::sound::info_begin_script_source(greeting_info),
                    crate::sound::info_end_script_source(greeting_info),
                    Some(greeting_info.form_id),
                );
                if (greeting_info.flags & fo3_esm::records::dial::info_flags::GOODBYE) != 0 {
                    dialog_state.is_goodbye_pending = true;
                }
                // 原典 DialogMenu::FUN_0063e730 準拠: 挨拶開始時点で begin スクリプトを即時実行。
                dialog_state.start_with_vm(&mut game.vm);
                // チャレンジ失敗時の好感度適用先として話者を保持する
                dialog_state.speaker = cond_ctx.speaker;

                // VFS から実機 menus/dialog/dialog_menu.xml をロードして MenuRuntime を構築
                if let Ok(xml_bytes) = game.vfs.read("menus/dialog/dialog_menu.xml") {
                    let xml_str = String::from_utf8_lossy(&xml_bytes);
                    let top_bracket = game.vfs
                        .read("menus/prefabs/top_bracket.xml")
                        .ok()
                        .map(|b| String::from_utf8_lossy(&b).to_string());
                    let bottom_bracket = game.vfs
                        .read("menus/prefabs/bottom_bracket.xml")
                        .ok()
                        .map(|b| String::from_utf8_lossy(&b).to_string());
                    let list_box = game.vfs
                        .read("menus/prefabs/list_box.xml")
                        .ok()
                        .map(|b| String::from_utf8_lossy(&b).to_string());

                    let loader = |prefab_name: &str| -> Option<String> {
                        let clean = prefab_name.to_lowercase();
                        if clean.contains("top_bracket") {
                            top_bracket.clone()
                        } else if clean.contains("bottom_bracket") {
                            bottom_bracket.clone()
                        } else if clean.contains("list_box") {
                            list_box.clone()
                        } else {
                            None
                        }
                    };
                    let parser = fo3_render::MenuXmlParser::new(Some(&loader));
                    if let Ok(root) = parser.parse(&xml_str) {
                        let mut runtime = fo3_render::MenuRuntime::new(root);
                        if let Ok(tai_bytes) =
                            game.vfs.read("textures/interface/interfaceshared.tai")
                        {
                            let tai_str = String::from_utf8_lossy(&tai_bytes);
                            runtime.atlas = Some(fo3_render::TextureAtlas::parse(&tai_str));
                        }
                        dialog_state.menu_runtime = Some(runtime);
                        println!("  - 実機 Menu XML (menus/dialog/dialog_menu.xml) ランタイム初期化完了");
                    }
                }

                println!(
                    "  - 会話UIモードへ遷移: 挨拶「{}」 (有効選択肢: {} 件)",
                    greeting,
                    dialog_state.choices.len()
                );
                return Some(dialog_state);
            }
            _ => {}
        }
    }
    None
}

pub fn perform_interact(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    queue: Option<&wgpu::Queue>,
    player_pos: glam::Vec3,
) -> InteractRequest {
    perform_interact_as(game, scene, queue, player_pos, FormId(0x0000_0014))
}

/// スクリプトからの有効化要求 (ScriptVm::activation_requests) を
/// 消化する (F-23)。毎フレーム、テレポート要求の消化と並んで
/// 呼ばれる。対象を一時的にフォーカスへ据え、本番の有効化経路
/// (perform_interact_as) を発火者付きで通すため、OnActivate の
/// 実行・抑制・既定動作 (ドア開閉等) はプレイヤーの E 操作と
/// 同じ規則になる。
impl GameState {
    /// スクリプトの Activate 要求から生じた保留中の遷移要求を 1 回だけ引き取る。
    pub fn take_pending_interact_request(&mut self) -> Option<InteractRequest> {
        self.ai.pending_interact_request.take()
    }
}

pub fn process_activation_requests(game: &mut GameState, scene: &mut dyn RendererBackend) {
    // スクリプトの SetOpenState (例: CG01PlaypenGateREF.setOpenState 0,
    // CG04OverseerSecretDoorSwitch.setOpenState 1, Vault101OverseerDeskREF.setOpenState 1) が
    // vm.locals の "{:08X}.openstate" に書いた開閉状態を、実ドア / アクティベーター /
    // コンテナの 3D アクター・アニメーター・is_open フラグへ同期する。
    let mut state_syncs: Vec<(u32, bool)> = Vec::new();
    for obj in &game.interactables {
        let current_open = match obj.kind {
            InteractableKind::Door { is_open, .. }
            | InteractableKind::Container { is_open, .. } => is_open,
            InteractableKind::Activator { .. } => game
                .animators
                .get(&obj.form_id)
                .map(|a| {
                    !matches!(
                        a.state,
                        crate::interactive_anim::OpenState::Closed
                            | crate::interactive_anim::OpenState::Closing
                    )
                })
                .unwrap_or(false),
            _ => continue,
        };
        let key = format!("{:08X}.openstate", obj.form_id);
        if let Some(&val) = game.vm.locals.get(&key) {
            let want_open = (val - 1.0).abs() < 0.5;
            let want_closed = (val - 3.0).abs() < 0.5;
            if want_open && !current_open {
                state_syncs.push((obj.form_id, true));
            } else if want_closed && current_open {
                state_syncs.push((obj.form_id, false));
            }
        }
    }
    for (form_id, target_open) in state_syncs {
        let on_actor = play_open_close_on_actor(scene, form_id, target_open);
        if let Some(binding) = game.refr_bindings.get(&form_id) {
            let anim = game.animators.entry(form_id).or_insert_with(|| {
                InteractiveAnimator::from_binding(binding, !target_open)
            });
            anim.physics_only = on_actor;
            anim.state = if target_open {
                crate::interactive_anim::OpenState::Opening
            } else {
                crate::interactive_anim::OpenState::Closing
            };
        }
        if let Some(obj) = game.interactables.iter_mut().find(|o| o.form_id == form_id) {
            match &mut obj.kind {
                InteractableKind::Door { ref mut is_open, .. }
                | InteractableKind::Container { ref mut is_open, .. } => {
                    *is_open = target_open;
                }
                _ => {}
            }
        }
    }

    if game.vm.activation_requests.is_empty() {
        return;
    }
    let requests: Vec<_> = game.vm.activation_requests.drain(..).collect();
    let player_pos = game.player.player_camera.current_eye;
    for (target, action_ref) in requests {
        let actor = action_ref.unwrap_or(target);
        let Some(obj) = game
            .interactables
            .iter()
            .find(|o| o.form_id == target.0)
            .cloned()
        else {
            // 実体化していない対象は OnActivate のディスパッチ
            // だけでも通す (既定動作は対象不在では行えない)。
            let _ = game
                .dispatcher
                .dispatch_activate(target, actor, &mut game.vm);
            continue;
        };
        let saved_focus = game.focused_interactable.take();
        game.focused_interactable = Some(obj);
        let req = perform_interact_as(game, scene, None, player_pos, actor);
        game.focused_interactable = saved_focus;
        if !matches!(req, InteractRequest::None) {
            game.ai.pending_interact_request = Some(req);
        }
    }
}

/// perform_interact の発火者指定版。スクリプトの Activate
/// (対象を他者が有効化する) では発火者が OnActivate の
/// IsActionRef 判定と抑制判定の基準になる (F-23)。
pub fn perform_interact_as(
    game: &mut GameState,
    scene: &mut dyn RendererBackend,
    queue: Option<&wgpu::Queue>,
    player_pos: glam::Vec3,
    actor: FormId,
) -> InteractRequest {
    let mut request = InteractRequest::None;
    let focused = match &game.focused_interactable {
        Some(f) => f.clone(),
        None => {
            println!("[インタラクト] 正面に操作可能なオブジェクトがありません。");
            return request;
        }
    };

    println!("[インタラクト実行] {}", focused.prompt_text());

    // Phase 10: オブジェクトスクリプト (OnActivate) の実行とアクティベート抑制判定
    // 参照元: references/openmw/apps/openmw/mwworld/refdata.cpp (Flag_SuppressActivate)
    let target_id = FormId(focused.form_id);
    let player_id = actor;
    if let Ok(suppressed) = game.dispatcher
        .dispatch_activate(target_id, player_id, &mut game.vm)
    {
        if suppressed {
            println!("  - スクリプト (OnActivate) によりアクティベートが抑制・処理されました。");
            return request;
        }
    }

    match &focused.kind {
        InteractableKind::Door {
            teleport,
            lock,
            is_open,
        } => {
            if let Some(l) = lock {
                if player_id == FormId(0x0000_0014) {
                    if player_lock_access(game, focused.form_id, l, &focused.name, &mut request)
                        == LockAccess::Blocked
                    {
                        return request;
                    }
                } else if game.vm.locked_state(FormId(focused.form_id)) != 0.0 {
                    // スクリプト経由の有効化では施錠されたドアは
                    // 開かない (プレイヤーの解錠フローは通さない)。
                    return request;
                }
            }
            if let Some(ref tp) = teleport {
                request = InteractRequest::DoorTransition(tp.clone());
                return request;
            } else {
                let currently_open = *is_open;
                let target_open = !currently_open;
                println!(
                    "  - 通常ドア開閉アニメーション起動: {} (現在: {})",
                    if target_open { "開く" } else { "閉じる" },
                    if currently_open { "開" } else { "閉" }
                );
                let form_id = focused.form_id;
                // 開閉状態をスクリプト可視の保持へ同期する
                // (GetOpenState が読む。F-23)。
                game.vm
                    .set_open_state(FormId(form_id), if target_open { 1 } else { 3 });
                // 原典の見た目の所有者は配置物自身のシーングラフ
                // (Open/Close シーケンス)。アクター経路が成立する
                // 場合はそちらで再生する。ただし剛体は原典でも
                // アニメーションへ追従する (bhkRigidBody の
                // MO_SYS_KEYFRAMED 追従) ため、アニメーターは
                // 物理専用で併走させる (見た目の二重所有は
                // physics_only が避ける)。
                let on_actor = play_open_close_on_actor(scene, form_id, target_open);
                if let Some(binding) = game.refr_bindings.get(&form_id) {
                    let anim = game.animators.entry(form_id).or_insert_with(|| {
                        InteractiveAnimator::from_binding(binding, currently_open)
                    });
                    anim.physics_only = on_actor;
                    anim.toggle();
                }

                // インタラクティブ対象の状態を更新
                if let Some(obj) = game.interactables.iter_mut().find(|o| o.form_id == form_id) {
                    if let InteractableKind::Door {
                        ref mut is_open, ..
                    } = obj.kind
                    {
                        *is_open = target_open;
                    }
                }
                if let Some(ref mut obj) = game.focused_interactable {
                    if obj.form_id == form_id {
                        if let InteractableKind::Door {
                            ref mut is_open, ..
                        } = obj.kind
                        {
                            *is_open = target_open;
                        }
                    }
                }
            }
        }
        InteractableKind::Container {
            form_id: base_form_id,
            lock,
            is_open,
        } => {
            if let Some(l) = lock {
                if player_lock_access(game, focused.form_id, l, &focused.name, &mut request)
                    == LockAccess::Blocked
                {
                    return request;
                }
            }
            let currently_open = *is_open;
            let target_open = !currently_open;
            println!(
                "  - コンテナ開閉アニメーション起動: \"{}\" -> {}",
                focused.name,
                if target_open { "開く" } else { "閉じる" }
            );
            let form_id = focused.form_id;
            // コンテナの開閉状態も同じ保持へ同期する (F-23)。
            game.vm
                .set_open_state(FormId(form_id), if target_open { 1 } else { 3 });
            // ドアと同じく、Open/Close シーケンスを持つコンテナは
            // 配置物自身のシーングラフ (アクター) で開閉し、
            // 剛体は物理専用のアニメーターに追従させる。
            let on_actor = play_open_close_on_actor(scene, form_id, target_open);
            if let Some(binding) = game.refr_bindings.get(&form_id) {
                let anim = game
                    .animators
                    .entry(form_id)
                    .or_insert_with(|| {
                        InteractiveAnimator::from_binding(binding, currently_open)
                    });
                anim.physics_only = on_actor;
                anim.toggle();
            }

            // インタラクティブ対象の状態を更新
            if let Some(obj) = game.interactables.iter_mut().find(|o| o.form_id == form_id) {
                if let InteractableKind::Container {
                    ref mut is_open, ..
                } = obj.kind
                {
                    *is_open = target_open;
                }
            }
            if let Some(ref mut obj) = game.focused_interactable {
                if obj.form_id == form_id {
                    if let InteractableKind::Container {
                        ref mut is_open, ..
                    } = obj.kind
                    {
                        *is_open = target_open;
                    }
                }
            }

            // S-GUI-22: 開く遷移ではコンテナメニューを開く。状態は
            // ベース CONT の CNTO から種付けする (中身の正本は
            // ContainerUiState 側)。CONT レコードが引けない場合は
            // 空の状態で開く (表示名は対象の保持名を使う)。
            if target_open {
                let base_id = FormId(*base_form_id);
                let title = game
                    .master_context
                    .cont_map
                    .get(&base_id)
                    .and_then(|c| c.full_name.clone())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| focused.name.clone());
                let state = if let Some(saved) = game.vm.container_inventories.get(&form_id) {
                    let stacks = saved
                        .iter()
                        .map(|(id, count, name)| crate::ui::container::ContainerStack {
                            form_id: *id,
                            count: *count,
                            name: name.clone(),
                        })
                        .collect();
                    crate::ui::ContainerUiState::with_items(form_id, base_id, title, stacks)
                } else {
                    match game.master_context.cont_map.get(&base_id) {
                        Some(cont) => crate::ui::ContainerUiState::from_record(
                            form_id,
                            cont,
                            &game.master_context,
                        ),
                        None => crate::ui::ContainerUiState::with_items(
                            form_id,
                            base_id,
                            title,
                            Vec::new(),
                        ),
                    }
                };
                request = InteractRequest::OpenContainer(state);
            }
        }
        InteractableKind::Item {
            form_id: base_form_id,
        } => {
            // アイテムをプレイヤーインベントリおよび VM 所持品へ追加 (二重適用防止のため quiet)
            game.inventory
                .add_item(FormId(*base_form_id), 1, &focused.name);
            game.vm.add_item_quiet(FormId(*base_form_id), 1);
            let total = game.inventory.get_count(FormId(*base_form_id));
            println!(
                "  - アイテム取得: \"{}\" (FormID: 0x{:08X}) をインベントリに追加 (所持数: {})",
                focused.name, base_form_id, total
            );

            // 物理ワールドから剛体を削除
            if let Some(binding) = game.refr_bindings.get(&focused.form_id) {
                for rb in &binding.static_rigid_bodies {
                    game.player.physics_mut().remove_rigid_body(*rb);
                }
                for part in &binding.moving_parts {
                    for rb in &part.rigid_bodies {
                        game.player.physics_mut().remove_rigid_body(*rb);
                    }
                }
                // GPU メッシュをスケール 0 にして不可視化
                let mut all_meshes = binding.static_mesh_indices.clone();
                for part in &binding.moving_parts {
                    all_meshes.extend_from_slice(&part.mesh_indices);
                }
                // GPU 側の不可視化は描画の都合であり、作動の論理
                // (取得・除去) はキュー無しでも同一に進む。ヘッド
                // レス駆動 (テスト) では None を渡す。
                if let Some(queue) = queue {
                    for mesh_idx in all_meshes {
                        if let Some(mesh) = scene.meshes().get(mesh_idx) {
                            queue.write_buffer(
                                &mesh.model_uniform_buffer,
                                0,
                                bytemuck::cast_slice(&[[[0.0f32; 4]; 4]]),
                            );
                        }
                    }
                }
            }

            // インタラクト候補から削除
            game.interactables
                .retain(|obj| obj.form_id != focused.form_id);
            game.focused_interactable = None;
        }
        InteractableKind::Actor {
            form_id: actor_form_id,
            base_form_id,
            is_dead,
        } => {
            if *is_dead {
                println!("  - アクター \"{}\" の所持品を調べます。", focused.name);
                let base_id = FormId(*base_form_id);
                let state = if let Some(saved) = game.vm.container_inventories.get(actor_form_id) {
                    let stacks = saved
                        .iter()
                        .map(|(id, count, name)| crate::ui::container::ContainerStack {
                            form_id: *id,
                            count: *count,
                            name: name.clone(),
                        })
                        .collect();
                    crate::ui::ContainerUiState::with_items(
                        *actor_form_id,
                        base_id,
                        focused.name.clone(),
                        stacks,
                    )
                } else if let Some(npc) = game.master_context.npc_map.get(&base_id) {
                    crate::ui::ContainerUiState::from_inventory_items(
                        *actor_form_id,
                        base_id,
                        focused.name.clone(),
                        &npc.inventory,
                        &game.master_context,
                    )
                } else if let Some(crea) = game.master_context.creature_map.get(&base_id) {
                    crate::ui::ContainerUiState::from_inventory_items(
                        *actor_form_id,
                        base_id,
                        focused.name.clone(),
                        &crea.items,
                        &game.master_context,
                    )
                } else {
                    crate::ui::ContainerUiState::with_items(
                        *actor_form_id,
                        base_id,
                        focused.name.clone(),
                        Vec::new(),
                    )
                };
                request = InteractRequest::OpenContainer(state);
                return request;
            }
            println!(
                "  - アクター \"{}\" (Base: 0x{:08X}, REFR: 0x{:08X}) との会話を開始します...",
                focused.name, base_form_id, actor_form_id
            );

            if let Some(dialog_state) = build_npc_dialog_state(
                game,
                &focused.name,
                FormId(*base_form_id),
                Some(FormId(*actor_form_id)),
                focused.position,
                player_pos,
            ) {
                request = InteractRequest::OpenDialog(dialog_state);
            } else {
                println!(
                    "  - アクター \"{}\" には利用可能な会話データがありません。",
                    focused.name
                );
            }
        }
        InteractableKind::Terminal {
            form_id: term_form_id,
            lock,
        } => {
            if let Some(l) = lock {
                if !game.vm.is_unlocked(FormId(focused.form_id)) {
                    // 施錠ターミナル: 鍵/パスワードノートで解錠するか、
                    // ハッキング画面へ遷移する。どちらでもなければ作動できない。
                    let esm_path = std::path::Path::new(&game.data_dir).join("Fallout3.esm");
                    let term_rec = fo3_esm::EsmReader::open(&esm_path)
                        .ok()
                        .and_then(|mut reader| {
                            reader.find_terminal(FormId(*term_form_id)).ok()
                        })
                        .and_then(|rec| rec);
                    match term_rec {
                        Some(rec) => {
                            if !try_terminal_access(game, &focused, l, &rec, &mut request) {
                                return request;
                            }
                        }
                        None => {
                            println!("  - このターミナルは施錠されています (難易度: {})。ハッキングまたは開錠が必要です。", l.lock_level);
                            return request;
                        }
                    }
                }
            }
            println!(
                "  - ターミナル \"{}\" (FormID: 0x{:08X}) を起動します...",
                focused.name, term_form_id
            );
            let esm_path = std::path::Path::new(&game.data_dir).join("Fallout3.esm");
            if let Ok(mut reader) = fo3_esm::EsmReader::open(&esm_path) {
                match reader.find_terminal(FormId(*term_form_id)) {
                    Ok(Some(term_rec)) => {
                        let term_state = TerminalState::from_record(&term_rec);
                        println!(
                            "  - ターミナルUIモードへ遷移: \"{}\" (項目: {} 件)",
                            term_state.title,
                            term_state.menu_items.len()
                        );
                        request = InteractRequest::OpenTerminal {
                            state: term_state,
                            form_id: *term_form_id,
                        };
                    }
                    _ => {
                        println!("  - ターミナルデータが見つかりませんでした。");
                    }
                }
            }
        }
        InteractableKind::Activator { form_id: base_id } => {
            // TACT (会話アクティベーター) の作動: SetTalking-
            // ActivatorActor で指定されたアクターの会話を開く
            // (原典のインターコム会話。実測: CG02 ステージ 35 の
            // 結果が CG02DinerIntercomREF に Jonas を設定し、
            // プレイヤーの作動で INFO begin → ステージ 36、
            // end → 38 が進む)。
            if game.master_context.tact_map.contains_key(&FormId(*base_id)) {
                if let Some(talker_ref) = game.vm.talking_activator_actor {
                    if let Some(talker_base) = game.vm.refr_base_map.get(&talker_ref).copied() {
                        let talker_name = game
                            .master_context
                            .npc_map
                            .get(&talker_base)
                            .and_then(|n| n.full_name.clone())
                            .unwrap_or_else(|| "NPC".to_string());
                        if let Some(dialog_state) = build_npc_dialog_state(
                            game,
                            &talker_name,
                            talker_base,
                            Some(talker_ref),
                            focused.position,
                            player_pos,
                        ) {
                            request = InteractRequest::OpenDialog(dialog_state);
                        }
                    }
                }
            } else {
                // 既定の作動 (F-23 補正): アニメーション付き
                // アクティベーター (Vault ギアドア等の ACTI
                // ドア) は開閉状態を反転し、ドアと同じ
                // Open/Close シーケンスで再生する。スクリプトが
                // 抑制した作動はここへ到達しない (抑制判定は
                // perform_interact_as の冒頭)。開閉状態は
                // GetOpenState が読む保持へ同期する。
                let form_id = focused.form_id;
                let currently_open = game.vm.get_open_state(FormId(form_id)) == 1;
                let target_open = !currently_open;
                game.vm
                    .set_open_state(FormId(form_id), if target_open { 1 } else { 3 });
                let on_actor = play_open_close_on_actor(scene, form_id, target_open);
                if let Some(binding) = game.refr_bindings.get(&form_id) {
                    let anim = game.animators.entry(form_id).or_insert_with(|| {
                        InteractiveAnimator::from_binding(binding, currently_open)
                    });
                    anim.physics_only = on_actor;
                    anim.toggle();
                }
            }
            println!(
                "  - アクティベーター \"{}\" を作動させました。",
                focused.name
            );
        }
        InteractableKind::Furniture {
            form_id: _base_form_id,
        } => {
            if player_id != FormId(0x0000_0014) {
                return request;
            }
            if let Some((chair_id, stand_pos)) = game.player.sitting_chair.take() {
                let offset = game.player.character_controller.feet_offset();
                game.player.character_controller.position =
                    stand_pos + glam::Vec3::new(0.0, 0.0, offset);
                println!(
                    "[Furniture] プレイヤーが家具 0x{:08X} から起立しました",
                    chair_id.0
                );
            } else {
                let stand_pos = game.player.character_controller.feet_position();
                let chair_fid = FormId(focused.form_id);
                let used_markers: std::collections::HashSet<usize> = game
                    .ai
                    .actors
                    .values()
                    .filter_map(|s| {
                        s.furniture
                            .as_ref()
                            .filter(|f| f.chair == chair_fid)
                            .map(|f| f.marker_index)
                    })
                    .collect();
                let player_scale = game
                    .player
                    .player_actor
                    .as_ref()
                    .map(|a| a.scale)
                    .unwrap_or(1.0);
                let (seat_pos, seat_yaw_opt) = match game.ai.refr_details.get(&chair_fid).copied() {
                    Some(detail) => {
                        let furn_xform = fo3_gamebryo_core::NiTransform::from_euler_xyz(
                            detail.position,
                            detail.rotation,
                            1.0,
                        );
                        let base_rot = furn_xform.rotation;
                        let marker_flags = game
                            .master_context
                            .furn_map
                            .get(&detail.base_object)
                            .map(|f| f.marker_flags)
                            .unwrap_or(0);
                        let selected = crate::furniture_idles::load_furniture_markers(
                            game,
                            detail.base_object,
                        )
                        .and_then(|markers| {
                            crate::furniture_idles::select_best_marker(
                                &markers,
                                marker_flags,
                                &used_markers,
                                &detail,
                                stand_pos,
                            )
                        });
                        match selected {
                            Some((_idx, m)) => {
                                let off = glam::Vec3::new(m.offset.x, m.offset.y, m.offset.z);
                                let heading = m.orientation_radians();
                                let entry_pos = detail.position + base_rot * off;
                                let entry_rot = base_rot * glam::Mat3::from_rotation_z(-heading);
                                let delta = crate::furniture_idles::marker_delta(
                                    &game.master_context,
                                    m.position_ref_1,
                                    player_scale,
                                );
                                let heading_delta = crate::furniture_idles::marker_heading_delta(
                                    &game.master_context,
                                    m.position_ref_1,
                                );
                                let sp = entry_pos + entry_rot * delta;
                                let sr = entry_rot * glam::Mat3::from_rotation_z(-heading_delta);
                                let fwd = sr * glam::Vec3::Y;
                                (sp, Some(fwd.y.atan2(fwd.x)))
                            }
                            None => {
                                let fwd = base_rot * glam::Vec3::Y;
                                (detail.position, Some(fwd.y.atan2(fwd.x)))
                            }
                        }
                    }
                    None => (focused.position, None),
                };
                let offset = game.player.character_controller.feet_offset();
                game.player.character_controller.position =
                    seat_pos + glam::Vec3::new(0.0, 0.0, offset);
                if let Some(yaw) = seat_yaw_opt {
                    game.player.player_camera.yaw = yaw;
                    game.player.player_camera.pitch = 0.0;
                }
                game.player.sitting_chair = Some((chair_fid, stand_pos));
                println!(
                    "[Furniture] プレイヤーが家具 0x{:08X} (\"{}\") に着席しました",
                    focused.form_id, focused.name
                );
            }
        }
    }
    request
}
/// 施錠ターミナルへのアクセスを試みる。戻り値が true のとき呼び出し側は
/// そのままターミナルを開いてよい (鍵またはパスワードノートで解錠済み)。
/// false のときは作動を中止する (ハッキング画面へ遷移した場合を含む)。
///
/// 手順は原典のターミナル作動の構造に従う: 錠前の鍵を所持していれば
/// その場で解錠し、TERM レコードのパスワードノート (PNAM) を所持して
/// いればそれでログインする。どちらも無ければハッキングへ進むが、
/// 鍵でしか開かない錠前 (Impossible バンド) はハッキングできない。
/// ハッキングの難易度ティアは `fo3_ui::difficulty_tier` (配置側バンドを
/// 対象ティア、TERM の DNAM をフォールバックとする) で決め、スキル
/// ゲートは exe 内蔵 INI 既定値から構築する。
fn try_terminal_access(
    game: &mut GameState,
    focused: &InteractableObject,
    lock: &LockData,
    term_rec: &TermRecord,
    request: &mut InteractRequest,
) -> bool {
    let target = FormId(focused.form_id);
    if let Some(key) = lock.key {
        if game.vm.get_item_count(key) > 0 {
            game.vm.unlock(target);
            println!("  - 鍵を使ってログインしました。");
            return true;
        }
    }
    if let Some(note) = term_rec.password_note {
        if game.vm.get_item_count(note) > 0 {
            game.vm.unlock(target);
            println!("  - パスワードノートを使ってログインしました。");
            return true;
        }
    }
    let settings = fo3_ui::UiSettings::from_gmst_map(&game.master_context.gmst_map);
    let band = fo3_ui::lock_band(lock.lock_level as i32, &settings);
    if band >= 5 {
        println!(
            "  - このターミナルはパスワードでしか開きません (難易度: {})。",
            lock.lock_level
        );
        return false;
    }
    let tier = fo3_ui::difficulty_tier(
        Some(band as i8),
        term_rec.difficulty as i8,
        false,
        0,
        0,
    ) as u8;
    let gate = crate::ui::hacking::hacking_gate_from_exe_defaults();
    let science = player_actor_value(&game.vm, "Science");
    if !gate.allows(science, tier) {
        // ロックピック側のスキル不足メッセージと同じ書式 (原典の表示は英語原文)
        println!(
            "  - You need a science skill of {} to hack this terminal.",
            gate.min_skill[tier as usize] as i32
        );
        return false;
    }
    let dict_bytes = match game.vfs.read("menus/falloutdict.txt") {
        Ok(bytes) => bytes,
        Err(_) => {
            println!("  - ハッキング用辞書 (Menus/FalloutDict.txt) が見つかりません。");
            return false;
        }
    };
    let mut rng = fo3_ui::XorShiftRng::new(seed_rng());
    let session = match crate::ui::hacking::build_session(
        &dict_bytes,
        tier,
        science,
        gate.min_skill[tier as usize],
        &settings,
        &mut rng,
    ) {
        Some(session) => session,
        None => {
            println!("  - ハッキングの単語候補を構築できませんでした。");
            return false;
        }
    };
    let state = HackingUiState::new(focused.form_id, focused.name.clone(), tier, session);
    println!("  - ハッキング画面へ遷移します。");
    *request = InteractRequest::OpenHacking {
        state,
        form_id: focused.form_id,
    };
    false
}

/// 対話用の軽量 RNG シード (xorshift64 用)。
fn seed_rng() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x2545F4914F6CDD1D)
        | 1
}

/// xorshift64 で [0, n) のインデックスを引く。
fn rand_below(state: &mut u64, n: usize) -> usize {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    if n == 0 {
        0
    } else {
        (x % n as u64) as usize
    }
}

/// 条件を満たした INFO 候補から 1 件を選ぶ。
///
/// 原典の意味論 (Phase 11a): Random フラグ付き候補があればその中から
/// 無作為に選び、無ければ先頭 (ファイル順 = 優先順) を選ぶ。
fn pick_dialogue_info<'a>(
    candidates: &[&'a InfoRecord],
    rng: &mut u64,
) -> Option<&'a InfoRecord> {
    if candidates.is_empty() {
        return None;
    }
    let randoms: Vec<&InfoRecord> = candidates
        .iter()
        .filter(|i| i.is_random())
        .copied()
        .collect();
    if !randoms.is_empty() {
        let idx = rand_below(rng, randoms.len());
        return Some(randoms[idx]);
    }
    candidates.first().copied()
}

/// プレイヤーのアクター値を VM のインデックスストアから引く。
/// chargen 経路がこのストアをまだ埋めていない場合は中立値 50 を返す
/// (Phase 11a seam: プレイヤー AV ストアの統合はキャラクター系の課題)。
fn player_actor_value(vm: &ScriptVm, av_edid: &str) -> f32 {
    let index = match fo3_esm::actor_values::av_index_of(av_edid) {
        Some(i) => i as u16,
        None => return 50.0,
    };
    vm.actor_values_by_index
        .get(&FormId(0x00000014))
        .and_then(|m| m.get(&index))
        .map(|v| *v as f32)
        .unwrap_or(50.0)
}

/// GMST を f32 で引く。データにレコードが無い場合は exe の .data
/// 初期値 (コンパイル時デフォルト) を使う — 原典の Setting オブジェクトは
/// レコードが無ければ初期値を保持し続ける。
fn gmst_f32(master: &EsmMasterContext, name: &str, exe_default: f32) -> f32 {
    // gmst_map のキーは EDID を大文字正規化してある
    // (fo3_esm::reader::read_gmst_map)。UiSettings と同じ規約で引く。
    match master.gmst_map.get(&name.to_ascii_uppercase()) {
        Some(fo3_esm::GmstValue::Int(v)) => *v as f32,
        Some(fo3_esm::GmstValue::Float(v)) => *v,
        _ => exe_default,
    }
}

/// スピーチチャレンジ系 GMST の解決済み値セット。
/// exe デフォルトは Fallout3.exe の .data にある Setting オブジェクトの
/// 初期値 (実測)。`speech_base` は実データの GMST レコードに存在しない
/// (全 6 ESM の生バイト実測、Phase 12-F) ため常に exe デフォルトが
/// 有効値になるが、`speech_mult` は Fallout3.esm に f32 2.0 のレコードが
/// あり、そちらが優先される (exe デフォルト 1.0 は影になる)。
struct SpeechSettings {
    speech_base: f32,
    speech_mult: f32,
    disp_base: f32,
    disp_mult: f32,
    auto_threshold: f32,
    failure_base: f32,
    failure_mult: f32,
}

fn resolve_speech_settings(master: &EsmMasterContext) -> SpeechSettings {
    SpeechSettings {
        speech_base: gmst_f32(master, "fSpeechChallengeSpeechBase", 50.0),
        speech_mult: gmst_f32(master, "fSpeechChallengeMultiplier", 1.0),
        disp_base: gmst_f32(master, "fSpeechChallengeDispositionBase", 50.0),
        disp_mult: gmst_f32(master, "fSpeechChallengeDispositionMultiplier", 2.0),
        auto_threshold: gmst_f32(master, "fSpeechAutoSuccessThreshold", 0.8),
        failure_base: gmst_f32(master, "fSpeechChallengeFailureBase", 10.0),
        failure_mult: gmst_f32(master, "fSpeechChallengeFailureMultiplier", 50.0),
    }
}

/// INFO の DNAM から難易度値を引く。原典 `FUN_00565d50`:
/// DNAM 1..5 → iSpeechChallengeDifficulty{VE,E,A,H,VH}、それ以外は -1。
fn speech_difficulty(master: &EsmMasterContext, dnam: u32) -> f32 {
    const LEVEL_GMSTS: [&str; 5] = [
        "iSpeechChallengeDifficultyVeryEasy",
        "iSpeechChallengeDifficultyEasy",
        "iSpeechChallengeDifficultyAverage",
        "iSpeechChallengeDifficultyHard",
        "iSpeechChallengeDifficultyVeryHard",
    ];
    // exe .data 初期値 (ESM レコードがあればそちらが優先)
    const LEVEL_DEFAULTS: [f32; 5] = [0.0, 25.0, 50.0, 75.0, 100.0];
    if (1..=5).contains(&dnam) {
        let idx = (dnam - 1) as usize;
        gmst_f32(master, LEVEL_GMSTS[idx], LEVEL_DEFAULTS[idx])
    } else {
        -1.0
    }
}

/// スピーチチャレンジの成功率 (整数 %)。原典 `FUN_00585330` の式そのもの:
///
///   t1 = (skill − SpeechBase) × SpeechMult / 100 + 1
///   t2 = (disp − DispositionBase) × DispositionMult / 100 + 1
///   p  = (100 − difficulty) / 100
///   x  = t1 × t2 × p
///   x > AutoSuccessThreshold なら 100、そうでなければ (int)(x × 100 + 0.5)
///
/// 中間値は原典通り f32 で計算し、最終スケールのみ f64 で行う
/// (原典の定数 100.0 / 0.5 は .rdata の double)。
fn speech_percent(skill: f32, disposition: f32, difficulty: f32, s: &SpeechSettings) -> i32 {
    let t1 = (skill - s.speech_base) * s.speech_mult / 100.0 + 1.0;
    let t2 = (disposition - s.disp_base) * s.disp_mult / 100.0 + 1.0;
    let p = (100.0 - difficulty) / 100.0;
    let x = t1 * t2 * p;
    if x > s.auto_threshold {
        return 100;
    }
    (x as f64 * 100.0 + 0.5) as i32
}

/// スピーチチャレンジ失敗時の好感度変化。原典 `FUN_005853d0`:
/// `-FailureBase − (1 − chance/100) × FailureMultiplier`。
/// 原典は失敗時に話者へ ModDisposition として適用する。
fn speech_failure_disposition(chance: i32, s: &SpeechSettings) -> f32 {
    -s.failure_base - (1.0 - chance as f32 / 100.0) * s.failure_mult
}

/// 話者のプレイヤーに対する好感度。原典は話者の GetDisposition を引く
/// (非アクター話者では DispositionBase 自身がフォールバック)。
/// 本ポートに NPC 好感度の計算系は無いため、スクリプト層の
/// GetDisposition と同じ VM ストア (`{話者}.disposition`、デフォルト
/// 50.0) を引く。話者が特定できない場合は原典の非アクターフォール
/// バック (DispositionBase) を使う。
fn speaker_disposition(master: &EsmMasterContext, vm: &ScriptVm, speaker: Option<FormId>) -> f32 {
    match speaker {
        Some(sp) => {
            let key = format!("{:08X}.disposition", sp.0);
            vm.locals.get(&key).copied().unwrap_or(50.0)
        }
        None => gmst_f32(master, "fSpeechChallengeDispositionBase", 50.0),
    }
}

/// スピーチチャレンジの成功率 (%) を算出する。
///
/// skill は常にプレイヤーの Speech AV。原典の両呼び出し箇所
/// (会話メニューの "[Speech, NN%]" 表示と MenuTopicManager のロール
/// 判定) は AV インデックス 0x2B (= Speech) を固定で引く。KNAM の
/// AV はラベル表示専用で、成功率には使われない。
fn speech_challenge_chance(
    master: &EsmMasterContext,
    vm: &ScriptVm,
    info: &InfoRecord,
    disposition: f32,
) -> f32 {
    let settings = resolve_speech_settings(master);
    let difficulty = speech_difficulty(master, info.speech_challenge.unwrap_or(0));
    let skill = player_actor_value(vm, "Speech");
    speech_percent(skill, disposition, difficulty, &settings) as f32
}

/// 1 トピック分の選択肢を構築する (TCLT/TCLF を再帰的に解決)。
#[allow(clippy::too_many_arguments)]
fn build_dialog_choice(
    dial: &DialRecord,
    infos: &[InfoRecord],
    cond_ctx: &ConditionContext,
    vm: &ScriptVm,
    master: &EsmMasterContext,
    master_topics: &HashMap<FormId, (&DialRecord, &Vec<InfoRecord>)>,
    depth: usize,
    rng: &mut u64,
) -> Option<DialogChoice> {
    // 原典 TESTopic::GetDialogResponse 準拠:
    // 挨拶と同一規則で SayOnce / QUST.CTDA / INFO.CTDA を評価し、
    // (実行中クエスト, QUST.priority, 条件付き) の最上位層から選択する。
    // これにより GOODBYE (0x000000D4) 等で CG03 (priority=80, SetStage CG03 10) が
    // DialogueGeneric の RANDOM 汎用応答に奪われる不具合を防ぐ。
    let mut passing: Vec<&InfoRecord> = infos
        .iter()
        .filter(|info| {
            if info.is_say_once() && vm.world_state.said_once_infos.contains(&info.form_id) {
                return false;
            }
            let quest_ok = info
                .quest_id
                .and_then(|qid| master.quest_map.get(&qid))
                .map(|q| q.conditions.is_empty() || evaluate_conditions(&q.conditions, cond_ctx, vm))
                .unwrap_or(true);
            if !quest_ok {
                return false;
            }
            info.conditions.is_empty() || evaluate_conditions(&info.conditions, cond_ctx, vm)
        })
        .collect();
    let quest_rank = |info: &InfoRecord| -> (u8, u8, u8) {
        let Some(qid) = info.quest_id else {
            return (0, 0, 0);
        };
        let prio = master
            .quest_map
            .get(&qid)
            .map(|q| q.priority)
            .unwrap_or(0);
        let running = if vm.quest_manager.get_stage(qid) > 0
            || master
                .quest_map
                .get(&qid)
                .map(|q| (q.flags & 0x01) != 0)
                .unwrap_or(false)
        {
            1u8
        } else {
            0u8
        };
        let has_specific_cond = if info.conditions.is_empty() { 0u8 } else { 1u8 };
        (running, prio, has_specific_cond)
    };
    if let Some(best_rank) = passing.iter().map(|i| quest_rank(i)).max() {
        passing.retain(|i| quest_rank(i) == best_rank);
    }
    let info = match passing.first() {
        Some(&first) if (first.flags & fo3_esm::records::dial::info_flags::RANDOM) == 0 => first,
        _ => pick_dialogue_info(&passing, rng)?,
    };

    let prompt = info
        .prompt_override
        .clone()
        .or_else(|| dial.prompt.clone())
        .unwrap_or_else(|| dial.edid.clone());

    let challenge_chance = if info.is_speech_challenge() {
        let disposition = speaker_disposition(master, vm, cond_ctx.speaker);
        Some(speech_challenge_chance(master, vm, info, disposition))
    } else {
        None
    };
    let challenge_failure_disposition = challenge_chance.map(|c| {
        let settings = resolve_speech_settings(master);
        speech_failure_disposition(c as i32, &settings)
    });

    let mut added_choices = Vec::new();
    let mut failure_choices = Vec::new();
    if depth < 3 {
        for target in &info.choices {
            if let Some((d2, infos2)) = master_topics.get(target) {
                if let Some(c) = build_dialog_choice(
                    d2,
                    infos2,
                    cond_ctx,
                    vm,
                    master,
                    master_topics,
                    depth + 1,
                    rng,
                ) {
                    added_choices.push(c);
                }
            }
        }
        for target in &info.forced_choices {
            if let Some((d2, infos2)) = master_topics.get(target) {
                if let Some(c) = build_dialog_choice(
                    d2,
                    infos2,
                    cond_ctx,
                    vm,
                    master,
                    master_topics,
                    depth + 1,
                    rng,
                ) {
                    failure_choices.push(c);
                }
            }
        }
    }
    let failure_response = failure_choices.first().map(|c| c.response.clone());

    Some(DialogChoice {
        prompt,
        response: info.response_text.clone(),
        is_goodbye: info.is_goodbye(),
        // INFO の開始/終了スクリプトは分離して保持する (S-PD-1:
        // end 優先・begin フォールバックの合体ソースは使わない)。
        begin_script: crate::sound::info_begin_script_source(info),
        end_script: crate::sound::info_end_script_source(info),
        info_form_id: Some(info.form_id),
        say_once: info.is_say_once(),
        challenge_chance,
        challenge_failure_disposition,
        failure_response,
        added_choices,
        failure_choices,
    })
}

#[cfg(test)]
mod speech_formula_tests {
    use super::*;

    fn esm_settings() -> SpeechSettings {
        // 実データの GMST 値で解決したセット (Phase 12-F 生バイト実測:
        // speech_base はレコード不在で exe 値 50、speech_mult は
        // Fallout3.esm のレコード値 2.0)
        SpeechSettings {
            speech_base: 50.0,
            speech_mult: 2.0,
            disp_base: 30.0,
            disp_mult: 1.0,
            auto_threshold: 0.9,
            failure_base: 5.0,
            failure_mult: 20.0,
        }
    }

    fn exe_settings() -> SpeechSettings {
        // exe .data 初期値のみのセット (GMST レコード皆無の場合)
        SpeechSettings {
            speech_base: 50.0,
            speech_mult: 1.0,
            disp_base: 50.0,
            disp_mult: 2.0,
            auto_threshold: 0.8,
            failure_base: 10.0,
            failure_mult: 50.0,
        }
    }

    #[test]
    fn percent_matches_fun_00585330_listing() {
        let s = esm_settings();
        // t1=(50-50)/100+1=1, t2=(50-30)/100+1=1.2, p=(100-55)/100=0.45
        // x=0.54 -> (int)(54.0+0.5)=54
        assert_eq!(speech_percent(50.0, 50.0, 55.0, &s), 54);
        // 自動成功: t1=1.5, t2=1.7, p=0.9 -> x=2.295 > 0.9
        assert_eq!(speech_percent(100.0, 100.0, 10.0, &s), 100);
        // DNAM 範囲外 (difficulty=-1): t1=0.4, t2=1.2, p=1.01 -> x=0.4848
        assert_eq!(speech_percent(20.0, 50.0, -1.0, &s), 48);
        // 旧近似式の [5,95] クランプは存在しない: 低スキルでは 5 未満になる
        // t1=0.0, t2=0.7, p=0.2 -> x=0.0 -> 0
        assert_eq!(speech_percent(0.0, 0.0, 80.0, &s), 0);
        let e = exe_settings();
        // exe デフォルト: t1=1, t2=1, p=0.5 -> x=0.5 -> 50
        assert_eq!(speech_percent(50.0, 50.0, 50.0, &e), 50);
        // 負の x は 0 方向へ切り捨て: t1=0.5, t2=-2, p=1 -> x=-1
        // (int)(-100.0+0.5) = -99
        assert_eq!(speech_percent(0.0, -100.0, 0.0, &e), -99);
    }

    #[test]
    fn difficulty_matches_fun_00565d50() {
        let mut master = EsmMasterContext::default();
        // レコード皆無 -> exe デフォルト 0/25/50/75/100、範囲外は -1
        assert_eq!(speech_difficulty(&master, 1), 0.0);
        assert_eq!(speech_difficulty(&master, 3), 50.0);
        assert_eq!(speech_difficulty(&master, 5), 100.0);
        assert_eq!(speech_difficulty(&master, 0), -1.0);
        assert_eq!(speech_difficulty(&master, 6), -1.0);
        // ESM レコードがあればそちらが優先 (実データ値)
        // gmst_map のキーは大文字正規化されている (read_gmst_map)
        master.gmst_map.insert(
            "ISPEECHCHALLENGEDIFFICULTYAVERAGE".to_string(),
            fo3_esm::GmstValue::Int(55),
        );
        assert_eq!(speech_difficulty(&master, 3), 55.0);
    }

    #[test]
    fn failure_disposition_matches_fun_005853d0() {
        let s = esm_settings();
        // -5 - (1-0.54)*20 = -14.2
        let d = speech_failure_disposition(54, &s);
        assert!((d - (-14.2)).abs() < 1e-5, "got {d}");
        // chance=100 では -FailureBase そのもの
        assert_eq!(speech_failure_disposition(100, &s), -5.0);
        let e = exe_settings();
        assert_eq!(speech_failure_disposition(50, &e), -35.0);
    }

    #[test]
    fn real_data_gmst_resolution() {
        // 実データが無い環境ではスキップ (streaming_tests と同じ流儀)
        let data_dir = "A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data";
        if !std::path::Path::new(data_dir).join("Fallout3.esm").exists() {
            return;
        }
        let master = crate::init::initialize_master_context(data_dir);
        // 実データの GMST 値 (Phase 11a 実測)
        assert_eq!(speech_difficulty(&master, 1), 10.0);
        assert_eq!(speech_difficulty(&master, 2), 40.0);
        assert_eq!(speech_difficulty(&master, 3), 55.0);
        assert_eq!(speech_difficulty(&master, 4), 70.0);
        assert_eq!(speech_difficulty(&master, 5), 80.0);
        let s = resolve_speech_settings(&master);
        assert_eq!(s.disp_base, 30.0);
        assert_eq!(s.disp_mult, 1.0);
        assert_eq!(s.auto_threshold, 0.9);
        assert_eq!(s.failure_base, 5.0);
        assert_eq!(s.failure_mult, 20.0);
        // Phase 12-F 生バイト実測 (全 6 ESM): fSpeechChallengeSpeechBase の
        // GMST レコードは存在せず exe デフォルト 50 が残る。一方
        // fSpeechChallengeMultiplier は Fallout3.esm に f32 2.0 のレコードが
        // あり、解決値は 2.0 (11a 記録の「レコード不在」は Multiplier については誤り)
        assert!(!master.gmst_map.contains_key("FSPEECHCHALLENGESPEECHBASE"));
        assert_eq!(s.speech_base, 50.0);
        assert_eq!(s.speech_mult, 2.0);
        // 実データ設定での代表値: skill=50, disp=50, Average -> 54%
        assert_eq!(speech_percent(50.0, 50.0, 55.0, &s), 54);
    }
}

/// Step 13 残件の実データ検証: 施錠ドアへのプレイヤー作動
/// (`player_lock_access`、`perform_interact` のドア/コンテナ分岐が
/// 呼ぶ本番の錠評価そのもの) を実 ESM の実 REFR で駆動する。
///
/// 対象 (いずれも Fallout3.esm の実配置):
/// - JailDoor01 配置 0x00072449: XLOC レベル 255 (鍵必須バンド)、
///   鍵 0x00071F01 (MQ02LootStashKey)。
/// - redRacerStefansCageDoor 0x0004B87C: レベル 50、鍵 0x000C71E2
///   (RedRacerSurgeonsKey)。
/// - UtlDoor01 配置 0x0003C676: レベル 50、鍵なし (レベルドロック)。
///
/// 正典: XLOC の構造は `references/openmw/components/esm4/
/// loadrefr.cpp:248-270`。バンド/必要スキルは iLockLevelMax* GMST
/// との比較 (Fallout3.exe v1.7.0.3、`fo3_ui::lockpick` の根拠)。
/// 実 ESM が無い環境ではスキップする。
#[cfg(test)]
mod lock_access_tests {
    use super::*;
    use crate::types::GameTarget;
    use fo3_esm::reader::EsmEntry;
    use fo3_esm::{EsmMasterContext, EsmReader};
    use std::collections::HashMap;
    use std::path::Path;
    use std::sync::Arc;

    const ESM_PATH: &str =
        "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
    const JAIL_DOOR_REF: u32 = 0x00072449;
    const JAIL_KEY: u32 = 0x00071F01;
    const CAGE_DOOR_REF: u32 = 0x0004B87C;
    const CAGE_KEY: u32 = 0x000C71E2;
    const LEVELED_DOOR_REF: u32 = 0x0003C676;
    /// 別の実在キー (StaleyRoomKey)。対象の鍵ではない。
    const WRONG_KEY: u32 = 0x0007CF3C;
    const PLAYER: FormId = FormId(0x0000_0014);

    fn build_game(master: EsmMasterContext) -> GameState {
        let mut vm = ScriptVm::new();
        vm.initialize_from_master(&master);
        let mut dispatcher = fo3_script::EventDispatcher::new();
        dispatcher.register_all_scripts(&master.script_map);
        let combat = crate::combat::CombatResolver::from_master(&master);
        let radio_manager = crate::radio::RadioManager::new(&master);
        let mut vfs = fo3_vfs::VfsManager::new();
        let anim = crate::anim::AnimState::new(
            &GameTarget::Cell("Megaton".into()),
            &mut vfs,
        );
        let player = crate::player::PlayerController::new(
            1.0,
            glam::Vec3::ZERO,
            fo3_physics::RapierPhysicsWorld::new(),
        );
        GameState {
            vm,
            dispatcher,
            master_context: Arc::new(master),
            vfs,
            data_dir: String::new(),
            nav_graph: fo3_navigation::NavGraph::new(),
            markers: HashMap::new(),
            markers_by_cell: HashMap::new(),
            refrs_by_cell: HashMap::new(),
            screen_fade_color: [0.0, 0.0, 0.0, 1.0],
            screen_fade_alpha: 0.0,
            frame_count: 0,
            ai: crate::ai::AiManager::new(),
            combat,
            inventory: crate::inventory::PlayerInventory::new(),
            interactables: Vec::new(),
            focused_interactable: None,
            refr_bindings: HashMap::new(),
            animators: HashMap::new(),
            player,
            anim,
            streamer: None,
            stream_loader: None,
            sound_engine: crate::sound::SoundEngine::new(),
            music_manager: crate::music::MusicManager::new(),
            radio_manager,
            chargen_menu: crate::chargen_menu::ChargenMenu::new(),
            current_cell: None,
        }
    }

    /// VM だけを初期状態へ戻す (所持品・解錠記録・AV を消す)。
    fn reset_vm(game: &mut GameState) {
        let mut vm = ScriptVm::new();
        vm.initialize_from_master(&game.master_context);
        game.vm = vm;
    }

    fn set_lockpick_skill(game: &mut GameState, value: f64) {
        let index = fo3_esm::actor_values::av_index_of("Lockpick").expect("Lockpick AV");
        game.vm
            .actor_values_by_index
            .entry(PLAYER)
            .or_default()
            .insert(index as u16, value);
    }

    /// 実 ESM を走査して対象 REFR を引き、本番ローダー
    /// (`try_resolve_interactable`) でドアとして構築する。
    fn load_door(
        game: &GameState,
        path: &Path,
        ref_id: u32,
    ) -> (LockData, InteractableObject) {
        let mut reader = EsmReader::open(path).expect("open esm");
        let mut found = None;
        while let Some(entry) = reader.read_next_entry().expect("read entry") {
            if let EsmEntry::Record(record, subs) = entry {
                if record.form_id.0 == ref_id
                    && record.type_id == fo3_esm::types::REC_REFR
                {
                    found = Some(
                        fo3_esm::records::refr::RefrRecord::from_record(&record, &subs)
                            .expect("parse refr"),
                    );
                    break;
                }
            }
        }
        let refr = found.expect("対象 REFR が実 ESM に存在すること");
        let lock = refr.lock.expect("対象 REFR に XLOC があること");
        // ベースが実在の DOOR レコードであることを実データで固定する。
        // 配置物の構築は本番ローダー (loader/interactable.rs: DOOR
        // なら teleport / lock / is_open=false をそのまま載せる) と
        // 同じ写像をここで再現する (同モジュールは loader 私有のため)。
        let info = game
            .master_context
            .model_map
            .get(&refr.base_object)
            .expect("ベース情報があること");
        assert_eq!(info.record_type, fo3_esm::types::REC_DOOR);
        let obj = InteractableObject {
            cell_id: Some(0),
            form_id: refr.form_id.0,
            base_id: refr.base_object.0,
            edid: refr.edid.clone(),
            name: refr.edid.clone(),
            position: glam::Vec3::from_array(refr.position),
            height: 140.0,
            radius: 50.0,
            kind: InteractableKind::Door {
                teleport: refr.teleport.clone(),
                lock: refr.lock,
                is_open: false,
            },
        };
        (lock, obj)
    }

    fn access(
        game: &mut GameState,
        ref_id: u32,
        lock: &LockData,
    ) -> (LockAccess, InteractRequest) {
        let mut request = InteractRequest::None;
        let result = player_lock_access(game, ref_id, lock, "door", &mut request);
        (result, request)
    }

    #[test]
    fn locked_doors_key_and_lockpick_gates_with_real_data() {
        let path = Path::new(ESM_PATH);
        if !path.exists() {
            eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
            return;
        }
        let mut reader = EsmReader::open(path).expect("open esm");
        let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
        let mut game = build_game(master);

        // 本番設定 (実 GMST マップ由来) でのバンド/必要スキルの固定。
        let settings = fo3_ui::UiSettings::from_gmst_map(&game.master_context.gmst_map);
        assert_eq!(fo3_ui::lock_band(255, &settings), 5);
        assert_eq!(fo3_ui::lock_band(50, &settings), 2);
        assert_eq!(fo3_ui::required_skill(2, &settings), 50);

        // --- ケース A: 鍵必須ドア (レベル 255) ---
        let (lock, _obj) = load_door(&game, path, JAIL_DOOR_REF);
        assert_eq!(lock.lock_level, 255);
        assert_eq!(lock.key, Some(FormId(JAIL_KEY)));

        // A1: 鍵なし。ピンとスキルがあっても開かない (鍵必須バンド)。
        reset_vm(&mut game);
        set_lockpick_skill(&mut game, 100.0);
        game.vm
            .add_item(FormId(crate::ui::lockpick::BOBBY_PIN_FORM_ID), 10);
        let (result, request) = access(&mut game, JAIL_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Blocked);
        assert!(matches!(request, InteractRequest::None));
        assert!(!game.vm.is_unlocked(FormId(JAIL_DOOR_REF)));

        // A2: 違う鍵では開かない。
        game.vm.add_item(FormId(WRONG_KEY), 1);
        let (result, _) = access(&mut game, JAIL_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Blocked);
        assert!(!game.vm.is_unlocked(FormId(JAIL_DOOR_REF)));

        // A3: 正しい鍵で解錠して通過する。解錠は記録され、鍵を
        // 手放した後も通過できる (解錠済み短絡)。
        game.vm.add_item(FormId(JAIL_KEY), 1);
        let (result, _) = access(&mut game, JAIL_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Proceed);
        assert!(game.vm.is_unlocked(FormId(JAIL_DOOR_REF)));
        game.vm.remove_item(FormId(JAIL_KEY), 1);
        let (result, _) = access(&mut game, JAIL_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Proceed);

        // --- ケース B: 鍵ドア (レベル 50、開錠も可能なバンド) ---
        let (lock, _obj) = load_door(&game, path, CAGE_DOOR_REF);
        assert_eq!(lock.lock_level, 50);
        assert_eq!(lock.key, Some(FormId(CAGE_KEY)));

        // B1: 正しい鍵があれば鍵経路で通過する (ピック判定より先)。
        reset_vm(&mut game);
        game.vm.add_item(FormId(CAGE_KEY), 1);
        let (result, _) = access(&mut game, CAGE_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Proceed);
        assert!(game.vm.is_unlocked(FormId(CAGE_DOOR_REF)));

        // B2: 鍵なし・ピンなしでは、スキルがあっても進めない。
        reset_vm(&mut game);
        set_lockpick_skill(&mut game, 100.0);
        game.vm.add_item(FormId(WRONG_KEY), 1);
        let (result, request) = access(&mut game, CAGE_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Blocked);
        assert!(matches!(request, InteractRequest::None));
        assert!(!game.vm.is_unlocked(FormId(CAGE_DOOR_REF)));

        // --- ケース C: レベルドロック (レベル 50、鍵なし) ---
        let (lock, _obj) = load_door(&game, path, LEVELED_DOOR_REF);
        assert_eq!(lock.lock_level, 50);
        assert_eq!(lock.key, None);

        // C1: スキル不足 (25 < 必要 50) では画面へ進めず遮断される。
        reset_vm(&mut game);
        set_lockpick_skill(&mut game, 25.0);
        game.vm
            .add_item(FormId(crate::ui::lockpick::BOBBY_PIN_FORM_ID), 5);
        let (result, request) = access(&mut game, LEVELED_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Blocked);
        assert!(matches!(request, InteractRequest::None));
        assert!(!game.vm.is_unlocked(FormId(LEVELED_DOOR_REF)));

        // C2: スキル十分でもピンが無ければ遮断される。
        reset_vm(&mut game);
        set_lockpick_skill(&mut game, 50.0);
        let (result, request) = access(&mut game, LEVELED_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Blocked);
        assert!(matches!(request, InteractRequest::None));

        // C3: スキル・ピンが揃うとロックピック画面が要求される。
        reset_vm(&mut game);
        set_lockpick_skill(&mut game, 50.0);
        game.vm
            .add_item(FormId(crate::ui::lockpick::BOBBY_PIN_FORM_ID), 500);
        let (result, request) = access(&mut game, LEVELED_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Blocked, "解錠完了までは通過しない");
        let mut state = match request {
            InteractRequest::OpenLockpick(state) => state,
            _ => panic!("OpenLockpick が要求されること"),
        };
        assert_eq!(state.target_form_id, LEVELED_DOOR_REF);
        assert_eq!(state.lock_level, 50);
        assert!(!game.vm.is_unlocked(FormId(LEVELED_DOOR_REF)));

        // C4: 完了連鎖の検証。ピックを甘い位置 (セッションの公開
        // 状態) に置き、ピック移動ドライブをセッションの契約どおり
        // 供給した上で、本番入力 API (トルク) で解錠し、次の作動が
        // 通過すること。
        //
        // 注意: ここでの供給は fo3_ui 自身の単体テスト
        // (supply_stop_angle) と同じ構築で、停止角 90 を作る
        // 中心特性 = 基準値 17.0 は exe .rdata 実測の seam 既定値
        // (DAT_00dd2760) である。本番供給そのもの
        // (`setup_pick_drive`) を使う検証は
        // `leveled_door_unlocked_via_production_drive_only` が担う
        // (VDD-1 解消)。
        play_until_unlocked(&mut game, &mut state);
        assert!(state.unlocked, "ピック操作で解錠できること");
        assert!(game.vm.is_unlocked(FormId(LEVELED_DOOR_REF)));
        let (result, _) = access(&mut game, LEVELED_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Proceed);
    }

    /// VDD-1 解消の本番経路 E2E: レベルドロック (ケース C と同じ
    /// 実 REFR) を、殻側が実際に行う供給
    /// (`LockpickUiState::setup_pick_drive`、fo3_game app/state.rs の
    /// OpenLockpick 遷移と同じ呼び出し・同じタイル幅 = ウィンドウ幅)
    /// と意味操作 (`move_pick_left` / `move_pick_right` /
    /// `apply_torque`) だけで解錠する。C4 の手供給
    /// (`set_pick_move_drive` の直接構築) は使わない。
    ///
    /// 抽選シードは到達可能性で選ぶ: ピック移動は 1 押下 = タイル幅の
    /// 2% の離散ステップのため、開始位置 (タイル幅 / 2) のステップ
    /// 格子から中心区間 (kind 17、停止角 90) の合格範囲へ入れる
    /// シードを選ぶ。これは抽選入力の選択であり、セッション内部への
    /// 介入ではない。
    #[test]
    fn leveled_door_unlocked_via_production_drive_only() {
        let path = Path::new(ESM_PATH);
        if !path.exists() {
            eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
            return;
        }
        let mut reader = EsmReader::open(path).expect("open esm");
        let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
        let mut game = build_game(master);

        let (lock, _obj) = load_door(&game, path, LEVELED_DOOR_REF);
        reset_vm(&mut game);
        set_lockpick_skill(&mut game, 50.0);
        game.vm
            .add_item(FormId(crate::ui::lockpick::BOBBY_PIN_FORM_ID), 500);
        let (result, request) = access(&mut game, LEVELED_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Blocked, "解錠完了までは通過しない");
        let mut state = match request {
            InteractRequest::OpenLockpick(state) => state,
            _ => panic!("OpenLockpick が要求されること"),
        };

        // 殻側と同じ供給: ウィンドウ幅 1280 をタイル幅として渡す。
        const TILE_W: f32 = 1280.0;
        let step = 0.02 * TILE_W;
        let mut chosen = false;
        for seed in 0..64u32 {
            state.setup_pick_drive(TILE_W, seed);
            let s = &state.session;
            // 中心区間の合格範囲 (range = 幅 x 係数 0.5) がステップ
            // 格子の到達誤差を十分上回り、最寄りの格子点が範囲内に
            // 入るシードを選ぶ。
            let range = s.segments[0].width * 0.5;
            let start = s.tile_width / 2.0;
            let k = ((s.sweet_tile - start) / step).round();
            let dist = (start + k * step - s.sweet_tile).abs();
            if range > step * 1.6 && dist < range * 0.5 {
                chosen = true;
                break;
            }
        }
        assert!(chosen, "到達可能な抽選シードが存在すること");

        // 意味操作だけで完走する: 拘束したら離して戻し、甘い位置から
        // 外れていれば寄せ、合っていればトルクを掛ける。
        let mut ops = 0usize;
        while !state.unlocked && !state.is_closed && ops < 3000 {
            state.note_key_frame();
            let (bound, dist) = {
                let s = &state.session;
                (
                    s.state == fo3_ui::LockpickState::Bound,
                    s.pick_tile_value - s.sweet_tile,
                )
            };
            if bound {
                state.move_pick_left();
            } else if dist.abs() > step * 1.05 {
                if dist < 0.0 {
                    state.move_pick_right();
                } else {
                    state.move_pick_left();
                }
            } else {
                state.apply_torque(&mut game.vm);
            }
            ops += 1;
        }
        assert!(
            state.unlocked,
            "本番ドライブだけで解錠できること (ops={ops})"
        );
        assert!(game.vm.is_unlocked(FormId(LEVELED_DOOR_REF)));
        let (result, _) = access(&mut game, LEVELED_DOOR_REF, &lock);
        assert_eq!(result, LockAccess::Proceed);
    }

    /// 甘い位置でトルクを掛け続け、解錠する。
    fn play_until_unlocked(game: &mut GameState, state: &mut crate::ui::LockpickUiState) {
        state.session.set_pick_position(state.session.sweet_spot);
        let template = fo3_ui::PickMoveInput {
            pad_active: false,
            pad_count: 0,
            mouse_count: 0.0,
            frame_scale: 1.0,
            mouse_divisor: 1,
            current_value: state.session.pick_tile_value,
            max_value: state.session.tile_width,
            sweet_value: state.session.sweet_tile,
            sweet_width: 1,
            segments: vec![fo3_ui::SegmentSpan {
                width_trait: 1.0,
                centre_trait: 17.0,
                color: [0.0; 3],
            }],
            base_color: [0.0; 3],
            prev_delta: 0.0,
            wrap_roll_zero: false,
        };
        state
            .session
            .set_pick_move_drive(Some(template), fo3_ui::PickMoveSeams::default());
        let mut ops = 0usize;
        while !state.unlocked && !state.is_closed && ops < 500 {
            state.note_key_frame();
            state.apply_torque(&mut game.vm);
            ops += 1;
        }
    }
}

/// ドア開閉アニメーションの所有者ルーティング検証 (2026-12-16
/// アニメーション静的物レーン)。
///
/// 原典ではドアの開閉は配置物自身のシーングラフ上の
/// `NiControllerSequence` ("Open" / "Close") が担う。実データ
/// `vdoor01.nif` (標準 Vault 室内ドア) をアクターとして登録した
/// シーンへ本番の `perform_interact` を駆動し、開閉が
/// `InteractiveAnimator` ではなくアクターのプレイヤーで再生される
/// ことを固定する。実 ESM / 実 BSA / GPU アダプタが無い環境では
/// スキップする。
#[cfg(test)]
mod door_sequence_tests {
    use super::*;
    use crate::types::GameTarget;
    use fo3_esm::{EsmMasterContext, EsmReader};
    use fo3_render::scene::RenderScene;
    use fo3_render::RenderActorInstance;
    use std::io::Cursor;
    use std::path::Path;
    use std::sync::Arc;

    const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
    const BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
    const DOOR_REF: u32 = 0x0008F001;

    fn block_on<F: std::future::Future>(fut: F) -> F::Output {
        use std::sync::Arc;
        use std::task::{Context, Poll, Wake, Waker};
        struct NoopWaker;
        impl Wake for NoopWaker {
            fn wake(self: Arc<Self>) {}
        }
        let waker: Waker = Arc::new(NoopWaker).into();
        let mut cx = Context::from_waker(&waker);
        let mut fut = Box::pin(fut);
        loop {
            match fut.as_mut().poll(&mut cx) {
                Poll::Ready(v) => return v,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
        let instance = wgpu::Instance::default();
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: true,
            compatible_surface: None,
        }))?;
        block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("door-sequence-test"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
            },
            None,
        ))
        .ok()
    }

    fn load_nif(rel: &str) -> Option<Arc<fo3_nif::NifFile>> {
        let mut bsa = fo3_bsa::BsaArchive::open(BSA_PATH).ok()?;
        let bytes = bsa.extract_file(rel).ok()?;
        fo3_nif::NifFile::read(&mut Cursor::new(&bytes))
            .ok()
            .map(Arc::new)
    }

    fn build_game(master: EsmMasterContext) -> GameState {
        let mut vm = ScriptVm::new();
        vm.initialize_from_master(&master);
        let mut dispatcher = fo3_script::EventDispatcher::new();
        dispatcher.register_all_scripts(&master.script_map);
        let combat = crate::combat::CombatResolver::from_master(&master);
        let radio_manager = crate::radio::RadioManager::new(&master);
        let mut vfs = fo3_vfs::VfsManager::new();
        let anim = crate::anim::AnimState::new(&GameTarget::Cell("Vault101d".into()), &mut vfs);
        let player = crate::player::PlayerController::new(
            1.0,
            glam::Vec3::ZERO,
            fo3_physics::RapierPhysicsWorld::new(),
        );
        GameState {
            vm,
            dispatcher,
            master_context: Arc::new(master),
            vfs,
            data_dir: String::new(),
            nav_graph: fo3_navigation::NavGraph::new(),
            markers: HashMap::new(),
            markers_by_cell: HashMap::new(),
            refrs_by_cell: HashMap::new(),
            screen_fade_color: [0.0, 0.0, 0.0, 1.0],
            screen_fade_alpha: 0.0,
            frame_count: 0,
            ai: crate::ai::AiManager::new(),
            combat,
            inventory: crate::inventory::PlayerInventory::new(),
            interactables: Vec::new(),
            focused_interactable: None,
            refr_bindings: HashMap::new(),
            animators: HashMap::new(),
            player,
            anim,
            streamer: None,
            stream_loader: None,
            sound_engine: crate::sound::SoundEngine::new(),
            music_manager: crate::music::MusicManager::new(),
            radio_manager,
            chargen_menu: crate::chargen_menu::ChargenMenu::new(),
            current_cell: None,
        }
    }

    fn make_actor(form_id: u32, skeleton: &Arc<fo3_nif::NifFile>) -> RenderActorInstance {
        RenderActorInstance {
            form_id,
            base_id: form_id,
            cell_id: None,
            name: String::new(),
            world_transform: fo3_gamebryo_core::NiTransform::default(),
            skeleton_nif: Arc::clone(skeleton),
            parts: Vec::new(),
            anim_player: None,
            kf_nif: None,
            sequence_manager: None,
            blend_from: None,
            blend_total: 0.3,
            anim_pose: fo3_render::animation::SkeletonPose::default(),
            anim_skin_meshes: Vec::new(),
            anim_rigid_meshes: Vec::new(),
            face_weights: fo3_render::FaceMorphWeights::default(),
            post_head_override: None,
        }
    }

    fn empty_scene() -> RenderScene {
        RenderScene {
            meshes: Vec::new(),
            collision_meshes: Vec::new(),
            bounds_center: glam::Vec3::ZERO,
            bounds_radius: 0.0,
            anim_skin_meshes: Vec::new(),
            anim_rigid_meshes: Vec::new(),
            actors: Vec::new(),
            refr_mesh_ranges: Vec::new(),
            particle_systems: Vec::new(),
            nif_lights: Vec::new(),
            decals: Vec::new(),
            nif_ambient: Vec::new(),
        }
    }

    fn door_object() -> InteractableObject {
        InteractableObject {
            cell_id: None,
            form_id: DOOR_REF,
            base_id: DOOR_REF,
            edid: String::new(),
            name: "Vault Door".into(),
            position: glam::Vec3::ZERO,
            height: 140.0,
            radius: 60.0,
            kind: InteractableKind::Door {
                teleport: None,
                lock: None,
                is_open: false,
            },
        }
    }

    #[test]
    fn door_activation_plays_open_close_on_actor() {
        if !Path::new(ESM_PATH).exists() || !Path::new(BSA_PATH).exists() {
            eprintln!("実データが無いためスキップ");
            return;
        }
        let Some((_device, queue)) = headless_device() else {
            eprintln!("GPU アダプタが無いためスキップ");
            return;
        };
        let Some(door_nif) = load_nif("meshes\\dungeons\\vault\\halls\\vdoor01.nif") else {
            eprintln!("vdoor01.nif が読めないためスキップ");
            return;
        };
        let mut reader = EsmReader::open(ESM_PATH).expect("open esm");
        let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
        let mut game = build_game(master);
        let mut scene = empty_scene();
        scene.actors.push(make_actor(DOOR_REF, &door_nif));
        game.interactables.push(door_object());
        game.focused_interactable = Some(door_object());

        // 1 回目: 開く。アニメーター経路へ落ちず、アクター上で
        // Open (実測 2.667 秒) が再生されること。
        perform_interact(&mut game, &mut scene, Some(&queue), glam::Vec3::ZERO);
        assert!(
            game.animators.is_empty(),
            "シーケンス持ちドアで InteractiveAnimator が起動してはいけない"
        );
        let player = scene.actors[0]
            .anim_player
            .as_ref()
            .expect("Open がアクターで再生される");
        assert!(
            (player.clip.duration - 2.6667).abs() < 0.01,
            "Open クリップの duration が実測と一致しない: {}",
            player.clip.duration
        );

        // 2 回目: 閉じる。Close (実測 2.633 秒) へ切り替わること。
        perform_interact(&mut game, &mut scene, Some(&queue), glam::Vec3::ZERO);
        assert!(game.animators.is_empty());
        let player = scene.actors[0]
            .anim_player
            .as_ref()
            .expect("Close がアクターで再生される");
        assert!(
            (player.clip.duration - 2.6333).abs() < 0.01,
            "Close クリップの duration が実測と一致しない: {}",
            player.clip.duration
        );
    }

    /// 開き途中の再有効化で姿勢が跳ばないことの回帰テスト
    /// (ANIM-BLEND レーン、オーナー実機報告 2026-12-18)。
    ///
    /// 原典の開閉駆動 `FUN_0044dc70` は目標シーケンスを先頭から
    /// 再開始せず、出荷データの Open/Close 対は鏡像に作られている
    /// (vdoor01.nif の VDoorHinge01: Open(f) と Close(1-f) の
    /// 回転が全サンプルで一致、実測済み)。したがって Open を
    /// 1.0 秒進めた時点 (ヒンジ約 39.2°) で閉へ切り替えても、
    /// Close の開始姿勢は同じ角度でなければならない。旧実装は
    /// Close を t=0 (全開 170°) から開始し、約 131° の跳びが
    /// 生じていた。
    #[test]
    fn door_reactivation_mid_open_reverses_without_pose_jump() {
        if !Path::new(ESM_PATH).exists() || !Path::new(BSA_PATH).exists() {
            eprintln!("実データが無いためスキップ");
            return;
        }
        let Some((_device, queue)) = headless_device() else {
            eprintln!("GPU アダプタが無いためスキップ");
            return;
        };
        let Some(door_nif) = load_nif("meshes\\dungeons\\vault\\halls\\vdoor01.nif") else {
            eprintln!("vdoor01.nif が読めないためスキップ");
            return;
        };
        let mut reader = EsmReader::open(ESM_PATH).expect("open esm");
        let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
        let mut game = build_game(master);
        let mut scene = empty_scene();
        scene.actors.push(make_actor(DOOR_REF, &door_nif));
        game.interactables.push(door_object());
        game.focused_interactable = Some(door_object());

        fn hinge_angle_deg(
            player: &mut fo3_render::animation::AnimationPlayer,
            nif: &fo3_nif::NifFile,
            dt: f32,
        ) -> f32 {
            let mut pose = fo3_render::animation::SkeletonPose::default();
            player.update(nif, dt, &mut pose);
            let q = pose
                .overrides
                .get("VDoorHinge01")
                .and_then(|o| o.rotation)
                .expect("ヒンジチャンネルの姿勢が得られる");
            2.0 * q.w.abs().clamp(0.0, 1.0).acos() * 180.0 / std::f32::consts::PI
        }

        // 1 回目: 開く。Open を 0.1 秒刻みで 1.0 秒進める。
        perform_interact(&mut game, &mut scene, Some(&queue), glam::Vec3::ZERO);
        let mut angle_open = 0.0;
        for _ in 0..10 {
            let player = scene.actors[0]
                .anim_player
                .as_mut()
                .expect("Open が再生中");
            angle_open = hinge_angle_deg(player, &door_nif, 0.1);
        }
        assert!(
            (angle_open - 39.23).abs() < 1.0,
            "Open 1.0 秒時点のヒンジ角が実測と合わない: {angle_open}"
        );

        // 2 回目: 開き途中で閉じる。切替直後の姿勢が連続すること。
        perform_interact(&mut game, &mut scene, Some(&queue), glam::Vec3::ZERO);
        let (angle_close_start, close_fraction) = {
            let player = scene.actors[0]
                .anim_player
                .as_mut()
                .expect("Close が再生中");
            assert_eq!(player.clip.name, "Close");
            (hinge_angle_deg(player, &door_nif, 0.0), player.fraction())
        };
        assert!(
            (angle_open - angle_close_start).abs() < 2.0,
            "切替で姿勢が跳んだ: Open {angle_open}° → Close {angle_close_start}°"
        );
        // Close の開始位置は鏡像位置 (1 - 1.0/2.6667 = 0.625)。
        assert!(
            (close_fraction - 0.625).abs() < 0.01,
            "Close の開始割合が鏡像位置と合わない: {close_fraction}"
        );

        // Close を最後まで進めると全閉 (0°) に戻ること。
        let mut angle_end = f32::MAX;
        for _ in 0..30 {
            let player = scene.actors[0]
                .anim_player
                .as_mut()
                .expect("Close が再生中");
            angle_end = hinge_angle_deg(player, &door_nif, 0.1);
        }
        assert!(angle_end < 1.0, "Close 完了後に全閉へ戻らない: {angle_end}°");
        assert!(scene.actors[0]
            .anim_player
            .as_ref()
            .expect("Close プレイヤー")
            .is_finished());

        // 3 回目: 全閉から開く。通常どおり先頭から開き始めること。
        perform_interact(&mut game, &mut scene, Some(&queue), glam::Vec3::ZERO);
        let player = scene.actors[0]
            .anim_player
            .as_mut()
            .expect("Open が再生中");
        assert_eq!(player.clip.name, "Open");
        let angle_reopen = hinge_angle_deg(player, &door_nif, 0.0);
        assert!(
            angle_reopen < 1.0,
            "全閉からの再開が先頭から始まらない: {angle_reopen}°"
        );
    }

    #[test]
    fn open_close_returns_false_without_named_sequence() {
        if !Path::new(BSA_PATH).exists() {
            eprintln!("実 BSA が無いためスキップ");
            return;
        }
        // 遺伝子プロジェクターは Forward/Backward のみで Open/Close を
        // 持たないため、アクター経路は不成立でなければならない。
        let Some(proj) = load_nif("meshes\\dungeons\\vault\\room\\vprojectorshow01.nif") else {
            eprintln!("vprojectorshow01.nif が読めないためスキップ");
            return;
        };
        let mut scene = empty_scene();
        scene.actors.push(make_actor(DOOR_REF, &proj));
        assert!(!play_open_close_on_actor(&mut scene, DOOR_REF, true));
        assert!(scene.actors[0].anim_player.is_none());
        assert!(!play_open_close_on_actor(&mut scene, 0x0099_9999, true));
    }
}
