use fo3_esm::types::FormId;
use fo3_esm::{EsmMasterContext, PackRecord, PackType, ScheduleInstant};
use fo3_script::ScriptVm;
use std::collections::HashMap;

pub struct ActorAiState {
    pub form_id: FormId,
    pub base_form_id: FormId,
    /// NPCのベースパッケージ群
    pub base_packages: Vec<FormId>,
    /// スクリプトで追加されたパッケージ群
    pub script_packages: Vec<FormId>,
    /// 現在アクティブなパッケージ
    pub current_package: Option<FormId>,
    /// 描画層へ Idle 適用済みのパッケージ。
    /// `current_package` と異なる間は未適用であり、描画層
    /// (`action::apply_active_package_idles`) がそのパッケージの
    /// Idle Collection (IDLA→IDLE→MODL) を解決してアクターへ適用する。
    pub applied_idle_pack: Option<FormId>,
    /// 現在のパッケージが有効化した通算時刻 (abs hours)。
    /// PSDT の time=Any + duration>0 は開始からの経過で失効するため保持する。
    pub package_started_abs: Option<f64>,
    /// 現在解決されているゴール参照 (Change セクション発火判定用)
    pub current_goal: Option<FormId>,
    /// 直近に発火した手続きセクションの Idle マーカー (IDLE レコード参照。
    /// アニメーション再生は描画層の責務で、ここでは解決結果だけを保持する)
    pub current_idle_marker: Option<FormId>,
    /// 算出された移動経路
    pub current_path: Option<fo3_navigation::NavPath>,
    /// 移動経路の現在の目標インデックス
    pub path_target_index: usize,
}

#[derive(Default)]
pub struct AiManager {
    pub actors: HashMap<FormId, ActorAiState>,
}

/// VM の時計グローバルからスケジュール評価用の瞬間を構築する。
///
/// PACK の PSDT は実データ全 4,567 件で month=Any / date=Any のため、
/// 月日はゲートに影響しない。曜日はゲーム開始日 (2277-08-17、火曜) を
/// 起点に GameDaysPassed から数える — 曜日ゲート付き 90 件の位相合わせは
/// 実機プローブ (V3) の候補として残る近似である。
pub fn schedule_instant_from_vm(vm: &ScriptVm) -> ScheduleInstant {
    let hour_raw = vm.globals.get("GameHour").copied().unwrap_or(8.0);
    let hour = hour_raw.rem_euclid(24.0);
    let days = vm.globals.get("GameDaysPassed").copied().unwrap_or(1.0);
    let elapsed = ((days as i64) - 1).max(0);
    ScheduleInstant {
        month: 7,
        day_of_week: ((2 + elapsed) % 7) as u8,
        day_of_month: (17 + elapsed).min(255) as u8,
        hour,
        abs_day: elapsed,
    }
}

/// パッケージの移動ゴール参照を解決する。
/// Follow/Escort/Accompany/UseItemAt/UseWeapon は対象 (PTDT) が主、
/// それ以外はロケーション (PLDT) が主で、欠けた側はもう一方で補う。
/// 第 2 ロケーション/ターゲット (PLD2/PTD2) は主が無い場合の代替。
fn goal_form_id(pack: &PackRecord) -> Option<FormId> {
    let loc = pack
        .location
        .as_ref()
        .and_then(|l| l.form_id)
        .or_else(|| pack.locations2.iter().find_map(|l| l.form_id));
    let tgt = pack
        .target
        .as_ref()
        .and_then(|t| t.form_id)
        .or_else(|| pack.target2.as_ref().and_then(|t| t.form_id));
    let target_first = matches!(
        pack.pack_type,
        PackType::Follow
            | PackType::Escort
            | PackType::Accompany
            | PackType::UseItemAt
            | PackType::UseWeapon
    );
    if target_first {
        tgt.or(loc)
    } else {
        loc.or(tgt)
    }
}

impl AiManager {
    pub fn new() -> Self {
        Self {
            actors: HashMap::new(),
        }
    }

    /// アクターをAI管理下に登録する
    pub fn register_actor(
        &mut self,
        form_id: FormId,
        base_form_id: FormId,
        master: &EsmMasterContext,
    ) {
        let mut base_packages = Vec::new();
        if let Some(npc) = master.npc_map.get(&base_form_id) {
            base_packages.clone_from(&npc.ai_packages);
        }
        self.actors.insert(
            form_id,
            ActorAiState {
                form_id,
                base_form_id,
                base_packages,
                script_packages: Vec::new(),
                current_package: None,
                applied_idle_pack: None,
                package_started_abs: None,
                current_goal: None,
                current_idle_marker: None,
                current_path: None,
                path_target_index: 0,
            },
        );
    }

    /// 手続きセクション (Begin/End/Change) を発火する:
    /// TNAM トピックを say_queue へ、埋め込みスクリプトを実行し、
    /// INAM アイドルマーカーをアクター状態へ記録する。
    fn fire_section(
        vm: &mut ScriptVm,
        master: &EsmMasterContext,
        state: &mut ActorAiState,
        pack_id: FormId,
        section: &fo3_esm::PackSection,
        which: &str,
    ) {
        state.current_idle_marker = section.idle_marker;
        if let Some(topic_id) = section.topic {
            // Topic FormID から EDID を逆引き
            if let Some((dial, _)) = master
                .topic_map
                .values()
                .find(|(d, _)| d.form_id == topic_id)
            {
                println!(
                    "[AiManager] NPC 0x{:08X} のパッケージ 0x{:08X} {} セクション発火。Topic: {}",
                    state.form_id.0, pack_id.0, which, dial.edid
                );
                vm.say_queue.push((Some(state.form_id), dial.edid.clone()));
            }
        }
        if let Some(script) = &section.script {
            if !script.bytecode.is_empty() {
                let _ = vm.execute_bytecode(&script.bytecode, Some(state.form_id));
            }
        }
    }

    /// パッケージがこの瞬間に実行可能か (スケジュール AND 条件)。
    /// 本体の評価順どおり、条件は Phase 3 評価器で AND/OR 順に評価する。
    fn package_runnable(
        pack: &PackRecord,
        now: &ScheduleInstant,
        started_abs: Option<f64>,
        cond_ctx: &fo3_script::ConditionContext,
        vm: &ScriptVm,
    ) -> bool {
        pack.schedule_active(now, started_abs)
            && fo3_script::evaluate_conditions(&pack.conditions, cond_ctx, vm)
    }

    /// 毎フレーム呼ばれ、全アクターのAIパッケージの条件を評価する
    pub fn update(
        &mut self,
        vm: &mut ScriptVm,
        master: &EsmMasterContext,
        nav_graph: &fo3_navigation::NavGraph,
        actor_positions: &HashMap<FormId, glam::Vec3>,
    ) {
        let now = schedule_instant_from_vm(vm);
        let now_abs = now.abs_day as f64 * 24.0 + now.hour as f64;
        // 派閥間戦闘反応はフレーム内で不変なのでループ外で 1 回だけ構築する。
        let faction_reactions = master.build_faction_combat_reactions();

        for state in self.actors.values_mut() {
            // 条件コンテキストはアクターごとに 1 回だけ構築する。
            // スクリプト変数はここでは投入しない (空マップのまま)。
            // CTDA の GetScriptVariable / GetQuestVariable は
            // (対象 FormID, 変数インデックス) を保持しており、正しい解決は
            // 「インデックス→スクリプトの局所変数名→実ストア (SCDA
            // インスタンス／名前ストア／globals・locals の実キー)」の順で
            // VM 側 (fo3_script の条件評価器) が行う。コンテキスト側マップは
            // VM 側解決より先に引かれるため、ここへ値を入れると誤判定になる
            // (旧実装は globals の EDID.変数名 キーを全て index 0 に潰して
            // 投入しており、index 0 を引く条件が別変数の値で判定されていた)。
            // 他の条件評価の呼び出し箇所 (interact / audio / radio) と同様、
            // 空のまま VM 側解決へ委ねる。
            let mut cond_ctx = fo3_script::ConditionContext {
                speaker: Some(state.form_id),
                target: None,
                speaker_pos: glam::Vec3::ZERO,
                player_pos: glam::Vec3::ZERO,
                quest_stages: vm.quest_stages.clone(),
                quest_stage_history: std::collections::HashMap::new(),
                inventory: vm.inventory.clone(),
                is_female: vm.player_is_female,
                speaker_voice_type: None,
                script_vars: Default::default(),
                // Phase 9: アクター自身の派閥・アクター値を subject へ
                // 投入し、派閥間反応マップも渡す。これにより
                // GetInFaction / GetFactionRank / GetActorValue /
                // GetFactionCombatReaction を使うパッケージ条件が
                // 実データで評価される。
                subject: crate::actor_state::subject_for_base(master, state.base_form_id),
                faction_combat_reactions: faction_reactions.clone(),
                ..Default::default()
            };
            cond_ctx.world.game_hour = now.hour;
            cond_ctx.world.day_of_week = now.day_of_week as u32;

            // Must Complete: 開始したパッケージは、スケジュールと条件が
            // 引き続き有効な間は上位候補へ切り替えない
            let mut active_pack = None;
            if let Some(cur_id) = state.current_package {
                if let Some(pack) = master.pack_map.get(&cur_id) {
                    if (pack.flags & fo3_esm::FLAG_MUST_COMPLETE) != 0
                        && Self::package_runnable(
                            pack,
                            &now,
                            state.package_started_abs,
                            &cond_ctx,
                            vm,
                        )
                    {
                        active_pack = Some(cur_id);
                    }
                }
            }


            // 優先度順 (スクリプト追加分 → ベース PKID 順) に評価
            if active_pack.is_none() {
                for pkg_id in state
                    .script_packages
                    .iter()
                    .chain(state.base_packages.iter())
                {
                    if let Some(pack) = master.pack_map.get(pkg_id) {
                        let started = if state.current_package == Some(*pkg_id) {
                            state.package_started_abs
                        } else {
                            None
                        };
                        if Self::package_runnable(pack, &now, started, &cond_ctx, vm) {
                            active_pack = Some(*pkg_id);
                            break; // 条件に合致する最初のパッケージを選択
                        }

                    }
                }
            }

            let new_goal = active_pack
                .and_then(|id| master.pack_map.get(&id))
                .and_then(goal_form_id);

            // アクティブなパッケージが切り替わった場合
            if state.current_package != active_pack {
                // 旧パッケージの End セクション
                if let Some(old_id) = state.current_package {
                    if let Some(old_pack) = master.pack_map.get(&old_id) {
                        if let Some(sections) = &old_pack.sections {
                            Self::fire_section(vm, master, state, old_id, &sections.end, "End");
                        }
                    }
                }
                state.current_package = active_pack;
                state.package_started_abs = active_pack.map(|_| now_abs);
                state.current_goal = new_goal;

                if let Some(pack_id) = active_pack {
                    if let Some(pack) = master.pack_map.get(&pack_id) {
                        // 新パッケージの Begin セクション
                        if let Some(sections) = &pack.sections {
                            Self::fire_section(vm, master, state, pack_id, &sections.begin, "Begin");
                        }

                        // 目的地座標を取得してNavPathを算出
                        if let Some(target_fid) = new_goal {
                            if let (Some(&start_pos), Some(&end_pos)) = (
                                actor_positions.get(&state.form_id),
                                actor_positions.get(&target_fid),
                            ) {
                                // 簡易的に最も近いNavMeshポリゴンを探索 (本来は空間分割・レイキャスト)
                                let mut best_start = None;
                                let mut best_start_dist = f32::MAX;
                                let mut best_end = None;
                                let mut best_end_dist = f32::MAX;

                                for (&mesh_id, nodes) in &nav_graph.nodes {
                                    for node in nodes {
                                        let s_dist = node.center.distance(start_pos);
                                        if s_dist < best_start_dist {
                                            best_start_dist = s_dist;
                                            best_start = Some((mesh_id, node.triangle_idx));
                                        }
                                        let e_dist = node.center.distance(end_pos);
                                        if e_dist < best_end_dist {
                                            best_end_dist = e_dist;
                                            best_end = Some((mesh_id, node.triangle_idx));
                                        }
                                    }
                                }

                                if let (Some((sm, st)), Some((em, et))) = (best_start, best_end)
                                {
                                    state.current_path = fo3_navigation::astar::find_path(
                                        nav_graph, sm, st, em, et,
                                    );
                                    state.path_target_index = 0;
                                    if let Some(path) = &state.current_path {
                                        println!("[AiManager] NPC 0x{:08X} の経路を算出しました (Waypoints: {})", state.form_id.0, path.points.len());
                                    }
                                }
                            }
                        }
                    }
                }
            } else if active_pack.is_some() && state.current_goal != new_goal {
                // 同一パッケージのままゴール対象が変わった場合は Change セクション
                state.current_goal = new_goal;
                if let Some(pack_id) = active_pack {
                    if let Some(pack) = master.pack_map.get(&pack_id) {
                        if let Some(sections) = &pack.sections {
                            Self::fire_section(vm, master, state, pack_id, &sections.change, "Change");
                        }
                    }
                }
            }
        }
    }
}

