//! その6: 戦闘対象の設定、カメラ更新、ハンドル割当、念動力の更新。

/// 戦闘対象オブジェクトの入力。
#[derive(Clone, Debug)]
pub struct EngageObject {
    pub obj_type: i32,
}

/// 戦闘対象設定の入力。
#[derive(Clone, Debug)]
pub struct EngageInput {
    pub has_context: bool,
    pub ctx_target_is_target: bool,
    pub blocked: bool,
    pub target_is_player: bool,
    pub other: Option<EngageObject>,
    pub self_present: bool,
    pub self_check: bool,
}

/// 0x006a6180: 文脈がある場合に目標を差し替え、遮断されていなければ
/// 相手と自身の種別条件を満たすときに交戦を開始する。
pub fn set_combat_target(inp: EngageInput, event: &mut dyn FnMut(&str)) {
    if inp.has_context {
        if !inp.ctx_target_is_target {
            event("set_target");
        }
        if !inp.blocked {
            let other_ok = match &inp.other {
                Some(o) => o.obj_type == 0x12,
                None => true,
            };
            let self_ok = !inp.self_present || !inp.self_check;
            if other_ok && self_ok {
                event("engage");
            }
        }
    }
}

/// カメラのアクター入力。
#[derive(Clone, Debug)]
pub struct CameraActor {
    pub alive: bool,
    pub has_node: bool,
}

/// カメラ更新の入力。
#[derive(Clone, Debug)]
pub struct CameraInput {
    pub source_actor: Option<CameraActor>,
    pub target_present: bool,
    pub node_present: bool,
    pub distance: f32,
    pub actor_is_player: bool,
    pub player_flag: bool,
    pub actor_pos: [f32; 3],
    pub node_world: [f32; 3],
    pub target_point: [f32; 3],
}

/// 0x006aaef0: アクターと対象とノードが揃わなければ真を返し、
/// 近距離のプレイヤーでは位置を吸着させ、距離がある場合は
/// 目標点への方位と pitch で回転を設定してからノードを更新する。
pub fn camera_update(inp: CameraInput, event: &mut dyn FnMut(&str)) -> bool {
    let actor_node = match &inp.source_actor {
        Some(a) if a.alive && a.has_node => true,
        _ => false,
    };
    if !actor_node || !inp.target_present || !inp.node_present {
        return true;
    }
    if inp.distance < 0.5 && inp.actor_is_player && !inp.player_flag {
        event("set_pos");
    }
    if inp.distance > 0.0 {
        let flat_x = inp.target_point[0] - inp.node_world[0];
        let flat_y = inp.target_point[1] - inp.node_world[1];
        let dz = inp.target_point[2] - inp.node_world[2];
        let flat_len = (flat_x * flat_x + flat_y * flat_y).sqrt();
        let pitch = (dz as f64).atan2(flat_len as f64);
        let heading = (flat_x as f64).atan2(flat_y as f64);
        event(&format!("set_rot:{}:{}", heading, -pitch));
    }
    event("update_node");
    false
}

/// ハンドル割当の所有者入力。
#[derive(Clone, Debug)]
pub struct HandleOwner {
    pub v02c_present: bool,
}

/// ハンドル割当の入力（探索結果とビット取得結果の seam）。
#[derive(Clone, Debug)]
pub struct HandleInput {
    pub has_node: bool,
    pub node_target: bool,
    pub target_inner: bool,
    pub owner: Option<HandleOwner>,
    pub owner_obj_v100: bool,
    pub owner_bits0: u32,
    pub lookup_holder: bool,
    pub holder_bits0: u32,
    pub inner_bits: u32,
    pub fallback_value: u32,
    pub b_after: i32,
    pub increment: f32,
    pub owner_is_player: bool,
}

/// ハンドル割当の保持状態。
#[derive(Clone, Debug, PartialEq)]
pub struct HandleState {
    pub counter: u32,
    pub accum: f32,
}

/// ハンドル割当の結果。
#[derive(Clone, Debug, PartialEq)]
pub struct HandleOut {
    pub hi_written: Option<u32>,
}

/// 0x006a9ca0: 初期化の後、所有者経路か自己経路かで上位16ビットを決め、
/// 下位ビットと合成して対象へ書き、最後に所有者がプレイヤーでない場合
/// 蓄積値へ増分を加える。カウンタが 0 に巻いた場合は 10 に戻す。
pub fn assign_handle(
    a: i32,
    b: i32,
    inp: HandleInput,
    st: &mut HandleState,
    event: &mut dyn FnMut(&str),
) -> HandleOut {
    let _ = b;
    event(&format!("init:{}:{}", a, b));
    let mut out = HandleOut { hi_written: None };
    if inp.has_node {
        let owner_v02c = inp.owner.as_ref().map(|o| o.v02c_present).unwrap_or(false);
        let hi: u32;
        if owner_v02c {
            if inp.owner_obj_v100 {
                hi = inp.owner_bits0 >> 16;
            } else if inp.lookup_holder {
                hi = inp.holder_bits0 >> 16;
            } else {
                hi = inp.fallback_value;
            }
        } else if inp.lookup_holder {
            hi = inp.inner_bits >> 16;
        } else {
            st.counter = (st.counter + 1) & 65535;
            if st.counter == 0 {
                st.counter = 10;
            }
            hi = st.counter;
        }
        event("node_bits");
        let lo = ((inp.b_after & 0xff80) | 7) as u32;
        let combined = (hi << 16) | lo;
        if inp.node_target {
            if inp.target_inner {
                out.hi_written = Some(combined);
            }
            event("target_update");
        }
    }
    // 原典の比較対象は所有者ではなく、その v02c() の戻り値である。
    let owner_is_player =
        inp.owner.as_ref().map(|o| o.v02c_present).unwrap_or(false) && inp.owner_is_player;
    if !owner_is_player {
        st.accum += inp.increment;
    }
    out
}

/// 念動力の保持状態。
#[derive(Clone, Debug, PartialEq)]
pub struct TeleState {
    pub velocity: f32,
    pub strength: f32,
    pub skip_cost: bool,
    pub released: bool,
}

/// 念動力更新の入力（入力ボタンと設定値の seam）。
#[derive(Clone, Debug)]
pub struct TeleInput {
    pub node_present: bool,
    pub node_object: bool,
    pub grab_present: bool,
    pub target_is_player: bool,
    pub field63c: i32,
    pub worlds_equal: bool,
    pub btn6: bool,
    pub btn4: bool,
    pub s_base: f32,
    pub s_rate: f32,
    pub dc_factor: f32,
    pub s_max: f32,
    pub s_min_strength: f32,
    pub s_cap_a: f32,
    pub s_cap_b: f32,
    pub offset1c: f32,
    pub base_strength: f32,
}

/// 0x006bbea0: 基底更新の後、掴み対象がプレイヤー自身で条件を満たす場合に
/// ボタン入力で速度を増減させ、強さをクランプして書き戻す。
/// それ以外は通知呼び出しで終わる。
pub fn telekinesis_update(
    delta: f32,
    inp: TeleInput,
    st: &mut TeleState,
    event: &mut dyn FnMut(&str),
) {
    event("base_update");
    if inp.node_present && inp.node_object {
        if inp.grab_present
            && inp.target_is_player
            && inp.field63c == 3
            && inp.worlds_equal
        {
            if inp.btn6 && inp.btn4 {
                if st.velocity > inp.s_base + inp.s_rate * inp.dc_factor {
                    st.released = true;
                }
                event("notify_false");
            } else if inp.btn4 {
                if st.velocity < inp.s_base {
                    st.velocity = inp.s_base;
                }
                st.velocity += inp.s_rate * delta;
                if st.velocity > inp.s_max {
                    st.velocity = inp.s_max;
                }
            } else if inp.btn6 {
                if st.velocity > -inp.s_base {
                    st.velocity = -inp.s_base;
                }
                st.velocity -= inp.s_rate * delta;
                if st.velocity < -inp.s_max {
                    st.velocity = -inp.s_max;
                }
            } else {
                st.velocity = 0.0;
            }
            st.strength = st.velocity * delta + inp.base_strength;
            if st.strength < inp.s_min_strength {
                st.strength = inp.s_min_strength;
            }
            if st.strength > inp.s_cap_a * (inp.s_cap_b * inp.offset1c) {
                st.strength = inp.offset1c * inp.s_cap_b * inp.s_cap_a;
            }
            event("set_field");
            if !st.skip_cost {
                event("charge");
            }
            st.skip_cost = false;
            return;
        }
    }
    event("notify_false");
}
