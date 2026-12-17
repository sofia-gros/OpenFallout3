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
//!   対応状態が無いため不動の入力とする (シーム)。
//!
//! 呼び出し側 (殻) から受け取る継ぎ目 (Step 9/10 の trait 化対象):
//! カメラの視点位置と照準方向、スニーク状態。物理ワールドは S8-4 で
//! `GameState.player` へ編入されたため、通常は
//! [`perform_player_attack`] 経由で実行する (`perform_attack` の
//! 物理引数は NPC 攻撃など物理を外から渡す経路用に残る)。

use glam::Vec3;

use crate::combat::gunshot::nearest_actor_hit;
use crate::combat::{equipment, VmActorValues};
use crate::interact::InteractableKind;
use crate::physics_backend::PhysicsBackend;
use crate::GameState;
use fo3_combat::{ActorValues, AvSet, Posture, WeaponAttack};
use fo3_esm::records::ProjectileData;
use fo3_esm::FormId;
use fo3_physics::RapierPhysicsWorld;

/// プレイヤー参照の FormID (PlayerRef)。VM の AV ストアのキーで、
/// 会話側の `player_actor_value` と同じ実機定数。
const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);

/// 装備武器が銃器 (DNAM 種別 3..=9) で発射体が解決できる場合に、
/// 解決入力と発射体データを返す。
fn equipped_gun_for(
    game: &GameState,
    weapon_id: Option<FormId>,
) -> Option<(WeaponAttack, ProjectileData)> {
    let form_id = weapon_id?;
    let weapon = equipment::weapon_attack_by_id(&game.master_context, form_id)?;
    if !(3..=9).contains(&weapon.weapon_type) {
        return None;
    }
    let proj = equipment::weapon_projectile_by_id(&game.master_context, form_id)?;
    Some((weapon, proj))
}

/// 死亡した対象の配置側フラグ (一覧とフォーカス中オブジェクト) へ反映する。
/// あわせて AI 管理への死亡伝播 (`AiManager::mark_dead` でパッケージ
/// 評価と経路移動を停止) と、スクリプトの OnDeath ブロックへの
/// イベント発行を行う (Step 14 で接続。従来は配置フラグのみで、
/// VM 側に用意された OnDeath ディスパッチ `fo3_script::event` へ
/// 誰もイベントを送っていなかった)。
/// 参照元: GECK Wiki `Begin OnDeath [KillerRef]`
/// (`fo3_script::GameEvent::OnDeath` の定義側ドキュメント)。
/// 本経路の殺害者は常にプレイヤー (本モジュールの攻撃はプレイヤー
/// 起点のみ) のため killer は PlayerRef を渡す。
fn reflect_death(game: &mut GameState, ref_id: u32) {
    if let Some(obj) = game
        .interactables
        .iter_mut()
        .find(|o| o.form_id == ref_id)
    {
        if let InteractableKind::Actor { is_dead, .. } = &mut obj.kind {
            *is_dead = true;
        }
    }
    if let Some(obj) = &mut game.focused_interactable {
        if let InteractableKind::Actor { is_dead, .. } = &mut obj.kind {
            *is_dead = true;
        }
    }
    game.ai.mark_dead(FormId(ref_id));
    game.dispatcher.push_event(fo3_script::GameEvent::OnDeath {
        actor: FormId(ref_id),
        killer: PLAYER_FORM_ID,
    });
}

/// 銃器の 1 射撃: 拡散ロール → レイキャスト → 命中解決。
/// `eye` はカメラ視点位置、`aim` は照準方向、`crouched` はスニーク状態
/// (いずれも呼び出し側のコントローラから供給される)。
#[allow(clippy::too_many_arguments)]
fn fire_gunshot(
    game: &mut GameState,
    physics: &dyn PhysicsBackend,
    eye: Vec3,
    aim: Vec3,
    crouched: bool,
    weapon: &WeaponAttack,
    proj: &ProjectileData,
) {
    // シーム: 姿勢はしゃがみのみ実状態から供給 (モジュール冒頭参照)。
    let posture = Posture {
        iron_sights: false,
        crouched,
        walking: false,
        running: false,
        drift: 0.0,
    };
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
        game.combat.spread_deg(weapon, attacker, &posture)
    };
    let dir = game.combat.roll_shot_direction(aim, spread);

    // 遮蔽と物理コライダー命中 (フォーカス判定と同じ物理レイ)。
    let wall = physics.cast_ray_interaction(eye, dir, proj.range);
    let mut wall_distance: Option<f32> = None;
    let mut direct_hit: Option<(u32, u32, f32, Vec3)> = None;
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
                    direct_hit = Some((*form_id, *base_form_id, hit.distance, hit.point));
                }
            }
        }
        if direct_hit.is_none() {
            wall_distance = Some(hit.distance);
        }
    }

    let target = direct_hit.or_else(|| {
        nearest_actor_hit(eye, dir, proj.range, wall_distance, &game.interactables).map(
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

    let mut subject = crate::actor_state::subject_for_base(&game.master_context, FormId(base_id));
    subject.ref_id = Some(FormId(ref_id));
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
        reflect_death(game, ref_id);
    }
}

/// プレイヤー攻撃を、`GameState` 内の物理ワールドを使って実行する。
/// 物理ワールドは S8-4 で `GameState.player` へ編入されたため、
/// [`perform_attack`] が要求する (&mut GameState, &dyn PhysicsBackend)
/// の借用分離をここで行う: 物理ワールドを一時的に取り出して引数で
/// 渡し、実行後に戻す。`perform_attack` の実行中、取り出し中の空の
/// ワールドが読まれることはない (物理参照は引数の実物だけを使う)。
pub fn perform_player_attack(game: &mut GameState, eye: Vec3, aim: Vec3, crouched: bool) {
    let weapon = game.combat.equipped_player_weapon();
    perform_player_attack_with_weapon(game, eye, aim, crouched, weapon);
}

/// プレイヤー攻撃を、使う武器を明示して実行する。
///
/// 攻撃アニメーション駆動 (`crate::player_attack`) の打撃接続点。
/// 駆動側が解決した装備武器とダメージ解決の武器を一致させるため、
/// 装備ストアを読み直さず引数の武器で解決する。`weapon` が None の
/// 場合は素手として解決する。
pub fn perform_player_attack_with_weapon(
    game: &mut GameState,
    eye: Vec3,
    aim: Vec3,
    crouched: bool,
    weapon: Option<FormId>,
) {
    let mut physics = std::mem::replace(
        &mut game.player.physics_world,
        RapierPhysicsWorld::new(),
    );
    perform_attack_with_weapon(game, &physics, eye, aim, crouched, weapon);
    std::mem::swap(&mut game.player.physics_world, &mut physics);
}

/// 攻撃を 1 回行い、結果を表示する。
/// `physics` は遮蔽レイキャスト用、`eye` / `aim` はカメラの視点位置と
/// 照準方向、`crouched` はスニーク状態 (いずれも呼び出し側から供給)。
#[allow(clippy::too_many_arguments)]
pub fn perform_attack(
    game: &mut GameState,
    physics: &dyn PhysicsBackend,
    eye: Vec3,
    aim: Vec3,
    crouched: bool,
) {
    let weapon = game.combat.equipped_player_weapon();
    perform_attack_with_weapon(game, physics, eye, aim, crouched, weapon);
}

/// 武器を明示した攻撃解決本体 ([`perform_attack`] の実体)。
#[allow(clippy::too_many_arguments)]
fn perform_attack_with_weapon(
    game: &mut GameState,
    physics: &dyn PhysicsBackend,
    eye: Vec3,
    aim: Vec3,
    crouched: bool,
    weapon_id: Option<FormId>,
) {
    // 銃器はレイ判定経路を優先する (フォーカス不問)。
    if let Some((weapon, proj)) = equipped_gun_for(game, weapon_id) {
        fire_gunshot(game, physics, eye, aim, crouched, &weapon, &proj);
        return;
    }

    let (ref_id, base_id) = match &game.focused_interactable {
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
    let mut subject = crate::actor_state::subject_for_base(&game.master_context, FormId(base_id));
    subject.ref_id = Some(FormId(ref_id));
    // 装備武器の解決入力 (明示武器から構築。None・喪失時は素手)。
    let weapon = weapon_id.and_then(|id| {
        if game.inventory.has_item(id) {
            equipment::weapon_attack_by_id(&game.master_context, id)
        } else {
            None
        }
    });
    let resolution = {
        let attacker = game
            .vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .map(VmActorValues);
        game.combat.attack_actor(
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
        reflect_death(game, ref_id);
    }
}
