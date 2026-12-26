//! # プレイヤー効果の持続状態と AV ストアへの橋渡し
//!
//! `fo3_esm::effects` の効果モデル ([`ActorValueSet`] の層モデル +
//! [`AppliedEffects`]) は実データ検証済みだったが、エンジン側の
//! どこからも使われていなかった (S-MF-1)。本モジュールがそれを
//! プレイヤーの実効 AV ストア (`ScriptVm::actor_values_by_index` の
//! プレイヤー項目) へ接続する。
//!
//! 橋渡しの規則:
//! - 効果セットは初回適用時に VM ストアから遅延シードする。
//!   基礎値はストアの現在値。ただし体力だけは原典の層モデルに
//!   合わせ、基礎値 = 最大体力 (基礎体力 100 + 耐久 ×20 +
//!   (レベル −1) ×10、`derive_player_health` と chargen の供給式
//!   と同一)、ダメージ層 = 最大 − 現在 とする。これで回復効果
//!   (DamagePool の負方向) が平坦なストアに対して正しく働く。
//! - 適用・tick のたびに、効果が管理していない AV (一時修正・
//!   ダメージ・永続修正のいずれにも載っていない AV) の基礎値を
//!   ストアから取り直し、スクリプト側の SetAV 等と競合しない。
//!   体力の基礎値は最大体力で固定し、取り直しの対象にしない。
//! - 書き戻しは効果セットが知る AV だけに限る (現在値 =
//!   `ActorValueSet::get`)。他の AV はストア側の値をそのまま残す。
//!
//! 体力の二重管理についての既知の継ぎ目: 戦闘解決器は対象の体力を
//! 自前の蓄積状態でも保持しており (S16-TUTORIAL-HEAL)、本橋渡しが
//! 書くストア側の体力と戦闘蓄積側が別々に進むことがある。統合は
//! 戦闘側の所有レーンの作業で、本モジュールはストアを正とする。

use std::collections::{HashMap, HashSet};

use fo3_combat::CombatRng;
use fo3_esm::actor_values::ActorValueSet;
use fo3_esm::effects::{AppliedEffects, IngestibleOutcome};
use fo3_esm::records::{AlchRecord, EffectItem, EnchantmentRecord};
use fo3_esm::{EsmMasterContext, FormId};

use super::equipment::PlayerEquipment;
use super::CombatResolver;
use crate::inventory::PlayerInventory;

/// 体力 AV のインデックス (`fo3_combat::av::HEALTH`)。
const AV_HEALTH: u32 = fo3_combat::av::HEALTH;

/// プレイヤーに効いている効果の持続状態。
/// [`PlayerEquipment`] が保持し、本モジュールのメソッドが操作する。
#[derive(Clone, Debug, Default)]
pub struct PlayerEffectState {
    /// 遅延シードされる効果セット (未使用の間は None)。
    set: Option<ActorValueSet>,
    /// 使用した ALCH のうち持続効果を持つものの適用結果。
    ingestibles: Vec<AppliedEffects>,
    /// 装備中防具のエンチャント適用結果 (防具 FormID と対)。
    enchants: Vec<(FormId, AppliedEffects)>,
}

/// VM ストアから効果セットをシードする (モジュール冒頭の規則)。
fn seed_set(vm_avs: &HashMap<u16, f64>, max_health: f32) -> ActorValueSet {
    let mut set = ActorValueSet::new();
    for (k, v) in vm_avs {
        set.set_base(*k as u32, *v as f32);
    }
    set.set_base(AV_HEALTH, max_health);
    let current = vm_avs
        .get(&(AV_HEALTH as u16))
        .copied()
        .unwrap_or(max_health as f64) as f32;
    let damage = (max_health - current).clamp(0.0, max_health.max(0.0));
    if damage > 0.0 {
        set.damage.insert(AV_HEALTH, damage);
    }
    set
}

/// 効果が管理していない AV の基礎値をストアから取り直す。
/// 体力の基礎値 (最大体力) は呼び出し側の最新値で固定し直す。
fn refresh_unmanaged_base(
    set: &mut ActorValueSet,
    vm_avs: &HashMap<u16, f64>,
    max_health: f32,
) {
    let mut managed: HashSet<u32> = HashSet::new();
    managed.extend(set.permanent_mods.keys().copied());
    managed.extend(set.temp_mods.keys().copied());
    managed.extend(set.damage.keys().copied());
    for (k, v) in vm_avs {
        let idx = *k as u32;
        if idx != AV_HEALTH && !managed.contains(&idx) {
            set.set_base(idx, *v as f32);
        }
    }
    set.set_base(AV_HEALTH, max_health);
}

/// 効果セットが知る AV の現在値をストアへ書き戻す。
fn sync_to_vm(set: &ActorValueSet, vm_avs: &mut HashMap<u16, f64>) {
    let mut keys: HashSet<u32> = HashSet::new();
    keys.extend(set.base.keys().copied());
    keys.extend(set.permanent_mods.keys().copied());
    keys.extend(set.temp_mods.keys().copied());
    keys.extend(set.damage.keys().copied());
    for idx in keys {
        vm_avs.insert(idx as u16, set.get(idx) as f64);
    }
}

impl PlayerEquipment {
    /// 持続効果が 1 件でも有効かどうか (tick の要否判定)。
    pub fn has_active_effects(&self) -> bool {
        self.effects
            .set
            .as_ref()
            .map(|_| {
                !self.effects.ingestibles.is_empty() || !self.effects.enchants.is_empty()
            })
            .unwrap_or(false)
    }

    /// ALCH アイテムの効果をプレイヤーへ適用する。中毒判定の乱数は
    /// 呼び出し側が戦闘 RNG から供給する (`apply_ingestible` の
    /// 継ぎ目契約どおり)。消費 (インベントリからの除去) は
    /// 呼び出し側の責務。
    pub fn apply_ingestible<F>(
        &mut self,
        master: &EsmMasterContext,
        vm_avs: &mut HashMap<u16, f64>,
        max_health: f32,
        alch: &AlchRecord,
        addiction_roll: f32,
        gate: F,
    ) -> IngestibleOutcome
    where
        F: Fn(&EffectItem) -> bool + Copy,
    {
        let state = &mut self.effects;
        let set = state
            .set
            .get_or_insert_with(|| seed_set(vm_avs, max_health));
        refresh_unmanaged_base(set, vm_avs, max_health);
        let outcome = fo3_esm::effects::apply_ingestible(
            master,
            set,
            alch,
            addiction_roll,
            gate,
        );
        if !outcome.applied.timed.is_empty() {
            state.ingestibles.push(outcome.applied.clone());
        }
        if let Some((_, add)) = &outcome.addiction {
            if !add.timed.is_empty() {
                state.ingestibles.push(add.clone());
            }
        }
        sync_to_vm(set, vm_avs);
        outcome
    }

    /// 防具エンチャント (EITM) を装備効果として適用する。
    /// 同じ防具の適用が残っていれば先に打ち消してから適用し直す。
    /// エンチャントが防具用 (ENIT type 3) でなければ false。
    pub fn apply_armor_enchant<F>(
        &mut self,
        master: &EsmMasterContext,
        vm_avs: &mut HashMap<u16, f64>,
        max_health: f32,
        armor_id: FormId,
        ench: &EnchantmentRecord,
        gate: F,
    ) -> bool
    where
        F: Fn(&EffectItem) -> bool,
    {
        let is_apparel = ench.enit.as_ref().map(|e| e.is_apparel()).unwrap_or(false);
        if !is_apparel {
            return false;
        }
        self.remove_armor_enchant(vm_avs, max_health, armor_id);
        let state = &mut self.effects;
        let set = state
            .set
            .get_or_insert_with(|| seed_set(vm_avs, max_health));
        refresh_unmanaged_base(set, vm_avs, max_health);
        let applied = fo3_esm::effects::apply_apparel_enchantment(master, set, ench, gate);
        if !applied.timed.is_empty() {
            state.enchants.push((armor_id, applied));
        }
        sync_to_vm(set, vm_avs);
        true
    }

    /// 防具エンチャントの適用を打ち消す。適用が残っていた場合は true。
    pub fn remove_armor_enchant(
        &mut self,
        vm_avs: &mut HashMap<u16, f64>,
        max_health: f32,
        armor_id: FormId,
    ) -> bool {
        let state = &mut self.effects;
        let pos = state.enchants.iter().position(|(id, _)| *id == armor_id);
        let Some(pos) = pos else {
            return false;
        };
        let (_, mut applied) = state.enchants.remove(pos);
        if let Some(set) = state.set.as_mut() {
            applied.remove_all(set);
            refresh_unmanaged_base(set, vm_avs, max_health);
            sync_to_vm(set, vm_avs);
        }
        true
    }

    /// 持続効果を時間進行させる (毎秒ダメージ/回復の適用と
    /// 一時修正の期限切れ)。効果を一度も適用していなければ何もしない。
    pub fn tick_effects(&mut self, vm_avs: &mut HashMap<u16, f64>, max_health: f32, dt: f32) {
        let state = &mut self.effects;
        let Some(set) = state.set.as_mut() else {
            return;
        };
        if dt > 0.0 {
            refresh_unmanaged_base(set, vm_avs, max_health);
            for src in state.ingestibles.iter_mut() {
                src.tick(set, dt);
            }
            for (_, src) in state.enchants.iter_mut() {
                src.tick(set, dt);
            }
            state.ingestibles.retain(|s| !s.timed.is_empty());
        }
        sync_to_vm(set, vm_avs);
    }
}

impl CombatResolver {
    /// プレイヤーの装備状態への参照 (装備 UI / 効果接続用)。
    pub fn player_equipment(&self) -> &PlayerEquipment {
        &self.player_equipment
    }

    /// プレイヤーの装備状態への可変参照。
    pub fn player_equipment_mut(&mut self) -> &mut PlayerEquipment {
        &mut self.player_equipment
    }

    /// 0..1 の一様乱数を戦闘 RNG から引く (ALCH の中毒判定用。
    /// `GlobalRng::next_f32` の原典変換式をそのまま使う)。
    pub fn roll_unit_f32(&mut self) -> f32 {
        self.rng.next_f32()
    }

    /// プレイヤーが防具を装備する (競合で外れた防具列を返す)。
    /// 装備できなければ None。
    pub fn equip_player_armor(
        &mut self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
        form_id: FormId,
    ) -> Option<Vec<FormId>> {
        self.player_equipment.equip_armor(inventory, master, form_id)
    }

    /// プレイヤーが防具を外す。装備中だった場合は true。
    pub fn unequip_player_armor(&mut self, form_id: FormId) -> bool {
        self.player_equipment.unequip_armor(form_id)
    }

    /// プレイヤーの装備中防具 FormID 列。
    pub fn equipped_player_armor(&self) -> &[FormId] {
        self.player_equipment.equipped_armor()
    }

    /// プレイヤーの装備中防具の DR 合計。
    pub fn player_armor_rating(
        &self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
    ) -> f32 {
        self.player_equipment
            .armor_rating_total_with_settings(inventory, master, &self.settings)
    }
}
