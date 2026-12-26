//! V.A.T.S. 状態機械の駆動 (`GameState` 実装)。
//!
//! 状態の定義と正典根拠は [`crate::vats`] の冒頭を参照。ここでは
//! 入場 (対象列挙) と選択操作 (対象/部位の切替、予約、取消し、
//! 確定) を担う。対象解決の補助は [`crate::vats_targeting`]、
//! 再生の発火は [`crate::vats_playback`]。
//!
//! AP は選択中は仮想プール (`VatsState::ap_override`) から
//! 差し引き、実 AV への消費は再生の発火時点に行う (原典の
//! VATSMenu が `m_fOverrideActionPoints` を持つ構造と一致。
//! 取消しで実 AP が戻るのは、選択中は実 AP を触らないため)。

use fo3_combat::{av, BodyPartTarget, CombatSettings, WeaponAttack};
use fo3_esm::FormId;
use glam::Vec3;

use crate::interact::InteractableKind;
use crate::vats::{QueuedVatsAction, VatsPartInfo, VatsPhase, VatsState, VatsTargetInfo};
use crate::GameState;

/// プレイヤー参照の FormID (PlayerRef)。VM の AV ストアのキー。
pub(crate) const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);
/// AV 番号: アクションポイント (AV ストアの index キー)。
pub(crate) const AV_ACTION_POINTS: u16 = av::ACTION_POINTS as u16;

/// 未装備時の素手解決入力 (attack_actor の weapon = None と
/// 等価な素手だが、命中率と費用の算出には形が要るため合成する)。
fn unarmed_attack() -> WeaponAttack {
    WeaponAttack {
        base_damage: 0.0,
        weapon_type: 0,
        condition: 1.0,
        skill_av: av::SKILL_UNARMED,
        ammo_bonus_field: 0.0,
        has_ammo: false,
        crit_damage: 0.0,
        crit_chance_mult: 0.0,
        projectiles_per_shot: 1,
        vats_ap_cost: 0.0,
        min_spread: 0.0,
        max_spread: 0.0,
        range_base: 0.0,
        range_max: 0.0,
        reach: 0.0,
        is_fists_form: true,
        rating: 0.0,
        flags: 0,
        is_current_weapon: false,
        effect_scale: None,
    }
}

/// `GameState::vats_frame` の戻り値: ワールド更新への指示。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VatsFrameDirective {
    /// 通常どおり更新する。
    Normal,
    /// 選択中: ワールドを静止させる (ムービー再生中と同じ扱い)。
    Freeze,
    /// 再生中: 世界側の dt を `fVATSPlayerTimeUpdateMult` で割る。
    SlowWorld,
}

impl GameState {
    /// スクリプト VM 側の所持品・装備変更をエンジン状態へ同期する (SSOT 同期層へ委譲)。
    pub fn sync_player_weapon_from_vm(&mut self) {
        self.sync_player_inventory_and_equipment_from_vm();
    }

    /// 装備中武器が弾薬を使う銃器 (`EWeaponType` 3..=9) の場合、(ammo_id, clip_size) を返す。
    pub(crate) fn vats_equipped_gun_ammo(&self) -> Option<(FormId, u32)> {
        let weap_id = self.combat.equipped_player_weapon()?;
        let rec = self.master_context.weapon_map.get(&weap_id)?;
        let anim_type = rec
            .dnam
            .as_ref()
            .map(|d| d.animation_type)
            .unwrap_or(rec.weapon_type);
        if !(3..=9).contains(&anim_type) {
            return None;
        }
        Some((rec.ammo_id?, rec.clip_size as u32))
    }

    /// プレイヤーの現在 AP と最大 AP (AV ストア未記録なら
    /// 現在 = 最大。`hud_state::player_vitals` と同じ読み規則)。
    /// V.A.T.S. へ入場する。対象が 1 体も無ければ入場しない
    /// (原典は対象不在では V.A.T.S. を開かない)。
    /// 戻り値は入場したか。
    pub fn vats_enter(&mut self, vats: &mut VatsState) -> bool {
        if vats.is_active() {
            return false;
        }
        self.sync_player_weapon_from_vm();
        let settings = CombatSettings::from_gmst_map(&self.master_context.gmst_map);
        // 未装備は素手解決 (命中率・費用の算出用に素手の形を使う)。
        let weapon = self
            .combat
            .player_weapon_attack(&self.inventory, &self.master_context)
            .unwrap_or_else(unarmed_attack);

        let player_feet = self.player.character_controller.feet_position();
        let eye = self.player.player_camera.current_eye;
        let mut targets: Vec<VatsTargetInfo> = Vec::new();
        // 対象列挙は interactables の複製に対して行う (借用の分離)。
        let candidates: Vec<(u32, u32, String, Vec3, f32, f32)> = self
            .interactables
            .iter()
            .filter_map(|o| match &o.kind {
                InteractableKind::Actor {
                    base_form_id,
                    is_dead: false,
                    ..
                } => Some((
                    o.form_id,
                    *base_form_id,
                    if o.name.is_empty() {
                        o.edid.clone()
                    } else {
                        o.name.clone()
                    },
                    o.position,
                    o.height,
                    o.radius,
                )),
                _ => None,
            })
            .collect();
        for (ref_id, base_raw, name, position, height, radius) in candidates {
            let base_id = FormId(base_raw);
            if !self.vats_is_targetable(base_id) {
                continue;
            }
            let aim_pos = position + Vec3::new(0.0, 0.0, height * 0.5);
            if !self.vats_line_of_sight(eye, aim_pos, ref_id) {
                continue;
            }
            let distance = player_feet.distance(position);
            let bound_size = self.vats_bound_size(base_id, radius);
            let subject = crate::actor_state::subject_for_base(&self.master_context, base_id);
            let max_health = subject
                .base_actor_values
                .get(&av::HEALTH)
                .copied()
                .unwrap_or(0.0);
            let current_health = self
                .combat
                .actor_state_mut(ref_id)
                .health
                .unwrap_or(max_health);
            let health_ratio = if max_health > 0.0 {
                (current_health / max_health).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (parts, unresolved) = match self.vats_resolve_parts(base_id) {
                Some(raw_parts) => {
                    let mut parts = Vec::with_capacity(raw_parts.len());
                    for (pname, tname, nname, ptarget) in raw_parts {
                        let chance = self.vats_part_chance(
                            &settings,
                            &weapon,
                            &subject,
                            distance,
                            bound_size,
                            ptarget.to_hit_chance,
                            1.0,
                        );
                        let condition =
                            self.vats_part_condition(ref_id, max_health, &ptarget);
                        parts.push(VatsPartInfo {
                            name: pname,
                            target_name: tname,
                            node_name: nname,
                            target: ptarget,
                            chance,
                            condition_percent: condition,
                        });
                    }
                    (parts, false)
                }
                None => {
                    // 部位未解決: 全体 1 件。命中率は weight 1.0 で算出。
                    let chance = self.vats_part_chance(
                        &settings,
                        &weapon,
                        &subject,
                        distance,
                        bound_size,
                        100,
                        1.0,
                    );
                    (
                        vec![VatsPartInfo {
                            name: name.clone(),
                            target_name: String::new(),
                            node_name: String::new(),
                            target: BodyPartTarget {
                                damage_multiplier: 1.0,
                                health_percent: 100,
                                to_hit_chance: 100,
                                actor_value: 0,
                                explodable_chance: 0,
                            },
                            chance,
                            condition_percent: 1.0,
                        }],
                        true,
                    )
                }
            };
            targets.push(VatsTargetInfo {
                ref_id,
                base_id,
                name,
                position,
                height,
                distance,
                bound_size,
                parts,
                parts_unresolved: unresolved,
                health_ratio,
            });
        }
        targets.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap_or(std::cmp::Ordering::Equal));
        if targets.is_empty() {
            return false;
        }
        let (ap_current, ap_max) = self.vats_player_ap();
        vats.reset();
        vats.phase = VatsPhase::Selecting;
        vats.targets = targets;
        // 初期フォーカスは原典のスキャン完了規則 (頭部近接 /
        // 胴 / 同一対象なら前回復元、FUN_006931c0)。
        if let Some(first) = vats.targets.first().cloned() {
            let idx = self.vats_default_part(vats, &first);
            vats.current_part = idx;
            vats.last_target_ref = Some(first.ref_id);
            if let Some(p) = first.parts.get(idx) {
                vats.last_part_av = Some(p.target.actor_value);
            }
        }
        vats.ap_override = ap_current;
        vats.ap_max = ap_max;
        vats.settings = Some(settings);
        vats.resolved.clear();
        self.vats_refresh_camera(vats);
        println!(
            "[V.A.T.S.] 入場: 対象 {} 体、AP {:.0}/{:.0}",
            vats.targets.len(),
            ap_current,
            ap_max
        );
        true
    }

    /// カメラ状態 (モード 4) を現在のフォーカス対象で更新する。
    /// 三人称点の供給は現行カメラの current_eye (接続点は
    /// [`crate::vats`] 冒頭参照)。
    pub fn vats_refresh_camera(&mut self, vats: &mut VatsState) {
        if let Some(target) = vats.current_target() {
            let (pos, height) = (target.position, target.height);
            let eye = self.player.player_camera.current_eye;
            vats.camera.update(eye, pos, height);
        }
    }

    /// 対象を前後へ切り替える (原典のホイール/矢印キー)。
    pub fn vats_cycle_target(&mut self, vats: &mut VatsState, dir: i32) {
        if !vats.is_selecting() || vats.targets.is_empty() {
            return;
        }
        let n = vats.targets.len() as i32;
        vats.current_target = (vats.current_target as i32 + dir).rem_euclid(n) as usize;
        // 対象が変われば初期フォーカス規則を適用し直す
        // (同一対象へ戻った場合は前回の部位が復元される)。
        if let Some(target) = vats.current_target().cloned() {
            let idx = self.vats_default_part(vats, &target);
            vats.current_part = idx;
            vats.last_target_ref = Some(target.ref_id);
            if let Some(p) = target.parts.get(idx) {
                vats.last_part_av = Some(p.target.actor_value);
            }
        }
        self.vats_refresh_camera(vats);
    }

    /// 部位を前後へ切り替える。
    pub fn vats_cycle_part(&mut self, vats: &mut VatsState, dir: i32) {
        if !vats.is_selecting() {
            return;
        }
        let Some(target) = vats.current_target() else {
            return;
        };
        let n = target.parts.len() as i32;
        if n <= 0 {
            return;
        }
        vats.current_part = (vats.current_part as i32 + dir).rem_euclid(n) as usize;
        // フォーカスの移動を記憶する (同一対象の再取得で復元)。
        if let Some(part) = vats.current_part() {
            let av = part.target.actor_value;
            let ref_id = vats.current_target().map(|t| t.ref_id);
            vats.last_part_av = Some(av);
            vats.last_target_ref = ref_id;
        }
    }

    /// 現在のフォーカス部位への攻撃を 1 件予約する。
    /// AP が足りなければ予約しない (原典は費用が仮想プールを
    /// 超える予約を受け付けない)。戻り値は予約したか。
    pub fn vats_queue_current(&mut self, vats: &mut VatsState) -> bool {
        if !vats.is_selecting() {
            return false;
        }
        let Some(settings) = vats.settings.clone() else {
            return false;
        };
        let Some(target) = vats.current_target().cloned() else {
            return false;
        };
        let Some(part) = target.parts.get(vats.current_part).cloned() else {
            return false;
        };
        self.sync_player_weapon_from_vm();
        if let Some((ammo_id, _)) = self.vats_equipped_gun_ammo() {
            let owned = self.inventory.get_count(ammo_id) as usize;
            if vats.queue.len() >= owned {
                println!(
                    "[V.A.T.S.] 弾薬不足: 予約数 {} >= 所持数 {}",
                    vats.queue.len(),
                    owned
                );
                return false;
            }
        }
        let weapon = self
            .combat
            .player_weapon_attack(&self.inventory, &self.master_context)
            .unwrap_or_else(unarmed_attack);
        let cost = fo3_combat::attack_ap_cost(&weapon, &settings);
        if cost > vats.ap_override {
            println!(
                "[V.A.T.S.] AP 不足: 費用 {:.0} > 残り {:.0}",
                cost, vats.ap_override
            );
            return false;
        }
        vats.ap_override -= cost;
        let label = format!("{} - {}", target.name, part.name);
        vats.queue.push(QueuedVatsAction {
            target_ref: target.ref_id,
            target_base: target.base_id,
            part: if target.parts_unresolved {
                None
            } else {
                Some(part.target)
            },
            part_name: part.name.clone(),
            weapon,
            ap_cost: cost,
            chance: part.chance,
            label,
        });
        println!(
            "[V.A.T.S.] 予約: {} の {} (命中 {:.0}%、費用 {:.0}、残 AP {:.0})",
            target.name,
            part.name,
            part.chance * 100.0,
            cost,
            vats.ap_override
        );
        true
    }

    /// 予約を 1 件取り消す (原典の右クリック: 予約があれば
    /// 最後の 1 件を戻し、無ければ V.A.T.S. を出る)。
    pub fn vats_cancel_step(&mut self, vats: &mut VatsState) {
        if !vats.is_selecting() {
            return;
        }
        if let Some(action) = vats.queue.pop() {
            vats.ap_override += action.ap_cost;
            println!("[V.A.T.S.] 予約取消し (残 AP {:.0})", vats.ap_override);
        } else {
            self.vats_exit(vats);
        }
    }

    /// V.A.T.S. を出る (取消し)。実 AV は選択中に触れていない
    /// ため、返金は仮想プールの破棄のみで完結する。
    pub fn vats_exit(&mut self, vats: &mut VatsState) {
        if vats.is_active() {
            println!("[V.A.T.S.] 退出 (取消し)");
        }
        vats.reset();
    }

    /// 確定 (原典の E / accept): 予約があれば再生へ、無ければ退出。
    pub fn vats_accept(&mut self, vats: &mut VatsState) {
        if !vats.is_selecting() {
            return;
        }
        if vats.queue.is_empty() {
            self.vats_exit(vats);
            return;
        }
        println!("[V.A.T.S.] 確定: {} 件を再生", vats.queue.len());
        vats.begin_playback();
        self.vats_refresh_camera(vats);
    }

    /// 再生中のプレイヤー被ダメージ倍率 (fVATSPlayerDamageMult)。
    ///
    /// 接続点: NPC → プレイヤー攻撃の解決は
    /// `CombatResolver::attack_actor(..., target_is_player = true)`
    /// を通る。現行ではその本番呼び手 (NPC 攻撃の発火) 自体が
    /// 未接続 (S14-1) のため、本関数は倍率の供給点として置き、
    /// 呼び手の接続時に解決前へ掛ける。
    pub fn vats_player_damage_mult(&self, vats: &VatsState) -> f32 {
        if vats.is_playback() {
            match &vats.settings {
                Some(s) => fo3_combat::vats::player_damage_mult(s),
                None => 1.0,
            }
        } else {
            1.0
        }
    }

}
