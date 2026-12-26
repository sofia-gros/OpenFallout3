//! # アイテム耐久度摩耗・正典修理・ドロップ処理
//!
//! 根拠:
//! - 武器摩耗: `OpenFallout3-source/src/f3staging/f3blk_00580000_o2.cpp:28086` (`FUN_00582640`)
//!   および `f3blk_004a0000_o2.cpp:51299` (`TESObjectWEAP::Fire`)
//! - 修理計算: `OpenFallout3-source/src/f3staging/f3blk_00580000_o2.cpp:17653-17673` (`FUN_00584860`)
//!   および `f3blk_00660000_o2.cpp:37722-37728` (`FUN_006720c0`)
//! - ドロップ: `OpenFallout3-source/src/f3staging/f3blk_00640000_o2.cpp:690-708, 3492-3506`
//!   (`InventoryMenu::FUN_00654750` case 7 -> `FUN_006542a0`)

use fo3_combat::CombatSettings;
use fo3_esm::records::WeapRecord;
use fo3_esm::{EsmMasterContext, FormId};
use glam::Vec3;

use crate::combat::{armor_data, projectiles::queue_weapon_sound};
use crate::interact::{InteractableKind, InteractableObject};
use crate::inventory_sync::resolve_player_item_name;
use crate::GameState;

/// プレイヤー参照 FormID (`PlayerRef`)。
const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);
/// Repair スキルの AV インデックス (`FUN_006720c0`: `values.FUN_005a29a0(39)`)。
const AV_REPAIR: u16 = 39;
/// `weaponFlags2` bit7: `OverrideDamageToWeaponMult`。
const WEAP_FLAG2_OVERRIDE_WEAR_MULT: u32 = 0x80;
/// `weaponFlags2` bit5: `NotUsedInNormalCombat` (`f3blk_004a0000_o2.cpp:51298`)。
const WEAP_FLAG2_NO_WEAR: u32 = 0x20;
/// 動的ドロップ参照 FormID プレフィックス。
const DYNAMIC_REF_PREFIX: u32 = 0xFF00_0000;
/// プレイヤー足元からのドロップ前方距離 (units)。
const DROP_FORWARD_DIST: f32 = 50.0;
/// プレイヤー足元からのドロップ高さオフセット (units)。
const DROP_HEIGHT_OFFSET: f32 = 12.0;

/// 修理結果。
#[derive(Clone, Debug, PartialEq)]
pub enum ItemRepairOutcome {
    /// 修理成功 (消費素材 FormID・修理前後コンディション)。
    Repaired {
        donor: FormId,
        old_condition: f32,
        new_condition: f32,
    },
    /// 対象を所持していない。
    NotOwned,
    /// 武器・防具以外など修理非対応。
    NotRepairable,
    /// 同種または `REPL` 修理リスト内の素材を所持していない。
    NoDonor,
    /// すでに最大耐久度または Repair スキル上限に到達。
    SkillCapOrFull,
}

/// ドロップ結果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemDropOutcome {
    /// ドロップ成功 (ドロップ個数・生成参照 FormID)。
    Dropped {
        dropped_count: u32,
        spawned_ref_id: u32,
    },
    /// 対象を所持していない。
    NotOwned,
    /// クエストアイテムのためドロップ不可。
    QuestItemBlocked,
}

/// 武器 1 射撃・1 攻撃あたりの耐久値 (HP 単位) 摩耗量を算出する (`FUN_00582640`)。
pub fn weapon_wear_hp(rec: &WeapRecord, settings: &CombatSettings, in_vats: bool) -> f32 {
    let mult = if let Some(dnam) = rec
        .dnam
        .as_ref()
        .filter(|d| (d.weapon_flags2() & WEAP_FLAG2_OVERRIDE_WEAR_MULT) != 0)
    {
        dnam.damage_to_weapon_mult()
    } else if rec.weapon_type <= 2 {
        settings.get("fDamageToWeaponMeleeMult")
    } else if (3..=9).contains(&rec.weapon_type) {
        match rec.weapon_type {
            8 | 9 => settings.get("fDamageToWeaponLauncherMult"),
            4 | 7 => settings.get("fDamageToWeaponEnergyMult"),
            _ => settings.get("fDamageToWeaponGunMult"),
        }
    } else {
        1.0
    };
    let mut wear = (rec.damage as f32) * mult;
    if in_vats {
        wear *= settings.get("fVATSDamageToWeaponMult");
    }
    wear.max(0.0)
}

/// 正典修理式 `FUN_00584860` で修理後の耐久度割合 (`0.0..=1.0`) を算出する。
/// 改善しない場合 (満タンまたはスキル上限到達) は `None`。
pub fn compute_repair_condition(
    repair_skill: f32,
    target_cond: f32,
    donor_cond: f32,
    settings: &CombatSettings,
) -> Option<f32> {
    let a = target_cond.clamp(0.0, 1.0) * 10.0;
    let b = donor_cond.clamp(0.0, 1.0) * 10.0;
    let skill = repair_skill.clamp(0.0, 100.0);
    let r_min = settings.get("fRepairMin");
    let r_max = settings.get("fRepairMax");
    let r_scav = settings.get("fRepairScavengeMult");
    let r_base = settings.get("fRepairSkillBase");
    let r_smax = settings.get("fRepairSkillMax");
    let bonus = (r_max - r_min) * skill / 100.0;
    let extra = a.min(b) * r_scav;
    let cap = (r_smax - r_base) * skill / 100.0 + r_base;
    let high = a.max(b);
    let result = (high + r_min + bonus + extra).min(cap);
    let new_cond = (result / 10.0).clamp(0.0, 1.0);
    if new_cond <= target_cond + 1e-4 {
        None
    } else {
        Some(new_cond)
    }
}

/// マスターコンテキストからアイテムの EDID とドロップ効果音 (`ZNAM`) を引く。
fn item_edid_and_drop_sound(ctx: &EsmMasterContext, form_id: FormId) -> (String, Option<FormId>) {
    if let Some(w) = ctx.weapon_map.get(&form_id) {
        return (w.editor_id.clone().unwrap_or_default(), w.drop_sound);
    }
    if let Some(a) = ctx.armor_map.get(&form_id) {
        return (a.edid.clone(), armor_data::armor_drop_sound(a));
    }
    if let Some(a) = ctx.alch_map.get(&form_id) {
        return (a.editor_id.clone().unwrap_or_default(), a.drop_sound);
    }
    if let Some(m) = ctx.misc_map.get(&form_id) {
        let soun = m
            .unknown_subrecords
            .iter()
            .find(|s| &s.type_id.0 == b"ZNAM" && s.data.len() >= 4)
            .map(|s| FormId(u32::from_le_bytes([s.data[0], s.data[1], s.data[2], s.data[3]])))
            .filter(|id| id.0 != 0);
        return (m.edid.clone(), soun);
    }
    if let Some(b) = ctx.book_map.get(&form_id) {
        return (b.editor_id.clone().unwrap_or_default(), None);
    }
    if let Some(k) = ctx.keym_map.get(&form_id) {
        return (k.editor_id.clone().unwrap_or_default(), None);
    }
    if let Some(a) = ctx.ammo_map.get(&form_id) {
        return (a.editor_id.clone().unwrap_or_default(), None);
    }
    let edid = ctx
        .model_map
        .get(&form_id)
        .map(|m| m.edid.clone())
        .unwrap_or_default();
    (edid, None)
}

impl GameState {
    /// プレイヤーの Repair スキル (AV 39) を VM ストアから読む。
    fn player_repair_skill(&self) -> f32 {
        if let Some(v) = self
            .vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .and_then(|m| m.get(&AV_REPAIR))
        {
            return *v as f32;
        }
        let key = format!("{:08X}.av.repair", PLAYER_FORM_ID.0);
        self.vm.locals.get(&key).copied().unwrap_or(0.0) as f32
    }

    /// 装備中の武器を摩耗させる (`FUN_00582640` + `fVATSDamageToWeaponMult`)。
    /// 耐久度が 0 に達した場合は自動で装備解除する。
    pub fn degrade_equipped_weapon(&mut self, in_vats: bool) -> Option<f32> {
        let weapon_id = self.combat.equipped_player_weapon()?;
        let rec = self.master_context.weapon_map.get(&weapon_id)?.clone();
        if rec.health == 0
            || rec
                .dnam
                .as_ref()
                .is_some_and(|d| (d.weapon_flags2() & WEAP_FLAG2_NO_WEAR) != 0)
        {
            return Some(self.inventory.get_condition(weapon_id));
        }
        let wear_hp = weapon_wear_hp(&rec, self.combat.settings(), in_vats);
        let delta = wear_hp / (rec.health as f32);
        let new_cond = self.inventory.degrade_item(weapon_id, delta)?;
        self.vm
            .world_state
            .weapon_health_perc
            .insert(PLAYER_FORM_ID, new_cond * 100.0);
        if new_cond <= 0.0 {
            self.combat.unequip_player_weapon();
            self.vm
                .set_equipped_quiet(PLAYER_FORM_ID, weapon_id, false);
        }
        Some(new_cond)
    }

    /// 修理対象 (`target_id`) に消費可能な素材 FormID を解決する。
    /// 同種アイテムの 2 個目以降を優先し、無ければ `REPL` (`FLST`) を探索する。
    fn find_repair_donor(&self, target_id: FormId) -> Option<FormId> {
        let repair_list = if let Some(w) = self.master_context.weapon_map.get(&target_id) {
            w.repair_list()
        } else if let Some(a) = self.master_context.armor_map.get(&target_id) {
            armor_data::armor_repair_list(a)
        } else {
            return None;
        };

        if self.inventory.get_count(target_id) >= 2
            && !self.vm.world_state.quest_objects.contains(&target_id)
        {
            return Some(target_id);
        }

        let list_id = repair_list?;
        let base_entries = self
            .master_context
            .form_list_map
            .get(&list_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let extra_entries = self
            .vm
            .world_state
            .form_list_additions
            .get(&list_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        for &donor in base_entries.iter().chain(extra_entries.iter()) {
            if donor != target_id
                && self.inventory.has_item(donor)
                && !self.vm.world_state.quest_objects.contains(&donor)
            {
                return Some(donor);
            }
        }
        None
    }

    /// 現在の所持品と Repair スキルで対象アイテムを修理できるか判定する。
    pub fn can_repair_item(&self, target_id: FormId) -> bool {
        if !self.inventory.has_item(target_id) {
            return false;
        }
        let Some(donor) = self.find_repair_donor(target_id) else {
            return false;
        };
        let target_cond = self.inventory.get_condition(target_id);
        let donor_cond = self.inventory.get_condition(donor);
        compute_repair_condition(
            self.player_repair_skill(),
            target_cond,
            donor_cond,
            self.combat.settings(),
        )
        .is_some()
    }

    /// 正典修理式 (`FUN_00584860`) で対象アイテムを修理し、素材を 1 個消費する。
    pub fn repair_inventory_item(&mut self, target_id: FormId) -> ItemRepairOutcome {
        self.sync_player_inventory_and_equipment_from_vm();
        if !self.inventory.has_item(target_id) {
            return ItemRepairOutcome::NotOwned;
        }
        let is_weapon = self.master_context.weapon_map.contains_key(&target_id);
        let is_armor = self.master_context.armor_map.contains_key(&target_id);
        if !is_weapon && !is_armor {
            return ItemRepairOutcome::NotRepairable;
        }
        let Some(donor) = self.find_repair_donor(target_id) else {
            return ItemRepairOutcome::NoDonor;
        };
        let old_condition = self.inventory.get_condition(target_id);
        let donor_cond = self.inventory.get_condition(donor);
        let Some(new_condition) = compute_repair_condition(
            self.player_repair_skill(),
            old_condition,
            donor_cond,
            self.combat.settings(),
        ) else {
            return ItemRepairOutcome::SkillCapOrFull;
        };

        let equipped_armor = is_armor && self.combat.equipped_player_armor().contains(&target_id);
        let rating_before = if equipped_armor {
            self.combat
                .player_armor_rating(&self.inventory, &self.master_context)
        } else {
            0.0
        };

        self.remove_player_item(donor, 1);
        self.inventory.set_condition(target_id, new_condition);
        if is_weapon && self.combat.equipped_player_weapon() == Some(target_id) {
            self.vm
                .world_state
                .weapon_health_perc
                .insert(PLAYER_FORM_ID, new_condition * 100.0);
        }
        if equipped_armor {
            self.apply_dr_delta(rating_before);
        }
        let repair_sound = self
            .master_context
            .soun_edid_map
            .get("UIITEMREPAIR")
            .copied();
        queue_weapon_sound(self, repair_sound);
        ItemRepairOutcome::Repaired {
            donor,
            old_condition,
            new_condition,
        }
    }

    /// 所持品をプレイヤー前方へドロップし、ワールドの拾得可能オブジェクトとして生成する。
    /// 根拠: `OpenFallout3-source/src/f3staging/f3blk_00640000_o2.cpp:690-708, 3492-3506`。
    pub fn drop_inventory_item(&mut self, form_id: FormId, count: u32) -> ItemDropOutcome {
        self.sync_player_inventory_and_equipment_from_vm();
        let owned = self.inventory.get_count(form_id);
        if owned == 0 {
            return ItemDropOutcome::NotOwned;
        }
        if self.vm.world_state.quest_objects.contains(&form_id) {
            return ItemDropOutcome::QuestItemBlocked;
        }
        let name = resolve_player_item_name(&self.master_context, form_id);
        let (edid, drop_sound) = item_edid_and_drop_sound(&self.master_context, form_id);
        let to_drop = count.max(1).min(owned);
        self.remove_player_item(form_id, to_drop);

        let max_low = self
            .interactables
            .iter()
            .filter(|o| (o.form_id & DYNAMIC_REF_PREFIX) == DYNAMIC_REF_PREFIX)
            .map(|o| o.form_id & !DYNAMIC_REF_PREFIX)
            .max()
            .unwrap_or(0);
        let spawned_ref_id = DYNAMIC_REF_PREFIX | max_low.saturating_add(1);

        let feet = self.player.character_controller.feet_position();
        let yaw = self.player.player_camera.yaw;
        let fwd = Vec3::new(yaw.cos(), yaw.sin(), 0.0);
        let pos = feet + fwd * DROP_FORWARD_DIST + Vec3::new(0.0, 0.0, DROP_HEIGHT_OFFSET);

        self.interactables.push(InteractableObject {
            cell_id: self.current_cell.as_ref().map(|c| c.form_id.0),
            form_id: spawned_ref_id,
            base_id: form_id.0,
            edid,
            name,
            position: pos,
            height: 16.0,
            radius: 16.0,
            kind: InteractableKind::Item { form_id: form_id.0 },
        });
        queue_weapon_sound(self, drop_sound);
        ItemDropOutcome::Dropped {
            dropped_count: to_drop,
            spawned_ref_id,
        }
    }
}
