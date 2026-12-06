//! バッチ32: 対象値の取得、メニュー開始、音声再生。

pub type V3 = [f32; 3];

/// VA 0076c870: 対象値の取得。半径を計算して対象を探し、無ければ代替を取り、
/// 対象があればその値を返す。
pub fn get_target_value(
    player: usize,
    mut self_value: impl FnMut() -> f32,
    mut unit_value: impl FnMut() -> f32,
    mut find_target: impl FnMut(usize, f32) -> Option<usize>,
    mut fallback_target: impl FnMut() -> Option<usize>,
    mut target_value: impl FnMut(usize) -> i32,
) -> i32 {
    let mut result = 0;
    let radius = self_value() * unit_value();
    let mut t = find_target(player, radius);
    if t.is_none() {
        t = fallback_target();
    }
    if let Some(target) = t {
        result = target_value(target);
    }
    result
}

/// VA 0077a5b0 の自己状態。
#[derive(Default)]
pub struct MenuStartState {
    pub flag_a: bool,
    pub flag_b: bool,
    pub flag_c: bool,
    pub flag_d: bool,
    pub global_value: i32,
}

/// VA 0077a5b0: メニューの開始。引数が有効なら何もしない。フラグ群を更新し、
/// UI 呼び出しを挟んでメニューパッケージを組み立てて取り付ける。
#[allow(clippy::too_many_arguments)]
pub fn start_menu(
    state: &mut MenuStartState,
    arg: usize,
    self_token: usize,
    min_global: i32,
    mut arg_valid: impl FnMut(usize) -> bool,
    mut apply_state: impl FnMut(i32),
    mut ui_call_a: impl FnMut(i32, usize),
    mut ui_call_b: impl FnMut(i32),
    mut create_menu: impl FnMut(i32) -> usize,
    mut menu_flags: impl FnMut(usize, i32),
    mut create_obj_a: impl FnMut() -> usize,
    mut obj_a_init_a: impl FnMut(usize, i32),
    mut obj_a_init_b: impl FnMut(usize, usize),
    mut menu_attach_a: impl FnMut(usize, usize),
    mut delete_temp: impl FnMut(usize),
    mut create_obj_b: impl FnMut() -> usize,
    mut menu_attach_b: impl FnMut(usize, usize),
    mut menu_set_value: impl FnMut(usize, i32),
    mut menu_target_a: impl FnMut(usize, i32),
    mut menu_target_b: impl FnMut(usize, usize),
    mut menu_target_range: impl FnMut(usize, i32),
    mut ui_call_c: impl FnMut(),
    mut attach_menu: impl FnMut(usize, i32, i32),
) {
    if arg_valid(arg) {
        return;
    }
    state.flag_a = true;
    if !state.flag_b && !state.flag_c {
        state.flag_c = true;
        if state.global_value < min_global {
            state.global_value = min_global;
        }
        if !state.flag_d {
            state.flag_b = true;
            apply_state(0);
        }
    }
    ui_call_a(0, self_token);
    ui_call_b(0);
    let m = create_menu(0x26);
    menu_flags(m, 6);
    let a = create_obj_a();
    obj_a_init_a(a, 0);
    obj_a_init_b(a, self_token);
    menu_attach_a(m, a);
    delete_temp(a);
    let b = create_obj_b();
    menu_attach_b(m, b);
    delete_temp(b);
    menu_set_value(m, 0x2f);
    menu_target_a(m, 0);
    menu_target_b(m, arg);
    menu_target_range(m, 0);
    ui_call_c();
    attach_menu(m, 0, 1);
}

/// VA 00769fa0 の音声再生の入力。
pub struct VoiceInput {
    pub sound_path: Option<String>,
    pub a3: i32,
    pub a4: i32,
    pub a5: i32,
    pub a6: Option<usize>,
    pub a7: Option<usize>,
    pub target_actor: Option<usize>,
    pub a9: bool,
    pub a10: bool,
    pub a11: bool,
    pub a12: bool,
    pub a13: bool,
}

/// VA 00769fa0 の唇アニメーション見え方。
#[derive(Clone, Copy)]
pub struct LipView {
    pub token: usize,
    pub length: i32,
    pub start_offset: f32,
}

/// VA 00769fa0: 音声の再生と唇同期。経路が無ければ 0。唇アニメーションを
/// 用意し、反応アニメーションを仕掛け、ハンドルを作って位置づけし、
/// 再生長を計算して返す。
#[allow(clippy::too_many_arguments)]
pub fn play_voice_with_lip(
    input: &VoiceInput,
    self_token: usize,
    player: usize,
    state: &mut (bool, bool), // (発声中フラグ, 対象フラグ)
    distance_limit: f64,
    delay_const: f32,
    rate_setting: f32,
    clock_now: u32,
    mut get79: impl FnMut() -> bool,
    mut process: impl FnMut() -> usize,
    mut process_lip: impl FnMut(usize) -> Option<LipView>,
    mut call_a: impl FnMut(i32),
    mut call_b: impl FnMut(i32),
    mut finalize_tail: impl FnMut(),
    mut distance_to_player: impl FnMut() -> f64,
    mut player_flag: impl FnMut() -> bool,
    mut get_facegen: impl FnMut(i32) -> Option<usize>,
    mut process_flag: impl FnMut(usize) -> bool,
    mut path_exists: impl FnMut(&str) -> bool,
    mut process_set_a: impl FnMut(usize, i32),
    mut process_set_b: impl FnMut(usize, i32),
    mut scene_call: impl FnMut(usize, &str),
    mut create_lip: impl FnMut(&str) -> Option<LipView>,
    mut set_global_rate: impl FnMut(f32),
    mut facegen_say: impl FnMut(usize),
    mut notify_global: impl FnMut(),
    mut get_anim: impl FnMut() -> Option<usize>,
    mut process_anim_call: impl FnMut(usize, Option<usize>, i32),
    mut target_check_a: impl FnMut(usize) -> bool,
    mut target_check_b: impl FnMut(usize) -> bool,
    mut target_package: impl FnMut(usize) -> Option<usize>,
    mut package_field: impl FnMut(usize) -> i32,
    mut target_process: impl FnMut(usize) -> usize,
    mut lip_apply: impl FnMut(LipView, Option<usize>),
    mut process_call_c: impl FnMut(usize, i32),
    mut get_3d: impl FnMut() -> Option<usize>,
    mut node_check: impl FnMut(usize) -> bool,
    mut create_handle: impl FnMut(String, u32) -> usize,
    mut schedule: impl FnMut(usize, usize),
    mut self_pos: impl FnMut() -> V3,
    mut handle_setup_a: impl FnMut(usize),
    mut handle_set_pos: impl FnMut(usize, f32, f32, f32),
    mut self_ref_value: impl FnMut() -> i32,
    mut handle_set_value: impl FnMut(usize, i32),
    mut handle_set_gain: impl FnMut(usize, u16),
    mut handle_length: impl FnMut(usize) -> i32,
    mut handle_set_delay: impl FnMut(usize, u32),
    mut process_set_end: impl FnMut(usize, u32),
    mut process_set_lip: impl FnMut(usize, LipView),
    mut process_finish: impl FnMut(usize, usize),
    mut process_current_lip: impl FnMut(usize) -> Option<LipView>,
    mut delete_lip: impl FnMut(LipView),
    mut process_clear_a: impl FnMut(usize),
    mut process_clear_lip: impl FnMut(usize),
    global_gain: f32,
    default_rate: f32,
) -> f32 {
    if !get79() {
        return 0.0;
    }
    let proc = process();
    let mut lip = process_lip(proc);
    let mut face_gen: Option<usize> = None;
    call_a(input.a3);
    call_b(input.a4);
    let sound_path = match &input.sound_path {
        None => return 0.0,
        Some(p) => p.clone(),
    };
    let buffer = sound_path.clone();
    finalize_tail();
    let mut lip_length = 0.0f32;
    let is_player = self_token == player;
    let non_positional = if is_player { true } else { input.a10 };
    if distance_to_player() < distance_limit {
        if !is_player || (is_player && player_flag()) {
            face_gen = get_facegen(0);
        }
    }
    if lip.is_none() {
        if input.a12 && !process_flag(proc) {
            if path_exists(&sound_path) {
                if input.a11 {
                    process_set_a(proc, 1);
                    process_set_b(proc, 1);
                    scene_call(self_token, &sound_path);
                    return 0.0;
                } else {
                    lip = create_lip(&sound_path);
                    if lip.is_none() {
                        set_global_rate(default_rate);
                    }
                    process_set_a(proc, 0);
                }
            }
        } else {
            if let Some(face) = get_facegen(0) {
                facegen_say(face);
            }
            if process_flag(proc) {
                notify_global();
                process_clear_a(proc);
            }
        }
    }
    if let Some(_anim) = get_anim() {
        if input.a6.is_some() || input.a13 {
            process_anim_call(self_token, input.a6, if input.a6.is_some() { 3 } else { 2 });
        }
        if let Some(target) = input.target_actor {
            if target != self_token && (target_check_a(target) || target_check_b(target)) {
                let mut react = true;
                if target_check_b(target) {
                    if let Some(pkg) = target_package(target) {
                        if package_field(pkg) != 0 {
                            react = false;
                        }
                    }
                }
                if input.a7.is_some() || react {
                    let tp = target_process(target);
                    let _ = tp;
                    process_anim_call(target, input.a7, if input.a7.is_some() { 3 } else { 2 });
                }
            }
        }
    }
    if let Some(l) = lip {
        lip_length = l.length as f32 / 30.0;
        lip_apply(l, face_gen);
    }
    if input.a9 {
        process_call_c(proc, input.a3);
    }
    let mut flags: u32 = 0x104;
    if let Some(node) = get_3d() {
        if !is_player && !node_check(node) {
            flags |= 0x80000;
        }
    }
    if !non_positional {
        flags |= 2;
    } else {
        flags |= 1;
    }
    let handle = create_handle(buffer, flags);
    let owner = match input.target_actor {
        Some(t) if target_check_b(t) => t,
        _ => self_token,
    };
    schedule(handle, owner);
    if !non_positional {
        let pos = self_pos();
        handle_setup_a(handle);
        handle_set_pos(handle, pos[0], pos[1], pos[2]);
        let v = self_ref_value();
        handle_set_value(handle, v);
    } else {
        handle_set_gain(handle, (global_gain * 100.0) as u16);
    }
    let mut result: f32;
    if let Some(l) = lip {
        let delay = (l.start_offset + delay_const) * 1000.0;
        let ms = delay as u32;
        handle_set_delay(handle, ms);
        result = l.start_offset + delay_const;
        if lip_length > 0.0 {
            result += lip_length;
        } else {
            let len = handle_length(handle);
            if len != 0 {
                result += len as f32 / 1000.0;
            } else {
                result += input.a5 as f32 * rate_setting;
            }
        }
        process_set_end(proc, ms.wrapping_add(clock_now));
        process_set_lip(proc, l);
    } else {
        handle_set_delay(handle, 1);
        result = input.a5 as f32 * rate_setting;
    }
    if state.0 {
        state.1 = false;
    }
    process_finish(proc, handle);
    if let Some(l) = lip {
        if process_current_lip(proc).map(|c| c.token) != Some(l.token) {
            delete_lip(l);
        }
        process_clear_lip(proc);
        process_set_a(proc, 0);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_value_fallback() {
        let v = get_target_value(1, || 2.0, || 3.0, |_, _| None, || Some(9), |_| 42);
        assert_eq!(v, 42);
    }
}
