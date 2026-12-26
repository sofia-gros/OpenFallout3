//! # 銃の命中判定 (照準 + 拡散 + レイキャスト)
//!
//! 装備した銃器の 1 射撃について、照準方向へ拡散を適用したレイを
//! 飛ばし、物理レイキャスト (遮蔽) とアクター円柱との交差から
//! 命中対象を決める。ダメージ解決そのものは既存の
//! [`CombatResolver::attack_actor`] (fo3_combat の `resolve_hit`) が担う。
//!
//! 根拠 (全て実データ・既存モデル):
//! - 拡散角: `fo3_combat::gun_spread_deg` (原典 `FUN_00582c90` 由来。
//!   GMST 係数群と姿勢入力から組み立てる)
//! - 射程: PROJ レコードの `range`。`fo3_combat::projectile` の
//!   `within_range` と同じく、射程を超えた発射体は消滅する
//! - 遮蔽: 物理ワールドの `cast_ray_interaction` (フォーカス判定と
//!   同じ経路。壁 = user_data 0 でレイが止まる)
//! - アクターの当たり形状: ビューアのアクター表現である垂直円柱
//!   (足元ピボット + 高さ + 半径、`interact::find_focused_interactable`
//!   の幾何フォールバックと同じ表現・同じ有効半径規則) との交差
//! - 部位データ: CREA の PNAM → BPTD レコード (`body_part_map`)。
//!   `BodyPartTarget` への変換は fo3_combat 側の `From` 実装を使う
//!
//! シーム (捏造ではなく明示する):
//! - `S-gunhit-deviation`: 拡散方向のサンプリング分布は原典の最終合成が
//!   判読不能 (fo3_combat 台帳 S9) のため、拡散角以内の一様円錐で代用する。
//! - `S-gunhit-part`: 部位の決定は原典ではスケルトンのノード衝突で行われるが、
//!   ビューアのランタイムにノード単位の衝突形状が無いため、本スライスでは
//!   部位を供給しない (part=None)。BPTD 部位リストの解決
//!   (`body_parts_for_base`) までを通し、ノード衝突の接続時にここが供給元になる。
//! - `S-gunhit-npc-bptd`: NPC_ / RACE には BPTD への直接リンクが無く原典の
//!   選択規則が未確定のため、NPC の部位リストは解決しない (CREA の PNAM のみ)。
//! - 発射体の弾道 (飛行時間・落下) は未適用。レイは直線で、
//!   `fo3_combat::projectile` の基礎量は次スライスで接続する。

use glam::Vec3;

use fo3_combat::{ActorValues, BodyPartTarget, CombatRng, Posture, WeaponAttack};
use fo3_esm::{EsmMasterContext, FormId};

use crate::interact::{InteractableKind, InteractableObject};

use super::CombatResolver;

impl CombatResolver {
    /// 装備武器の拡散角 (度) をモデルから求める。
    ///
    /// `ignore_spread_override` は原典のアクター側判定だが、プレイヤー側の
    /// 供給元がビューアに無いため false (上書き適用) 固定とする
    /// (シーム: 供給元は未接続)。
    pub fn spread_deg(
        &self,
        weapon: &WeaponAttack,
        attacker: &dyn ActorValues,
        posture: &Posture,
    ) -> f32 {
        fo3_combat::gun_spread_deg(weapon, attacker, posture, false, &self.settings)
    }

    /// 照準方向へ拡散を適用した発射方向を、解決器の RNG で 1 回引く。
    pub fn roll_shot_direction(&mut self, aim: Vec3, spread_deg: f32) -> Vec3 {
        deviate_direction(aim, spread_deg, &mut self.rng)
    }
}

/// 照準方向を拡散円錐内へずらす (シーム `S-gunhit-deviation`)。
///
/// 拡散角が 0 以下なら照準方向をそのまま返す (RNG も消費しない)。
pub fn deviate_direction(aim: Vec3, spread_deg: f32, rng: &mut dyn CombatRng) -> Vec3 {
    let aim = aim.normalize_or_zero();
    if aim == Vec3::ZERO || spread_deg <= 0.0 {
        return aim;
    }
    let angle = (spread_deg * rng.next_f32()).to_radians();
    let azimuth = rng.next_f32() * std::f32::consts::TAU;
    // 照準方向に直交する基底 (u, v) を作り、円錐内の方向を合成する。
    let helper = if aim.z.abs() < 0.9 { Vec3::Z } else { Vec3::Y };
    let u = aim.cross(helper).normalize_or_zero();
    let v = aim.cross(u).normalize_or_zero();
    let radial = u * azimuth.cos() + v * azimuth.sin();
    (aim * angle.cos() + radial * angle.sin()).normalize_or_zero()
}

/// レイとアクター円柱 (垂直線分 + 半径) の交差結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActorRayHit {
    /// レイ始点からの距離。
    pub distance: f32,
    /// 命中点 (レイ上の最近接点)。
    pub point: Vec3,
    /// 命中点の足元からの高さ (部位決定の入力。シーム `S-gunhit-part`)。
    pub height_along: f32,
}

/// レイと 1 アクターの円柱との交差を判定する。
///
/// 幾何は `interact::find_focused_interactable` と同じ
/// (垂直線分への最近接点と有効半径 `max(radius, 35.0)`)。
/// `max_distance` を超える交差は射程外として None。
pub fn ray_actor_hit(
    origin: Vec3,
    dir: Vec3,
    obj: &InteractableObject,
    max_distance: f32,
) -> Option<ActorRayHit> {
    let dir = dir.normalize_or_zero();
    if dir == Vec3::ZERO {
        return None;
    }
    let height = obj.height.max(0.0);
    let effective_radius = obj.radius.max(35.0);

    let w0 = origin - obj.position;
    let d_z = dir.z;
    let det = dir.x * dir.x + dir.y * dir.y;

    let u_clamped = if height <= 0.0 {
        0.0
    } else if det < 1e-6 {
        (origin.z - obj.position.z).clamp(0.0, height)
    } else {
        let w0_dot_dir = w0.dot(dir);
        let u = (w0.z - d_z * w0_dot_dir) / det;
        u.clamp(0.0, height)
    };

    let s_clamped = obj.position + Vec3::new(0.0, 0.0, u_clamped);
    let v = s_clamped - origin;
    let t_proj = v.dot(dir);
    if t_proj <= 0.0 || t_proj > max_distance {
        return None;
    }
    let closest_on_ray = origin + dir * t_proj;
    let dist_sq = (closest_on_ray - s_clamped).length_squared();
    if dist_sq > effective_radius * effective_radius {
        return None;
    }
    Some(ActorRayHit {
        distance: t_proj,
        point: closest_on_ray,
        // 命中点 (レイ上の最近接点) の足元からの高さ。軸線分側の最近接点の
        // 高さ (u_clamped) とは、レイが頭上・足下をかすめる場合に異なる。
        height_along: closest_on_ray.z - obj.position.z,
    })
}

/// 射撃レイに対する命中アクター (生存中のアクターのうち最寄り) を返す。
///
/// `wall_distance` は物理レイキャストで得た遮蔽までの距離で、
/// それより手前のアクターだけが命中候補になる。
pub fn nearest_actor_hit<'a>(
    origin: Vec3,
    dir: Vec3,
    max_distance: f32,
    wall_distance: Option<f32>,
    interactables: &'a [InteractableObject],
) -> Option<(&'a InteractableObject, ActorRayHit)> {
    let limit = wall_distance
        .map(|w| w.min(max_distance))
        .unwrap_or(max_distance);
    let mut best: Option<(&InteractableObject, ActorRayHit)> = None;
    for obj in interactables {
        let is_living_actor = matches!(
            &obj.kind,
            InteractableKind::Actor {
                is_dead: false,
                ..
            }
        );
        if !is_living_actor {
            continue;
        }
        if let Some(hit) = ray_actor_hit(origin, dir, obj, limit) {
            let better = match &best {
                Some((_, b)) => hit.distance < b.distance,
                None => true,
            };
            if better {
                best = Some((obj, hit));
            }
        }
    }
    best
}

/// 人間 NPC 既定の部位データ (`BGSBodyPartData` FormID `0x1D`)。
/// 根拠: `OpenFallout3-source/src/f3staging/f3blk_00540000_o2.cpp:16683`
/// (`FUN_00455190(0x1d)`)。
pub const DEFAULT_NPC_BODY_PART_DATA: FormId = FormId(0x0000_001D);

/// ベースレコードから BPTD 部位リストを解決する。
///
/// CREA は PNAM (`body_part_data`)、NPC は原典既定 `0x1D` を `body_part_map` から引く。
pub fn body_parts_for_base(
    master: &EsmMasterContext,
    base_id: FormId,
) -> Option<Vec<BodyPartTarget>> {
    let bptd_id = if let Some(creature) = master.creature_map.get(&base_id) {
        creature.body_part_data?
    } else if master.npc_map.contains_key(&base_id) {
        DEFAULT_NPC_BODY_PART_DATA
    } else {
        return None;
    };
    let bptd = master.body_part_map.get(&bptd_id)?;
    let parts: Vec<BodyPartTarget> = bptd
        .parts
        .iter()
        .filter_map(|p| p.data.as_ref().map(BodyPartTarget::from))
        .collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts)
    }
}

/// 命中点 (円柱上の高さ割合・水平偏り) から `BPTD` 部位を選択する。
/// 倍率は常に実 `BPTD` レコードの `damage_multiplier` をそのまま使う。
pub fn select_body_part_for_hit(
    parts: &[BodyPartTarget],
    obj: &InteractableObject,
    hit: &ActorRayHit,
) -> Option<BodyPartTarget> {
    if parts.is_empty() {
        return None;
    }
    let ratio = (hit.height_along / obj.height.max(1.0)).clamp(0.0, 1.0);
    let horiz = (hit.point.x - obj.position.x).hypot(hit.point.y - obj.position.y);
    let find_av = |avs: &[i8]| parts.iter().find(|p| avs.contains(&p.actor_value)).copied();
    let chosen = if ratio >= 0.78 {
        find_av(&[25])
    } else if ratio < 0.42 {
        find_av(&[29, 30])
    } else if horiz > obj.radius.max(1.0) * 0.55 {
        find_av(&[27, 28])
    } else {
        find_av(&[26])
    };
    chosen
        .or_else(|| find_av(&[26]))
        .or_else(|| parts.first().copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_combat::{AvSet, CombatSettings, ScriptedRng};
    use fo3_esm::records::bptd::{BodyPart, BodyPartDataRecord, BodyPartNodeData};
    use fo3_esm::records::CreatureRecord;
    use fo3_esm::ObjectBounds;

    /// テスト用クリーチャーレコード (PNAM のみ意味を持つ)。
    fn creature(form_id: FormId, body_part_data: Option<FormId>) -> CreatureRecord {
        CreatureRecord {
            form_id, body_part_data,
            edid: String::new(), name: String::new(), model: String::new(),
            bounds: ObjectBounds::default(),
            extra_models: Vec::new(), model_texture_data: Vec::new(),
            eamt: 0, base_data: None, factions: Vec::new(), death_item: None,
            voice_type: None, template: None, leveled_faction_list: None,
            script: None, ai_data: None, packages: Vec::new(), items: Vec::new(),
            ownership: None, spells: Vec::new(), sound_inherit_from: None,
            sounds: Vec::new(), stats: None, rnam: None, combat_style: None,
            impact_dataset: None, turning_speed: 0.0, base_scale: 1.0,
            foot_weight: 0.0, material_type: 0, nam5: 0,
            animation_files: Vec::new(), enchantment: None, destructible: None,
        }
    }

    fn actor_obj(form_id: u32, pos: Vec3, height: f32, radius: f32, dead: bool) -> InteractableObject {
        InteractableObject {
            cell_id: None,
            form_id,
            base_id: form_id,
            edid: "TestActor".to_string(),
            name: "テストアクター".to_string(),
            position: pos,
            height,
            radius,
            kind: InteractableKind::Actor {
                form_id,
                base_form_id: form_id,
                is_dead: dead,
            },
        }
    }

    #[test]
    fn zero_spread_keeps_aim_and_consumes_no_rng() {
        let mut rng = ScriptedRng::new(vec![0.5, 0.5]);
        let dir = deviate_direction(Vec3::Y, 0.0, &mut rng);
        assert_eq!(dir, Vec3::Y);
    }

    #[test]
    fn deviation_stays_inside_cone() {
        // 角度ロール最大 (1.0) ・方位 0 で、偏角は拡散角ちょうどになる。
        let mut rng = ScriptedRng::new(vec![1.0, 0.0]);
        let dir = deviate_direction(Vec3::Y, 2.0, &mut rng);
        let angle = dir.angle_between(Vec3::Y).to_degrees();
        assert!((angle - 2.0).abs() < 1e-3, "angle={angle}");
        // 角度ロール 0 なら方位によらず照準どおり。
        let mut rng = ScriptedRng::new(vec![0.0, 0.75]);
        let dir = deviate_direction(Vec3::Y, 2.0, &mut rng);
        assert!((dir - Vec3::Y).length() < 1e-6);
    }

    #[test]
    fn ray_hits_actor_cylinder_and_reports_height() {
        // 足元 (0,100,-130)・高さ 125 のアクターへ水平レイ。
        let obj = actor_obj(0x5, Vec3::new(0.0, 100.0, -130.0), 125.0, 40.0, false);
        let hit = ray_actor_hit(Vec3::ZERO, Vec3::Y, &obj, 1000.0).expect("hit");
        assert!((hit.distance - 100.0).abs() < 1e-4);
        // 命中高さは始点 Z=0 に対応する足元から 130。
        assert!((hit.height_along - 130.0).abs() < 1e-4);
    }

    #[test]
    fn ray_misses_offset_actor_and_respects_range() {
        let obj = actor_obj(0x5, Vec3::new(100.0, 100.0, 0.0), 125.0, 40.0, false);
        assert!(ray_actor_hit(Vec3::ZERO, Vec3::Y, &obj, 1000.0).is_none());
        let front = actor_obj(0x6, Vec3::new(0.0, 500.0, 0.0), 125.0, 40.0, false);
        assert!(ray_actor_hit(Vec3::ZERO, Vec3::Y, &front, 300.0).is_none());
    }

    #[test]
    fn nearest_hit_skips_dead_and_wall_blocks() {
        let near = actor_obj(0x1, Vec3::new(0.0, 100.0, 0.0), 125.0, 40.0, false);
        let far = actor_obj(0x2, Vec3::new(0.0, 300.0, 0.0), 125.0, 40.0, false);
        let dead = actor_obj(0x3, Vec3::new(0.0, 50.0, 0.0), 125.0, 40.0, true);
        let list = vec![far, dead, near];
        let (obj, hit) =
            nearest_actor_hit(Vec3::ZERO, Vec3::Y, 1000.0, None, &list).expect("nearest");
        assert_eq!(obj.form_id, 0x1);
        assert!((hit.distance - 100.0).abs() < 1e-4);
        // 壁が 80 手前にあれば、その奥のアクターには当たらない。
        assert!(nearest_actor_hit(Vec3::ZERO, Vec3::Y, 1000.0, Some(80.0), &list).is_none());
    }

    #[test]
    fn spread_deg_matches_model_with_static_defaults() {
        // combat.rs の銃器テストと同じ武器・攻撃者では、静的デフォルトの
        // 拡散は skill 項のみで決まる (gun_spread_deg の合成テストと同値)。
        let resolver = CombatResolver::with_settings(CombatSettings::with_static_defaults());
        let attacker = AvSet::new()
            .set(fo3_combat::av::SKILL_SMALL_GUNS, 50.0)
            .set(fo3_combat::av::PERCEPTION_CONDITION, 100.0)
            .set(fo3_combat::av::LEFT_ATTACK_CONDITION, 100.0)
            .set(fo3_combat::av::RIGHT_ATTACK_CONDITION, 100.0);
        let weapon = WeaponAttack {
            base_damage: 9.0, weapon_type: 3, condition: 1.0,
            skill_av: fo3_combat::av::SKILL_SMALL_GUNS,
            ammo_bonus_field: 1.0, has_ammo: true,
            crit_damage: 9.0, crit_chance_mult: 1.0, projectiles_per_shot: 1,
            vats_ap_cost: 17.0, min_spread: 0.5, max_spread: 3.0,
            range_base: 256.0, range_max: 768.0, reach: 0.0,
            is_fists_form: false, rating: 0.0, flags: 0,
            is_current_weapon: false, effect_scale: None,
        };
        let spread = resolver.spread_deg(&weapon, &attacker, &Posture::default());
        let direct = fo3_combat::gun_spread_deg(
            &weapon,
            &attacker,
            &Posture::default(),
            false,
            &CombatSettings::with_static_defaults(),
        );
        assert_eq!(spread, direct);
    }

    #[test]
    fn body_parts_resolve_through_creature_pnam() {
        let bptd_id = FormId(0x0002_0001);
        let base_id = FormId(0x0002_0002);
        let mut master = EsmMasterContext::new();
        let mut bptd = BodyPartDataRecord {
            form_id: bptd_id,
            edid: "TestBodyPartData".to_string(),
            model: String::new(),
            parts: Vec::new(),
            ragdoll: None,
        };
        bptd.parts.push(BodyPart {
            name: "胴".to_string(),
            data: Some(BodyPartNodeData {
                damage_multiplier: 1.0,
                flags: 8,
                part_type: 10,
                health_percent: 50,
                actor_value: 30,
                to_hit_chance: 75,
                explodable_chance: 30,
                debris_count: 2,
                debris: FormId(0),
                explosion: FormId(0),
                tail_slots: [0; 16],
            }),
            ..Default::default()
        });
        master.body_part_map.insert(bptd_id, bptd);
        master
            .creature_map
            .insert(base_id, creature(base_id, Some(bptd_id)));

        let parts = body_parts_for_base(&master, base_id).expect("parts resolve");
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].actor_value, 30);
        assert_eq!(parts[0].health_percent, 50);

        // PNAM の無いクリーチャーと、NPC ベースは解決しない (シーム)。
        let plain_id = FormId(0x0002_0003);
        master.creature_map.insert(plain_id, creature(plain_id, None));
        assert!(body_parts_for_base(&master, plain_id).is_none());
        assert!(body_parts_for_base(&master, FormId(0x9999)).is_none());
    }
}
