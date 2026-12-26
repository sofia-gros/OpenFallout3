//! # 戦闘解決のランタイム接続 (Gemini プラン Phase 2 / Step 5 実証スライス)
//!
//! 原典準拠の戦闘計算モデル `fo3_combat` をゲームの実行経路へ接続する。
//! 1 ヒットの解決は `fo3_combat::resolve_hit` (原典 `FUN_00583a40` の
//! 紙面ダメージ + クリティカル判定 + 部位倍率 + ダメージ抵抗) を唯一の
//! 経路とし、結果は対象アクターの `ConditionSubject` (AV マップ・体力
//! 割合・死亡フラグ) と、本モジュールが保持する部位ダメージ蓄積へ
//! 反映する。
//!
//! 供給元 (全て実データ):
//! - 設定値 (GMST): `EsmMasterContext::gmst_map` → `CombatSettings`
//! - 攻撃者の AV: プレイヤーは VM の `actor_values_by_index`
//!   (キー FormId 0x14 = PlayerRef)、NPC は `ConditionSubject` の AV マップ
//! - 武器: `WeaponAttack::from_record` (WEAP / AMMO / PROJ レコード)
//! - 装備状態: `equipment::PlayerEquipment` (本リゾルバが保持。
//!   NPC の装備武器は `equipment::npc_weapon_attack` で CNTO から解決)
//!
//! AV インデックス空間は `fo3_esm` の AV_INDEX_TABLE と
//! `fo3_combat::av` で一致する (例: Health = 16、DamageResistance = 18)。
//!
//! シーム (fo3_combat 側の台帳を引き継ぐ。捏造ではなく明示する):
//! - `PaperDamageInput` の double 定数群は原典 exe から未抽出のため、
//!   fo3_combat 自身の検証テストが使うシーム既定値 (skill_scale = 0.01、
//!   bonus_add = 0.0) をそのまま使う。通常の銃器/近接ヒットで効くのは
//!   skill_scale のみ。
//! - 難易度倍率 (`external_mult`) は難易度設定が未接続のため
//!   中立値 1.0。素手コンディション係数ペア (`unarmed_cond_base/mult`) は
//!   原典のポインタ-or-zero ヘルパー経由の設定で同定先が未確定のため 0.0
//!   (種別 0 の素手武器でのみ効く)。

pub mod armor_data;
pub mod equipment;
pub mod gunshot;
pub mod npc_attack;
pub mod player_effects;
pub mod projectiles;

use std::collections::HashMap;

use fo3_combat::damage::PaperDamageInput;
use fo3_combat::{
    av, ActorValues, BodyPartTarget, CombatSettings, GlobalRng, HitResolution, HitTargetState,
    WeaponAttack,
};
use fo3_esm::{EsmMasterContext, FormId};
use fo3_script::conditions::ConditionSubject;

use crate::inventory::PlayerInventory;

/// `ConditionSubject` の AV マップを fo3_combat の読み取り面へ適応させる。
pub struct SubjectActorValues<'a>(pub &'a ConditionSubject);

impl ActorValues for SubjectActorValues<'_> {
    fn av(&self, index: u32) -> f32 {
        self.0.actor_values.get(&index).copied().unwrap_or(0.0)
    }
}

/// VM の `actor_values_by_index` の 1 アクター分 (u16 → f64) を
/// fo3_combat の読み取り面へ適応させる。プレイヤー (FormId 0x14) 用。
pub struct VmActorValues<'a>(pub &'a HashMap<u16, f64>);

impl ActorValues for VmActorValues<'_> {
    fn av(&self, index: u32) -> f32 {
        self.0
            .get(&(index as u16))
            .map(|v| *v as f32)
            .unwrap_or(0.0)
    }
}

/// アクター 1 体分の戦闘ランタイム状態。
///
/// 対象 subject はレコードから都度構築されるため、現在体力と部位
/// ダメージ蓄積はここで持ち回す。キーは配置参照 (ACHR) の FormID。
#[derive(Clone, Debug, Default)]
pub struct ActorCombatState {
    /// 現在体力。None は未被弾 (subject の AV から初期化する)。
    pub health: Option<f32>,
    /// 部位ごとの蓄積ダメージ。キーは部位コンディション AV 番号。
    pub limb_damage: HashMap<i8, f32>,
}

impl ActorCombatState {
    /// 指定部位に蓄積済みのダメージ量。
    pub fn limb_damage_taken(&self, part: &BodyPartTarget) -> f32 {
        self.limb_damage
            .get(&part.actor_value)
            .copied()
            .unwrap_or(0.0)
    }
}

/// 戦闘解決器。GMST 設定と原典 RNG を保持し、`resolve_hit` への
/// 入力構築と結果の反映を担う。
pub struct CombatResolver {
    settings: CombatSettings,
    rng: GlobalRng,
    /// 配置参照 FormID → 戦闘ランタイム状態。
    actors: HashMap<u32, ActorCombatState>,
    /// プレイヤーの装備状態 (武器)。切り替え UI は未接続で、
    /// 装備は `equip_player_weapon` が入口になる。
    player_equipment: equipment::PlayerEquipment,
    /// 滞空中の発射体 (`PROJ` 弾道飛行)。
    projectiles: Vec<projectiles::ActiveProjectile>,
}

impl CombatResolver {
    /// マスターコンテキストの GMST マップから構築する。
    pub fn from_master(master: &EsmMasterContext) -> Self {
        Self {
            settings: CombatSettings::from_gmst_map(&master.gmst_map),
            rng: GlobalRng::new(),
            actors: HashMap::new(),
            player_equipment: equipment::PlayerEquipment::new(),
            projectiles: Vec::new(),
        }
    }

    /// 設定を直接与えて構築する (単体テスト用)。
    pub fn with_settings(settings: CombatSettings) -> Self {
        Self {
            settings,
            rng: GlobalRng::new(),
            actors: HashMap::new(),
            player_equipment: equipment::PlayerEquipment::new(),
            projectiles: Vec::new(),
        }
    }

    /// 戦闘 GMST 設定への不変参照。
    pub fn settings(&self) -> &CombatSettings {
        &self.settings
    }

    /// 滞空中の発射体一覧。
    pub fn active_projectiles(&self) -> &[projectiles::ActiveProjectile] {
        &self.projectiles
    }

    /// 滞空中の発射体一覧 (可変)。
    pub(crate) fn active_projectiles_mut(&mut self) -> &mut Vec<projectiles::ActiveProjectile> {
        &mut self.projectiles
    }

    /// 滞空中の発射体を一時的に取り出す。
    pub(crate) fn take_active_projectiles(&mut self) -> Vec<projectiles::ActiveProjectile> {
        std::mem::take(&mut self.projectiles)
    }

    /// トレーサー発生判定 (`PROJ.tracer_chance`)。
    pub fn roll_tracer(&mut self, proj: &fo3_esm::records::ProjectileData) -> bool {
        fo3_combat::projectile::tracer_roll(proj, &mut self.rng)
    }

    /// 爆発等の直接ダメージに DR を適用し、対象体力へ反映する。
    pub fn apply_direct_damage(
        &mut self,
        ref_id: u32,
        raw_damage: f32,
        target: &mut ConditionSubject,
    ) -> f32 {
        let state = self.actors.entry(ref_id).or_default();
        let max_health = target.base_actor_values.get(&av::HEALTH).copied().unwrap_or(0.0);
        let cur = state.health.unwrap_or_else(|| {
            target.actor_values.get(&av::HEALTH).copied().unwrap_or(max_health)
        });
        let dr = target.actor_values.get(&av::DAMAGE_RESISTANCE).copied().unwrap_or(0.0);
        let applied = fo3_combat::damage::apply_damage_resistance(raw_damage, dr, &self.settings);
        let next = (cur - applied).max(0.0);
        state.health = Some(next);
        target.actor_values.insert(av::HEALTH, next);
        if max_health > 0.0 {
            target.health_percentage = (next / max_health).clamp(0.0, 1.0);
        }
        if next <= 0.0 {
            target.is_dead = true;
        }
        applied
    }

    /// プレイヤーの武器を装備する (所持 + 武器レコード実在が条件)。
    // 装備 UI (Pip-Boy) の接続は後続スライス。それまでは API と
    // テストからのみ使う。
    #[allow(dead_code)]
    pub fn equip_player_weapon(
        &mut self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
        form_id: FormId,
    ) -> bool {
        self.player_equipment.equip_weapon(inventory, master, form_id)
    }

    /// プレイヤーの装備を外す (素手に戻る)。
    #[allow(dead_code)]
    pub fn unequip_player_weapon(&mut self) {
        self.player_equipment.unequip_weapon();
    }

    /// プレイヤーの装備中武器 FormID (未装備は None)。
    #[allow(dead_code)]
    pub fn equipped_player_weapon(&self) -> Option<FormId> {
        self.player_equipment.equipped_weapon()
    }

    /// 装備武器の解決入力。未装備・喪失時は None (素手解決になる)。
    pub fn player_weapon_attack(
        &self,
        inventory: &PlayerInventory,
        master: &EsmMasterContext,
    ) -> Option<WeaponAttack> {
        self.player_equipment.weapon_attack(inventory, master)
    }

    /// 配置参照に対する蓄積状態を取得する (無ければ初期状態を登録)。
    pub fn actor_state_mut(&mut self, ref_id: u32) -> &mut ActorCombatState {
        self.actors.entry(ref_id).or_default()
    }

    /// 1 回の攻撃を解決し、対象 subject と蓄積状態へ反映する。
    ///
    /// `attacker` は攻撃者の AV 読み取り面 (プレイヤーは
    /// [`VmActorValues`]、NPC は [`SubjectActorValues`])。`weapon` は
    /// 装備武器の解決入力で、None は素手攻撃そのもの。
    /// 戻り値はモデルの解決結果 (最終ダメージ・クリティカル・部位)。
    pub fn attack_actor(
        &mut self,
        ref_id: u32,
        attacker: Option<&dyn ActorValues>,
        weapon: Option<&WeaponAttack>,
        target: &mut ConditionSubject,
        target_is_player: bool,
        part: Option<&BodyPartTarget>,
    ) -> HitResolution {
        let state = self.actors.entry(ref_id).or_default();
        let max_health = target
            .base_actor_values
            .get(&av::HEALTH)
            .copied()
            .unwrap_or(0.0);
        let current_health = state.health.unwrap_or_else(|| {
            target
                .actor_values
                .get(&av::HEALTH)
                .copied()
                .unwrap_or(max_health)
        });
        let target_state = HitTargetState {
            damage_resistance: target
                .actor_values
                .get(&av::DAMAGE_RESISTANCE)
                .copied()
                .unwrap_or(0.0),
            max_health,
            limb_damage_taken: part.map(|p| state.limb_damage_taken(p)).unwrap_or(0.0),
            is_player: target_is_player,
        };
        let input = PaperDamageInput {
            attacker,
            weapon,
            // シーム: 難易度倍率は未接続のため中立値 (モジュール冒頭参照)。
            external_mult: 1.0,
            skip_effect: false,
            // シーム: 素手コンディション係数ペアは同定先未確定のため 0.0。
            unarmed_cond_base: 0.0,
            unarmed_cond_mult: 0.0,
            // シーム: double 定数群は fo3_combat のシーム既定値を引き継ぐ。
            bonus_add: 0.0,
            skill_scale: 0.01,
            default_skill: 0.0,
            final_scale_value: 1.0,
            final_scale_blocked: false,
        };
        let resolution = fo3_combat::resolve_hit(
            &input,
            part,
            &target_state,
            &self.settings,
            &mut self.rng,
        );
        // 反映: 部位蓄積 → 体力減算 → 割合・死亡フラグの更新。
        if let Some(p) = part {
            *state.limb_damage.entry(p.actor_value).or_insert(0.0) +=
                resolution.limb_damage;
        }
        let new_health = (current_health - resolution.damage).max(0.0);
        state.health = Some(new_health);
        target.actor_values.insert(av::HEALTH, new_health);
        if max_health > 0.0 {
            target.health_percentage = (new_health / max_health).clamp(0.0, 1.0);
        }
        if new_health <= 0.0 {
            target.is_dead = true;
        }
        resolution
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_combat::AvSet;
    use fo3_esm::records::equipment::{WeapCrdt, WeapDnam};
    use fo3_esm::records::WeapRecord;
    use fo3_esm::FormId;

    /// 体力 100・DR 0 の対象 subject を構築する。
    fn target_subject() -> ConditionSubject {
        let mut subject = ConditionSubject::default();
        subject.base_actor_values.insert(av::HEALTH, 100.0);
        subject.permanent_actor_values.insert(av::HEALTH, 100.0);
        subject.actor_values.insert(av::HEALTH, 100.0);
        subject.health_percentage = 1.0;
        subject
    }

    /// 基礎ダメージ指定の銃器レコード (DNAM 種別 3 = 片手銃)。
    fn gun_record(damage: u16) -> WeapRecord {
        WeapRecord {
            form_id: FormId(0x0001_0002),
            editor_id: Some("TestGun".to_string()),
            weapon_type: 3,
            speed: 1.0,
            health: 100,
            weight: 1.0,
            damage,
            dnam: Some(WeapDnam { animation_type: 3, ..Default::default() }),
            ..Default::default()
        }
    }

    #[test]
    fn gun_hit_flows_through_model_and_reduces_health() {
        // 静的デフォルト: fDamageWeaponMult=1.0, fDamageSkillBase=0.2,
        // fDamageSkillMult=1.8。基礎 10・スキル 50・満コンディションでは
        // 紙面 = 10 * (50*0.01*1.8 + 0.2) = 11.0、DR 0 でそのまま適用。
        let mut resolver = CombatResolver::with_settings(CombatSettings::with_static_defaults());
        let attacker = AvSet::new()
            .set(av::SKILL_SMALL_GUNS, 50.0)
            .set(av::CRIT_CHANCE, 0.0);
        let weapon = WeaponAttack::from_record(&gun_record(10), 1.0, None, None);
        let mut target = target_subject();
        let res = resolver.attack_actor(
            0xAAAA,
            Some(&attacker),
            Some(&weapon),
            &mut target,
            false,
            None,
        );
        assert!((res.damage - 11.0).abs() < 1e-4, "damage={}", res.damage);
        assert!(!res.critical);
        assert_eq!(target.actor_values[&av::HEALTH], 89.0);
        assert!((target.health_percentage - 0.89).abs() < 1e-6);
        assert!(!target.is_dead);
        // 2 発目は蓄積済み体力から引かれる。
        let res2 = resolver.attack_actor(
            0xAAAA,
            Some(&attacker),
            Some(&weapon),
            &mut target_subject(),
            false,
            None,
        );
        assert!((res2.damage - 11.0).abs() < 1e-4);
        let state = resolver.actor_state_mut(0xAAAA);
        assert_eq!(state.health, Some(78.0));
    }

    #[test]
    fn limb_damage_accumulates_and_cripples() {
        // 部位プール = 最大体力 100 * 体力割合 10% = 10。
        // 基礎 10 の銃器 (紙面 11.0) の部位ダメージで 1 発で超過する。
        let mut resolver = CombatResolver::with_settings(CombatSettings::with_static_defaults());
        let attacker = AvSet::new()
            .set(av::SKILL_SMALL_GUNS, 50.0)
            .set(av::CRIT_CHANCE, 0.0);
        let weapon = WeaponAttack::from_record(&gun_record(10), 1.0, None, None);
        let part = BodyPartTarget {
            damage_multiplier: 1.0,
            health_percent: 10,
            to_hit_chance: 0,
            actor_value: 27,
            explodable_chance: 0,
        };
        let mut target = target_subject();
        let res = resolver.attack_actor(
            0xBBBB,
            Some(&attacker),
            Some(&weapon),
            &mut target,
            false,
            Some(&part),
        );
        assert!(res.crippled_now, "limb_damage={}", res.limb_damage);
        let state = resolver.actor_state_mut(0xBBBB);
        assert_eq!(state.limb_damage_taken(&part), res.limb_damage);
    }

    #[test]
    fn lethal_hit_marks_target_dead() {
        let mut resolver = CombatResolver::with_settings(CombatSettings::with_static_defaults());
        let attacker = AvSet::new()
            .set(av::SKILL_SMALL_GUNS, 50.0)
            .set(av::CRIT_CHANCE, 0.0);
        let weapon = WeaponAttack::from_record(&gun_record(10), 1.0, None, None);
        let mut target = target_subject();
        target.base_actor_values.insert(av::HEALTH, 5.0);
        target.actor_values.insert(av::HEALTH, 5.0);
        let _ = resolver.attack_actor(
            0xCCCC,
            Some(&attacker),
            Some(&weapon),
            &mut target,
            false,
            None,
        );
        assert!(target.is_dead);
        assert_eq!(target.actor_values[&av::HEALTH], 0.0);
        assert_eq!(target.health_percentage, 0.0);
    }

    #[test]
    fn unarmed_ownerless_hit_uses_rating_one() {
        // 武器なし・owner 無し: base = rating 1.0 * fDamageWeaponMult 1.0。
        let mut resolver = CombatResolver::with_settings(CombatSettings::with_static_defaults());
        let mut target = target_subject();
        let res = resolver.attack_actor(0xDDDD, None, None, &mut target, false, None);
        assert!((res.damage - 1.0).abs() < 1e-4, "damage={}", res.damage);
        assert_eq!(target.actor_values[&av::HEALTH], 99.0);
    }
}
