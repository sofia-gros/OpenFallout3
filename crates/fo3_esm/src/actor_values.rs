//! # アクター値 (Actor Value) システム (Phase 9)
//!
//! AVIF レコードが定義するアクター値の、エンジンインデックス表・
//! 基礎値/永続修正/一時修正/ダメージの層モデル・導出式を提供する。
//!
//! インデックス表の根拠:
//! - スキル 14 種 = 32..45: CLAS のタグ値が AV インデックスであることと
//!   DNAM の並びから実データで確定。
//! - それ以外: SCTX ソースの `GetAV <名前>` と同一スクリプトの SCDA
//!   バイトコード内 u16 インデックスの相関投票 (diff-harness av-corr
//!   モード、725 スクリプト) で確定した対応のみを収録する。
//!
//! 導出式の根拠 (全て実データ GMST / 人口フィットで裏取り):
//! - スキル基礎値 = fAVDSkill*Base (2) + 2 × 支配能力 + ceil(Luck / 2)。
//!   支配能力は NPC 人口 2,734 件のフィットで確定 (Barter→Cha,
//!   BigGuns→End, EnergyWeapons→Per, Explosives→Per, Lockpick→Per,
//!   Medicine→Int, MeleeWeapons→Str, Repair→Int, Science→Int,
//!   SmallGuns→Agi, Sneak→Agi, Speech→Cha, Throwing→Per (形骸),
//!   Unarmed→End)。
//! - タグボーナス = fAVDTagSkillBonus (15) + floor((level-1) ×
//!   (10 + Int) / タグ数)。人口比: 非タグ位置の完全一致 88.9%、
//!   タグ位置 38.0% (GECK 側のテンプレート継承ノイズを含む最良近似)、
//!   全 13 位置で残差の最頻値は 0。
//! - プレイヤー体力 = NPC 基礎体力 (Player レコードで 100) +
//!   fAVDHealthEnduranceMult (20) × End + fAVDHealthLevelMult (10) ×
//!   (level - 1) + fAVDHealthEnduranceOffset (0)。
//! - NPC 体力 (自動計算時) = 基礎体力 + fAVDNPCHealthEnduranceMult (5)
//!   × End + fAVDNPCHealthLevelMult (5) × (level - 1)。
//! - 所持重量上限 = fAVDCarryWeightsBase (150) + fAVDCarryWeightMult
//!   (10) × Str。行動ポイント = fAVDActionPointsBase (65) +
//!   fAVDActionPointsMult (2) × Agi。近接ダメージ =
//!   fAVDMeleeDamageStrengthMult (0.5) × Str + offset (0)。
//!   素手ダメージ = fAVDUnarmedDamageBase (0.5) +
//!   fAVDUnarmedDamageMult (0.05) × Unarmed スキル値。

use std::collections::HashMap;

use crate::master::EsmMasterContext;
use crate::records::NpcRecord;

/// エンジン AV インデックス表: (名前, インデックス)。
///
/// 名前は AVIF の EDID から "AV" 接頭辞を除いた形 (SCTX の表記と一致)。
/// 根拠の格付け:
/// - 投票確定 (43 件): SCTX の `GetAV <名前>` と同一スクリプトの SCDA
///   u16 インデックスの相関投票 (725 スクリプト、1,788 票、競合 0)。
///   0-12, 16, 18, 21-23, 25-43, 45, 51, 54, 55, 57, 62-71。
///   なお 21 SpeedMult は AVIF レコードを持たない (投票でのみ存在)。
/// - 隙間補完 (16 件): 投票アンカーに両側を挟まれ、AVIF FormID の
///   作成順 (例: InventoryWeight 0x5DC → Paralysis 0x5DD →
///   Invisibility 0x5DE → Chameleon 0x5DF → NightEye 0x5E0 →
///   DetectLifeRange 0x5E1 = 51) と原典の列挙順序が一致するもの。
///   13, 14, 15, 17, 19, 20, 24, 44, 46-50, 52, 53, 56。
/// - 未確定: EnergyResist / IgnoreCrippledLimbs は 58-61 のいずれか
///   (証拠不足のため表に含めない)。インデックス 58-61 と 72 は
///   AVIF を持たないスロットを含むため未割当とする。
pub const AV_INDEX_TABLE: &[(&str, u32)] = &[
    ("Aggression", 0),
    ("Confidence", 1),
    ("Energy", 2),
    ("Responsibility", 3),
    ("Mood", 4),
    ("Strength", 5),
    ("Perception", 6),
    ("Endurance", 7),
    ("Charisma", 8),
    ("Intelligence", 9),
    ("Agility", 10),
    ("Luck", 11),
    ("ActionPoints", 12),
    ("CarryWeight", 13),
    ("CritChance", 14),
    ("HealRate", 15),
    ("Health", 16),
    ("MeleeDamage", 17),
    ("DamageResist", 18),
    ("PoisonResist", 19),
    ("RadResist", 20),
    ("SpeedMult", 21),
    ("Fatigue", 22),
    ("Karma", 23),
    ("XP", 24),
    ("PerceptionCondition", 25),
    ("EnduranceCondition", 26),
    ("LeftAttackCondition", 27),
    ("RightAttackCondition", 28),
    ("LeftMobilityCondition", 29),
    ("RightMobilityCondition", 30),
    ("BrainCondition", 31),
    ("Barter", 32),
    ("BigGuns", 33),
    ("EnergyWeapons", 34),
    ("Explosives", 35),
    ("Lockpick", 36),
    ("Medicine", 37),
    ("MeleeWeapons", 38),
    ("Repair", 39),
    ("Science", 40),
    ("SmallGuns", 41),
    ("Sneak", 42),
    ("Speech", 43),
    ("Throwing", 44),
    ("Unarmed", 45),
    ("InventoryWeight", 46),
    ("Paralysis", 47),
    ("Invisibility", 48),
    ("Chameleon", 49),
    ("NightEye", 50),
    ("DetectLifeRange", 51),
    ("FireResist", 52),
    ("WaterBreathing", 53),
    ("RadiationRads", 54),
    ("BloodyMess", 55),
    ("UnarmedDamage", 56),
    ("Assistance", 57),
    ("Variable01", 62),
    ("Variable02", 63),
    ("Variable03", 64),
    ("Variable04", 65),
    ("Variable05", 66),
    ("Variable06", 67),
    ("Variable07", 68),
    ("Variable08", 69),
    ("Variable09", 70),
    ("Variable10", 71),
];

/// S.P.E.C.I.A.L. の AV インデックス (Str, Per, End, Cha, Int, Agi, Luc)。
/// 全て投票確定。
pub const SPECIAL_AV_INDICES: [u32; 7] = [5, 6, 7, 8, 9, 10, 11];

/// アクター値インデックスを名前から引く。AVIF EDID 形式
/// ("AVStrength") と SCTX 形式 ("Strength") の双方を受ける
/// (大文字小文字不問)。
pub fn av_index_of(name: &str) -> Option<u32> {
    let stripped = if name.len() > 2 && name[..2].eq_ignore_ascii_case("av") {
        &name[2..]
    } else {
        name
    };
    AV_INDEX_TABLE
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(stripped) || n.eq_ignore_ascii_case(name))
        .map(|(_, idx)| *idx)
}

/// AVIF レコード群とインデックス表から、インデックス → 定義名の
/// レジストリを構築する (AVIF の EDID と表の対応を検証する用途)。
pub fn av_registry(ctx: &EsmMasterContext) -> HashMap<u32, String> {
    let mut out = HashMap::new();
    for rec in ctx.actor_value_map.values() {
        if let Some(idx) = av_index_of(&rec.edid) {
            out.insert(idx, rec.edid.clone());
        }
    }
    out
}

/// スキル 14 種の AV インデックス (DNAM / CLAS タグと同じ並び)。
pub const SKILL_AV_INDICES: [u32; 14] = [
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45,
];

/// スキル位置 (0..14) ごとの支配 SPECIAL 位置 (0=Str..6=Luc)。
/// Throwing (位置 12) は形骸スキル: 実データに式の痕跡が無く、
/// 支配能力は慣例の Per を置くが導出には使わない。
pub const SKILL_GOVERNING_ATTR: [usize; 14] = [
    3, // Barter -> Charisma
    2, // BigGuns -> Endurance
    1, // EnergyWeapons -> Perception
    1, // Explosives -> Perception
    1, // Lockpick -> Perception
    4, // Medicine -> Intelligence
    0, // MeleeWeapons -> Strength
    4, // Repair -> Intelligence
    4, // Science -> Intelligence
    5, // SmallGuns -> Agility
    5, // Sneak -> Agility
    3, // Speech -> Charisma
    1, // Throwing -> Perception (形骸)
    2, // Unarmed -> Endurance
];

/// Throwing のスキル位置 (形骸スキル。導出式を持たない)。
pub const SKILL_POS_THROWING: usize = 12;

/// スキル基礎値 (定数指定版)。
/// base = skill_base + 2 × 支配能力 + ceil(Luck / 2)
pub fn derive_skill_base_c(skill_base: f32, skill_pos: usize, special: &[u8; 7]) -> u8 {
    let gov = SKILL_GOVERNING_ATTR[skill_pos];
    let luck_bonus = (special[6] as u16 + 1) / 2; // ceil(Luck/2)
    (skill_base as u16 + 2 * special[gov] as u16 + luck_bonus).min(255) as u8
}

/// スキル基礎値 (fAVDSkill*Base = 2 は全スキル共通の実測 GMST 値)。
pub fn derive_skill_base(skill_pos: usize, special: &[u8; 7]) -> u8 {
    derive_skill_base_c(2.0, skill_pos, special)
}

/// タグボーナス (定数指定版)。
pub fn derive_tag_bonus_c(
    tag_base: i32,
    level: i32,
    intelligence: u8,
    tag_count: usize,
) -> u8 {
    if tag_count == 0 {
        return 0;
    }
    let extra = ((level.max(1) - 1) * (10 + intelligence as i32)) / tag_count as i32;
    (tag_base + extra).min(255) as u8
}

/// タグボーナス (レベル 1 では fAVDTagSkillBonus = 15 のみ)。
pub fn derive_tag_bonus(level: i32, intelligence: u8, tag_count: usize) -> u8 {
    derive_tag_bonus_c(TAG_SKILL_BONUS, level, intelligence, tag_count)
}

/// fAVDTagSkillBonus の実測値。
pub const TAG_SKILL_BONUS: i32 = 15;

/// プレイヤー体力 (定数指定版)。
pub fn derive_player_health_c(
    base_health: i32,
    endurance: u8,
    level: u32,
    endurance_mult: f32,
    level_mult: f32,
    endurance_offset: f32,
) -> f32 {
    base_health as f32
        + endurance_mult * endurance as f32
        + endurance_offset
        + level_mult * (level.saturating_sub(1)) as f32
}

/// プレイヤー体力: base + 20 × End + 10 × (level - 1) + 0。
/// base は Player NPC レコードの基礎体力 (実測 100)。
pub fn derive_player_health(base_health: i32, endurance: u8, level: u32) -> f32 {
    derive_player_health_c(base_health, endurance, level, 20.0, 10.0, 0.0)
}

/// NPC 体力 (定数指定版)。
pub fn derive_npc_health_c(
    base_health: i32,
    endurance: u8,
    level: i32,
    endurance_mult: f32,
    level_mult: f32,
) -> f32 {
    base_health as f32
        + endurance_mult * endurance as f32
        + level_mult * (level.max(1) - 1) as f32
}

/// NPC 体力 (自動計算): base + 5 × End + 5 × (level - 1)。
pub fn derive_npc_health(base_health: i32, endurance: u8, level: i32) -> f32 {
    derive_npc_health_c(base_health, endurance, level, 5.0, 5.0)
}

/// AV 導出に使う GMST 定数一式。値は全て実データの GMST レコードから
/// 測った正典値で、`from_gmst` がコンテキストの GMST マップから読み、
/// 欠けた項目は正典値にフォールバックする (データ駆動 + 実測デフォルト)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AvFormulaConstants {
    /// fAVDSkill*Base (全スキル共通 2.0)
    pub skill_base: f32,
    /// fAVDTagSkillBonus (15.0)
    pub tag_bonus: f32,
    /// fAVDHealthEnduranceMult (20.0, プレイヤー)
    pub health_endurance_mult: f32,
    /// fAVDHealthEnduranceOffset (0.0)
    pub health_endurance_offset: f32,
    /// fAVDHealthLevelMult (10.0, プレイヤー)
    pub health_level_mult: f32,
    /// fAVDNPCHealthEnduranceMult (5.0)
    pub npc_health_endurance_mult: f32,
    /// fAVDNPCHealthLevelMult (5.0)
    pub npc_health_level_mult: f32,
    /// fAVDCarryWeightsBase (150.0)
    pub carry_weight_base: f32,
    /// fAVDCarryWeightMult (10.0)
    pub carry_weight_mult: f32,
    /// fAVDActionPointsBase (65.0)
    pub action_points_base: f32,
    /// fAVDActionPointsMult (2.0)
    pub action_points_mult: f32,
    /// fAVDMeleeDamageStrengthMult (0.5)
    pub melee_damage_mult: f32,
    /// fAVDMeleeDamageStrengthOffset (0.0)
    pub melee_damage_offset: f32,
    /// fAVDUnarmedDamageBase (0.5)
    pub unarmed_damage_base: f32,
    /// fAVDUnarmedDamageMult (0.05; GMST 名 fAVDUnarmedDamageMult)
    pub unarmed_damage_mult: f32,
}

impl AvFormulaConstants {
    /// 実測した正典値 (Fallout3.esm の GMST そのもの)。
    pub fn canonical() -> Self {
        Self {
            skill_base: 2.0,
            tag_bonus: 15.0,
            health_endurance_mult: 20.0,
            health_endurance_offset: 0.0,
            health_level_mult: 10.0,
            npc_health_endurance_mult: 5.0,
            npc_health_level_mult: 5.0,
            carry_weight_base: 150.0,
            carry_weight_mult: 10.0,
            action_points_base: 65.0,
            action_points_mult: 2.0,
            melee_damage_mult: 0.5,
            melee_damage_offset: 0.0,
            unarmed_damage_base: 0.5,
            unarmed_damage_mult: 0.05,
        }
    }

    /// GMST マップ (EDID 大文字キー) から定数を構築する。
    pub fn from_gmst(
        gmst: &std::collections::HashMap<String, crate::records::GmstRecord>,
    ) -> Self {
        use crate::records::GmstValue;
        let get = |key: &str| -> Option<f32> {
            match gmst.get(key).map(|r| &r.value) {
                Some(GmstValue::Float(f)) => Some(*f),
                Some(GmstValue::Int(i)) => Some(*i as f32),
                _ => None,
            }
        };
        let mut c = Self::canonical();
        // スキル基本値はスキル毎 GMST が 14 本あるが全て同値 (実測)。
        if let Some(v) = get("FAVDSKILLBARTERBASE") {
            c.skill_base = v;
        }
        if let Some(v) = get("FAVDTAGSKILLBONUS") {
            c.tag_bonus = v;
        }
        if let Some(v) = get("FAVDHEALTHENDURANCEMULT") {
            c.health_endurance_mult = v;
        }
        if let Some(v) = get("FAVDHEALTHENDURANCEOFFSET") {
            c.health_endurance_offset = v;
        }
        if let Some(v) = get("FAVDHEALTHLEVELMULT") {
            c.health_level_mult = v;
        }
        if let Some(v) = get("FAVDNPCHEALTHENDURANCEMULT") {
            c.npc_health_endurance_mult = v;
        }
        if let Some(v) = get("FAVDNPCHEALTHLEVELMULT") {
            c.npc_health_level_mult = v;
        }
        if let Some(v) = get("FAVDCARRYWEIGHTSBASE") {
            c.carry_weight_base = v;
        }
        if let Some(v) = get("FAVDCARRYWEIGHTMULT") {
            c.carry_weight_mult = v;
        }
        if let Some(v) = get("FAVDACTIONPOINTSBASE") {
            c.action_points_base = v;
        }
        if let Some(v) = get("FAVDACTIONPOINTSMULT") {
            c.action_points_mult = v;
        }
        if let Some(v) = get("FAVDMELEEDAMAGESTRENGTHMULT") {
            c.melee_damage_mult = v;
        }
        if let Some(v) = get("FAVDMELEEDAMAGESTRENGTHOFFSET") {
            c.melee_damage_offset = v;
        }
        if let Some(v) = get("FAVDUNARMEDDAMAGEBASE") {
            c.unarmed_damage_base = v;
        }
        if let Some(v) = get("FAVDUNARMEDDAMAGEMULT") {
            c.unarmed_damage_mult = v;
        }
        c
    }
}

/// アクター値の層モデル。原典の意味論:
/// 現在値 = 基礎値 + 永続修正 + 一時修正 − ダメージ。
/// P3 条件エンジンの 3 マップ (base / permanent / current) へ写せる。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActorValueSet {
    /// 基礎値 (AV インデックス → 値)
    pub base: HashMap<u32, f32>,
    /// 永続修正 (レベルアップ・永続効果)
    pub permanent_mods: HashMap<u32, f32>,
    /// 一時修正 (装備・薬物・一時効果)
    pub temp_mods: HashMap<u32, f32>,
    /// ダメージ (体力等の減少分。正の量で保持)
    pub damage: HashMap<u32, f32>,
}

impl ActorValueSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// 基礎値を設定する。
    pub fn set_base(&mut self, index: u32, value: f32) {
        self.base.insert(index, value);
    }

    /// 基礎値 (未設定は 0)。
    pub fn base_value(&self, index: u32) -> f32 {
        self.base.get(&index).copied().unwrap_or(0.0)
    }

    /// 永続値 = 基礎値 + 永続修正 (GetBaseActorValue 相当)。
    pub fn permanent_value(&self, index: u32) -> f32 {
        self.base_value(index) + self.permanent_mods.get(&index).copied().unwrap_or(0.0)
    }

    /// 現在値 = 永続値 + 一時修正 − ダメージ (GetActorValue 相当)。
    pub fn get(&self, index: u32) -> f32 {
        self.permanent_value(index)
            + self.temp_mods.get(&index).copied().unwrap_or(0.0)
            - self.damage.get(&index).copied().unwrap_or(0.0)
    }

    /// P3 条件エンジン用: 基礎値マップ。
    pub fn base_as_map(&self) -> HashMap<u32, f32> {
        self.base.clone()
    }

    /// P3 条件エンジン用: 永続値マップ (基礎+永続修正)。
    pub fn permanent_as_map(&self) -> HashMap<u32, f32> {
        let mut out = self.base.clone();
        for (k, v) in &self.permanent_mods {
            *out.entry(*k).or_insert(0.0) += v;
        }
        out
    }

    /// P3 条件エンジン用: 現在値マップ。
    pub fn current_as_map(&self) -> HashMap<u32, f32> {
        let mut keys: Vec<u32> = self.base.keys().copied().collect();
        for k in self
            .permanent_mods
            .keys()
            .chain(self.temp_mods.keys())
            .chain(self.damage.keys())
        {
            if !keys.contains(k) {
                keys.push(*k);
            }
        }
        keys.iter().map(|k| (*k, self.get(*k))).collect()
    }
}

/// ACBS の自動計算フラグ (bit 0x10)。
pub const ACBS_FLAG_AUTO_CALC: u32 = 0x0010;

/// NPC レコードからアクター値セットを導出する。
///
/// - SPECIAL: DATA の格納値 (TPLT 継承の実行時解決は原典でも
///   テンプレートフラグ依存のため、ここでは自レコード値を正とする)。
/// - スキル: 自動計算 NPC は基礎式 + クラス (CNAM) のタグボーナス、
///   非自動計算 NPC は DNAM の格納値 (実測: 多くが式−10 の
///   GECK 作成時値だが、データとしてそのまま採用する)。
/// - 体力: 自動計算 NPC は NPC 体力式、それ以外は基礎体力そのまま。
/// - 派生値: 所持重量上限 / 行動ポイント / 近接ダメージ / 素手ダメージ。
pub fn npc_actor_values(ctx: &EsmMasterContext, npc: &NpcRecord) -> ActorValueSet {
    let mut set = ActorValueSet::new();
    let Some(stats) = &npc.stats else {
        return set;
    };
    let k = AvFormulaConstants::from_gmst(&ctx.gmst_map);
    let special = stats.special;
    for (i, idx) in SPECIAL_AV_INDICES.iter().enumerate() {
        set.set_base(*idx, special[i] as f32);
    }
    let base_data = npc.base_data;
    let level = base_data.map(|b| b.level as i32).unwrap_or(1);
    let auto_calc = base_data
        .map(|b| b.flags & ACBS_FLAG_AUTO_CALC != 0)
        .unwrap_or(false);

    // スキル
    let class_tags: Vec<u32> = npc
        .class
        .and_then(|c| ctx.class_map.get(&c))
        .and_then(|rec| rec.data)
        .map(|d| {
            d.tag_skills
                .iter()
                .filter(|t| (32..=45).contains(*t))
                .map(|t| *t as u32)
                .collect()
        })
        .unwrap_or_default();
    for (pos, av) in SKILL_AV_INDICES.iter().enumerate() {
        let value = if pos == SKILL_POS_THROWING {
            // 形骸スキル: 格納値があればそれ、無ければ 0。
            npc.skill_values
                .as_ref()
                .map(|s| s.skills[pos])
                .unwrap_or(0)
        } else if auto_calc {
            let mut v = derive_skill_base_c(k.skill_base, pos, &special) as u16;
            if class_tags.contains(av) {
                v += derive_tag_bonus_c(
                    k.tag_bonus as i32,
                    level,
                    special[4],
                    class_tags.len(),
                ) as u16;
            }
            v.min(255) as u8
        } else {
            npc.skill_values
                .as_ref()
                .map(|s| s.skills[pos])
                .unwrap_or_else(|| derive_skill_base_c(k.skill_base, pos, &special))
        };
        set.set_base(*av, value as f32);
    }

    // 体力
    if let Some(health_idx) = av_index_of("Health") {
        let health = if auto_calc {
            derive_npc_health_c(
                stats.base_health,
                special[2],
                level,
                k.npc_health_endurance_mult,
                k.npc_health_level_mult,
            )
        } else {
            stats.base_health as f32
        };
        set.set_base(health_idx, health);
    }

    // 派生値 (インデックスが表にある場合のみ)
    if let Some(idx) = av_index_of("CarryWeight") {
        set.set_base(idx, k.carry_weight_base + k.carry_weight_mult * special[0] as f32);
    }
    if let Some(idx) = av_index_of("ActionPoints") {
        set.set_base(
            idx,
            k.action_points_base + k.action_points_mult * special[5] as f32,
        );
    }
    if let Some(idx) = av_index_of("MeleeDamage") {
        set.set_base(
            idx,
            k.melee_damage_mult * special[0] as f32 + k.melee_damage_offset,
        );
    }
    if let Some(idx) = av_index_of("UnarmedDamage") {
        let unarmed = set.base_value(SKILL_AV_INDICES[13]);
        set.set_base(idx, k.unarmed_damage_base + k.unarmed_damage_mult * unarmed);
    }
    set
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_base_formula() {
        // Str 6, Per 5, End 7, Cha 4, Int 8, Agi 5, Luc 9
        let special = [6, 5, 7, 4, 8, 5, 9];
        // Barter (Cha 4): 2 + 8 + ceil(9/2)=5 -> 15
        assert_eq!(derive_skill_base(0, &special), 15);
        // Medicine (Int 8): 2 + 16 + 5 = 23
        assert_eq!(derive_skill_base(5, &special), 23);
        // MeleeWeapons (Str 6): 2 + 12 + 5 = 19
        assert_eq!(derive_skill_base(6, &special), 19);
        // Unarmed (End 7): 2 + 14 + 5 = 21
        assert_eq!(derive_skill_base(13, &special), 21);
    }

    #[test]
    fn tag_bonus_levels() {
        assert_eq!(derive_tag_bonus(1, 8, 3), 15);
        // level 11, Int 8, 3 tags: 15 + 10*18/3 = 75
        assert_eq!(derive_tag_bonus(11, 8, 3), 75);
        assert_eq!(derive_tag_bonus(5, 5, 0), 0);
    }

    #[test]
    fn health_formulas() {
        // プレイヤー: 100 + 20*5 + 10*0 = 200 (レベル 1)
        assert_eq!(derive_player_health(100, 5, 1), 200.0);
        // レベル 20, End 8: 100 + 160 + 190 = 450
        assert_eq!(derive_player_health(100, 8, 20), 450.0);
        // NPC: 120 + 5*7 + 5*4 = 175
        assert_eq!(derive_npc_health(120, 7, 5), 175.0);
    }

    #[test]
    fn layered_value_model() {
        // 層モデルの算術テスト (キー 999 は任意の AV インデックス)
        let mut set = ActorValueSet::new();
        set.set_base(999, 200.0);
        set.permanent_mods.insert(999, 20.0);
        set.temp_mods.insert(999, 10.0);
        set.damage.insert(999, 55.0);
        assert_eq!(set.base_value(999), 200.0);
        assert_eq!(set.permanent_value(999), 220.0);
        assert_eq!(set.get(999), 175.0);
    }
}
