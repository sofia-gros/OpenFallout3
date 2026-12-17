//! # 装備状態のプレイヤーモデル反映 (S-MF-1)
//!
//! [`crate::item_use`] が変更する装備状態をプレイヤーアクターの
//! 三人称モデルへ反映する。`GameState::update_actors` から年齢適用の
//! 直後に呼ばれ、装備モデルとの食い違いがある時だけ再構築する。

use crate::frame::FrameSeams;
use crate::GameState;

impl GameState {
    /// 装備状態とプレイヤーモデルの食い違いを検出して再構築する
    /// (update_actors から年齢適用の直後に呼ばれる)。
    ///
    /// パーツ再構成は年齢再構築と同じ土台
    /// (`resolve_player_third_person_parts`) の上に、NPC ローダーの
    /// スロット規則で解決した装備モデルを重ねる:
    /// 先頭 (胴体) をアウトフィットへ差し替え、末尾 2 件 (右手・
    /// 左手の素手) は装備のある側だけを手装備へ差し替え (バイペッド
    /// の手は左右独立スロット)、頭装備と武器を末尾へ足す。
    pub fn refresh_player_equipment_model(&mut self, seams: &mut FrameSeams<'_>) {
        let (weapon_now, armor_now) = {
            let eq = self.combat.player_equipment();
            (eq.equipped_weapon(), eq.equipped_armor().to_vec())
        };
        let is_female = self.vm.player_is_female;
        let weapon_model = self
            .combat
            .player_equipment()
            .equipped_weapon_model(&self.master_context);
        let armor_models = self
            .combat
            .player_equipment()
            .equipped_armor_models(&self.master_context, is_female);
        let Some(actor) = self.player.player_actor.as_ref() else {
            return;
        };
        let parts_now = &actor.model_part_paths;
        let model_missing = [
            weapon_model.as_deref(),
            armor_models.outfit.as_deref(),
            armor_models.head_gear.as_deref(),
            armor_models.left_hand_gear.as_deref(),
            armor_models.right_hand_gear.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(|m| !parts_now.iter().any(|p| p == m));
        let snapshot_stale =
            actor.built_equipment_weapon != weapon_now || actor.built_equipment_armor != armor_now;
        if !snapshot_stale && !model_missing {
            return;
        }
        let Some(base_race) = actor.base_race else {
            return;
        };
        let effective = actor.effective_race.unwrap_or(base_race);
        let (pos, yaw, view_mode) = (actor.position, actor.yaw, actor.view_mode);
        let Some(mut parts) = crate::player_age::resolve_player_third_person_parts(
            &self.master_context,
            effective,
            is_female,
            Some(base_race),
        ) else {
            return;
        };
        if let Some(outfit) = &armor_models.outfit {
            if let Some(first) = parts.first_mut() {
                *first = outfit.clone();
            }
        }
        // 手は末尾 2 件が (右手, 左手) の素手。バイペッドの手は
        // 左右独立スロットなので、装備のある側だけを差し替え、
        // 装備の無い側の素手は残す。左右同一モデルの両手装備は
        // 従来どおり 1 件へ畳む。
        let left_gear = armor_models.left_hand_gear.as_ref();
        let right_gear = armor_models.right_hand_gear.as_ref();
        if left_gear.is_some() || right_gear.is_some() {
            if left_gear.is_some() && left_gear == right_gear {
                if parts.len() >= 2 {
                    let keep = parts.len() - 2;
                    parts.truncate(keep);
                }
                parts.push(left_gear.unwrap().clone());
            } else if parts.len() >= 2 {
                let n = parts.len();
                if let Some(r) = right_gear {
                    parts[n - 2] = r.clone();
                }
                if let Some(l) = left_gear {
                    parts[n - 1] = l.clone();
                }
            }
        }
        if let Some(head) = &armor_models.head_gear {
            parts.push(head.clone());
        }
        if let Some(weapon) = &weapon_model {
            parts.push(weapon.clone());
        }
        // 一人称側も実効種族と装備で解決する (年齢形態の再構築と
        // 対称)。胴体は装備中の防具モデルがあればそれを使う
        // (FO3 では同一モデルが一人称にも付属する)。
        let first_parts = crate::player_age::resolve_player_first_person_parts(
            &self.master_context,
            effective,
            is_female,
            Some(base_race),
            armor_models.outfit.as_deref(),
        );
        let Some(mut new_actor) = crate::player_build::build_player_actor_with_form_parts(
            seams.device,
            seams.queue,
            seams.render_context.as_ref(),
            &mut self.vfs,
            seams.nif_cache,
            seams.texture_cache,
            &mut *seams.scene,
            pos,
            yaw,
            &parts,
            &first_parts,
        ) else {
            eprintln!("[Equip] 装備モデルの再構築に失敗したため旧モデルを維持します");
            return;
        };
        if let Some(old) = self.player.player_actor.as_ref() {
            new_actor.inherit_age_state_from(old);
            old.retire(seams.scene.meshes_mut());
        }
        new_actor.built_equipment_weapon = weapon_now;
        new_actor.built_equipment_armor = armor_now;
        new_actor.set_view_mode(view_mode, seams.scene.meshes_mut());
        self.player.player_actor = Some(new_actor);
        println!("[Equip] プレイヤーモデルを装備状態で再構築しました");
    }
}
