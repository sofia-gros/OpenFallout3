//! # プレイヤー攻撃アクション (`Use` / 左クリック)
//!
//! フォーカス中アクターへの攻撃を `fo3_combat` の解決モデルへ通す
//! 実行経路。対象の特定は既存のクロスヘア判定
//! (`focused_interactable`) をそのまま使い、対象 subject は
//! `actor_state::subject_for_base` で実レコードから構築する。
//!
//! 現在の到達範囲 (未接続は捏造せず明示する):
//! - 攻撃者はプレイヤー。AV は VM の `actor_values_by_index`
//!   (FormId 0x14 = PlayerRef) から引く。
//! - 武器はプレイヤーの装備状態 (`combat::equipment`) から解決する。
//!   装備があればその `WeaponAttack`、未装備・喪失時は素手で解決する。
//!   装備の切り替え UI は未接続 (装備は `CombatResolver` の API 経由)。
//! - 射程・拡散・発射体の判定は未接続。対象はフォーカス判定の範囲
//!   (GMST `fActivatePickLength` = 180) に限られる。

use crate::app::ViewerState;
use crate::combat::VmActorValues;
use crate::interact::InteractableKind;
use fo3_esm::FormId;

/// プレイヤー参照の FormID (PlayerRef)。VM の AV ストアのキーで、
/// 会話側の `player_actor_value` と同じ実機定数。
const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);

/// フォーカス中アクターへ 1 回の攻撃を行い、結果を表示する。
pub fn perform_attack(app: &mut ViewerState) {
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
    let mut subject = crate::actor_state::subject_for_base(&app.master_context, FormId(base_id));
    subject.ref_id = Some(FormId(ref_id));
    // 装備武器の解決入力 (未装備・喪失時は None = 素手)。
    let weapon = app
        .combat
        .player_weapon_attack(&app.inventory, &app.master_context);
    let resolution = {
        let attacker = app
            .vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .map(VmActorValues);
        app.combat.attack_actor(
            ref_id,
            attacker.as_ref().map(|a| a as &dyn fo3_combat::ActorValues),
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
        // 配置側の死亡フラグへ反映する (フォーカス中オブジェクトと一覧)。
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
}
