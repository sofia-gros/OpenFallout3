//! その2: 生成系コンストラクタと単純な判定。

#[derive(Clone, Copy, Debug)]
pub struct ProjCtorInput {
    pub scale74: f32,
    pub mult: f32,
    pub init: bool,
    pub node: bool,
    pub ctrl: bool,
    pub model: bool,
    pub handle_playing: bool,
    pub mover: bool,
    pub obj_id: Option<u32>,
    pub global_id: u32,
    pub add: f32,
    pub timer: f32,
    pub rot_w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjCtorOut {
    pub radius: f32,
    pub factor: f32,
    pub speed: f32,
    pub timer: f32,
}

/// 0x006aa2b0: 基底生成後、radius=scale*倍率、諸フィールド初期化、
/// init の有無で参照登録経路を分け、回転 (w=大域定数,0,0,0) を適用し、
/// モデルがあればハンドルを差し替え、mover を登録する。
/// 最後に保持オブジェクトが大域プレイヤーと異なれば大域タイマへ加算する。
pub fn construct_projectile(inp: ProjCtorInput, event: &mut dyn FnMut(&str)) -> ProjCtorOut {
    event("base_ctor");
    let radius = inp.scale74 * inp.mult;
    event("init_fields");
    if inp.init {
        event("attach_ref");
    } else {
        event("clear_ref");
    }
    event("post1");
    event("post2");
    let _rot = (inp.rot_w, 0.0f32, 0.0f32, 0.0f32);
    event("get_node");
    if inp.node && inp.ctrl {
        event("apply_rotation");
    }
    event("register");
    if inp.model {
        if inp.handle_playing {
            event("stop_handle");
        }
        event("assign_handle");
    }
    if inp.mover {
        event("mover_attach");
    }
    event("finalize");
    let mut timer = inp.timer;
    if inp.obj_id.map(|id| id != inp.global_id).unwrap_or(false) {
        timer += inp.add;
    }
    event("set_flag");
    ProjCtorOut { radius, factor: 1.0, speed: 0.0, timer }
}

/// 0x006b9c40: 型変換失敗→false、状態チェック失敗→false、状態 4/6→false、それ以外 true。
pub fn can_target(cast_ok: bool, check_ok: bool, state: i32) -> bool {
    if !cast_ok {
        return false;
    }
    if !check_ok {
        return false;
    }
    if state == 4 || state == 6 {
        return false;
    }
    true
}

#[derive(Clone, Copy, Debug)]
pub struct FogCtorInput {
    pub dur_raw: f32,
    pub dur_min: f32,
    pub mag_raw: f32,
    pub mag_min: f32,
    pub speed_base: f32,
    pub speed_mult: f32,
    pub reference: bool,
    pub sound: bool,
    pub handle_playing: bool,
    pub controller: bool,
    pub caster_ref: Option<u32>,
    pub global_id: u32,
    pub add: f32,
    pub timer: f32,
    pub rot_w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogCtorOut {
    pub duration: f32,
    pub magnitude: f32,
    pub speed: f32,
    pub scale: f32,
    pub timer: f32,
}

/// 0x006b1700: duration/magnitude は生値と下限の大きい方、speed=設定値*倍率。
/// 参照・音声・コントローラを順に登録し、施術者参照が大域と異なれば加算する。
pub fn construct_fog(inp: FogCtorInput, event: &mut dyn FnMut(&str)) -> FogCtorOut {
    event("base_ctor");
    let duration = if inp.dur_raw > inp.dur_min { inp.dur_raw } else { inp.dur_min };
    let magnitude = if inp.mag_raw > inp.mag_min { inp.mag_raw } else { inp.mag_min };
    let speed = inp.speed_base * inp.speed_mult;
    event("init_fields");
    if inp.reference {
        event("attach_ref");
    } else {
        event("clear_ref");
    }
    event("init_a");
    event("init_b");
    let _rot = (inp.rot_w, 0.0f32, 0.0f32, 0.0f32);
    event("apply_rotation");
    event("register_cell");
    if inp.sound {
        if inp.handle_playing {
            event("stop_handle");
        }
        event("assign_sound");
        event("set_volume:1");
    }
    if inp.controller {
        event("controller_attach");
        event("controller_config");
    }
    event("finalize");
    let mut timer = inp.timer;
    if inp.caster_ref.map(|id| id != inp.global_id).unwrap_or(false) {
        timer += inp.add;
    }
    FogCtorOut { duration, magnitude, speed, scale: 1.0, timer }
}

#[derive(Clone, Copy, Debug)]
pub struct TargetView {
    pub blocked: bool,
    pub second: bool,
    pub id: u16,
    pub state: i32,
}

/// 0x006a7160: object→target を取り、ブロック/第2チェック/適用判定を短絡評価し、
/// 通過したら型検査が真か state!=4 のときに true。
pub fn check_object_target(
    object_present: bool,
    target: Option<TargetView>,
    value: f32,
    cast_check: bool,
    mut apply: impl FnMut(u16, f32) -> bool,
) -> bool {
    if object_present {
        if let Some(t) = target {
            if !t.blocked && !t.second && apply(t.id, value) {
                if cast_check || t.state != 4 {
                    return true;
                }
            }
        }
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchOutcome {
    Special,
    Fallback,
}

/// 0x006a80c0: 前処理の後、大域フラグ有効・レベル>=2・対象がプレイヤーのときだけ
/// スロット経路 (1, 0.0) を取り、それ以外は通常経路へフォールバックする。
pub fn dispatch_actor_event(
    global_flag: bool,
    level: i32,
    is_player: bool,
    event: &mut dyn FnMut(&str),
) -> DispatchOutcome {
    event("pre");
    if global_flag && level >= 2 && is_player {
        event("slot:1:0");
        return DispatchOutcome::Special;
    }
    event("fallback");
    DispatchOutcome::Fallback
}

/// 0x006a8060: 前処理の後、同条件なら値 1.0 と状態 (1, 大域値) を設定し、
/// それ以外は通常経路へフォールバックする。
pub fn actor_special_or_fallback(
    global_flag: bool,
    level: i32,
    is_player: bool,
    state_value: f32,
    event: &mut dyn FnMut(&str),
) -> DispatchOutcome {
    event("pre");
    if global_flag && level >= 2 && is_player {
        event("set_value:1");
        let _ = state_value;
        event("set_state:1");
        return DispatchOutcome::Special;
    }
    event("fallback");
    DispatchOutcome::Fallback
}
