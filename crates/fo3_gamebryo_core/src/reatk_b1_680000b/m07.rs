//! m07: Pipboy 系（可視切替・修飾値・管理クラス生成・ライト・画面初期化）。
use crate::reatk_b1_680000b::Log;

/// 0x006983c0: ルートがあれば対象オブジェクトの unk30 bit0 を show で切り替え、
/// store 時は first 側／他方側の保存欄へ書く。ルートが無ければ保存のみ。
/// オブジェクトが無い場合は保存もせず戻る。
pub fn set_visibility_6983c0(
    first: bool,
    show: bool,
    store: bool,
    root_present: bool,
    object_present: bool,
    unk30: &mut u32,
    stored: &mut (bool, bool),
) {
    if root_present {
        if !object_present {
            return;
        }
        if !show {
            *unk30 |= 1;
        } else {
            *unk30 &= !1;
        }
        if store {
            if first {
                stored.0 = show;
            } else {
                stored.1 = show;
            }
        }
        return;
    }
    if store {
        if first {
            stored.0 = show;
        } else {
            stored.1 = show;
        }
    }
}

/// 0x006984d0: (value - unk164) / 除数を 0–1 へクランプし、unk168==0 なら反転して
/// 状態へ書き込む（カウンタ加算）。計算した t を返す。
#[allow(clippy::too_many_arguments)]
pub fn modifier_apply_6984d0(
    value: f32,
    unk164: f32,
    divisor: f32,
    unk168: f32,
    state_present: bool,
    count: &mut u32,
    state_val: &mut f32,
    _log: &mut Log,
) -> Option<f32> {
    let v = (value - unk164) / divisor;
    let mut t = if v < 1.0 { v } else { 1.0 };
    if 0.0 > t {
        t = 0.0;
    }
    if unk168 == 0.0 {
        t = 1.0 - t;
    }
    if state_present {
        *count += 1;
        *state_val = t;
    }
    Some(t)
}

/// 0x006985a0: Pipboy 管理クラスのコンストラクタ相当の初期状態。
pub struct PipboyManager {
    pub objects: [u32; 4],
    pub groups: [[u32; 3]; 3],
    pub values: [[f32; 3]; 3],
    pub unk144: bool,
    pub unk150: bool,
    pub state: i32,
    pub unk158: bool,
    pub unk15c: u32,
    pub unk160: bool,
    pub unk161: bool,
    pub enabled: bool,
    pub unk162: bool,
}

impl PipboyManager {
    /// 全ポインタ空、値 0、state=-1、enabled=true で生成する。
    pub fn new_manager() -> Self {
        PipboyManager {
            objects: [0; 4],
            groups: [[0; 3]; 3],
            values: [[0.0; 3]; 3],
            unk144: false,
            unk150: false,
            state: -1,
            unk158: false,
            unk15c: 0,
            unk160: false,
            unk161: false,
            enabled: true,
            unk162: false,
        }
    }
}

/// 0x00698fe0 の状態。
#[derive(Default)]
pub struct LightState {
    pub active: bool,
    pub start: f32,
    pub unk168: f32,
    pub ctrl_count: u32,
    pub ctrl_value: f32,
}

/// 0x00698fe0 の入力。
#[derive(Default)]
pub struct LightIn {
    pub time: f32,
    pub root_present: bool,
    pub effect_present: bool,
    pub divisor: f32,
    pub effect2_controllers: usize,
    pub mgr_present: bool,
    pub ctrl2_present: bool,
}

/// 0x00698fe0: Pipboy ライトのフェード。t を計算してコントローラへ書き、
/// t が unk168 と一致したら消灯処理へ進む。
pub fn pipboy_light_698fe0(st: &mut LightState, inp: &LightIn, log: &mut Log) {
    if !st.active {
        return;
    }
    log.push("call_6984d0");
    if inp.root_present && inp.effect_present {
        log.push("effect_hide");
    }
    let mut t = (inp.time - st.start) / inp.divisor;
    t = if t < 1.0 { t } else { 1.0 };
    if 0.0 > t {
        t = 0.0;
    }
    if st.unk168 == 0.0 {
        t = 1.0 - t;
    }
    if inp.root_present && inp.effect_present && inp.effect2_controllers > 0 && inp.mgr_present {
        if inp.ctrl2_present {
            st.ctrl_count += 1;
            st.ctrl_value = t;
        } else {
            log.push("ctrl3_set");
        }
        log.push("mgr_update");
    }
    if t == st.unk168 {
        st.active = false;
        if st.unk168 == 0.0 && inp.root_present && inp.effect_present {
            log.push("effect_show");
        }
    }
}

/// 0x00699230 の入力。
#[derive(Default)]
pub struct ScreenIn {
    pub g1077610: bool,
    pub unk28: bool,
    pub player_present: bool,
    pub player_check: bool,
    pub object_present: bool,
    pub object1_present: bool,
    pub geometry_present: bool,
    pub geometry1_present: bool,
    pub screen_present: bool,
    pub screen1st_present: bool,
    pub rect_ok: bool,
    pub light_present: bool,
    pub light1_present: bool,
    pub unk44v: u32,
    pub unk40v: u32,
    pub scale: f32,
}

/// 0x00699230 の状態。
#[derive(Default)]
pub struct ScreenState {
    pub unk44: u32,
    pub unk40: u32,
    pub unk48: f32,
    pub unk4c: bool,
    pub unk94: bool,
    pub unk160: bool,
    pub unk161: bool,
}

/// 0x00699230: Pipboy 画面の初期化。ガードを通過したら形状を取り込み、
/// 補助関数群を順に呼び、スケール等を保存してライトを点ける。
pub fn pipboy_screen_699230(st: &mut ScreenState, inp: &ScreenIn, log: &mut Log) {
    if !inp.g1077610 || inp.unk28 || !inp.player_present || !inp.player_check {
        return;
    }
    if !inp.object_present {
        return;
    }
    log.push("call_69a4b0");
    log.push("attach_screen");
    if inp.geometry_present && inp.object1_present && inp.geometry1_present {
        log.push("call_69b090_a");
        log.push("call_69b090_b");
        log.push("call_697660");
    }
    log.push("call_698b40");
    log.push("call_697f00");
    log.push("call_697dd0");
    if inp.screen_present {
        log.push("update_screen");
    }
    if inp.screen1st_present {
        log.push("update_screen1st");
    }
    if inp.rect_ok {
        log.push("call_697330");
        log.push("call_697300");
    }
    st.unk44 = inp.unk44v;
    st.unk40 = inp.unk40v;
    st.unk4c = true;
    st.unk94 = true;
    st.unk48 = inp.scale;
    if inp.screen_present {
        if inp.light_present {
            log.push("light_on");
            st.unk161 = false;
        }
    } else {
        st.unk161 = false;
    }
    if inp.screen1st_present {
        if inp.light1_present {
            log.push("light1_on");
            st.unk160 = false;
        }
    } else {
        st.unk160 = false;
    }
}
