//! # プレイヤー所持品・装備の単一同期層 (SSOT 同期)
//!
//! 原典 `Fallout3.exe v1.7.0.3` では以下が単一実体を読む:
//! - 所持品: `ExtraContainerChanges` -> `InventoryChanges` -> `InventoryStackRecord`
//!   (`OpenFallout3-source/include/ExtraContainerChanges.h:8`)
//! - 装備: `Actor::FUN_007198e0` (`EquipObject`, `f3blk_00700000_o2.cpp:3235`) /
//!   スクリプト `EquipItem` (`FUN_0053cf40`, `f3blk_00520000_o2.cpp:36331`) /
//!   `UnequipItem` (`FUN_0053d170`)
//!
//! 本クレートと `fo3_script::ScriptVm` の分離構造の下では、
//! `ScriptVm::world_state` の変更ジャーナル (`pending_player_inventory_ops` /
//! `pending_player_equip_ops`) を消化して `game.inventory` および
//! `game.combat.player_equipment` と常時一致させ、逆にエンジン起点の
//! 変更は `*_quiet` API でジャーナルへ積まずに VM へ書き戻す。

use fo3_esm::{EsmMasterContext, FormId};
use fo3_script::PlayerInventoryOp;

use crate::GameState;

/// プレイヤー参照の FormID (`PlayerRef`)。
const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);

/// マスターコンテキストから所持品表示名を解決する。
/// 名称未設定時は FormID の 16 進表記へフォールバックする。
pub fn resolve_player_item_name(ctx: &EsmMasterContext, form_id: FormId) -> String {
    crate::ui::container::item_display_name(ctx, form_id)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("Item {:08X}", form_id.0))
}

impl GameState {
    /// プレイヤー所持品へ追加し、`game.inventory` と `vm.inventory` を同時更新する。
    /// 根拠: `OpenFallout3-source` `FUN_00530c50` (`AddItem`)。
    pub fn add_player_item(&mut self, form_id: FormId, count: u32) -> u32 {
        if count == 0 {
            return self.inventory.get_count(form_id);
        }
        let name = resolve_player_item_name(&self.master_context, form_id);
        let total = self.inventory.add_item(form_id, count, &name);
        self.vm.add_item_quiet(form_id, count);
        total
    }

    /// プレイヤー所持品から消費・削除し、`game.inventory` と `vm.inventory` を同時更新する。
    /// 残数が 0 になった場合は装備状態・DR・エンチャントも解除する。
    pub fn remove_player_item(&mut self, form_id: FormId, count: u32) -> u32 {
        if count == 0 {
            return 0;
        }
        let removed_eng = self.inventory.remove_item(form_id, count);
        let removed_vm = self.vm.remove_item_quiet(form_id, count);
        if self.inventory.get_count(form_id) == 0 {
            self.unequip_lost_player_item(form_id);
        }
        removed_eng.max(removed_vm)
    }

    /// 喪失した (残数 0) アイテムが装備中であれば解除し、DR/エンチャントと VM 装備状態を更新する。
    fn unequip_lost_player_item(&mut self, form_id: FormId) {
        if self.combat.equipped_player_weapon() == Some(form_id) {
            self.combat.unequip_player_weapon();
            self.vm.set_equipped_quiet(PLAYER_FORM_ID, form_id, false);
        }
        if self.combat.equipped_player_armor().contains(&form_id) {
            let rating_before = self
                .combat
                .player_armor_rating(&self.inventory, &self.master_context);
            self.combat.unequip_player_armor(form_id);
            self.sync_armor_enchant(form_id, false);
            self.apply_dr_delta(rating_before);
            self.vm.set_equipped_quiet(PLAYER_FORM_ID, form_id, false);
        }
    }

    /// 未所持のまま装備状態に残っている武器・防具を解除する。
    fn prune_unowned_player_equipment(&mut self) {
        if let Some(weapon) = self.combat.equipped_player_weapon() {
            if !self.inventory.has_item(weapon) {
                self.unequip_lost_player_item(weapon);
            }
        }
        let armors: Vec<FormId> = self.combat.equipped_player_armor().to_vec();
        for armor in armors {
            if !self.inventory.has_item(armor) {
                self.unequip_lost_player_item(armor);
            }
        }
    }

    /// スクリプト起点の装備/解除をエンジン装備状態 (`combat.player_equipment`) へ適用する。
    /// 原典 `FUN_0053cf40` (`EquipItem`) / `FUN_007198e0` (`EquipObject`) に準拠し、
    /// 武器・防具とも未所持なら 1 個補完し、防具はバイペッド競合と DR・エンチャントを追随させる。
    pub fn apply_script_player_equip(&mut self, item: FormId, equip: bool) {
        if equip {
            if self.master_context.weapon_map.contains_key(&item) {
                if !self.inventory.has_item(item) {
                    let name = resolve_player_item_name(&self.master_context, item);
                    self.inventory.add_item(item, 1, &name);
                    if self.vm.get_item_count(item) == 0 {
                        self.vm.add_item_quiet(item, 1);
                    }
                }
                if self.combat.equipped_player_weapon() == Some(item) {
                    self.vm.set_equipped_quiet(PLAYER_FORM_ID, item, true);
                    return;
                }
                let prev = self.combat.equipped_player_weapon();
                if self
                    .combat
                    .equip_player_weapon(&self.inventory, &self.master_context, item)
                {
                    if let Some(old) = prev {
                        if old != item {
                            self.vm.set_equipped_quiet(PLAYER_FORM_ID, old, false);
                        }
                    }
                    self.vm.set_equipped_quiet(PLAYER_FORM_ID, item, true);
                }
                return;
            }
            if self.master_context.armor_map.contains_key(&item) {
                if !self.inventory.has_item(item) {
                    let name = resolve_player_item_name(&self.master_context, item);
                    self.inventory.add_item(item, 1, &name);
                    if self.vm.get_item_count(item) == 0 {
                        self.vm.add_item_quiet(item, 1);
                    }
                }
                if self.combat.equipped_player_armor().contains(&item) {
                    self.vm.set_equipped_quiet(PLAYER_FORM_ID, item, true);
                    return;
                }
                let rating_before = self
                    .combat
                    .player_armor_rating(&self.inventory, &self.master_context);
                if let Some(displaced) =
                    self.combat
                        .equip_player_armor(&self.inventory, &self.master_context, item)
                {
                    for d in &displaced {
                        self.sync_armor_enchant(*d, false);
                        self.vm.set_equipped_quiet(PLAYER_FORM_ID, *d, false);
                    }
                    self.sync_armor_enchant(item, true);
                    self.apply_dr_delta(rating_before);
                    self.vm.set_equipped_quiet(PLAYER_FORM_ID, item, true);
                }
            }
        } else {
            if self.combat.equipped_player_weapon() == Some(item) {
                self.combat.unequip_player_weapon();
            }
            if self.combat.equipped_player_armor().contains(&item) {
                let rating_before = self
                    .combat
                    .player_armor_rating(&self.inventory, &self.master_context);
                self.combat.unequip_player_armor(item);
                self.sync_armor_enchant(item, false);
                self.apply_dr_delta(rating_before);
            }
            self.vm.set_equipped_quiet(PLAYER_FORM_ID, item, false);
        }
    }

    /// VM 側の所持品・装備変更ジャーナルを消化し、エンジン状態と一致させる。
    ///
    /// (a) `pending_player_inventory_ops` を順次 `self.inventory` へ適用する。
    /// (b) `pending_player_equip_ops` を順次 `apply_script_player_equip` へ適用する。
    /// (c) 未所持のまま残った装備を解除する。
    /// (d) テスト互換フォールバックとして、武器未装備かつ `vm.equipped_items` に
    ///     武器が存在する場合は最小 FormID の武器を装備状態へ反映する。
    pub fn sync_player_inventory_and_equipment_from_vm(&mut self) {
        let inv_ops: Vec<PlayerInventoryOp> = self
            .vm
            .world_state
            .pending_player_inventory_ops
            .drain(..)
            .collect();
        for op in inv_ops {
            match op {
                PlayerInventoryOp::Add {
                    item,
                    count,
                    health_percent,
                } => {
                    let name = resolve_player_item_name(&self.master_context, item);
                    if let Some(hp) = health_percent {
                        self.inventory.add_item_with_condition(item, count, &name, hp);
                    } else {
                        self.inventory.add_item(item, count, &name);
                    }
                }
                PlayerInventoryOp::Remove { item, count } => {
                    self.inventory.remove_item(item, count);
                    if self.inventory.get_count(item) == 0 {
                        self.unequip_lost_player_item(item);
                    }
                }
                PlayerInventoryOp::Clear => {
                    let mut equipped = self.combat.equipped_player_armor().to_vec();
                    if let Some(w) = self.combat.equipped_player_weapon() {
                        equipped.push(w);
                    }
                    self.inventory.clear();
                    for item in equipped {
                        self.unequip_lost_player_item(item);
                    }
                }
                PlayerInventoryOp::SetEquippedWeaponCondition { condition } => {
                    if let Some(w) = self.combat.equipped_player_weapon() {
                        self.inventory.set_condition(w, condition);
                    }
                }
            }
        }

        let equip_ops: Vec<_> = self
            .vm
            .world_state
            .pending_player_equip_ops
            .drain(..)
            .collect();
        for op in equip_ops {
            self.apply_script_player_equip(op.item, op.equip);
        }

        self.prune_unowned_player_equipment();

        // 既存テスト互換フォールバック: ジャーナルを経ずに vm.equipped_items へ
        // 直接武器が入った場合に備え、武器未装備時のみ最小 FormID の WEAP を反映する。
        if self.combat.equipped_player_weapon().is_none() {
            let fallback_weapon = self
                .vm
                .equipped_items
                .get(&PLAYER_FORM_ID)
                .into_iter()
                .flat_map(|set| set.iter().copied())
                .filter(|id| self.master_context.weapon_map.contains_key(id))
                .min();
            if let Some(weap_id) = fallback_weapon {
                self.apply_script_player_equip(weap_id, true);
            }
        }
    }
}
