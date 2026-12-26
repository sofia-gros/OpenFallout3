//! # 装備武器の状態と解決 (Gemini プラン Phase 2 / Step 5 残件スライス)
//!
//! ビューアには装備中武器を表す仕組みが無かったため
//! (`PlayerInventory` は FormID → 個数 + 名前のみ)、本モジュールが
//! プレイヤーの装備状態を新設し、攻撃解決へ渡す `WeaponAttack` の
//! 構築を担う。NPC 側はベースレコード (NPC_) の所持品から装備武器を
//! 解決する。
//!
//! 供給元 (全て実データ):
//! - 武器: `EsmMasterContext::weapon_map` (WEAP レコード)
//! - 弾薬: WEAP の `ammo_id` (NAM0) → `ammo_map`
//! - 発射体: WEAP の `projectile_override` (NNAM) を優先し、無ければ
//!   DNAM の `projectile` → `projectile_map`
//!   (`fo3_combat` の golden テストと同じ解決順)
//!
//! シーム (捏造ではなく明示する):
//! - アイテム個体のコンディションはビューアのどこにも保持されて
//!   いないため、`WeaponAttack::from_record` へ渡す condition は
//!   満コンディション 1.0 固定。個体コンディション管理が入れば
//!   ここが供給元になる。
//! - `is_fists_form` は原典ではグローバルな現在武器オブジェクトとの
//!   同一性判定で、レコードからは導出できないため `from_record` の
//!   既定 (false) のままにする (combat.rs の素手係数シームと同じ扱い)。
//! - NPC_ の CNTO には装備フラグが存在しない。装備武器は所持順で
//!   最初に武器レコードへ解決できるものとする (ローダーが武器
//!   モデルを選ぶ「最初の武器」の規則と揃えた)。アウトフィット
//!   (DOFT/OTFT) やレベルドリスト (LVLI) 経由の所持品は未対象。

use fo3_combat::WeaponAttack;
use fo3_esm::records::{ProjectileData, ProjectileRecord, WeapRecord};
use fo3_esm::{EsmMasterContext, FormId};

use crate::inventory::PlayerInventory;

/// 武器レコードの発射体レコードを解決する。解決順は
/// `WeaponAttack::from_record` の golden テストと同じ
/// (NNAM 上書き → DNAM `projectile`)。
fn projectile_record_for<'a>(
    master: &'a EsmMasterContext,
    rec: &WeapRecord,
) -> Option<&'a ProjectileRecord> {
    let projectile_id = rec
        .projectile_override
        .or_else(|| rec.dnam.as_ref().map(|d| d.projectile));
    projectile_id.and_then(|id| master.projectile_map.get(&id))
}

/// 武器レコードと付随レコード (弾薬・発射体) をマスターから解決し、
/// 指定コンディション (`0.0..=1.0`) の `WeaponAttack` を構築する。
pub fn weapon_attack_for_with_condition(
    master: &EsmMasterContext,
    rec: &WeapRecord,
    condition: f32,
) -> WeaponAttack {
    let ammo = rec.ammo_id.and_then(|id| master.ammo_map.get(&id));
    let projectile = projectile_record_for(master, rec);
    WeaponAttack::from_record(rec, condition.clamp(0.0, 1.0), ammo, projectile)
}

/// 武器レコードと付随レコード (弾薬・発射体) をマスターから解決し、
/// 満コンディションの `WeaponAttack` を構築する共通経路。
pub fn weapon_attack_for(master: &EsmMasterContext, rec: &WeapRecord) -> WeaponAttack {
    weapon_attack_for_with_condition(master, rec, 1.0)
}

/// 武器レコードの発射体データ (PROJ DATA) を解決する。
/// 銃の命中判定 (射程・種別) の入力になる。発射体が解決できない
/// 武器では None。
pub fn weapon_projectile_for(
    master: &EsmMasterContext,
    rec: &WeapRecord,
) -> Option<ProjectileData> {
    projectile_record_for(master, rec).and_then(|p| p.data)
}

/// FormID から武器レコードを引いて発射体データを解決する。
pub fn weapon_projectile_by_id(
    master: &EsmMasterContext,
    form_id: FormId,
) -> Option<ProjectileData> {
    master
        .weapon_map
        .get(&form_id)
        .and_then(|rec| weapon_projectile_for(master, rec))
}

/// FormID と指定コンディション (`0.0..=1.0`) から武器レコードを引いて `WeaponAttack` を構築する。
pub fn weapon_attack_by_id_with_condition(
    master: &EsmMasterContext,
    form_id: FormId,
    condition: f32,
) -> Option<WeaponAttack> {
    master
        .weapon_map
        .get(&form_id)
        .map(|rec| weapon_attack_for_with_condition(master, rec, condition))
}

/// FormID から武器レコードを引いて `WeaponAttack` を構築する。
/// 武器レコードとして実在しなければ None。
pub fn weapon_attack_by_id(master: &EsmMasterContext, form_id: FormId) -> Option<WeaponAttack> {
    weapon_attack_by_id_with_condition(master, form_id, 1.0)
}

/// プレイヤーの装備状態 (武器・防具・ホットキー割り当て)。
/// 効果の持続状態は [`super::player_effects::PlayerEffectState`] が
/// 保持し、本構造体はその入れ物も兼ねる。
#[derive(Clone, Debug, Default)]
pub struct PlayerEquipment {
    /// 装備中の武器の FormID。None は未装備 (素手)。
    weapon: Option<FormId>,
    /// 装備中の防具の FormID 列 (装備した順)。
    armor: Vec<FormId>,
    /// ホットキー 1..=8 への割り当て (原典の Pip-Boy 数字キー割り当て)。
    hotkeys: [Option<FormId>; 8],
    /// 効果 (ALCH 使用・防具エンチャント) の持続状態。
    pub(crate) effects: super::player_effects::PlayerEffectState,
}

#[allow(dead_code)]
impl PlayerEquipment {
    /// 空の装備状態 (未装備) を生成する。
    pub fn new() -> Self {
        Self::default()
    }

    /// 装備中の武器 FormID (未装備は None)。
    pub fn equipped_weapon(&self) -> Option<FormId> {
        self.weapon
    }

    /// 武器を装備する。所持していて、かつ武器レコードとして
    /// 実在するものだけが装備できる (どちらを欠いても false で
    /// 状態は変わらない)。
    pub fn equip_weapon(
        &mut self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
        form_id: FormId,
    ) -> bool {
        if !inventory.has_item(form_id) || !master.weapon_map.contains_key(&form_id) {
            return false;
        }
        self.weapon = Some(form_id);
        true
    }

    /// 装備を外す (素手に戻る)。
    pub fn unequip_weapon(&mut self) {
        self.weapon = None;
    }

    /// 装備武器の解決入力を構築する。未装備、または装備品を
    /// 所持しなくなった場合は None (素手解決になる)。
    pub fn weapon_attack(
        &self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
    ) -> Option<WeaponAttack> {
        let form_id = self.weapon?;
        if !inventory.has_item(form_id) {
            return None;
        }
        weapon_attack_by_id_with_condition(master, form_id, inventory.get_condition(form_id))
    }

    /// 装備中武器のモデルパスを解決する。NPC ローダーが武器モデルを
    /// 選ぶ規則と同一 (`loader::actor` 参照): `model_map` のエントリで
    /// モデルが空でなく、レコード種別が WEAP か、パスに "weapon(s)" を
    /// 含むもの。装備武器は WEAP レコードであることが保証されるため、
    /// 実質はその model_map エントリを引く。
    pub fn equipped_weapon_model(&self, master: &EsmMasterContext) -> Option<String> {
        let form_id = self.weapon?;
        let info = master.model_map.get(&form_id)?;
        let m_lower = info.model.to_ascii_lowercase();
        if !info.model.is_empty()
            && (info.record_type == fo3_esm::types::REC_WEAP
                || m_lower.contains("weapons")
                || m_lower.contains("weapon"))
        {
            Some(info.model.clone())
        } else {
            None
        }
    }

    // ------------------------------------------------------------------
    // 防具
    // ------------------------------------------------------------------

    /// 装備中の防具 FormID 列 (装備した順)。
    pub fn equipped_armor(&self) -> &[FormId] {
        &self.armor
    }

    /// 指定の防具を装備中かどうか。
    pub fn is_armor_equipped(&self, form_id: FormId) -> bool {
        self.armor.contains(&form_id)
    }

    /// 防具を装備する。所持していて、かつ防具レコードとして実在する
    /// ものだけが装備できる。原典の装備規則どおり、バイペッド
    /// スロットフラグ (BMDT/BODT) が重なる既装備品は外れる。
    ///
    /// 戻り値: 装備できなければ None。装備できれば、競合で外れた
    /// 防具の列 (無ければ空)。既に装備中のものを再装備した場合は
    /// 空列を返す (状態は変わらない)。
    pub fn equip_armor(
        &mut self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
        form_id: FormId,
    ) -> Option<Vec<FormId>> {
        if !inventory.has_item(form_id) {
            return None;
        }
        let rec = master.armor_map.get(&form_id)?;
        if self.armor.contains(&form_id) {
            return Some(Vec::new());
        }
        let flags = rec.armor_flags;
        let mut displaced = Vec::new();
        self.armor.retain(|&equipped| {
            let conflict = master
                .armor_map
                .get(&equipped)
                .map(|r| r.armor_flags & flags != 0)
                .unwrap_or(false);
            if conflict {
                displaced.push(equipped);
            }
            !conflict
        });
        self.armor.push(form_id);
        Some(displaced)
    }

    /// 防具を外す。装備中だった場合は true。
    pub fn unequip_armor(&mut self, form_id: FormId) -> bool {
        let before = self.armor.len();
        self.armor.retain(|&id| id != form_id);
        self.armor.len() != before
    }

    /// 装備中防具のダメージ抵抗 (DR) 合計 (指定 `CombatSettings` 使用・耐久度スケーリング適用)。
    /// 参照: `OpenFallout3-source/src/f3staging/f3blk_00580000_o2.cpp:4768` (`FUN_00582720`)。
    pub fn armor_rating_total_with_settings(
        &self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
        settings: &fo3_combat::CombatSettings,
    ) -> f32 {
        self.armor
            .iter()
            .filter(|id| inventory.has_item(**id))
            .filter_map(|id| {
                let rec = master.armor_map.get(id)?;
                Some(super::armor_data::armor_rating_at_condition(
                    rec,
                    inventory.get_condition(*id),
                    settings,
                ))
            })
            .sum()
    }

    /// 装備中防具のダメージ抵抗 (DR) 合計。DNAM の防具レーティングに
    /// 個体耐久度係数 (`FUN_00582720`) を掛けて合算する。
    pub fn armor_rating_total(
        &self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
    ) -> f32 {
        let settings = fo3_combat::CombatSettings::from_gmst_map(&master.gmst_map);
        self.armor_rating_total_with_settings(inventory, master, &settings)
    }

    /// 装備中防具のモデルをスロット別に解決する。NPC ローダーが
    /// アウトフィットを選ぶ規則と同一 (`loader::actor` 参照):
    /// 装備順に走査し、頭 → 胴体 → 手の優先で各スロット最初に
    /// 当たった防具の性別モデルを採る。
    pub fn equipped_armor_models(
        &self,
        master: &EsmMasterContext,
        is_female: bool,
    ) -> EquippedArmorModels {
        let mut models = EquippedArmorModels::default();
        for id in &self.armor {
            let Some(rec) = master.armor_map.get(id) else {
                continue;
            };
            let model = rec.model_for_gender(is_female);
            if rec.is_head() && models.head_gear.is_none() {
                models.head_gear = model.map(str::to_string);
            } else if rec.is_upper_body() && models.outfit.is_none() {
                models.outfit = model.map(str::to_string);
            } else if rec.is_hands() {
                // NPC ローダーと同じく側ごとに解決する (片手装備で
                // 反対側の素手を落とさない)。
                if rec.is_left_hand() && models.left_hand_gear.is_none() {
                    models.left_hand_gear = model.map(str::to_string);
                }
                if rec.is_right_hand() && models.right_hand_gear.is_none() {
                    models.right_hand_gear = model.map(str::to_string);
                }
            }
        }
        models
    }

    // ------------------------------------------------------------------
    // ホットキー
    // ------------------------------------------------------------------

    /// ホットキー (0 = キー 1 .. 7 = キー 8) へアイテムを割り当てる。
    /// None で割り当て解除。範囲外スロットは無視する。
    pub fn assign_hotkey(&mut self, slot: usize, form_id: Option<FormId>) {
        if let Some(entry) = self.hotkeys.get_mut(slot) {
            *entry = form_id;
        }
    }

    /// ホットキーへ割り当てたアイテム (未割り当て・範囲外は None)。
    pub fn hotkey_item(&self, slot: usize) -> Option<FormId> {
        self.hotkeys.get(slot).copied().flatten()
    }
}

/// 装備中防具のスロット別モデル (プレイヤーモデル再構築の入力)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EquippedArmorModels {
    /// 胴体衣装 (アウトフィット) のモデル
    pub outfit: Option<String>,
    /// 頭装備のモデル
    pub head_gear: Option<String>,
    /// 左手装備のモデル (バイペッドの手は左右独立スロット)
    pub left_hand_gear: Option<String>,
    /// 右手装備のモデル
    pub right_hand_gear: Option<String>,
}

/// NPC の装備武器をベースレコードの所持品 (CNTO) から解決する。
///
/// 所持順で最初に武器レコードへ解決できるものを装備武器とする
/// (モジュール冒頭のシーム参照)。NPC レコードが無い、または
/// 武器を所持していなければ None。
pub fn npc_weapon_attack(master: &EsmMasterContext, base_id: FormId) -> Option<WeaponAttack> {
    let npc = master.npc_map.get(&base_id)?;
    for entry in &npc.inventory {
        if let Some(attack) = weapon_attack_by_id(master, entry.item) {
            return Some(attack);
        }
    }
    None
}

#[cfg(test)]
#[path = "equipment/tests.rs"]
mod tests;
