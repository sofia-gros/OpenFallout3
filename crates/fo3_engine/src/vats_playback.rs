//! V.A.T.S. 再生の発火 (`GameState` 実装)。
//!
//! 確定した予約列を原典の間隔 (`fVATSPlaybackDelay`) で発火し、
//! 命中抽選 → 既存の戦闘解決器 (`CombatResolver::attack_actor`)
//! へ部位付きで通す。状態機械の選択側は
//! [`crate::vats_control`]、状態定義と正典根拠は
//! [`crate::vats`] を参照。
//!
//! 接続点: 攻撃アニメーション連動の入口 (攻撃レーン) が
//! 出来たら、発火点は `vats_fire` の 1 箇所を差し替える。

use fo3_combat::{ActorValues, AvSet, CombatSettings};
use fo3_esm::FormId;
use glam::Vec3;

use crate::combat::VmActorValues;
use crate::interact::InteractableKind;
use crate::vats::{QueuedVatsAction, VatsPhase, VatsShotResult, VatsState};
use crate::vats_control::{VatsFrameDirective, PLAYER_FORM_ID};
use crate::GameState;

impl GameState {
    /// 予約動作 1 件を発火する (命中抽選 → 既存の戦闘解決)。
    fn vats_fire(&mut self, vats: &mut VatsState, index: usize) {
        let Some(action) = vats.queue.get(index).cloned() else {
            return;
        };
        // 実 AP の消費は実行時点 (モジュール冒頭の仮想プール規則)。
        let settings = vats.settings.clone();
        if settings.is_some() {
            let (current, _) = self.vats_player_ap();
            self.vats_set_player_ap((current - action.ap_cost).max(0.0));
        }
        // 対象の生存確認 (再生中に対象が消えた動作は空振り)。
        let alive = self.interactables.iter().any(|o| {
            o.form_id == action.target_ref
                && matches!(
                    &o.kind,
                    InteractableKind::Actor { is_dead: false, .. }
                )
        });
        let mut result = VatsShotResult {
            target_ref: action.target_ref,
            part_av: action.part.map(|p| p.actor_value),
            hit: false,
            chance: action.chance,
            damage: 0.0,
            killed: false,
        };
        if !alive {
            println!("[V.A.T.S.] 対象消滅のため空振り (ref {:08X})", action.target_ref);
            vats.resolved.push(result);
            return;
        }
        // 原典 vSpend: V.A.T.S. 発射時も弾薬を消費し、弾切れ時は空撃ちとする。
        if let Some((ammo_id, clip_size)) = self.vats_equipped_gun_ammo() {
            if self.inventory.get_count(ammo_id) == 0 {
                println!("[V.A.T.S.] 弾薬切れのため空撃ち");
                vats.resolved.push(result);
                return;
            }
            let use_cnt = crate::player_attack::driver::ammo_use_of(
                self.combat
                    .equipped_player_weapon()
                    .and_then(|id| self.master_context.weapon_map.get(&id)),
            );
            crate::player_attack::driver::spend_ammo(self, ammo_id, use_cnt);
            if self.player.attack.loaded_ammo == 0 {
                let total = crate::player_attack::driver::total_ammo(self, ammo_id);
                if total > 0 {
                    self.player.attack.loaded_ammo = clip_size.min(total);
                }
            }
        }
        // 原典 FUN_00582640 + fVATSDamageToWeaponMult: V.A.T.S. 発射時の武器摩耗。
        if self.combat.equipped_player_weapon().is_some() {
            self.degrade_equipped_weapon(true);
        }
        // 近接/素手はワープで間合いを詰める (fVATSH2HWarpDistanceMult
        // 0.27 / fVATSMeleeWarpDistanceMult 0.32: 残距離の割合)。
        if action.weapon.weapon_type <= 2 {
            self.vats_melee_warp(&action, settings.as_ref());
        }
        // 命中率は発火時点で再算出する (表示値は予約時点のもの。
        // 選択中はワールド静止のため通常は一致する)。
        if let Some(settings) = &settings {
            let target_pos = self
                .interactables
                .iter()
                .find(|o| o.form_id == action.target_ref)
                .map(|o| o.position);
            if let Some(pos) = target_pos {
                let distance = self.player.character_controller.feet_position().distance(pos);
                let bound = self.vats_bound_size(action.target_base, 45.0);
                let subject =
                    crate::actor_state::subject_for_base(&self.master_context, action.target_base);
                let to_hit = action.part.map(|p| p.to_hit_chance).unwrap_or(100);
                result.chance = self.vats_part_chance(
                    settings,
                    &action.weapon,
                    &subject,
                    distance,
                    bound,
                    to_hit,
                    1.0,
                );
            }
        }
        let roll = vats.roll();
        result.hit = roll < result.chance;
        if result.hit {
            let mut subject =
                crate::actor_state::subject_for_base(&self.master_context, action.target_base);
            subject.ref_id = Some(FormId(action.target_ref));
            let resolution = {
                let empty = AvSet::new();
                let vm = self
                    .vm
                    .actor_values_by_index
                    .get(&PLAYER_FORM_ID)
                    .map(VmActorValues);
                let attacker: &dyn ActorValues = match &vm {
                    Some(v) => v,
                    None => &empty,
                };
                self.combat.attack_actor(
                    action.target_ref,
                    Some(attacker),
                    Some(&action.weapon),
                    &mut subject,
                    false,
                    action.part.as_ref(),
                )
            };
            result.damage = resolution.damage;
            result.killed = subject.is_dead;
            println!(
                "[V.A.T.S.] 命中: {:.1} ダメージ{} (抽選 {:.2} < 命中率 {:.2})",
                resolution.damage,
                if resolution.critical { " (クリティカル)" } else { "" },
                roll,
                result.chance
            );
            if subject.is_dead {
                self.vats_reflect_death(action.target_ref);
            }
        } else {
            println!(
                "[V.A.T.S.] 外れ (抽選 {:.2} >= 命中率 {:.2})",
                roll, result.chance
            );
        }
        vats.resolved.push(result);
        // 再生カメラは次の対象へ追随する (ショット追随)。
        self.vats_refresh_camera(vats);
    }

    /// 近接ワープ: 対象が到達範囲の外にいれば、残距離が
    /// 距離 × 倍率 (素手 0.27 / 近接武器 0.32) になる位置まで
    /// プレイヤーを対象方向へ寄せる。倍率の意味 (残距離の割合)
    /// は S-PLR-7 残件として報告に明記する。
    fn vats_melee_warp(&mut self, action: &QueuedVatsAction, settings: Option<&CombatSettings>) {
        let Some(target) = self
            .interactables
            .iter()
            .find(|o| o.form_id == action.target_ref)
        else {
            return;
        };
        let target_pos = target.position;
        let feet = self.player.character_controller.feet_position();
        let to = target_pos - feet;
        let dist = to.length();
        // 到達範囲: 武器 reach があればそれ、無ければ作動範囲。
        let reach = if action.weapon.reach > 0.0 {
            action.weapon.reach
        } else {
            crate::interact::F_ACTIVATE_PICK_LENGTH
        };
        if dist <= reach || dist <= 1.0 {
            return;
        }
        let mult = match settings {
            Some(s) => {
                if action.weapon.weapon_type == 0 {
                    s.get("fVATSH2HWarpDistanceMult")
                } else {
                    s.get("fVATSMeleeWarpDistanceMult")
                }
            }
            None => 0.32,
        };
        let new_dist = (dist * mult).max(reach * 0.5);
        let dir = to / dist;
        let new_feet = target_pos - dir * new_dist;
        self.player.character_controller.position =
            new_feet + Vec3::new(0.0, 0.0, 64.0);
        println!(
            "[V.A.T.S.] 近接ワープ: 距離 {:.0} → {:.0}",
            dist, new_dist
        );
    }

    /// 死亡の反映 (リアルタイム攻撃の `reflect_death` と同じ
    /// 3 点: 配置フラグ、AI 死亡伝播、OnDeath イベント)。
    fn vats_reflect_death(&mut self, ref_id: u32) {
        if let Some(obj) = self
            .interactables
            .iter_mut()
            .find(|o| o.form_id == ref_id)
        {
            if let InteractableKind::Actor { is_dead, .. } = &mut obj.kind {
                *is_dead = true;
            }
        }
        if let Some(obj) = &mut self.focused_interactable {
            if obj.form_id == ref_id {
                if let InteractableKind::Actor { is_dead, .. } = &mut obj.kind {
                    *is_dead = true;
                }
            }
        }
        self.ai.mark_dead(FormId(ref_id));
        self.vm.world_state.dead_refs.insert(FormId(ref_id));
        self.dispatcher.push_event(fo3_script::GameEvent::OnDeath {
            actor: FormId(ref_id),
            killer: PLAYER_FORM_ID,
        });
    }

    /// フレーム駆動: `GameState::update` の継ぎ目から呼ばれる。
    ///
    /// 選択中は何も進めず Freeze を返す。再生中は
    /// `fVATSPlaybackDelay` 間隔で予約を発火し、全件発火後に
    /// V.A.T.S. を閉じる (原典は再生完了で通常操作へ戻る)。
    pub fn vats_frame(&mut self, vats: &mut VatsState, dt: f32) -> VatsFrameDirective {
        match vats.phase {
            VatsPhase::Inactive => VatsFrameDirective::Normal,
            VatsPhase::Selecting => VatsFrameDirective::Freeze,
            VatsPhase::Playback => {
                if let Some(idx) = vats.playback_due(dt) {
                    self.vats_fire(vats, idx);
                }
                if vats.playback_finished() {
                    println!("[V.A.T.S.] 再生完了 ({} 件解決)", vats.resolved.len());
                    // resolved は提示側とテストが読むため残し、
                    // 次回入場時に消去する。
                    vats.reset();
                }
                VatsFrameDirective::SlowWorld
            }
        }
    }

    /// 再生中の世界時間倍率 (プレイヤー時間基準の逆数)。
    pub fn vats_world_time_scale(&self, vats: &VatsState) -> f32 {
        if vats.is_playback() {
            match &vats.settings {
                Some(s) => {
                    let mult = s.get("fVATSPlayerTimeUpdateMult");
                    if mult > 0.0 {
                        1.0 / mult
                    } else {
                        1.0
                    }
                }
                None => 1.0,
            }
        } else {
            1.0
        }
    }
}
