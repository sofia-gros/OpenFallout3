//! バッチ36: VA 0077c690（攻撃の制御）。

/// VA 0077c690 の状態。
#[derive(Default)]
pub struct AttackState {
    pub attack_stage: i32,
    pub counter: i32,
    pub timer: f32,
    pub delay: f32,
    pub fired_flag: bool,
    pub block_flag: bool,
    pub alt_flag: i32,
    pub counter2: i32,
}

/// 選択対象の見え方。
#[derive(Clone, Copy)]
pub struct SelectionView {
    pub token: usize,
    pub kind: i32,
    pub remaining: i32,
    pub valid: bool,
    pub flag: bool,
}

/// VA 0077c690: 攻撃の制御。入力とアニメーション状態から発射アニメーションを
/// 決め、関連フラグを更新する。
#[allow(clippy::too_many_arguments)]
pub fn control_attack(
    state: &mut AttackState,
    self_token: usize,
    delta_base: f32,
    time_scale: f32,
    in_vats: bool,
    mode_value: i32,
    weapon: Option<usize>,
    selection: Option<SelectionView>,
    anim_group: i32,
    anim_step: i32,
    anim_char: i32,
    track_flags: (bool, bool, bool),
    settings: (f32, f32), // (上限, 別上限)
    mut weapon_anim: impl FnMut(usize) -> i32,
    mut weapon_is_repeater: impl FnMut(usize) -> bool,
    mut weapon_is_low: impl FnMut(usize) -> bool,
    mut weapon_is_kind: impl FnMut(usize, i32) -> bool,
    mut group_check_a: impl FnMut(i32) -> bool,
    mut group_check_b: impl FnMut(i32) -> bool,
    mut group_check_c: impl FnMut(i32) -> bool,
    mut group_id: impl FnMut(i32) -> i32,
    mut selection_decrement: impl FnMut(usize),
    mut input_reset: impl FnMut(i32),
    mut input_state: impl FnMut(i32, i32) -> bool,
    mut vats_target_check: impl FnMut() -> bool,
    mut vats_time_left: impl FnMut() -> f32,
    mut anim_playing: impl FnMut() -> bool,
    mut anim_matches: impl FnMut(i32) -> bool,
    mut proc_flag_a: impl FnMut() -> bool,
    mut proc_flag_b: impl FnMut() -> bool,
    mut proc_flag_c: impl FnMut() -> bool,
    mut proc_flag_d: impl FnMut() -> bool,
    mut proc_flag_e: impl FnMut() -> bool,
    mut proc_flag_f: impl FnMut() -> bool,
    mut proc_flag_g: impl FnMut() -> bool,
    mut proc_flag_h: impl FnMut() -> bool,
    vats_flag_value: i32,
    vats_target_present: bool,
    sound_value_a: f32,
    sound_value_b: f32,
    reload_value: f32,
    reload_limit: f32,
    mut proc_set_a: impl FnMut(bool),
    mut proc_set_b: impl FnMut(bool),
    mut proc_set_c: impl FnMut(bool),
    mut proc_count: impl FnMut(usize) -> u8,
    mut proc_apply_count: impl FnMut(u8),
    mut movement_mode: impl FnMut() -> i32,
    mut input_flags: impl FnMut() -> i32,
    mut trigger_effect: impl FnMut(i32),
    mut check_c: impl FnMut() -> bool,
    mut play_sound: impl FnMut(i32, f32),
    mut can_act: impl FnMut() -> bool,
    mut state_check: impl FnMut() -> bool,
    mut clear_selection: impl FnMut(usize),
    mut reload_call: impl FnMut(i32),
    mut weapon_action: impl FnMut(Option<usize>, i32),
    mut set_flag_6d8: impl FnMut(bool),
    mut seq_sum: impl FnMut() -> f32,
    mut move_flag: impl FnMut() -> bool,
    mut attribute_value: impl FnMut(i32) -> f32,
    mut random_check: impl FnMut() -> bool,
    mut anim_valid: impl FnMut(i32) -> bool,
    mut compute_value: impl FnMut(Option<usize>) -> f32,
    mut report_value: impl FnMut(f32),
    mut apply_value: impl FnMut(f32),
    mut lucky_call: impl FnMut(),
    mut stop_anim: impl FnMut(i32),
    mut refresh_call: impl FnMut(),
    mut self_flag: impl FnMut() -> bool,
    mut reset_tracks: impl FnMut(),
) -> bool {
    let mut anim: i32 = 0xff;
    let mut result = false;
    let delta = delta_base * time_scale;
    let mut sel = selection;
    if in_vats {
        state.attack_stage = 0;
        if state.counter != 0 {
            state.counter -= 1;
        } else if let Some(s) = sel {
            if s.valid && s.remaining != 0 && !s.flag
                && ((weapon.is_some() && weapon_is_repeater(weapon.unwrap()))
                    || ((group_id(anim_group) == 0x11 || group_id(anim_group) == 0x14)
                        && track_flags.0
                        && track_flags.1
                        && track_flags.2))
            {
                let mut reset = false;
                if vats_flag_value != 0
                    || ((weapon.is_none() || weapon_is_low(weapon.unwrap()))
                        && vats_target_present
                        && vats_target_check()
                        && vats_time_left() <= 0.0)
                {
                    if anim_playing() && !anim_matches(vats_flag_value) {
                        reset = true;
                    }
                } else {
                    reset = true;
                }
                if reset {
                    input_reset(4);
                    if weapon.is_none() || !weapon_is_repeater(weapon.unwrap()) {
                        state.counter = 3;
                        match s.kind {
                            0 | 1 | 2 => selection_decrement(s.token),
                            _ => {}
                        }
                    }
                }
            }
        }
    } else {
        state.counter = 0;
    }
    if proc_flag_a() {
        state.attack_stage = 0;
        input_reset(4);
    }
    let mut used_alt = false;
    if state.attack_stage != 0 {
        if group_check_a(anim_group) {
            if !group_check_b(anim_group) {
                if proc_flag_b() {
                    if (movement_mode() != 5 && movement_mode() != 6) || anim_step > 2 {
                        let a = pick_weapon_anim(weapon, &mut weapon_anim);
                        anim = if a != 0xff {
                            a
                        } else if proc_flag_c() {
                            0x6d
                        } else {
                            0x61
                        };
                        state.delay = 0.0;
                    }
                } else if anim_step == 3 {
                    match state.attack_stage {
                        1 => {
                            anim = match anim_char {
                                0x33 => 0x26,
                                0x34 => 0x2c,
                                0x35 => 0x32,
                                0x36 => 0x38,
                                0x37 => 0x3e,
                                0x38 => 0x44,
                                0x6c => 0x1a,
                                _ => {
                                    let a = pick_weapon_anim(weapon, &mut weapon_anim);
                                    if a == 0xff { 0x20 } else { a }
                                }
                            };
                        }
                        2 => anim = 0x5c,
                        _ => {}
                    }
                }
            }
        } else if proc_flag_b() {
            if movement_mode() != 4 || anim_step > 2 {
                let a = pick_weapon_anim(weapon, &mut weapon_anim);
                anim = if a != 0xff {
                    a
                } else if proc_flag_c() {
                    0x6d
                } else {
                    0x61
                };
                state.delay = 0.0;
            }
        } else {
            match state.attack_stage {
                1 => {
                    let a = pick_weapon_anim(weapon, &mut weapon_anim);
                    anim = if a != 0xff { a } else { 0x20 };
                }
                2 => anim = 0x5c,
                _ => {}
            }
        }
    } else if input_state(4, 1) && !state.block_flag {
        if !proc_flag_d() {
            if input_flags() & 0x800 == 0 {
                trigger_effect(1);
            }
        } else if group_check_a(anim_group) && (weapon.is_none() || !weapon_is_repeater(weapon.unwrap())) {
            if !proc_flag_b() && (!check_c() || !group_check_b(anim_group)) {
                if weapon.is_some() && (weapon_is_kind(weapon.unwrap(), 0x29) || weapon_is_kind(weapon.unwrap(), 0x55)) {
                    if anim_step == 3 {
                        state.attack_stage = 1;
                    }
                } else {
                    state.attack_stage = 1;
                }
            }
        } else {
            state.alt_flag = 0;
            proc_set_a(true);
            proc_set_b(true);
            if weapon.is_some() {
                used_alt = true;
            }
            if weapon.is_some() && weapon_is_repeater(weapon.unwrap()) && !group_check_c(anim_from(weapon, &mut weapon_anim)) {
                proc_set_c(true);
            }
            if weapon.is_none() || !group_check_c(anim_from(weapon, &mut weapon_anim)) {
                if proc_flag_c() {
                    let a = pick_weapon_anim(weapon, &mut weapon_anim);
                    anim = if a != 0xff { a } else { 0x6d };
                    play_sound(2, sound_value_a);
                    state.delay = if in_vats { 10.0 } else { 0.0 };
                } else if proc_flag_e() {
                    let a = pick_weapon_anim(weapon, &mut weapon_anim);
                    anim = if a != 0xff { a } else { 0x61 };
                    play_sound(4, sound_value_a);
                    state.delay = if in_vats { 10.0 } else { 0.0 };
                } else {
                    let a = pick_weapon_anim(weapon, &mut weapon_anim);
                    anim = if a != 0xff { a } else { 0x20 };
                }
            }
        }
        state.timer = 0.0;
        result = true;
    } else if input_state(4, 0) && proc_flag_d() && can_act() && !state.block_flag {
        if proc_flag_c() && (movement_mode() == 5 || movement_mode() == 6) && anim_step <= 2 {
            state.delay += delta;
        }
        if let Some(s) = sel {
            if !proc_flag_f() && weapon.is_some() && weapon_is_kind(weapon.unwrap(), 0x29) {
                clear_selection(s.token);
                sel = Some(SelectionView { remaining: 0, ..s });
            }
        }
        if weapon.is_some()
            && ((!weapon_is_kind(weapon.unwrap(), 0x29) && weapon_is_repeater(weapon.unwrap()))
                || (weapon_is_kind(weapon.unwrap(), 0x29) && proc_flag_f()))
        {
            play_sound(3, sound_value_b);
            if weapon_is_repeater(weapon.unwrap()) {
                let mut can_fire = true;
                let count = proc_count(self_token);
                if group_check_c(anim_group) {
                    if anim_step < 1 || anim_step >= 2 {
                        can_fire = false;
                    } else {
                        used_alt = true;
                    }
                } else {
                    used_alt = true;
                }
                if count != 0 && can_fire {
                    proc_apply_count(count);
                    anim = match anim_char {
                        0x33 => 0x26,
                        0x34 => 0x2c,
                        0x35 => 0x32,
                        0x36 => 0x38,
                        0x37 => 0x3e,
                        0x38 => 0x44,
                        0x6c => 0x1a,
                        _ => {
                            let a = pick_weapon_anim(weapon, &mut weapon_anim);
                            if a == 0xff { 0x20 } else { a }
                        }
                    };
                }
            }
        } else {
            if proc_flag_c() {
                play_sound(2, sound_value_a);
            } else if proc_flag_e() {
                play_sound(4, sound_value_a);
            } else {
                play_sound(1, 1.5);
            }
            if !group_check_b(anim_group) && state.attack_stage != 2 && !proc_flag_b() {
                state.timer += delta;
            }
        }
        if !state_check() {
            if state.timer > settings.0 {
                if self_flag() {
                    state.attack_stage = 1;
                } else if group_check_a(anim_group) && seq_sum() > 0.0 {
                    state.attack_stage = 2;
                } else {
                    anim = 0x5c;
                }
                state.timer = 0.0;
            }
        }
        result = true;
    } else if input_state(7, 2) && proc_flag_d() && reload_value != 0.0 && reload_value < reload_limit && proc_flag_g() {
        if movement_mode() == -1 || anim_step == 3 {
            if weapon.is_some() && weapon_is_kind(weapon.unwrap(), 0x55) {
                reload_call(1);
            } else {
                weapon_action(weapon, 2);
            }
            set_flag_6d8(false);
        }
    } else if group_check_a(anim_group) {
        if input_state(4, 2) || !input_state(4, 0) {
            set_flag_6d8(false);
            if group_check_c(anim_group) {
                state.alt_flag = if anim_step < 1 { 1 } else { 0 };
            }
        }
    }
    if anim != 0xff {
        if weapon.is_none() || weapon_is_low(weapon.unwrap()) {
            if movement_mode() == 7 {
                stop_anim(0);
            }
        }
        if move_flag()
            && (weapon.is_none() || (weapon_is_low(weapon.unwrap()) && !weapon_is_repeater(weapon.unwrap())))
            && !self_flag()
        {
            anim = 0x5c;
        }
        let mut lucky = false;
        if anim == 0x5c {
            if !move_flag() && (attribute_value(0x1d) > 0.0 || attribute_value(0x1e) > 0.0) {
                let flags = input_flags() as u16;
                if flags & 1 != 0 {
                    anim = 0x5d;
                } else if flags & 2 != 0 {
                    anim = 0x5e;
                } else if flags & 4 != 0 {
                    anim = 0x5f;
                } else if flags & 8 != 0 {
                    anim = 0x60;
                }
            }
            if random_check() {
                lucky = true;
            }
        }
        if anim_valid(anim) {
            if weapon.is_none()
                || !weapon_is_repeater(weapon.unwrap())
                || (!proc_flag_h() && !used_alt)
            {
                if mode_value == 0 && sel.is_none() {
                    let value = compute_value(weapon);
                    report_value(value);
                    apply_value(value);
                }
            }
            if weapon.is_some() && weapon_is_repeater(weapon.unwrap()) && used_alt {
                set_flag_6d8(true);
            }
            if lucky {
                lucky_call();
            }
        }
        state.attack_stage = 0;
        state.fired_flag = true;
        state.counter2 = 0;
    }
    if (input_state(4, 0) || input_state(4, 1)) && proc_flag_d() && !state.block_flag {
        if (weapon.is_none() || weapon_is_low(weapon.unwrap()) || proc_flag_c())
            && (weapon.is_none() || weapon_is_kind(weapon.unwrap(), 0x29) || !weapon_is_repeater(weapon.unwrap()))
            && group_check_a(anim_group)
            && !group_check_b(anim_group)
            && state.attack_stage == 0
            && !in_vats
        {
            if proc_flag_c() {
                if state.fired_flag {
                    refresh_call();
                }
            } else if (seq_sum() <= 0.0 || !track_flags.0) && !state_check() {
                reset_tracks();
            }
        }
    } else {
        state.fired_flag = false;
        if movement_mode() == -1 {
            state.block_flag = false;
        }
    }
    result
}

fn pick_weapon_anim(weapon: Option<usize>, weapon_anim: &mut impl FnMut(usize) -> i32) -> i32 {
    match weapon {
        Some(w) => weapon_anim(w),
        None => 0xff,
    }
}

fn anim_from(weapon: Option<usize>, weapon_anim: &mut impl FnMut(usize) -> i32) -> i32 {
    pick_weapon_anim(weapon, weapon_anim)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_state_defaults() {
        let s = AttackState::default();
        assert_eq!(s.attack_stage, 0);
    }
}
