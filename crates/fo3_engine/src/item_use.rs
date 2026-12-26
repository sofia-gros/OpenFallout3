//! # プレイヤーのアイテム装備/使用の統合 (S-MF-1)
//!
//! Pip-Boy の所持品アクティベート (Enter) とホットキーを入口に、
//! 武器・防具の装備/解除と ALCH の使用を実データで駆動する。
//! 状態の所有は分割されている:
//! - 装備状態と効果の持続状態: [`crate::combat::CombatResolver`] 内の
//!   `PlayerEquipment` (武器解決・戦闘が既にそこを読むため)
//! - アクター値の実効ストア: `ScriptVm::actor_values_by_index` の
//!   プレイヤー項目 (条件評価・戦闘の対象構築が既にそこを読むため)
//! - ダメージ抵抗 (DR): 装備合計を DamageResistance AV へ差分で
//!   反映する (下記)。戦闘の対象構築 (`npc_attack`) がストアから
//!   そのまま読むため、戦闘側の変更は不要。
//!
//! DR の差分方式について: DR AV の基礎値は素の状態で 0 であり、
//! 装備寄与は加算分として扱う。装備変更のたびに「変更後の合計 −
//! 現在ストアに載っている装備寄与」を差分適用し、寄与分を本
//! モジュールの計算で追跡する代わりに合計そのものから再導出する
//! (合計は `PlayerEquipment::armor_rating_total` が権威)。
//! ただし寄与の追跡は装備変更イベント駆動のため、スクリプトが
//! DR を直接書き換えた場合は次回装備変更で合計へ寄せ直される。
//! これは継ぎ目として SEAMS.md S-MF-1 に記録する。
//!
//! 効果の CTDA ゲートはプレイヤーを主体に構築した
//! [`ConditionContext`] で評価する (ai.rs のパッケージ条件と同じ
//! 構築規則: クエストステージは鏡像と QuestManager の大きい方、
//! スクリプト変数は空にして VM 側解決へ委ねる)。

use std::collections::HashMap;

use fo3_esm::effects::IngestibleOutcome;
use fo3_esm::records::EffectItem;
use fo3_esm::FormId;
use fo3_script::conditions::ConditionSubject;
use fo3_script::ConditionContext;

use crate::GameState;

mod model;

/// プレイヤーの配置参照 FormID。
const PLAYER_REF_ID: FormId = FormId(0x14);
/// DamageResistance の AV インデックス。
const AV_DAMAGE_RESISTANCE: u16 = fo3_combat::av::DAMAGE_RESISTANCE as u16;
/// Endurance の AV インデックス。
const AV_ENDURANCE: u16 = fo3_combat::av::ENDURANCE as u16;
/// Health の AV インデックス。
const AV_HEALTH: u16 = fo3_combat::av::HEALTH as u16;

/// アイテムアクティベートの結果 (配線層がフィード表示に使う)。
#[derive(Clone, Debug, PartialEq)]
pub enum ItemActivation {
    /// 武器を装備した
    WeaponEquipped,
    /// 武器を外した (素手)
    WeaponUnequipped,
    /// 防具を装備した (競合で外れた防具列つき)
    ArmorEquipped { displaced: Vec<FormId> },
    /// 防具を外した
    ArmorUnequipped,
    /// ALCH を使用した (効果の適用結果つき)
    IngestibleUsed { outcome: IngestibleOutcome },
    /// 所持していない
    NotOwned,
    /// 装備も使用もできないアイテム種別
    NotUsable,
}

impl GameState {
    /// プレイヤーの最大体力。chargen と同じ供給式
    /// (基礎 100 + 耐久 ×20 + (レベル −1) ×10)。耐久は VM ストアの
    /// 実効値、無ければ SPECIAL 基礎値 (全 5)、レベルは現行の
    /// レベル継ぎ目定数 (`save::PLAYER_LEVEL`)。
    fn player_max_health(&self) -> f32 {
        let endurance = self
            .vm
            .actor_values_by_index
            .get(&PLAYER_REF_ID)
            .and_then(|m| m.get(&AV_ENDURANCE))
            .copied()
            .unwrap_or(crate::chargen::SPECIAL_BASE as f64);
        fo3_esm::actor_values::derive_player_health(
            100,
            endurance.clamp(0.0, 255.0) as u8,
            crate::save::PLAYER_LEVEL,
        )
    }

    /// プレイヤーの VM ストア AV 写しを取り出す (効果適用の作業域)。
    fn player_avs_copy(&self) -> HashMap<u16, f64> {
        self.vm
            .actor_values_by_index
            .get(&PLAYER_REF_ID)
            .cloned()
            .unwrap_or_default()
    }

    /// 効果 CTDA ゲート用の条件コンテキストをプレイヤー主体で構築する。
    fn player_condition_context(&self, player_avs: &HashMap<u16, f64>) -> ConditionContext {
        let mut subject = ConditionSubject {
            ref_id: Some(PLAYER_REF_ID),
            ..Default::default()
        };
        for (k, v) in player_avs {
            let idx = *k as u32;
            let val = *v as f32;
            subject.base_actor_values.insert(idx, val);
            subject.permanent_actor_values.insert(idx, val);
            subject.actor_values.insert(idx, val);
        }
        // 体力割合はストア現在値 / 最大体力 (npc_attack の対象構築は
        // 基礎=現在で 1.0 固定になるが、効果ゲートでは実割合が正しい)。
        let max_health = self.player_max_health();
        if max_health > 0.0 {
            if let Some(cur) = player_avs.get(&AV_HEALTH) {
                subject.health_percentage = (*cur as f32 / max_health).clamp(0.0, 1.0);
            }
        }
        let player_pos = self
            .player
            .player_actor
            .as_ref()
            .map(|a| a.position)
            .unwrap_or_default();
        ConditionContext {
            speaker: None,
            target: Some(PLAYER_REF_ID),
            speaker_pos: player_pos,
            player_pos,
            quest_stages: self
                .vm
                .quest_stages
                .iter()
                .map(|(q, s)| (*q, (*s).max(self.vm.get_stage(*q))))
                .collect(),
            inventory: self.vm.inventory.clone(),
            dead_counts: self.vm.dead_counts.clone(),
            is_female: self.vm.player_is_female,
            subject: subject.clone(),
            target_subject: subject,
            ..Default::default()
        }
    }

    /// 効果項目の CTDA ゲートを作る (条件が無ければ無条件に通す)。
    /// VM への参照だけを捕捉し、戦闘解決器への可変借用と競合しない。
    fn effect_gate<'a>(
        vm: &'a fo3_script::ScriptVm,
        ctx: &'a ConditionContext,
    ) -> impl Fn(&EffectItem) -> bool + Copy + 'a {
        move |item: &EffectItem| {
            item.conditions.is_empty() || fo3_script::evaluate_conditions(&item.conditions, ctx, vm)
        }
    }

    /// 装備中防具の DR 合計を DamageResistance AV へ寄せる。
    /// `before` は変更前の合計で、差分だけをストアへ加算する
    /// (モジュール冒頭の差分方式)。
    pub(crate) fn apply_dr_delta(&mut self, before: f32) {
        let after = self
            .combat
            .player_armor_rating(&self.inventory, &self.master_context);
        let delta = after - before;
        if delta == 0.0 {
            return;
        }
        let entry = self
            .vm
            .actor_values_by_index
            .entry(PLAYER_REF_ID)
            .or_default()
            .entry(AV_DAMAGE_RESISTANCE)
            .or_insert(0.0);
        *entry = (*entry + delta as f64).max(0.0);
    }

    /// 防具 1 件のエンチャント適用/解除を効果状態へ反映する。
    pub(crate) fn sync_armor_enchant(&mut self, armor_id: FormId, equipped: bool) {
        let ench_id = self
            .master_context
            .armor_map
            .get(&armor_id)
            .and_then(|rec| crate::combat::armor_data::armor_enchant_id(rec));
        let max_health = self.player_max_health();
        if equipped {
            if let Some(ench) = ench_id
                .and_then(|id| self.master_context.enchantment_map.get(&id))
                .cloned()
            {
                let mut player_avs = self.player_avs_copy();
                let ctx = self.player_condition_context(&player_avs);
                let gate = Self::effect_gate(&self.vm, &ctx);
                self.combat.player_equipment_mut().apply_armor_enchant(
                    &self.master_context,
                    &mut player_avs,
                    max_health,
                    armor_id,
                    &ench,
                    gate,
                );
                self.vm
                    .actor_values_by_index
                    .insert(PLAYER_REF_ID, player_avs);
            }
        } else {
            let mut player_avs = self.player_avs_copy();
            let had_entry = self.vm.actor_values_by_index.contains_key(&PLAYER_REF_ID);
            self.combat.player_equipment_mut().remove_armor_enchant(
                &mut player_avs,
                max_health,
                armor_id,
            );
            // 適用が無かった場合はストアへ空の項目を作らない。
            if had_entry || !player_avs.is_empty() {
                self.vm
                    .actor_values_by_index
                    .insert(PLAYER_REF_ID, player_avs);
            }
        }
    }

    /// 所持品アイテムをアクティベートする (Pip-Boy の決定キーと
    /// ホットキーの共通入口)。武器・防具は装備トグル、ALCH は使用。
    pub fn activate_inventory_item(&mut self, form_id: FormId) -> ItemActivation {
        self.sync_player_inventory_and_equipment_from_vm();
        if !self.inventory.has_item(form_id) {
            return ItemActivation::NotOwned;
        }
        // 武器: 装備トグル。攻撃解決・VM GetEquipped の双方を同期する。
        if self.master_context.weapon_map.contains_key(&form_id) {
            if let Some(prev) = self.combat.equipped_player_weapon() {
                if prev == form_id {
                    self.combat.unequip_player_weapon();
                    self.vm.set_equipped_quiet(PLAYER_REF_ID, form_id, false);
                    return ItemActivation::WeaponUnequipped;
                }
                if self.inventory.get_condition(form_id) <= 0.0 {
                    return ItemActivation::NotUsable;
                }
                if self
                    .combat
                    .equip_player_weapon(&self.inventory, &self.master_context, form_id)
                {
                    self.vm.set_equipped_quiet(PLAYER_REF_ID, prev, false);
                    self.vm.set_equipped_quiet(PLAYER_REF_ID, form_id, true);
                    return ItemActivation::WeaponEquipped;
                }
                return ItemActivation::NotUsable;
            }
            if self.inventory.get_condition(form_id) <= 0.0 {
                return ItemActivation::NotUsable;
            }
            if self
                .combat
                .equip_player_weapon(&self.inventory, &self.master_context, form_id)
            {
                self.vm.set_equipped_quiet(PLAYER_REF_ID, form_id, true);
                return ItemActivation::WeaponEquipped;
            }
            return ItemActivation::NotUsable;
        }
        // 防具: 装備トグル。DR・エンチャント・VM GetEquipped を追随させる。
        if self.master_context.armor_map.contains_key(&form_id) {
            let rating_before = self
                .combat
                .player_armor_rating(&self.inventory, &self.master_context);
            if self.combat.equipped_player_armor().contains(&form_id) {
                self.combat.unequip_player_armor(form_id);
                self.sync_armor_enchant(form_id, false);
                self.apply_dr_delta(rating_before);
                self.vm.set_equipped_quiet(PLAYER_REF_ID, form_id, false);
                return ItemActivation::ArmorUnequipped;
            }
            match self
                .combat
                .equip_player_armor(&self.inventory, &self.master_context, form_id)
            {
                Some(displaced) => {
                    for d in &displaced {
                        self.sync_armor_enchant(*d, false);
                        self.vm.set_equipped_quiet(PLAYER_REF_ID, *d, false);
                    }
                    self.sync_armor_enchant(form_id, true);
                    self.apply_dr_delta(rating_before);
                    self.vm.set_equipped_quiet(PLAYER_REF_ID, form_id, true);
                    return ItemActivation::ArmorEquipped { displaced };
                }
                None => return ItemActivation::NotUsable,
            }
        }
        // ALCH: 使用して 1 個消費する (VM 側も同時減算)。
        if let Some(alch) = self.master_context.alch_map.get(&form_id).cloned() {
            let mut player_avs = self.player_avs_copy();
            let ctx = self.player_condition_context(&player_avs);
            let gate = Self::effect_gate(&self.vm, &ctx);
            let max_health = self.player_max_health();
            let roll = self.combat.roll_unit_f32();
            let outcome = self.combat.player_equipment_mut().apply_ingestible(
                &self.master_context,
                &mut player_avs,
                max_health,
                &alch,
                roll,
                gate,
            );
            self.vm
                .actor_values_by_index
                .insert(PLAYER_REF_ID, player_avs);
            self.remove_player_item(form_id, 1);
            return ItemActivation::IngestibleUsed { outcome };
        }
        ItemActivation::NotUsable
    }

    /// ホットキー (0 = キー 1 .. 7 = キー 8) に割り当てたアイテムを
    /// アクティベートする。未割り当ては None。
    pub fn activate_hotkey(&mut self, slot: usize) -> Option<ItemActivation> {
        let form_id = self.combat.player_equipment().hotkey_item(slot)?;
        Some(self.activate_inventory_item(form_id))
    }

    /// 持続効果の毎フレーム進行 (update_actors から呼ばれる)。
    pub fn tick_player_effects(&mut self, dt: f32) {
        if !self.combat.player_equipment().has_active_effects() {
            return;
        }
        let mut player_avs = self.player_avs_copy();
        let max_health = self.player_max_health();
        self.combat
            .player_equipment_mut()
            .tick_effects(&mut player_avs, max_health, dt);
        self.vm
            .actor_values_by_index
            .insert(PLAYER_REF_ID, player_avs);
    }
}
