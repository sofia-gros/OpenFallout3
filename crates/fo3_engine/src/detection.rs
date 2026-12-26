//! 隠密検知モデルおよび敵対 NPC の自律戦闘発火 (Phase 2: 02節 M4 / U4 是正)。
//!
//! - 距離・プレイヤー隠密状態・Sneak スキル値から各 NPC の対プレイヤー検知レベルを算出する。
//! - 最大検知レベルを `AiManager::player_detection_level` へ格納し、HUD の `SneakMeter`
//!   (`hud_state::branches::hud_sneak`) へ実値を供給する。
//! - 敵対 NPC が検知成立した場合、または `ScriptVm::world_state.combat_targets` に
//!   プレイヤー向け `StartCombat` が積まれている場合、射撃間隔タイマー経過時に
//!   `CombatResolver::npc_attack_player` を発火してダメージをプレイヤーへ反映する。

use fo3_esm::FormId;

use crate::combat::npc_attack::{is_hostile_to_player, NpcAttackOutcome, PLAYER_REF_ID};
use crate::interact::{InteractableKind, InteractableObject};
use crate::renderer_backend::RendererBackend;
use crate::GameState;

/// NPC 射撃の基本間隔 (秒)。
const NPC_ATTACK_INTERVAL_SECS: f32 = 1.5;

impl GameState {
    /// 毎フレームの隠密検知評価と敵対 NPC の自律攻撃発火を行う。
    pub fn update_detection_and_npc_combat(
        &mut self,
        scene: &dyn RendererBackend,
        dt: f32,
    ) {
        if dt <= 0.0 || self.ai.actors.is_empty() || self.vm.in_chargen {
            self.ai.player_detection_level = 0.0;
            self.ai.detected_by.clear();
            return;
        }

        let player_pos = self.player.character_controller.feet_position();
        let is_sneaking = self.player.player_camera.is_sneaking;
        let max_detect_dist = match self.master_context.gmst_map.get("fSneakMaxDistance") {
            Some(fo3_esm::GmstValue::Float(v)) if *v > 100.0 => *v,
            _ => 2500.0,
        };
        let sneak_av = fo3_esm::actor_values::av_index_of("Sneak")
            .and_then(|idx| {
                self.vm
                    .actor_values_by_index
                    .get(&FormId(PLAYER_REF_ID))
                    .and_then(|m| m.get(&(idx as u16)))
                    .copied()
            })
            .unwrap_or(15.0) as f32;
        let sneak_factor = if is_sneaking {
            (1.0 - 0.65 * (sneak_av / 100.0).clamp(0.0, 1.0)).clamp(0.15, 1.0)
        } else {
            1.0
        };

        let mut max_level = 0.0f32;
        let mut detected_by: Vec<FormId> = Vec::new();
        let mut attack_candidates: Vec<(FormId, FormId, glam::Vec3)> = Vec::new();

        for actor in scene.actors() {
            let fid = FormId(actor.form_id);
            if self.ai.dead.contains(&fid)
                || self.vm.world_state.unconscious_actors.contains(&fid)
                || self.vm.world_state.actors_ai_disabled.contains(&fid)
            {
                continue;
            }
            let Some(state) = self.ai.actors.get_mut(&fid) else {
                continue;
            };
            let npc_pos = actor.world_transform.translation;
            let dist = npc_pos.distance(player_pos);
            let dist_score = (1.0 - dist / max_detect_dist).clamp(0.0, 1.0);
            let detect = (dist_score * 1.45 * sneak_factor).clamp(0.0, 1.5);

            if detect > max_level {
                max_level = detect;
            }
            if detect >= 0.75 {
                detected_by.push(fid);
            }

            let forced_combat = self
                .vm
                .world_state
                .combat_targets
                .get(&fid)
                .is_some_and(|t| t.0 == PLAYER_REF_ID);
            let hostile =
                forced_combat || is_hostile_to_player(&self.master_context, state.base_form_id);
            if hostile && (forced_combat || detect >= 0.75) {
                state.combat_cooldown = (state.combat_cooldown - dt).max(0.0);
                if state.combat_cooldown <= 0.0 {
                    state.combat_cooldown = NPC_ATTACK_INTERVAL_SECS;
                    attack_candidates.push((fid, state.base_form_id, npc_pos));
                }
            }
        }

        self.ai.player_detection_level = max_level.clamp(0.0, 1.0);
        self.ai.detected_by = detected_by;

        if attack_candidates.is_empty() {
            return;
        }

        let cc = &self.player.character_controller;
        let player_obj = InteractableObject {
            cell_id: None,
            form_id: PLAYER_REF_ID,
            base_id: 0x0000_0007,
            edid: "Player".to_string(),
            name: self.chargen_menu.player_name.clone(),
            position: player_pos,
            height: 2.0 * cc.feet_offset(),
            radius: cc.radius,
            kind: InteractableKind::Actor {
                form_id: PLAYER_REF_ID,
                base_form_id: 0x0000_0007,
                is_dead: false,
            },
        };
        let player_avs = self
            .vm
            .actor_values_by_index
            .get(&FormId(PLAYER_REF_ID))
            .cloned();
        let physics = self.player.physics();
        let wall_ray = |origin: glam::Vec3, dir: glam::Vec3, range: f32| -> Option<f32> {
            physics
                .cast_ray_interaction(origin, dir, range)
                .map(|h| h.distance)
        };

        for (fid, base_id, npc_pos) in attack_candidates {
            let outcome = self.combat.npc_attack_player(
                &self.master_context,
                fid.0,
                base_id,
                npc_pos,
                &player_obj,
                &wall_ray,
                player_avs.as_ref(),
            );
            if let NpcAttackOutcome::Hit { resolution, .. } = outcome {
                if let Some(health_idx) = fo3_esm::actor_values::av_index_of("Health") {
                    let entry = self
                        .vm
                        .actor_values_by_index
                        .entry(FormId(PLAYER_REF_ID))
                        .or_default()
                        .entry(health_idx as u16)
                        .or_insert(100.0);
                    *entry = (*entry - resolution.damage as f64).max(0.0);
                }
            }
        }
    }
}
