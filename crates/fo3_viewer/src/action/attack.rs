//! # プレイヤー攻撃アクション (`Use` / 左クリック)
//!
//! 攻撃を `fo3_combat` の解決モデルへ通す実行経路。対象 subject は
//! `fo3_engine::actor_state::subject_for_base` で実レコードから構築する。
//!
//! 対象の特定は武器種別で分かれる:
//! - 銃器 (装備武器があり、発射体レコードが解決できる場合):
//!   照準方向 + 拡散ロール → 物理レイキャスト (遮蔽) とアクター円柱の
//!   交差で命中を決める (`combat::gunshot`)。射程は PROJ の range。
//! - それ以外 (素手・近接・投擲・発射体が解決できない銃):
//!   従来どおりクロスヘア判定 (`focused_interactable`) の対象へ攻撃する。
//!   到達範囲はフォーカス判定の範囲 (GMST `fActivatePickLength` = 180)。
//!
//! 現在の到達範囲 (未接続は捏造せず明示する):
//! - 攻撃者はプレイヤー。AV は VM の `actor_values_by_index`
//!   (FormId 0x14 = PlayerRef) から引く。
//! - 武器はプレイヤーの装備状態 (`combat::equipment`) から解決する。
//!   装備の切り替え UI は未接続 (装備は `CombatResolver` の API 経由)。
//! - 部位決定はシーム `S-gunhit-part` (gunshot.rs 参照) のため、
//!   銃命中でも部位は供給しない (part=None)。
//! - 拡散の姿勢入力は、しゃがみのみ実状態 (コントローラのスニーク
//!   キー) から供給し、アイアンサイト・歩行/走行・ドリフトは
//!   ビューアに対応状態が無いため不動の入力とする (シーム)。

use glam::Vec3;

use crate::app::ViewerState;
use crate::combat::gunshot::nearest_actor_hit;
use crate::combat::{equipment, VmActorValues};
use crate::interact::InteractableKind;
use fo3_combat::{ActorValues, AvSet, Posture, WeaponAttack};
use fo3_esm::records::ProjectileData;
use fo3_esm::FormId;

/// プレイヤー参照の FormID (PlayerRef)。VM の AV ストアのキーで、
/// 会話側の `player_actor_value` と同じ実機定数。
const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);

/// 装備武器が銃器 (DNAM 種別 3..=9) で発射体が解決できる場合に、
/// 解決入力と発射体データを返す。
fn equipped_gun(app: &ViewerState) -> Option<(WeaponAttack, ProjectileData)> {
    let weapon = app
        .combat
        .player_weapon_attack(&app.inventory, &app.game.master_context)?;
    if !(3..=9).contains(&weapon.weapon_type) {
        return None;
    }
    let form_id = app.combat.equipped_player_weapon()?;
    let proj = equipment::weapon_projectile_by_id(&app.game.master_context, form_id)?;
    Some((weapon, proj))
}

/// 死亡した対象の配置側フラグ (一覧とフォーカス中オブジェクト) へ反映する。
fn reflect_death(app: &mut ViewerState, ref_id: u32) {
    if let Some(obj) = app
        .interactables
        .iter_mut()
        .find(|o| o.form_id == ref_id)
    {
        if let InteractableKind::Actor { is_dead, .. } = &mut obj.kind {
            *is_dead = true;
        }
    }
    if let Some(obj) = &mut app.focused_interactable {
        if let InteractableKind::Actor { is_dead, .. } = &mut obj.kind {
            *is_dead = true;
        }
    }
}

/// 銃器の 1 射撃: 拡散ロール → レイキャスト → 命中解決。
fn fire_gunshot(app: &mut ViewerState, weapon: &WeaponAttack, proj: &ProjectileData) {
    let eye = app.controller.camera.eye_position();
    let aim = app.controller.camera.forward_vector();
    // シーム: 姿勢はしゃがみのみ実状態から供給 (モジュール冒頭参照)。
    let posture = Posture {
        iron_sights: false,
        crouched: app.controller.key_sneak,
        walking: false,
        running: false,
        drift: 0.0,
    };
    let empty = AvSet::new();
    let spread = {
        let vm = app
            .game.vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .map(VmActorValues);
        let attacker: &dyn ActorValues = match &vm {
            Some(v) => v,
            None => &empty,
        };
        app.combat.spread_deg(weapon, attacker, &posture)
    };
    let dir = app.combat.roll_shot_direction(aim, spread);

    // 遮蔽と物理コライダー命中 (フォーカス判定と同じ物理レイ)。
    let wall = app
        .controller
        .physics_world
        .cast_ray_interaction(eye, dir, proj.range);
    let mut wall_distance: Option<f32> = None;
    let mut direct_hit: Option<(u32, u32, f32, Vec3)> = None;
    if let Some(hit) = &wall {
        if hit.user_data != 0 {
            if let Some(obj) = app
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
                    direct_hit = Some((*form_id, *base_form_id, hit.distance, hit.point));
                }
            }
        }
        if direct_hit.is_none() {
            wall_distance = Some(hit.distance);
        }
    }

    let target = direct_hit.or_else(|| {
        nearest_actor_hit(eye, dir, proj.range, wall_distance, &app.interactables).map(
            |(obj, hit)| match &obj.kind {
                InteractableKind::Actor {
                    form_id,
                    base_form_id,
                    ..
                } => (*form_id, *base_form_id, hit.distance, hit.point),
                _ => unreachable!("nearest_actor_hit はアクターのみ返す"),
            },
        )
    });

    let (ref_id, base_id, distance, _point) = match target {
        Some(t) => t,
        None => {
            println!(
                "[Use] 発射: 命中なし (拡散 {:.2} 度{})",
                spread,
                if wall_distance.is_some() {
                    "、遮蔽に命中"
                } else {
                    ""
                }
            );
            return;
        }
    };

    let mut subject = fo3_engine::actor_state::subject_for_base(&app.game.master_context, FormId(base_id));
    subject.ref_id = Some(FormId(ref_id));
    let resolution = {
        let vm = app
            .game.vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .map(VmActorValues);
        let attacker: &dyn ActorValues = match &vm {
            Some(v) => v,
            None => &empty,
        };
        app.combat.attack_actor(
            ref_id,
            Some(attacker),
            Some(weapon),
            &mut subject,
            false,
            // シーム S-gunhit-part: 部位は未供給。
            None,
        )
    };
    println!(
        "[Use] 発射: {} に {:.1} ダメージ{} (距離 {:.0}、残り体力 {:.1})",
        subject
            .base_id
            .map(|f| format!("0x{:08X}", f.0))
            .unwrap_or_default(),
        resolution.damage,
        if resolution.critical {
            " (クリティカル)"
        } else {
            ""
        },
        distance,
        subject
            .actor_values
            .get(&fo3_combat::av::HEALTH)
            .copied()
            .unwrap_or(0.0),
    );
    if subject.is_dead {
        println!("[Use] 対象は死亡した");
        reflect_death(app, ref_id);
    }
}

/// 攻撃を 1 回行い、結果を表示する。
pub fn perform_attack(app: &mut ViewerState) {
    // 銃器はレイ判定経路を優先する (フォーカス不問)。
    if let Some((weapon, proj)) = equipped_gun(app) {
        fire_gunshot(app, &weapon, &proj);
        return;
    }

    let (ref_id, base_id) = match &app.focused_interactable {
        Some(obj) => match &obj.kind {
            InteractableKind::Actor {
                form_id,
                base_form_id,
                is_dead: false,
            } => (*form_id, *base_form_id),
            _ => return,
        },
        None => return,
    };
    let mut subject = fo3_engine::actor_state::subject_for_base(&app.game.master_context, FormId(base_id));
    subject.ref_id = Some(FormId(ref_id));
    // 装備武器の解決入力 (未装備・喪失時は None = 素手)。
    let weapon = app
        .combat
        .player_weapon_attack(&app.inventory, &app.game.master_context);
    let resolution = {
        let attacker = app
            .game.vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .map(VmActorValues);
        app.combat.attack_actor(
            ref_id,
            attacker.as_ref().map(|a| a as &dyn ActorValues),
            weapon.as_ref(),
            &mut subject,
            false,
            None,
        )
    };
    println!(
        "[Use] 攻撃: {} に {:.1} ダメージ{} (残り体力 {:.1})",
        subject
            .base_id
            .map(|f| format!("0x{:08X}", f.0))
            .unwrap_or_default(),
        resolution.damage,
        if resolution.critical { " (クリティカル)" } else { "" },
        subject
            .actor_values
            .get(&fo3_combat::av::HEALTH)
            .copied()
            .unwrap_or(0.0),
    );
    if subject.is_dead {
        println!("[Use] 対象は死亡した");
        reflect_death(app, ref_id);
    }
}
