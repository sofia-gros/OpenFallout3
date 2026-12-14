//! # NPC の攻撃発火 (NPC → プレイヤー)
//!
//! 敵対 NPC の 1 射撃を、プレイヤーの銃撃と同じ仕組み
//! (`combat::gunshot`: 拡散ロール → アクター円柱との交差) で解決し、
//! ダメージは既存の [`CombatResolver::attack_actor`]
//! (fo3_combat の `resolve_hit`、`target_is_player = true`) へ通す。
//! 対象 (プレイヤー) の体力は解決器の蓄積状態 (キー = PlayerRef) で
//! 持ち回るため、連続した被弾が正しく積み上がる。
//!
//! 根拠 (全て実データ・既存モデル):
//! - 敵対判定: FACT の XNAM 戦闘反応 (`EsmMasterContext::
//!   actor_combat_reaction`、Enemy = `fo3_esm::faction::REACTION_ENEMY`)
//!   と AIDT の攻撃性 (0: Unaggressive は戦闘を開始しない。
//!   `CreatureAiData::aggression` の値域定義どおり)。
//! - プレイヤーの所属ファクション: EDID が `PlayerFaction` の FACT を
//!   マスターから引く (FormID の直書きはしない)。
//! - 武器と発射体: `equipment` の NPC 装備規則 (所持順で最初に解決
//!   できる武器) と同じ経路で WEAP / PROJ を解決する。
//! - 発射原点と照準点の高さ: アクターの目線高さとして
//!   `camera::F_1ST_PERSON_CAMERA_HEIGHT` (Camera1st ノード高さ 118.0、
//!   camera.rs の実定数) を使う。
//! - 射程: PROJ レコードの `range` (プレイヤー側と同じ規則。
//!   射程を超えた発射体は消滅する)。
//!
//! シーム (捏造ではなく明示する):
//! - `S-npc-detection`: 検知 (視覚・聴覚・プレイヤーの隠密との相互
//!   作用) と発射間隔 (攻撃タイミング) は本スライスの対象外。
//!   呼び出し側が「攻撃してよいタイミング」で 1 発ずつ呼ぶ前提で、
//!   間隔の規則は原典の武器速度・アニメーション接続時に決める。
//! - `S-npc-melee`: 装備武器が銃でない NPC は対象外 (`NoGun`)。
//!   近接の到達範囲規則がランタイムにまだ無いため。
//! - `S-npc-frenzied`: 攻撃性 3 (Frenzied) の無差別攻撃は未モデル化。
//!   本スライスは敵対対象への攻撃のみを扱う。
//! - `S-npc-posture`: NPC の姿勢入力 (しゃがみ・移動) はビューアに
//!   保持場所が無いため `Posture::default()` (立位・静止)。
//!   プレイヤー側の姿勢シームと同種。
//! - `S-npc-player-av`: プレイヤー subject の基礎値・永続値は、
//!   ビューアにプレイヤー基礎 AV の別ストアが無いため、VM の現在値
//!   ストア (`actor_values_by_index`、キー 0x14) から同値で種付けする。
//! - `S-npc-player-factions`: プレイヤーの所属は `PlayerFaction` のみ。
//!   スクリプトで付与される所属はビューアに保持場所が無い。
//! - 部位決定はプレイヤー側と同じ `S-gunhit-part` (part=None)。

use std::collections::HashMap;

use glam::Vec3;

use fo3_combat::{ActorValues, HitResolution, Posture, WeaponAttack};
use fo3_esm::faction::REACTION_ENEMY;
use fo3_esm::records::ProjectileData;
use fo3_esm::{EsmMasterContext, FormId};
use fo3_script::conditions::ConditionSubject;

use crate::camera::F_1ST_PERSON_CAMERA_HEIGHT;
use crate::interact::InteractableObject;

use super::equipment;
use super::gunshot::ray_actor_hit;
use super::{CombatResolver, SubjectActorValues};

/// プレイヤー参照 (PlayerRef) の FormID。VM の AV ストアのキーで、
/// `action::attack` の `PLAYER_FORM_ID` と同じ実機定数。
pub const PLAYER_REF_ID: u32 = 0x0000_0014;

/// プレイヤーの所属ファクションを EDID から解決する
/// (シーム `S-npc-player-factions`)。該当 FACT が無ければ空。
pub fn player_faction_ids(master: &EsmMasterContext) -> Vec<FormId> {
    master
        .faction_map
        .values()
        .filter(|f| f.edid == "PlayerFaction")
        .map(|f| f.form_id)
        .collect()
}

/// ベースレコードの AIDT 攻撃性。NPC_ / CREA のどちらにも無ければ
/// None (不明な場合は戦闘を開始しない側に倒す)。
fn base_aggression(master: &EsmMasterContext, base_id: FormId) -> Option<u8> {
    if let Some(npc) = master.npc_map.get(&base_id) {
        return npc.ai_data.map(|d| d.aggression);
    }
    if let Some(creature) = master.creature_map.get(&base_id) {
        return creature.ai_data.map(|d| d.aggression);
    }
    None
}

/// NPC / クリーチャーがプレイヤーへ敵対し、戦闘を開始するか。
///
/// 条件は実データの 2 つの積: (1) AIDT 攻撃性が 1 以上
/// (Aggressive / Very Aggressive / Frenzied。0 = Unaggressive は
/// 敵対ファクションでも攻撃しない)、(2) 所属ファクション集合から
/// プレイヤーの所属への戦闘反応が Enemy。
pub fn is_hostile_to_player(master: &EsmMasterContext, base_id: FormId) -> bool {
    match base_aggression(master, base_id) {
        Some(a) if a >= 1 => {}
        _ => return false,
    }
    let player_factions = player_faction_ids(master);
    if player_factions.is_empty() {
        return false;
    }
    let subject = fo3_engine::actor_state::subject_for_base(master, base_id);
    if subject.factions.is_empty() {
        return false;
    }
    let npc_factions: Vec<FormId> = subject.factions.keys().copied().collect();
    master.actor_combat_reaction(&npc_factions, &player_factions) == REACTION_ENEMY
}

/// NPC の装備武器が銃 (DNAM 種別 3..=9) で発射体が解決できる場合に、
/// 解決入力と発射体データを返す。装備武器の選択は `equipment` の
/// NPC 規則 (所持順で最初に武器へ解決できるもの) と同一で、
/// それが銃でなければ None (シーム `S-npc-melee`)。
fn npc_gun(master: &EsmMasterContext, base_id: FormId) -> Option<(WeaponAttack, ProjectileData)> {
    let npc = master.npc_map.get(&base_id)?;
    for entry in &npc.inventory {
        if let Some(attack) = equipment::weapon_attack_by_id(master, entry.item) {
            if !(3..=9).contains(&attack.weapon_type) {
                return None;
            }
            let proj = equipment::weapon_projectile_by_id(master, entry.item)?;
            return Some((attack, proj));
        }
    }
    None
}

/// VM のプレイヤー AV ストアから対象 subject を構築する
/// (シーム `S-npc-player-av`)。
fn player_target_subject(player_avs: Option<&HashMap<u16, f64>>) -> ConditionSubject {
    let mut subject = ConditionSubject {
        ref_id: Some(FormId(PLAYER_REF_ID)),
        ..Default::default()
    };
    if let Some(map) = player_avs {
        for (k, v) in map {
            let idx = *k as u32;
            let val = *v as f32;
            subject.base_actor_values.insert(idx, val);
            subject.permanent_actor_values.insert(idx, val);
            subject.actor_values.insert(idx, val);
        }
        if let Some(health_idx) = fo3_esm::actor_values::av_index_of("Health") {
            let cur = subject.actor_values.get(&health_idx).copied().unwrap_or(0.0);
            let base = subject
                .base_actor_values
                .get(&health_idx)
                .copied()
                .unwrap_or(0.0);
            if base > 0.0 {
                subject.health_percentage = (cur / base).clamp(0.0, 1.0);
            }
        }
    }
    subject
}

/// NPC の 1 射撃の結果。
#[derive(Clone, Debug)]
pub enum NpcAttackOutcome {
    /// 敵対条件 (ファクション反応・攻撃性) を満たさない。
    NotHostile,
    /// 攻撃側が既に死亡している (解決器の蓄積状態で体力 0)。
    AttackerDead,
    /// 銃が解決できない (武器なし・近接のみ・発射体なし)。
    NoGun,
    /// プレイヤーが発射体の射程外。
    OutOfRange,
    /// レイがプレイヤー円柱へ届く前に遮蔽へ当たった。
    Blocked { wall_distance: f32 },
    /// 拡散後のレイがプレイヤー円柱を外した。
    Missed { spread_deg: f32 },
    /// 命中し、解決結果がプレイヤーへ反映された。
    Hit {
        resolution: HitResolution,
        distance: f32,
        player_dead: bool,
    },
}

impl CombatResolver {
    /// 敵対 NPC の 1 射撃をプレイヤーへ解決する。
    ///
    /// `npc_pos` は NPC の足元位置、`player` はプレイヤーの
    /// アクター円柱 (プレイヤー側の命中判定と同じ表現)。
    /// `wall_ray` は発射原点・方向・最大距離を受けて遮蔽までの
    /// 距離を返す呼び出し側の物理レイキャストで、拡散ロール後の
    /// 実際の方向で評価される (プレイヤー側の
    /// `cast_ray_interaction` と同じ経路を呼び出し側が渡す)。
    /// `player_avs` は VM のプレイヤー AV ストア
    /// (`actor_values_by_index` の 0x14 エントリ)。
    #[allow(clippy::too_many_arguments)]
    pub fn npc_attack_player(
        &mut self,
        master: &EsmMasterContext,
        npc_ref_id: u32,
        npc_base_id: FormId,
        npc_pos: Vec3,
        player: &InteractableObject,
        wall_ray: &dyn Fn(Vec3, Vec3, f32) -> Option<f32>,
        player_avs: Option<&HashMap<u16, f64>>,
    ) -> NpcAttackOutcome {
        if matches!(
            self.actors.get(&npc_ref_id).and_then(|s| s.health),
            Some(h) if h <= 0.0
        ) {
            return NpcAttackOutcome::AttackerDead;
        }
        if !is_hostile_to_player(master, npc_base_id) {
            return NpcAttackOutcome::NotHostile;
        }
        let (weapon, proj) = match npc_gun(master, npc_base_id) {
            Some(g) => g,
            None => return NpcAttackOutcome::NoGun,
        };
        if npc_pos.distance(player.position) > proj.range {
            return NpcAttackOutcome::OutOfRange;
        }

        let npc_subject = fo3_engine::actor_state::subject_for_base(master, npc_base_id);
        let attacker = SubjectActorValues(&npc_subject);
        // シーム S-npc-posture: 姿勢は既定 (立位・静止)。
        let spread = self.spread_deg(&weapon, &attacker, &Posture::default());
        // シーム: 発射原点と照準点の高さは Camera1st ノード高さで代用。
        let origin = npc_pos + Vec3::new(0.0, 0.0, F_1ST_PERSON_CAMERA_HEIGHT);
        let aim_point =
            player.position + Vec3::new(0.0, 0.0, F_1ST_PERSON_CAMERA_HEIGHT);
        let aim = (aim_point - origin).normalize_or_zero();
        let dir = self.roll_shot_direction(aim, spread);

        let hit = match ray_actor_hit(origin, dir, player, proj.range) {
            Some(h) => h,
            None => return NpcAttackOutcome::Missed { spread_deg: spread },
        };
        if let Some(wall) = wall_ray(origin, dir, proj.range) {
            if wall < hit.distance {
                return NpcAttackOutcome::Blocked {
                    wall_distance: wall,
                };
            }
        }

        let mut target = player_target_subject(player_avs);
        let resolution = self.attack_actor(
            PLAYER_REF_ID,
            Some(&attacker as &dyn ActorValues),
            Some(&weapon),
            &mut target,
            true,
            // シーム S-gunhit-part: 部位は未供給 (プレイヤー側と同じ)。
            None,
        );
        NpcAttackOutcome::Hit {
            resolution,
            distance: hit.distance,
            player_dead: target.is_dead,
        }
    }
}

#[cfg(test)]
mod tests;
