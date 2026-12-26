//! # 発射体の弾道飛行・散弾・爆発解決・武器サウンド
//!
//! 根拠:
//! - `OpenFallout3-source/src/f3staging/f3blk_004a0000_o2.cpp:51070-51335` (`TESObjectWEAP::Fire`)
//! - `OpenFallout3-source/src/f3staging/f3blk_006c0000_o2.cpp:430-505` (`FUN_006c6250` 発射音)
//! - `OpenFallout3-source/src/f3staging/f3blk_007c0000_o2.cpp:45254-45336` (着弾爆発)
//! - `fo3_combat::projectile` / `fo3_combat::explosion`

use glam::Vec3;

use fo3_combat::{ActorValues, AvSet, Posture, WeaponAttack};
use fo3_esm::records::ProjectileData;
use fo3_esm::FormId;
use fo3_physics::RapierPhysicsWorld;

use crate::combat::gunshot::{body_parts_for_base, nearest_actor_hit, select_body_part_for_hit, ActorRayHit};
use crate::combat::VmActorValues;
use crate::interact::InteractableKind;
use crate::physics_backend::PhysicsBackend;
use crate::GameState;

/// プレイヤー参照 FormID (`PlayerRef`)。
const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);
/// 発射体の滞空寿命上限 (秒)。
const MAX_PROJECTILE_AGE: f32 = 15.0;
/// 発射直後の初回進行ステップ (秒)。高速弾を 1 フレーム以内に着弾させる。
const INITIAL_STEP_DT: f32 = 1.0 / 60.0;

/// 滞空中の発射体インスタンス (`PROJ` 実測 `speed` / `gravity` / `range` / `explosion` 保持)。
#[derive(Clone, Debug)]
pub struct ActiveProjectile {
    /// 現在ワールド位置。
    pub pos: Vec3,
    /// 現在速度ベクトル (units/s)。
    pub vel: Vec3,
    /// 発射起点ワールド位置。
    pub origin: Vec3,
    /// 累積飛行距離。
    pub traveled: f32,
    /// 経過秒数。
    pub age: f32,
    /// 発射武器の FormID。
    pub weapon_id: Option<FormId>,
    /// 発射時点の武器解決入力。
    pub weapon: WeaponAttack,
    /// 発射体レコードデータ (`PROJ DATA`)。
    pub proj: ProjectileData,
    /// トレーサー発生判定済みフラグ。
    pub has_tracer: bool,
    /// 発射者 FormID。
    pub shooter: FormId,
}

/// 武器・爆発の `SOUN` FormID を `vm.sound_queue` へ積む。
/// `SoundEngine` が 16 進 FormID 文字列から `master.soun_map` を逆引きして再生する。
pub(crate) fn queue_weapon_sound(game: &mut GameState, soun: Option<FormId>) {
    if let Some(id) = soun {
        if id.0 != 0 {
            game.vm.sound_queue.push(format!("0x{:08X}", id.0));
        }
    }
}

/// 銃器 1 射撃の発火処理 (発射音・反動・`num_projectiles` 散弾・ビーム即時/弾道滞空)。
#[allow(clippy::too_many_arguments)]
pub fn fire_gunshot_projectiles(
    game: &mut GameState,
    physics: &dyn PhysicsBackend,
    eye: Vec3,
    aim: Vec3,
    posture: &Posture,
    weapon_id: Option<FormId>,
    weapon: &WeaponAttack,
    proj: &ProjectileData,
) {
    let weap_rec = weapon_id.and_then(|id| game.master_context.weapon_map.get(&id).cloned());
    if let Some(rec) = &weap_rec {
        // 原典 FUN_006c6250: プレイヤー一人称は 2D 発射音 (XNAM) を優先し無ければ 3D (SNAM)。
        queue_weapon_sound(game, rec.attack_sound_2d.or(rec.attack_sound_3d));
        if let Some(dnam) = &rec.dnam {
            let rumble = dnam.rumble_right_motor().max(dnam.rumble_left_motor());
            let mut kick = (rumble * 0.025).clamp(0.0, 0.06);
            if posture.iron_sights {
                kick *= 0.7;
            }
            game.player.player_camera.apply_recoil(kick);
        }
    }

    let empty = AvSet::new();
    let spread = {
        let vm = game
            .vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .map(VmActorValues);
        let attacker: &dyn ActorValues = match &vm {
            Some(v) => v,
            None => &empty,
        };
        game.combat.spread_deg(weapon, attacker, posture)
    };

    let pellets = weap_rec
        .as_ref()
        .and_then(|r| r.dnam.as_ref())
        .map(|d| d.num_projectiles().max(1) as usize)
        .unwrap_or(1);

    let beam = fo3_combat::projectile::is_beam(proj);
    for _ in 0..pellets {
        let dir = game.combat.roll_shot_direction(aim, spread);
        if beam {
            let _ = resolve_segment(game, physics, eye, dir, proj.range, weapon_id, weapon, proj, PLAYER_FORM_ID);
            continue;
        }
        let has_tracer = game.combat.roll_tracer(proj);
        let mut p = ActiveProjectile {
            pos: eye,
            vel: dir * proj.speed,
            origin: eye,
            traveled: 0.0,
            age: 0.0,
            weapon_id,
            weapon: weapon.clone(),
            proj: *proj,
            has_tracer,
            shooter: PLAYER_FORM_ID,
        };
        if !advance_one_projectile(game, physics, &mut p, INITIAL_STEP_DT) {
            game.combat.active_projectiles_mut().push(p);
        }
    }
    if weapon_id.is_some() {
        game.degrade_equipped_weapon(false);
    }
}

/// 滞空発射体を 1 件進め、着弾または寿命/射程到達で消滅したら `true` を返す。
fn advance_one_projectile(
    game: &mut GameState,
    physics: &dyn PhysicsBackend,
    p: &mut ActiveProjectile,
    dt: f32,
) -> bool {
    let dt = dt.max(0.0);
    p.vel.z -= p.proj.gravity * dt;
    let step = p.vel * dt;
    let step_dist = step.length();
    let rem = (p.proj.range - p.traveled).max(0.0);
    let seg_len = step_dist.min(rem);
    let dir = if step_dist > 1e-6 {
        step / step_dist
    } else {
        Vec3::ZERO
    };
    if seg_len > 0.0
        && resolve_segment(
            game,
            physics,
            p.pos,
            dir,
            seg_len,
            p.weapon_id,
            &p.weapon,
            &p.proj,
            p.shooter,
        )
    {
        return true;
    }
    p.pos += if step_dist > seg_len && step_dist > 1e-6 {
        dir * seg_len
    } else {
        step
    };
    p.traveled += seg_len;
    p.age += dt;
    p.traveled >= p.proj.range || p.age >= MAX_PROJECTILE_AGE
}

/// 滞空中の全発射体を指定物理ワールドで `dt` 秒進める。
pub fn step_active_projectiles_with_physics(
    game: &mut GameState,
    physics: &dyn PhysicsBackend,
    dt: f32,
) {
    let mut active = game.combat.take_active_projectiles();
    if active.is_empty() {
        return;
    }
    let mut kept = Vec::with_capacity(active.len());
    for mut p in active.drain(..) {
        if !advance_one_projectile(game, physics, &mut p, dt) {
            kept.push(p);
        }
    }
    game.combat.active_projectiles_mut().extend(kept);
}

/// 1 線分区間の遮蔽・アクター・部位・爆発解決。命中で `true` を返す。
#[allow(clippy::too_many_arguments)]
fn resolve_segment(
    game: &mut GameState,
    physics: &dyn PhysicsBackend,
    origin: Vec3,
    dir: Vec3,
    max_distance: f32,
    weapon_id: Option<FormId>,
    weapon: &WeaponAttack,
    proj: &ProjectileData,
    shooter: FormId,
) -> bool {
    let wall = physics.cast_ray_interaction(origin, dir, max_distance);
    let mut wall_distance: Option<f32> = None;
    let mut direct_hit: Option<(u32, u32, ActorRayHit)> = None;
    if let Some(hit) = &wall {
        if hit.user_data != 0 {
            if let Some(obj) = game
                .interactables
                .iter()
                .find(|o| o.form_id as u128 == hit.user_data)
            {
                if let InteractableKind::Actor {
                    form_id,
                    base_form_id,
                    is_dead: false,
                } = &obj.kind
                {
                    let ray_hit = ActorRayHit {
                        distance: hit.distance,
                        point: hit.point,
                        height_along: hit.point.z - obj.position.z,
                    };
                    direct_hit = Some((*form_id, *base_form_id, ray_hit));
                }
            }
        }
        if direct_hit.is_none() {
            wall_distance = Some(hit.distance);
        }
    }

    let actor_hit = direct_hit.or_else(|| {
        nearest_actor_hit(origin, dir, max_distance, wall_distance, &game.interactables).map(
            |(obj, hit)| match &obj.kind {
                InteractableKind::Actor {
                    form_id,
                    base_form_id,
                    ..
                } => (*form_id, *base_form_id, hit),
                _ => unreachable!("nearest_actor_hit はアクターのみ返す"),
            },
        )
    });

    let Some((ref_id, base_id, ray_hit)) = actor_hit else {
        if let Some(hit) = &wall {
            if hit.user_data != 0 {
                let hit_ref = FormId(hit.user_data as u32);
                game.dispatcher.push_event(fo3_script::GameEvent::OnHit {
                    target: hit_ref,
                    attacker: shooter,
                    weapon: weapon_id,
                });
            }
            if fo3_combat::projectile::has_explosion(proj) {
                detonate_explosion(game, hit.point, proj.explosion, shooter, weapon_id);
            }
            return true;
        }
        return false;
    };

    let part = game
        .interactables
        .iter()
        .find(|o| o.form_id == ref_id)
        .and_then(|obj| {
            let parts = body_parts_for_base(&game.master_context, FormId(base_id))?;
            select_body_part_for_hit(&parts, obj, &ray_hit)
        });
    let mut subject = crate::actor_state::subject_for_base(&game.master_context, FormId(base_id));
    subject.ref_id = Some(FormId(ref_id));
    let empty = AvSet::new();
    let resolution = {
        let vm = game
            .vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .map(VmActorValues);
        let attacker: &dyn ActorValues = match &vm {
            Some(v) => v,
            None => &empty,
        };
        game.combat.attack_actor(
            ref_id,
            Some(attacker),
            Some(weapon),
            &mut subject,
            false,
            part.as_ref(),
        )
    };
    println!(
        "[Use] 発射命中: 0x{:08X} に {:.1} ダメージ{} (距離 {:.0}、部位AV {:?}、残り {:.1})",
        base_id,
        resolution.damage,
        if resolution.critical { " (クリティカル)" } else { "" },
        ray_hit.distance,
        part.map(|p| p.actor_value),
        subject
            .actor_values
            .get(&fo3_combat::av::HEALTH)
            .copied()
            .unwrap_or(0.0),
    );
    game.dispatcher.push_event(fo3_script::GameEvent::OnHit {
        target: FormId(ref_id),
        attacker: shooter,
        weapon: weapon_id,
    });
    if subject.is_dead {
        crate::action::attack::reflect_death(game, ref_id);
    }
    if fo3_combat::projectile::has_explosion(proj) {
        detonate_explosion(game, ray_hit.point, proj.explosion, shooter, weapon_id);
    }
    true
}

/// 着弾爆発 (`EXPL` レコード) の範囲ダメージ・爆発音・死亡伝播を適用する。
pub fn detonate_explosion(
    game: &mut GameState,
    pos: Vec3,
    expl_id: FormId,
    shooter: FormId,
    weapon_id: Option<FormId>,
) {
    let Some(expl) = game
        .master_context
        .explosion_map
        .get(&expl_id)
        .and_then(|r| r.data)
    else {
        return;
    };
    queue_weapon_sound(game, Some(expl.sound1));
    let victims: Vec<(u32, u32, Vec3, f32)> = game
        .interactables
        .iter()
        .filter_map(|o| match &o.kind {
            InteractableKind::Actor {
                form_id,
                base_form_id,
                is_dead: false,
            } => Some((*form_id, *base_form_id, o.position, o.height)),
            _ => None,
        })
        .collect();
    for (ref_id, base_id, actor_pos, height) in victims {
        let center = actor_pos + Vec3::new(0.0, 0.0, height * 0.5);
        let dist = center.distance(pos).min(actor_pos.distance(pos));
        let outcome = fo3_combat::explosion::explosion_at(&expl, dist);
        if !outcome.within_radius || outcome.damage <= 0.0 {
            continue;
        }
        let mut subject =
            crate::actor_state::subject_for_base(&game.master_context, FormId(base_id));
        subject.ref_id = Some(FormId(ref_id));
        let applied = game
            .combat
            .apply_direct_damage(ref_id, outcome.damage, &mut subject);
        println!(
            "[Explosion] 0x{:08X} -> 0x{:08X} に {:.1} ダメージ (距離 {:.0})",
            expl_id.0, ref_id, applied, dist
        );
        game.dispatcher.push_event(fo3_script::GameEvent::OnHit {
            target: FormId(ref_id),
            attacker: shooter,
            weapon: weapon_id,
        });
        if subject.is_dead {
            crate::action::attack::reflect_death(game, ref_id);
        }
    }
}

impl GameState {
    /// `GameState` 内の物理ワールドを使って滞空発射体を 1 フレーム進める。
    pub fn step_active_projectiles(&mut self, dt: f32) {
        if self.combat.active_projectiles().is_empty() {
            return;
        }
        let mut physics = std::mem::replace(
            &mut self.player.physics_world,
            RapierPhysicsWorld::new(),
        );
        step_active_projectiles_with_physics(self, &physics, dt);
        std::mem::swap(&mut self.player.physics_world, &mut physics);
    }
}
