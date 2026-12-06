//! ≤100行帯その3: HUD鎖処理・書式ID指令・効果記録・メニューtick等。
use crate::reatk_b1_680000a::m01::{bit, Record};

/// HUD鎖ノード（0x0068b720）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HudNode {
    pub has_next: bool,
    pub key: Option<u32>,
}

/// 0x0068b720: タイルがあれば音と鎖処理とフェード再開を行う。
/// 正典は menu 不在でも末尾で menu を参照する（未定義寄り）ため、
/// フェード部は menu 存在時のみモデル化した（MAPPING 参照）。
pub fn hud_sequence(
    tile_present: bool,
    menu_present: bool,
    nodes: &[HudNode],
    fade_const: f32,
    log: &mut dyn FnMut(String),
) {
    if !tile_present {
        return;
    }
    if menu_present {
        log("sound".to_string());
        log("tile_set(0x1772,1)".to_string());
        log("menu_refresh".to_string());
        for node in nodes {
            if !node.has_next && node.key.is_none() {
                break;
            }
            if let Some(key) = node.key {
                log(format!("key({key})"));
            }
        }
        log(format!("hud_fa9={fade_const}"));
    }
    log("chain_refresh".to_string());
    if menu_present {
        log("fade_a(0)".to_string());
        log("fade_a(1)".to_string());
        log("fade_b(0)".to_string());
        log("fade_b(1)".to_string());
    }
}

/// 書式ID指令の状態（0x00680d10）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FormCmdState {
    pub flag_a: bool,
    pub ent_flag: u8,
    pub mgr_flags: u32,
    pub settings_b88: bool,
    pub settings_b87: bool,
    pub flag_b: bool,
}

/// 0x00680d10: 入力文字列から書式を引き、型とキャストが合えば出現処理を行う。
/// 正典は管理体不在チェック前に音響タイルへ触れる（未定義寄り）ため、
/// 音響設定とフラグ加算は管理体存在時のみモデル化した。
pub fn form_id_command(
    form: Option<u32>,
    type_id: u32,
    cast_ok: bool,
    mgr_present: bool,
    settings_present: bool,
    state: &mut FormCmdState,
    log: &mut dyn FnMut(String),
) {
    if form.is_some() && type_id == 0x47 && cast_ok {
        log("code(0)".to_string());
        state.flag_a = true;
        state.ent_flag = 0;
        log("cam_set".to_string());
        log("player_show(true)".to_string());
        if mgr_present {
            log("snd_set".to_string());
            state.mgr_flags |= 8;
        }
        log("post".to_string());
        if settings_present {
            state.settings_b88 = true;
            state.settings_b87 = true;
        }
        state.flag_b = true;
        log(format!("menu({},{},{})", 0x19, 0x3eb, 0x200));
        log(format!("menu({},{},{})", 5, 0x3ea, 0x200));
        log(format!("menu({},{},{})", 0x1a, 0x3ff, 0x200));
        return;
    }
    log("error".to_string());
    log("refresh".to_string());
}

/// 効果の要約（0x00685220）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectRec {
    pub value: f32,
    pub item_index: i32,
    pub type_flags: u32,
}

/// 0x00685220: 効果を記録へ集約する（値は整数化、既存は加算）。
pub fn add_effect_record(
    records: &mut Vec<Record>,
    effect: Option<&EffectRec>,
    find: &mut dyn FnMut(i32) -> Option<usize>,
) {
    let Some(effect) = effect else { return };
    let key = if bit(effect.type_flags, 1) { effect.item_index } else { -1 };
    if let Some(idx) = find(key) {
        records[idx].count += effect.value as i32;
        return;
    }
    records.push(Record { key, count: effect.value as i32, value: 0 });
}

/// 対象フラグ更新の状態（0x0069d440）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct A6State {
    pub target_flags: u32,
    pub has_target: bool,
    pub field08: u32,
}

/// 0x0069d440: 対象にフラグを立て更新し、管理体へ渡して後処理する。
pub fn target_flag_update(state: &mut A6State, log: &mut dyn FnMut(String)) {
    if state.has_target {
        state.target_flags |= 1;
        log("target_update".to_string());
    }
    log(format!("mgr_v58({})", state.field08));
    log("refresh".to_string());
}

/// メニューtick入力（0x00683e10）。
#[derive(Clone, Copy, Debug)]
pub struct TickIn {
    pub closing: bool,
    pub bit19: bool,
    pub dialog_present: bool,
    pub dialog_ready: bool,
    pub bit4: bool,
    pub tile_active: bool,
    pub fade_present: bool,
    pub fade_value: f32,
    pub tile_value: f32,
    pub fade_const: f64,
    pub bit10: bool,
    pub other_present: bool,
    pub other_state: i32,
}

/// メニューtick状態（0x00683e10）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TickState {
    pub flags: u32,
    pub global_flag: bool,
}

/// 0x00683e10: 閉鎖中は false。各ビット条件で対話・フェード・他タイル処理を行う。
pub fn menu_tick(state: &mut TickState, inp: &TickIn, log: &mut dyn FnMut(String)) -> bool {
    if inp.closing {
        return false;
    }
    if inp.bit19 && inp.dialog_present && inp.dialog_ready {
        log("dialog".to_string());
    }
    if inp.bit4 && !inp.tile_active {
        if !inp.fade_present || inp.fade_value == 0.0 {
            let value = inp.tile_value;
            if value == 0.0 {
                if (inp.tile_value as f64) < inp.fade_const {
                    log("fade_to".to_string());
                }
            } else if (value as f64) == inp.fade_const {
                log("refresh".to_string());
                state.global_flag = false;
                state.flags &= !0x10;
            }
        }
    }
    if inp.bit10 && inp.other_present && inp.other_state == 1 {
        state.flags &= !0x400;
        log("close_anim".to_string());
    }
    true
}

/// 0x00697300: 4つの値を保持領域へ順にコピーする。
pub fn copy_four(values: &[u32; 4]) -> [u32; 4] {
    [values[0], values[1], values[2], values[3]]
}

/// Bip 位置の状態（0x00689a90）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BipState {
    pub pos: [f32; 3],
    pub scale: f32,
}

/// 0x00689a90: ルートがあれば Bip01 の位置と拡縮を大域値から設定する。
/// globals = [-x の基値, y の基値, x の基値, 拡縮の基値]。
pub fn bip_position(
    root_present: bool,
    globals: [f32; 4],
    x: f32,
    y: f32,
    scale_in: f32,
    state: &mut BipState,
    log: &mut dyn FnMut(&'static str),
) {
    if !root_present {
        return;
    }
    log("lookup");
    state.pos = [-globals[0], globals[1] - y, globals[2] - x];
    log("lookup");
    state.scale = (globals[3] * scale_in).abs();
    log("update");
}

/// 0x0069af10: 破棄時に所有者リセット（別本体）を呼ぶだけの薄い破棄処理。
pub fn sub_dtor(log: &mut dyn FnMut(&'static str)) {
    log("reset_owner");
}

/// 照明器具B（0x0069b6e0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightB {
    pub unk_a8: i32,
    pub ambient: [f32; 3],
    pub diffuse: [f32; 3],
    pub atten: [f32; 3],
    pub dimmer: f32,
    pub position: [f32; 3],
}

/// 照明器具Bの保持状態（0x0069b6e0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FixtureState {
    pub color: [f32; 3],
    pub intensity: f32,
    pub light_scale: f32,
}

/// 0x0069b6e0: 場面が有効で光源があれば黒色・減衰ゼロ・位置(10,0,0)に設定する。
pub fn light_fixture_b(
    scene_enabled: bool,
    light: Option<&mut LightB>,
    state: &mut FixtureState,
    log: &mut dyn FnMut(&'static str),
) {
    if !scene_enabled {
        return;
    }
    if let Some(light) = light {
        light.unk_a8 += 7;
        light.ambient = [0.0; 3];
        light.diffuse = [0.0; 3];
        light.atten = [0.0; 3];
        light.dimmer = 1.0;
        light.position = [10.0, 0.0, 0.0];
        state.color = [0.5; 3];
        state.intensity = 1.0;
        state.light_scale = 1.0;
        log("update");
    }
}

/// 所有物の状態（0x0069a630）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OwnState {
    pub owned: Option<u32>,
    pub control_object: Option<u32>,
}

/// 0x0069a630: 所有物があれば制御先から外し、プールへ返して空にする。
pub fn detach_owned(state: &mut OwnState, log: &mut dyn FnMut(String)) {
    if let Some(owned) = state.owned {
        if state.control_object.is_some() {
            log(format!("detach({owned})"));
        }
        log(format!("pool_release({owned})"));
        state.owned = None;
    }
}
