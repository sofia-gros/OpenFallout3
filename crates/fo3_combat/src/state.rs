//! 戦闘解決への狭い状態インターフェース。
//!
//! 完全なアクターシミュレーションは後続フェーズの担当であるため、
//! 本クレートは解決核が必要とする最小限の読み取り面だけを要求する。
//! 実装側 (Phase 8 以降) はこの trait を自分のアクター状態に実装する。

use std::collections::HashMap;

use fo3_esm::{AmmoRecord, BodyPartNodeData, ProjectileRecord, WeapRecord};

/// アクターバリュー (AV) のインデックス。
///
/// 根拠: BPTD の部位 AV (頭 25 / 胴 26 / 腕 27・28 / 脚 29・30) と
/// 原典コードの呼び出し箇所 (近接ボーナス AV 17、素手 AV 56、
/// 既定スキル AV 45) の相互アンカーで確定した。
pub mod av {
    pub const STRENGTH: u32 = 5;
    pub const PERCEPTION: u32 = 6;
    pub const ENDURANCE: u32 = 7;
    pub const CHARISMA: u32 = 8;
    pub const INTELLIGENCE: u32 = 9;
    pub const AGILITY: u32 = 10;
    pub const LUCK: u32 = 11;
    pub const ACTION_POINTS: u32 = 12;
    pub const CRIT_CHANCE: u32 = 14;
    pub const HEALTH: u32 = 16;
    pub const MELEE_DAMAGE: u32 = 17;
    pub const DAMAGE_RESISTANCE: u32 = 18;
    pub const PERCEPTION_CONDITION: u32 = 25;
    pub const ENDURANCE_CONDITION: u32 = 26;
    pub const LEFT_ATTACK_CONDITION: u32 = 27;
    pub const RIGHT_ATTACK_CONDITION: u32 = 28;
    pub const LEFT_MOBILITY_CONDITION: u32 = 29;
    pub const RIGHT_MOBILITY_CONDITION: u32 = 30;
    pub const BRAIN_CONDITION: u32 = 31;
    pub const SKILL_BARTER: u32 = 32;
    pub const SKILL_BIG_GUNS: u32 = 33;
    pub const SKILL_ENERGY_WEAPONS: u32 = 34;
    pub const SKILL_EXPLOSIVES: u32 = 35;
    pub const SKILL_LOCKPICK: u32 = 36;
    pub const SKILL_MEDICINE: u32 = 37;
    pub const SKILL_MELEE_WEAPONS: u32 = 38;
    pub const SKILL_REPAIR: u32 = 39;
    pub const SKILL_SCIENCE: u32 = 40;
    pub const SKILL_SMALL_GUNS: u32 = 41;
    pub const SKILL_SNEAK: u32 = 42;
    pub const SKILL_SPEECH: u32 = 43;
    pub const SKILL_THROWING: u32 = 44;
    pub const SKILL_UNARMED: u32 = 45;
    pub const UNARMED_DAMAGE: u32 = 56;
}

/// アクター値の読み取り面。解決核はこの trait だけに依存する。
pub trait ActorValues {
    /// AV インデックスの現在値。未定義は 0.0。
    fn av(&self, index: u32) -> f32;
}

/// テスト・単体検証用の単純な AV 保持。
#[derive(Clone, Debug, Default)]
pub struct AvSet {
    pub values: HashMap<u32, f32>,
}

impl AvSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(mut self, index: u32, value: f32) -> Self {
        self.values.insert(index, value);
        self
    }
}

impl ActorValues for AvSet {
    fn av(&self, index: u32) -> f32 {
        self.values.get(&index).copied().unwrap_or(0.0)
    }
}

/// 攻撃に使う武器インスタンスの解決入力。
///
/// レコード静的値 (WeapRecord) と、インスタンス状態 (コンディション) を
/// 分離して保持する。原典ではコンディションは武器オブジェクト側の値。
#[derive(Clone, Debug)]
pub struct WeaponAttack {
    /// WEAP DATA の基礎ダメージ
    pub base_damage: f32,
    /// DNAM アニメーション種別 (0 素手, 1/2 近接, 3..9 銃器系, 10/11 投擲)
    pub weapon_type: u8,
    /// 武器コンディション (0.0..=1.0 の割合)
    pub condition: f32,
    /// 支配スキル AV (seam S-skill-av: [`derive_skill_av`] で導出)
    pub skill_av: u32,
    /// 弾薬ボーナス項の float (seam S-ammo-field)
    pub ammo_bonus_field: f32,
    /// 弾薬が装填されているか
    pub has_ammo: bool,
    /// CRDT クリティカルダメージ
    pub crit_damage: f32,
    /// CRDT クリティカル確率百分率倍率
    pub crit_chance_mult: f32,
    /// 1 射撃あたりの発射体数 (ショットガンのペレット等。レコード側の
    /// 対応フィールドは未確定のため呼び出し側が与える)
    pub projectiles_per_shot: u32,
    /// DNAM @68 の V.A.T.S. AP 消費 (0 はクラス既定へのフォールバック)
    pub vats_ap_cost: f32,
    /// DNAM 最小拡散 (度)
    pub min_spread: f32,
    /// DNAM 最大拡散 (度)
    pub max_spread: f32,
    /// DNAM @44 (射程系ペア下側。投擲の射程基礎の候補 — seam S-vats-input)
    pub range_base: f32,
    /// DNAM @48 (射程系ペア上側)
    pub range_max: f32,
    /// DNAM リーチ
    pub reach: f32,
    /// 原典の「拳」フォーム (プレイヤーの Fists) か。
    /// 種別 0 の素手武器でコンディション係数が 1.0 固定になる分岐に使う
    pub is_fists_form: bool,
    /// 武器コンディションオブジェクトの GetRating() 結果 (float 化済み)。
    /// 紙面ダメージの base はこの値 × fDamageWeaponMult (原典 0x00583a40)
    pub rating: f32,
    /// 武器フラグ (bit1 が紙面ダメージの finalScale 適用条件)
    pub flags: u8,
    /// グローバルに保持された現在武器と同一のオブジェクトか
    /// (種別 -1/0 のコンディション係数分岐で使う)
    pub is_current_weapon: bool,
    /// 効果リンク先オブジェクトの scale。None は効果リンク/効果なし
    pub effect_scale: Option<f32>,
}

impl WeaponAttack {
    /// レコードとインスタンス状態から構築する。
    ///
    /// `ammo` は装填中の弾薬 (WEAP の NAM0 解決結果)。
    /// `projectile` は DNAM @36 / NNAM の発射体 (スキル導出の補助)。
    pub fn from_record(
        rec: &WeapRecord,
        condition: f32,
        ammo: Option<&AmmoRecord>,
        projectile: Option<&ProjectileRecord>,
    ) -> Self {
        let dnam = rec.dnam.as_ref();
        Self {
            base_damage: rec.damage as f32,
            weapon_type: dnam.map(|d| d.animation_type as u8).unwrap_or(0),
            condition,
            skill_av: derive_skill_av(rec, ammo, projectile),
            // seam S-ammo-field: 既定提供は AMMO DATA の Speed
            ammo_bonus_field: ammo.map(|a| a.speed).unwrap_or(0.0),
            has_ammo: ammo.is_some(),
            crit_damage: rec.crdt.map(|c| c.damage as f32).unwrap_or(0.0),
            crit_chance_mult: rec.crdt.map(|c| c.chance_percent_mult).unwrap_or(0.0),
            projectiles_per_shot: dnam
                .map(|d| (d.num_projectiles() as u32).max(1))
                .unwrap_or(1),
            vats_ap_cost: dnam.map(|d| d.vats_ap_cost).unwrap_or(0.0),
            min_spread: dnam.map(|d| d.min_spread).unwrap_or(0.0),
            max_spread: dnam.map(|d| d.max_spread).unwrap_or(0.0),
            range_base: dnam.map(|d| d.range_min).unwrap_or(0.0),
            range_max: dnam.map(|d| d.range_max).unwrap_or(0.0),
            reach: dnam.map(|d| d.reach).unwrap_or(0.0),
            is_fists_form: false,
            // GetRating() は WEAP DATA のダメージ値を返す (シーム既定値)。
            rating: rec.damage as f32,
            flags: dnam.map(|d| d.weapon_flags1()).unwrap_or(0),
            is_current_weapon: false,
            effect_scale: None,
        }
    }
}

/// 武器の支配スキル AV の導出 (seam S-skill-av)。
///
/// 原典はメモリ上の武器オブジェクト +0x15c に保持する (FUN_0073b220) が、
/// レコードからの導出規則は未確定。本表はアニメーション種別と
/// エネルギー武器判定 (弾薬 Speed >= 10 またはビーム系発射体) による代用。
pub fn derive_skill_av(
    rec: &WeapRecord,
    ammo: Option<&AmmoRecord>,
    projectile: Option<&ProjectileRecord>,
) -> u32 {
    let anim = rec.dnam.as_ref().map(|d| d.animation_type).unwrap_or(0);
    let energy = ammo.map(|a| a.speed >= 10.0).unwrap_or(false)
        || projectile
            .and_then(|p| p.data)
            .map(|d| d.projectile_type == 4)
            .unwrap_or(false);
    match anim {
        0 => av::SKILL_UNARMED,
        1 | 2 => av::SKILL_MELEE_WEAPONS,
        3 | 5 | 6 => {
            if energy {
                av::SKILL_ENERGY_WEAPONS
            } else {
                av::SKILL_SMALL_GUNS
            }
        }
        8 => {
            if energy {
                av::SKILL_ENERGY_WEAPONS
            } else {
                av::SKILL_BIG_GUNS
            }
        }
        9 => av::SKILL_BIG_GUNS,
        10 | 11 | 12 => av::SKILL_EXPLOSIVES,
        _ => av::SKILL_SMALL_GUNS,
    }
}

/// 狙う身体部位 (BPTD の 1 部位分)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyPartTarget {
    /// ダメージ倍率 (例: 頭 2.0, 胴 1.0)
    pub damage_multiplier: f32,
    /// 体力割合 (%)。部位プールの算出に使う (seam S-limb-pool)
    pub health_percent: u8,
    /// V.A.T.S. 基礎命中率 (%)
    pub to_hit_chance: u8,
    /// 対応する部位コンディション AV
    pub actor_value: i8,
    /// 爆発率 (%)
    pub explodable_chance: u8,
}

impl From<&BodyPartNodeData> for BodyPartTarget {
    fn from(d: &BodyPartNodeData) -> Self {
        Self {
            damage_multiplier: d.damage_multiplier,
            health_percent: d.health_percent,
            to_hit_chance: d.to_hit_chance,
            actor_value: d.actor_value,
            explodable_chance: d.explodable_chance,
        }
    }
}
