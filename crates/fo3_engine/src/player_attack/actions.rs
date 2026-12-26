//! 攻撃動作の開始・入力解釈・表示制御 (driver の補助群)。
//!
//! 開始系は全て「クリップが両視点とも引けなければ従来動作へ落とす」
//! 規則で統一する: 抜刀/納刀/リロードは即時状態遷移、攻撃は即時
//! 解決。原典の機構が存在する経路 (Vault 導線の 5 クラス) では
//! 出荷 KF が必ず引けるため、この縮退は未実測クラス向けの保全策で
//! ある (捏造クリップは作らない)。

use fo3_esm::records::WeapRecord;
use fo3_esm::FormId;

use crate::frame::FrameSeams;
use crate::player::PlayerInput;
use crate::player_attack::clips::{
    attack_suffixes, power_suffix, stem_of, AnimClass, MoveDir, EQUIP_SUFFIX, RELOAD_SUFFIX,
    UNEQUIP_SUFFIX,
};
use crate::player_attack::driver::{
    ammo_use_of, apply_clip_pair, class_for, get_clip, gun_info, record_for, reserve_ammo,
    restore_owned_clips, spend_ammo, strike, total_ammo,
};
use crate::player_attack::{attach, PlayerAttackPhase};
use crate::GameState;

const PLAYER_REF_ID: u32 = 0x0000_0014;
const READY_HOLD_SECS: f32 = 0.25;

/// 抜刀を開始する。クリップが無ければ即時に抜刀済みにする。
pub(super) fn start_draw(game: &mut GameState, seams: &mut FrameSeams<'_>, weapon: FormId) {
    let rec = record_for(game, Some(weapon));
    crate::combat::projectiles::queue_weapon_sound(game, rec.as_ref().and_then(|r| r.equip_sound));
    let Some(class) = class_for(game, Some(weapon)) else {
        game.player.attack.drawn = true;
        return;
    };
    let stem = stem_of(class, EQUIP_SUFFIX);
    let speed = rec.as_ref().map(|r| r.speed).unwrap_or(1.0);
    let Some(t) = apply_clip_pair(game, seams, &stem, speed) else {
        game.player.attack.drawn = true;
        return;
    };
    game.player.attack.drawn = false;
    game.player.attack.phase = PlayerAttackPhase::Drawing {
        elapsed: 0.0,
        total: t.total,
        attach_at: t.attach_at,
        attach_applied: false,
        weapon,
    };
}

/// 納刀を開始する。クリップが無ければ即時に隠し、後続の抜刀へ進む。
pub(super) fn start_holster(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    weapon: FormId,
    then_draw: Option<FormId>,
) {
    let rec = record_for(game, Some(weapon));
    crate::combat::projectiles::queue_weapon_sound(game, rec.as_ref().and_then(|r| r.unequip_sound));
    let Some(class) = class_for(game, Some(weapon)) else {
        game.player.attack.drawn = false;
        if let Some(next) = then_draw {
            start_draw(game, seams, next);
        }
        return;
    };
    let stem = stem_of(class, UNEQUIP_SUFFIX);
    let speed = rec.as_ref().map(|r| r.speed).unwrap_or(1.0);
    let Some(t) = apply_clip_pair(game, seams, &stem, speed) else {
        game.player.attack.drawn = false;
        if let Some(next) = then_draw {
            start_draw(game, seams, next);
        }
        return;
    };
    game.player.attack.phase = PlayerAttackPhase::Holstering {
        elapsed: 0.0,
        total: t.total,
        detach_at: t.detach_at,
        detach_applied: false,
        weapon,
        then_draw,
    };
}

/// リロードを開始する。条件を満たさない場合は何もしない。
pub(super) fn start_reload(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    weapon: FormId,
    record: Option<&WeapRecord>,
    class: Option<AnimClass>,
) {
    if !game.player.attack.drawn {
        return;
    }
    let Some((ammo, clip_size)) = gun_info(record, class) else {
        return;
    };
    if game.player.attack.loaded_ammo >= clip_size || reserve_ammo(game, ammo) == 0 {
        return;
    }
    let Some(class) = class else { return };
    crate::combat::projectiles::queue_weapon_sound(game, record.and_then(|r| r.reload_sound));
    let stem = stem_of(class, RELOAD_SUFFIX);
    let speed = record.map(|r| r.speed).unwrap_or(1.0);
    let Some(t) = apply_clip_pair(game, seams, &stem, speed) else {
        finish_reload(game, weapon);
        return;
    };
    game.player.attack.phase = PlayerAttackPhase::Reloading {
        elapsed: 0.0,
        total: t.total,
        weapon,
    };
}

/// リロード完了時の装填数更新 (原典 `FUN_006ffc60`: 総在庫は減らさず上限 clipSize)。
pub(super) fn finish_reload(game: &mut GameState, weapon: FormId) {
    let rec = record_for(game, Some(weapon));
    let class = class_for(game, Some(weapon));
    let Some((ammo, clip_size)) = gun_info(rec.as_ref(), class) else {
        return;
    };
    let total = total_ammo(game, ammo);
    game.player.attack.loaded_ammo = clip_size.min(total);
}

/// 攻撃を開始する。通常は回転表から実在する最初のステムを選び、
/// 強攻撃は方向別ステムを使う。両視点ともクリップが引けない
/// 場合は従来の即時解決へ落とす (未実測クラスの保全策)。
pub(super) fn try_start_attack(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    input: &PlayerInput,
    weapon: Option<FormId>,
    record: Option<&WeapRecord>,
    class: Option<AnimClass>,
    power: Option<MoveDir>,
) {
    let Some(class) = class else {
        strike(game, seams, input, weapon);
        return;
    };
    if class.is_gun() {
        if game.player.attack.loaded_ammo == 0 {
            if let Some(id) = weapon {
                let has_reserve = gun_info(record, Some(class))
                    .is_some_and(|(ammo, _)| reserve_ammo(game, ammo) > 0);
                if has_reserve {
                    start_reload(game, seams, id, record, Some(class));
                } else {
                    crate::combat::projectiles::queue_weapon_sound(
                        game,
                        record.and_then(|r| r.attack_fail_sound),
                    );
                }
            }
            return;
        }
    }
    let stem = if let Some(dir) = power {
        let Some(suffix) = power_suffix(class, dir) else {
            return;
        };
        stem_of(class, suffix)
    } else {
        let suffixes = attack_suffixes(class);
        let start = game.player.attack.variant_cursor % suffixes.len();
        let mut chosen = None;
        for off in 0..suffixes.len() {
            let idx = (start + off) % suffixes.len();
            let candidate = stem_of(class, suffixes[idx]);
            if get_clip(game, true, &candidate).is_some()
                || get_clip(game, false, &candidate).is_some()
            {
                chosen = Some(candidate);
                game.player.attack.variant_cursor = idx + 1;
                break;
            }
        }
        let Some(stem) = chosen else {
            strike(game, seams, input, weapon);
            return;
        };
        stem
    };
    let speed = record.map(|r| r.speed).unwrap_or(1.0);
    let Some(t) = apply_clip_pair(game, seams, &stem, speed) else {
        strike(game, seams, input, weapon);
        if let Some((ammo, _)) = gun_info(record, Some(class)) {
            spend_ammo(game, ammo, ammo_use_of(record));
        }
        return;
    };
    game.player.attack.phase = PlayerAttackPhase::Attacking {
        elapsed: 0.0,
        total: t.total,
        hit_at: t.hit_at,
        hit_done: false,
        weapon,
        power: power.is_some(),
    };
}

/// ブロック保持クリップを適用する。
pub(super) fn enter_block(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    class: AnimClass,
) -> bool {
    let Some((idle, _hit)) = class.block_stems() else {
        return false;
    };
    if apply_clip_pair(game, seams, idle, 1.0).is_none() {
        return false;
    }
    game.player.attack.block_active = true;
    true
}

/// ブロックを解く。
pub(super) fn exit_block(game: &mut GameState, seams: &mut FrameSeams<'_>) {
    restore_owned_clips(game, seams);
    game.player.attack.block_active = false;
}

/// ブロック中の被弾を観測し、被弾クリップへ遷移する。
///
/// 被ダメージ軽減そのものは戦闘解決器の `final_scale_blocked`
/// (combat.rs 内で false 固定、S-MF-1 レーン所有) が接続点で、
/// 本機構はアニメーション側だけを担う (報告書に明記)。
pub(super) fn observe_block_hit(game: &mut GameState, seams: &mut FrameSeams<'_>) {
    let health = game
        .vm
        .actor_values_by_index
        .get(&FormId(PLAYER_REF_ID))
        .and_then(|m| m.get(&(fo3_combat::av::HEALTH as u16)))
        .copied();
    let prev = game.player.attack.last_player_health;
    game.player.attack.last_player_health = health;
    let (Some(prev), Some(now)) = (prev, health) else {
        return;
    };
    if now >= prev || !game.player.attack.block_active {
        return;
    }
    if !matches!(game.player.attack.phase, PlayerAttackPhase::Idle) {
        return;
    }
    let weapon = game.player.attack.equipped_seen;
    let Some(class) = class_for(game, weapon) else {
        return;
    };
    let Some((_idle, hit)) = class.block_stems() else {
        return;
    };
    restore_owned_clips(game, seams);
    if let Some(t) = apply_clip_pair(game, seams, hit, 1.0) {
        game.player.attack.phase = PlayerAttackPhase::BlockHit {
            elapsed: 0.0,
            total: t.total,
        };
    } else {
        game.player.attack.block_active = false;
    }
}

/// ReadyWeapon (R) の解釈 (原典 Fallout 3 操作):
/// 納刀時短押し=抜刀 / 抜刀時短押し=リロード / 抜刀時長押し (0.25秒)=納刀。
/// 戻り値は「この入力で動作を開始したか」。
pub(super) fn handle_ready(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    input: &PlayerInput,
    dt: f32,
    equipped: Option<FormId>,
    record: Option<&WeapRecord>,
    class: Option<AnimClass>,
) -> bool {
    if input.ready_weapon_down {
        if !game.player.attack.prev_ready_down {
            game.player.attack.ready_held_secs = 0.0;
            game.player.attack.ready_consumed = false;
        } else {
            game.player.attack.ready_held_secs += dt;
        }
        if game.player.attack.drawn
            && game.player.attack.ready_held_secs >= READY_HOLD_SECS
            && !game.player.attack.ready_consumed
        {
            game.player.attack.ready_consumed = true;
            if let Some(id) = equipped {
                start_holster(game, seams, id, None);
            }
            return true;
        }
        return false;
    }
    if game.player.attack.prev_ready_down && !game.player.attack.ready_consumed {
        if let Some(id) = equipped {
            if game.player.attack.drawn {
                start_reload(game, seams, id, record, class);
            } else {
                start_draw(game, seams, id);
            }
            return true;
        }
    }
    false
}

/// 攻撃入力の解釈 (待機位相でのみ呼ばれる)。
pub(super) fn handle_attack_input(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    input: &PlayerInput,
    equipped: Option<FormId>,
    record: Option<&WeapRecord>,
    class: Option<AnimClass>,
) {
    if !input.attack_down {
        return;
    }
    let edge = !game.player.attack.prev_attack_down;
    if let Some(id) = equipped {
        if !game.player.attack.drawn {
            game.player.attack.pending_attack = true;
            start_draw(game, seams, id);
            return;
        }
    }
    if !edge {
        return;
    }
    match class {
        Some(c) if c.is_gun() => {
            try_start_attack(game, seams, input, equipped, record, class, None);
        }
        Some(_) => {
            game.player.attack.phase = PlayerAttackPhase::Windup {
                elapsed: 0.0,
                weapon: equipped,
            };
        }
        None => {
            strike(game, seams, input, equipped);
        }
    }
}

/// 武器表示の毎フレーム適用。位相と Attach/Detach 適用済み
/// フラグから「見えるべきか」を決め、再構築直後でも収束させる。
pub(super) fn apply_visibility(
    game: &GameState,
    seams: &mut FrameSeams<'_>,
    equipped: Option<FormId>,
) {
    let state = &game.player.attack;
    let show = match &state.phase {
        PlayerAttackPhase::Drawing {
            attach_applied, ..
        } => *attach_applied,
        PlayerAttackPhase::Holstering {
            detach_applied, ..
        } => !*detach_applied,
        PlayerAttackPhase::Attacking { .. }
        | PlayerAttackPhase::Reloading { .. }
        | PlayerAttackPhase::BlockHit { .. } => true,
        PlayerAttackPhase::Windup { .. } | PlayerAttackPhase::Idle => state.drawn,
    };
    if equipped.is_some() {
        attach::set_weapon_visible(game, seams, show);
    } else if state.attach_1p.is_some() {
        attach::set_weapon_visible(game, seams, false);
    }
}
