//! プレイヤー攻撃アニメーションの状態機械。
//!
//! 接続点: 装備武器の正本は S-MF-1 の
//! `CombatResolver::equipped_player_weapon`。それが無い場合だけ、
//! スクリプト VM の `equipped_items` にある WEAP レコードを
//! FormID 順で決定的に選ぶ。打撃は必ず本モジュールが解決した
//! 武器を明示して `perform_player_attack_with_weapon` へ渡すため、
//! アニメーションとダメージで武器が食い違わない。
//!
//! 時刻の正典は出荷 KF のテキストキーである: 攻撃は Hit、抜刀は
//! Attach、納刀は Detach。リロード KF には装填キーが無く Sound
//! キーのみのため、弾薬移転はクリップ完了時に置く (実測に基づく
//! 配置判断として明示する)。R の短押し=構え切替 / 長押し=リロード
//! の 0.25 秒境界と、近接強攻撃の 0.3 秒保持境界は入力層の定数で、
//! 原典数値としては主張しない (R の割当自体は FalloutPrefs 実測)。

use std::sync::Arc;

use fo3_esm::records::WeapRecord;
use fo3_esm::FormId;

use crate::frame::FrameSeams;
use crate::player::PlayerInput;
use crate::player_attack::actions::{
    apply_visibility, enter_block, exit_block, handle_attack_input, handle_ready,
    observe_block_hit, start_draw, start_holster,
};
use crate::player_attack::clips::{
    clip_path, load_clip, timing, AnimClass, ClipTiming, LoadedClip, MoveDir,
};
use crate::player_attack::phases::advance_phase;
use crate::player_attack::attach;
use crate::player_attack::PlayerAttackPhase;
use crate::GameState;

const PLAYER_FORM_ID: FormId = FormId(0x0000_0014);
pub(crate) const POWER_HOLD_SECS: f32 = 0.3;

/// `update_actors` のプレイヤー効果処理直後から毎フレーム呼ばれる。
pub fn tick_player_attack(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    input: &PlayerInput,
    dt: f32,
) {
    let dt = dt.max(0.0);
    // chargen 状態 (SetInCharGen) は攻撃を抑止しない: 原典で
    // SetInCharGen 0 が現れるのは CG04 (QUST 0x00014E86)
    // ステージ 200 の Result Script の 1 箇所だけで、CG02 の
    // BB ガン区間 (ステージ 55〜70) では chargen が立ったまま
    // 射撃するのが原典の設計。攻撃の可否は
    // DisablePlayerControls の fight 区分だけが決める
    // (CG00/CG01 ではスクリプトが fight を落とすため、この
    // 条件だけでも幼児期の攻撃は成立しない)。旧条件
    // (in_chargen) は殻側の E 作動ゲートと同じ発明で、実機
    // CG02 の射撃を丸ごと止める同形のバグだった。
    if game.player.player_actor.is_none() || !game.vm.player_controls.fight {
        cancel_action(game, seams);
        game.player.attack.prev_attack_down = input.attack_down;
        game.player.attack.prev_block_down = input.block_down;
        game.player.attack.prev_ready_down = input.ready_weapon_down;
        game.player.attack.ready_held_secs = 0.0;
        game.player.attack.ready_consumed = false;
        apply_visibility(game, seams, resolve_equipped_weapon(game));
        return;
    }

    let equipped = resolve_equipped_weapon(game);
    let record = equipped.and_then(|id| game.master_context.weapon_map.get(&id).cloned());
    let class = anim_class(equipped, record.as_ref());

    if matches!(game.player.attack.phase, PlayerAttackPhase::Drawing { .. }) && input.attack_down {
        game.player.attack.pending_attack = true;
    }
    observe_block_hit(game, seams);
    if !game.player.attack.initialized || game.player.attack.equipped_seen != equipped {
        handle_equip_change(game, seams, equipped);
    }
    if let Some((ammo, _)) = gun_info(record.as_ref(), class) {
        let total = total_ammo(game, ammo);
        if game.player.attack.loaded_ammo > total {
            game.player.attack.loaded_ammo = total;
        }
    }
    advance_phase(game, seams, input, dt, equipped, record.as_ref(), class);

    if game.player.attack.is_idle() {
        if game.player.attack.block_active {
            if !input.block_down {
                exit_block(game, seams);
            }
        } else if !handle_ready(game, seams, input, dt, equipped, record.as_ref(), class) {
            if input.block_down
                && game.player.attack.drawn
                && class.and_then(|c| c.block_stems()).is_some()
            {
                if let Some(c) = class {
                    enter_block(game, seams, c);
                }
            } else {
                handle_attack_input(game, seams, input, equipped, record.as_ref(), class);
            }
        }
    }

    if let Some(weapon) = equipped {
        attach::ensure_arms_weapon(game, seams, weapon);
    }
    apply_visibility(game, seams, equipped);
    game.player.attack.prev_attack_down = input.attack_down;
    game.player.attack.prev_block_down = input.block_down;
    game.player.attack.prev_ready_down = input.ready_weapon_down;
}

/// 装備武器を戦闘ストア優先、VM ストア後方互換で解決する。
pub(super) fn resolve_equipped_weapon(game: &GameState) -> Option<FormId> {
    if let Some(id) = game.combat.equipped_player_weapon() {
        if game.master_context.weapon_map.contains_key(&id) {
            return Some(id);
        }
    }
    let set = game.vm.equipped_items.get(&PLAYER_FORM_ID)?;
    let mut ids: Vec<FormId> = set
        .iter()
        .copied()
        .filter(|id| game.master_context.weapon_map.contains_key(id))
        .collect();
    ids.sort_by_key(|id| id.0);
    ids.first().copied()
}

/// レコードからアニメーションクラスを引く (DNAM 優先)。
pub(super) fn anim_class(equipped: Option<FormId>, record: Option<&WeapRecord>) -> Option<AnimClass> {
    match (equipped, record) {
        (None, _) => Some(AnimClass::HandToHand),
        (Some(_), Some(rec)) => {
            let t = rec
                .dnam
                .as_ref()
                .map(|d| d.animation_type)
                .unwrap_or(rec.weapon_type);
            AnimClass::from_anim_type(t)
        }
        (Some(_), None) => None,
    }
}

/// クリップをキャッシュ経由で読む。
pub(super) fn get_clip(game: &mut GameState, first_person: bool, stem: &str) -> Option<Arc<LoadedClip>> {
    let path = clip_path(first_person, stem);
    if let Some(cached) = game.player.attack.clips.get(&path) {
        return cached.clone();
    }
    let loaded = load_clip(&mut game.vfs, &path).map(Arc::new);
    game.player.attack.clips.insert(path, loaded.clone());
    loaded
}

/// 両視点へ同じステムのクリップを適用する。他者が所有する
/// クリップ (パッケージ等) が再生中のアクターは触らない。
pub(super) fn apply_clip_pair(
    game: &mut GameState,
    seams: &mut FrameSeams<'_>,
    stem: &str,
    speed: f32,
) -> Option<ClipTiming> {
    let arms_loaded = get_clip(game, true, stem);
    let third_loaded = get_clip(game, false, stem);
    if arms_loaded.is_none() && third_loaded.is_none() {
        return None;
    }
    let player = game.player.player_actor.as_ref()?;
    let third_idx = player.third_person_actor_idx;
    let arms_idx = player.first_person_arms_actor_idx;
    let mut applied_timing = None;

    for (is_arms, idx, loaded) in [
        (false, Some(third_idx), third_loaded.clone()),
        (true, arms_idx, arms_loaded.clone()),
    ] {
        let (Some(idx), Some(loaded)) = (idx, loaded) else {
            continue;
        };
        let applied_name = if is_arms {
            game.player.attack.applied_arms_clip.clone()
        } else {
            game.player.attack.applied_third_clip.clone()
        };
        let Some(actor) = seams.scene.actors_mut().get_mut(idx) else {
            continue;
        };
        if let Some(current) = &actor.anim_player {
            if applied_name.as_deref() != Some(current.clip.name.as_str()) {
                continue;
            }
        }
        let mut clip = loaded.clip.clone();
        clip.frequency *= if speed > 0.0 { speed } else { 1.0 };
        actor.set_animation(Arc::clone(&loaded.kf), Arc::new(clip));
        if is_arms {
            game.player.attack.applied_arms_clip = Some(loaded.clip.name.clone());
            applied_timing = Some(timing(&loaded, speed));
        } else {
            game.player.attack.applied_third_clip = Some(loaded.clip.name.clone());
            if applied_timing.is_none() {
                applied_timing = Some(timing(&loaded, speed));
            }
        }
    }
    applied_timing
}

/// 本機構が所有するクリップだけを手放し、ロコモーションへ返す。
pub(super) fn restore_owned_clips(game: &mut GameState, seams: &mut FrameSeams<'_>) {
    let Some(player) = game.player.player_actor.as_ref() else {
        game.player.attack.applied_third_clip = None;
        game.player.attack.applied_arms_clip = None;
        return;
    };
    let targets = [
        (player.third_person_actor_idx, true),
        (player.first_person_arms_actor_idx.unwrap_or(usize::MAX), false),
    ];
    for (idx, is_third) in targets {
        let expected = if is_third {
            game.player.attack.applied_third_clip.take()
        } else {
            game.player.attack.applied_arms_clip.take()
        };
        let Some(expected) = expected else { continue };
        if let Some(actor) = seams.scene.actors_mut().get_mut(idx) {
            if actor
                .anim_player
                .as_ref()
                .map(|p| p.clip.name == expected)
                .unwrap_or(false)
            {
                actor.anim_player = None;
                actor.kf_nif = None;
                actor.blend_from = None;
            }
        }
    }
}

/// 現在の動作を取り消す (位相とブロックだけを待機へ戻す)。
pub(super) fn cancel_action(game: &mut GameState, seams: &mut FrameSeams<'_>) {
    restore_owned_clips(game, seams);
    game.player.attack.phase = PlayerAttackPhase::Idle;
    game.player.attack.block_active = false;
    game.player.attack.pending_attack = false;
}

/// 打撃を、駆動側が解決した武器と実姿勢の明示で解決する。
pub(super) fn strike(game: &mut GameState, seams: &FrameSeams<'_>, input: &PlayerInput, weapon: Option<FormId>) {
    let eye = seams.camera.eye_position();
    let aim = seams.camera.forward_vector();
    let moving = input.forward || input.backward || input.left || input.right || input.auto_move;
    let posture = fo3_combat::Posture {
        iron_sights: game.player.player_camera.is_aiming,
        crouched: input.sneak,
        walking: moving && !input.run,
        running: moving && input.run,
        drift: 0.0,
    };
    crate::action::perform_player_attack_with_posture(game, eye, aim, posture, weapon);
}

/// 対応銃の (弾薬, 装弾数)。クラスが銃で、レコードが弾薬を持つ場合のみ。
pub(super) fn gun_info(record: Option<&WeapRecord>, class: Option<AnimClass>) -> Option<(FormId, u32)> {
    let rec = record?;
    if !class.map(|c| c.is_gun()).unwrap_or(false) {
        return None;
    }
    Some((rec.ammo_id?, rec.clip_size as u32))
}

/// 弾薬の総所持数 (原典 `FUN_006ffc60`: 装填数を含めた総在庫)。
pub(crate) fn total_ammo(game: &GameState, ammo: FormId) -> u32 {
    game.inventory.get_count(ammo)
}

/// 予備弾薬数 (総所持数 − 現装填数)。
pub(super) fn reserve_ammo(game: &GameState, ammo: FormId) -> u32 {
    total_ammo(game, ammo).saturating_sub(game.player.attack.loaded_ammo)
}

/// 1 射撃あたりの弾薬消費数 (`DNAM.ammoUse`、0 なら 1 扱い)。
pub(crate) fn ammo_use_of(record: Option<&WeapRecord>) -> u32 {
    record
        .and_then(|r| r.dnam.as_ref())
        .map(|d| d.ammo_use().max(1) as u32)
        .unwrap_or(1)
}

/// 発射時の弾薬消費 (原典 `vSpend`, `f3blk_004a0000_o2.cpp:51277`)。
/// 総在庫と装填数を同時に減算し、VM 側へも同期する。
pub(crate) fn spend_ammo(game: &mut GameState, ammo: FormId, count: u32) {
    game.remove_player_item(ammo, count);
    let rem = total_ammo(game, ammo);
    game.player.attack.loaded_ammo = game.player.attack.loaded_ammo.saturating_sub(count).min(rem);
}

/// 新規装備時の初期装填数 (原典 `FUN_006ffc60`: 在庫からは先引きしない)。
fn initial_loaded_ammo(game: &GameState, weapon: Option<FormId>) -> u32 {
    let Some(weapon) = weapon else { return 0 };
    let record = game.master_context.weapon_map.get(&weapon);
    let class = anim_class(Some(weapon), record);
    let Some((ammo, clip_size)) = gun_info(record, class) else {
        return 0;
    };
    clip_size.min(total_ammo(game, ammo))
}

/// 装備変化: 動作取消、抜刀/納刀の開始、初期装填数の設定。
fn handle_equip_change(game: &mut GameState, seams: &mut FrameSeams<'_>, new_weapon: Option<FormId>) {
    let was_drawn = game.player.attack.drawn;
    let was_initialized = game.player.attack.initialized;
    let old_seen = game.player.attack.equipped_seen;
    game.player.attack.loaded_ammo = 0;
    game.player.attack.loaded_weapon = None;
    cancel_action(game, seams);
    game.player.attack.equipped_seen = new_weapon;
    game.player.attack.initialized = true;
    game.player.attack.loaded_weapon = new_weapon;
    game.player.attack.loaded_ammo = initial_loaded_ammo(game, new_weapon);
    game.player.attack.variant_cursor = 0;
    let Some(new_id) = new_weapon else {
        game.player.attack.drawn = true;
        return;
    };
    if !was_initialized {
        game.player.attack.drawn = false;
        return;
    }
    if was_drawn {
        match old_seen {
            Some(old) if old != new_id => {
                start_holster(game, seams, old, Some(new_id));
            }
            _ => {
                start_draw(game, seams, new_id);
            }
        }
    } else {
        game.player.attack.drawn = false;
    }
}

/// 武器 ID からレコードを引く (位相保持武器用)。
pub(super) fn record_for(game: &GameState, weapon: Option<FormId>) -> Option<WeapRecord> {
    weapon.and_then(|id| game.master_context.weapon_map.get(&id).cloned())
}

/// 武器 ID からクラスを引く。
pub(super) fn class_for(game: &GameState, weapon: Option<FormId>) -> Option<AnimClass> {
    let rec = record_for(game, weapon);
    anim_class(weapon, rec.as_ref())
}

/// 入力方向を強攻撃の向きへ写す。
pub(super) fn move_dir(input: &PlayerInput) -> MoveDir {
    if input.forward {
        MoveDir::Forward
    } else if input.backward {
        MoveDir::Back
    } else if input.left {
        MoveDir::Left
    } else if input.right {
        MoveDir::Right
    } else {
        MoveDir::Still
    }
}
