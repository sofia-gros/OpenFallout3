//! 攻撃位相の進行 (抜刀・納刀・攻撃・リロード・ブロック被弾)。
//!
//! 位相の完了条件と Hit / Attach / Detach キーの発火は全て
//! `clips::timing` が出荷 KF から換算した実時間で判定する。

use fo3_esm::records::WeapRecord;
use fo3_esm::FormId;

use crate::frame::FrameSeams;
use crate::player::PlayerInput;
use crate::player_attack::actions::{
    enter_block, finish_reload, start_draw, start_reload, try_start_attack,
};
use crate::player_attack::clips::{AnimClass, MoveDir};
use crate::player_attack::driver::{
    ammo_use_of, class_for, gun_info, move_dir, record_for, restore_owned_clips, spend_ammo, strike,
    POWER_HOLD_SECS,
};
use crate::player_attack::PlayerAttackPhase;
use crate::GameState;

/// 位相の経過秒数だけを更新する。
fn set_elapsed(game: &mut GameState, elapsed: f32) {
    match &mut game.player.attack.phase {
        PlayerAttackPhase::Windup { elapsed: e, .. }
        | PlayerAttackPhase::Drawing { elapsed: e, .. }
        | PlayerAttackPhase::Holstering { elapsed: e, .. }
        | PlayerAttackPhase::Attacking { elapsed: e, .. }
        | PlayerAttackPhase::Reloading { elapsed: e, .. }
        | PlayerAttackPhase::BlockHit { elapsed: e, .. } => *e = elapsed,
        PlayerAttackPhase::Idle => {}
    }
}

/// 進行中の位相を進める。完了時は所有クリップを返し、保持入力に
/// よる連射・自動リロードを同フレームでつなぐ。
pub(super) fn advance_phase(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    input: &PlayerInput,
    dt: f32,
    equipped: Option<FormId>,
    record: Option<&WeapRecord>,
    class: Option<AnimClass>,
) {
    let phase = game.player.attack.phase.clone();
    match phase {
        PlayerAttackPhase::Idle => {}
        PlayerAttackPhase::Windup { elapsed, weapon } => {
            let elapsed = elapsed + dt;
            set_elapsed(game, elapsed);
            if !input.attack_down {
                try_start_attack(game, seams, input, weapon, record_for(game, weapon).as_ref(), class_for(game, weapon), None);
            } else if elapsed >= POWER_HOLD_SECS {
                let dir = move_dir(input);
                try_start_attack(game, seams, input, weapon, record_for(game, weapon).as_ref(), class_for(game, weapon), Some(dir));
            }
        }
        PlayerAttackPhase::Drawing { elapsed, total, attach_at, attach_applied, weapon } => {
            let elapsed = elapsed + dt;
            set_elapsed(game, elapsed);
            if !attach_applied && elapsed >= attach_at.unwrap_or(total) {
                if let PlayerAttackPhase::Drawing { attach_applied, .. } = &mut game.player.attack.phase {
                    *attach_applied = true;
                }
            }
            if elapsed >= total {
                game.player.attack.phase = PlayerAttackPhase::Idle;
                game.player.attack.drawn = true;
                restore_owned_clips(game, seams);
                if game.player.attack.pending_attack && input.attack_down {
                    game.player.attack.pending_attack = false;
                    // 予約済み攻撃は保持状態そのものが意思表示のため、
                    // 押下エッジを要求せず直接開始する (近接は保持
                    // 時間で強攻撃へ進む Windup へ入る)。
                    let cls = class_for(game, Some(weapon));
                    if cls.map(|c| c.is_gun()).unwrap_or(false) {
                        try_start_attack(game, seams, input, Some(weapon), record_for(game, Some(weapon)).as_ref(), cls, None);
                    } else if cls.is_some() {
                        game.player.attack.phase = PlayerAttackPhase::Windup { elapsed: 0.0, weapon: Some(weapon) };
                    }
                }
            }
        }
        PlayerAttackPhase::Holstering { elapsed, total, detach_at, detach_applied, then_draw, .. } => {
            let elapsed = elapsed + dt;
            set_elapsed(game, elapsed);
            if !detach_applied && elapsed >= detach_at.unwrap_or(total) {
                if let PlayerAttackPhase::Holstering { detach_applied, .. } = &mut game.player.attack.phase {
                    *detach_applied = true;
                }
            }
            if elapsed >= total {
                game.player.attack.phase = PlayerAttackPhase::Idle;
                game.player.attack.drawn = false;
                restore_owned_clips(game, seams);
                if let Some(next) = then_draw {
                    start_draw(game, seams, next);
                }
            }
        }
        PlayerAttackPhase::Attacking { elapsed, total, hit_at, hit_done, weapon, .. } => {
            let elapsed = elapsed + dt;
            set_elapsed(game, elapsed);
            if !hit_done && elapsed >= hit_at.unwrap_or(total) {
                if let PlayerAttackPhase::Attacking { hit_done, .. } = &mut game.player.attack.phase {
                    *hit_done = true;
                }
                strike(game, seams, input, weapon);
                let rec = record_for(game, weapon);
                if let Some((ammo, _)) = gun_info(rec.as_ref(), class_for(game, weapon)) {
                    spend_ammo(game, ammo, ammo_use_of(rec.as_ref()));
                }
            }
            if elapsed >= total {
                game.player.attack.phase = PlayerAttackPhase::Idle;
                restore_owned_clips(game, seams);
                let rec = record_for(game, weapon);
                let cls = class_for(game, weapon);
                if gun_info(rec.as_ref(), cls).is_some() && game.player.attack.loaded_ammo == 0 {
                    if let Some(id) = weapon {
                        start_reload(game, seams, id, rec.as_ref(), cls);
                    }
                } else if input.attack_down {
                    if cls.map(|c| c.is_gun()).unwrap_or(false) {
                        // 原典 weaponFlags1 bit1 (0x02): オートマチック銃のみ保持連射。
                        let is_auto = rec
                            .as_ref()
                            .and_then(|r| r.dnam.as_ref())
                            .is_some_and(|d| (d.weapon_flags1() & 0x02) != 0);
                        if is_auto {
                            try_start_attack(game, seams, input, weapon, rec.as_ref(), cls, None);
                        }
                    } else if cls.is_some() {
                        game.player.attack.phase = PlayerAttackPhase::Windup { elapsed: 0.0, weapon };
                    }
                }
            }
        }
        PlayerAttackPhase::Reloading { elapsed, total, weapon } => {
            let elapsed = elapsed + dt;
            set_elapsed(game, elapsed);
            if elapsed >= total {
                game.player.attack.phase = PlayerAttackPhase::Idle;
                restore_owned_clips(game, seams);
                finish_reload(game, weapon);
                if input.attack_down && game.player.attack.loaded_ammo > 0 {
                    let rec = record_for(game, Some(weapon));
                    try_start_attack(game, seams, input, Some(weapon), rec.as_ref(), class_for(game, Some(weapon)), None);
                }
            }
        }
        PlayerAttackPhase::BlockHit { elapsed, total } => {
            let elapsed = elapsed + dt;
            set_elapsed(game, elapsed);
            if elapsed >= total {
                game.player.attack.phase = PlayerAttackPhase::Idle;
                restore_owned_clips(game, seams);
                if input.block_down {
                    if let Some(c) = class {
                        if !enter_block(game, seams, c) {
                            game.player.attack.block_active = false;
                        }
                    }
                } else {
                    game.player.attack.block_active = false;
                }
            }
        }
    }
    let _ = (equipped, record, class);
}

