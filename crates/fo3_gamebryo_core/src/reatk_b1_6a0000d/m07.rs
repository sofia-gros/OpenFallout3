//! その7: ビーム生成・付着生成・適用・体力演出・再起状態。

#[derive(Clone, Copy, Debug)]
pub struct BeamCtorInput {
    pub beam_const: i32,
    pub speed: f32,
    pub owner_is_player: bool,
    pub player_data: bool,
    pub player_flags: u32,
    pub pos_z: f32,
    pub z_add: f32,
    pub ctrl_node: bool,
    pub sound_form: Option<u32>,
    pub sound_playing: bool,
    pub unkb8: bool,
    pub shooter_is_player: bool,
    pub timer_add: f32,
    pub timer: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamCtorOut {
    pub beam_count: i32,
    pub speed: f32,
    pub pos_z: f32,
    pub timer: f32,
}

/// 0x006acae0: 基底生成後、ビーム数を大域定数で初期化し速度を設定。
/// 発生元がプレイヤーでプレイヤーデータがあり flags&1 が無ければ z に定数を加える。
/// ビームを生成して即解放し、物理初期化・角度設定・音声初期化を行い、
/// 回転ベクトル (-3.402823466e+38,0,0,0) をコントローラノードへ適用、
/// セルへ登録する。音声フォームがあれば差し替え、保持対象があるときだけ
/// 位置と所有者を設定して再生する。最後に 3D 更新し、
/// 射手がプレイヤーでなければ大域タイマへ加算、そうでなければリストへ追加する。
pub fn construct_beam(inp: BeamCtorInput, event: &mut dyn FnMut(&str)) -> BeamCtorOut {
    event("base_ctor");
    let mut pos_z = inp.pos_z;
    if inp.owner_is_player && inp.player_data && (inp.player_flags & 1) == 0 {
        pos_z = inp.z_add + pos_z;
        event("adjust_pos");
    }
    event("create_beam");
    event("init_physics");
    event("set_angle");
    event("init_sound");
    if inp.ctrl_node {
        event("apply_rotation");
    }
    event("add_reference");
    if let Some(_id) = inp.sound_form {
        if inp.sound_playing {
            event("stop_sound");
        }
        if inp.unkb8 {
            event("assign_sound");
            event("sound_pos");
            event("sound_owner");
            event("sound_play");
        }
    }
    event("update3d");
    let mut timer = inp.timer;
    if !inp.shooter_is_player {
        timer += inp.timer_add;
    } else {
        event("list_add");
    }
    BeamCtorOut { beam_count: inp.beam_const, speed: inp.speed, pos_z, timer }
}

#[derive(Clone, Debug)]
pub struct AttachCtorInput {
    pub target_id: u32,
    pub target_root: Option<u32>,
    pub bone: Option<u32>,
    pub loaded: u32,
    pub model_path: Option<String>,
    pub handle_playing: bool,
    pub root_node: bool,
    pub follow: i32,
}

/// 0x006ab6e0: 基底処理の後、対象 ID があればフォームを引きルートの骨を保持する。
/// 後処理・読込対象の付着・登録を行い、モデルがあれば音声ハンドルを差し替え、
/// ルートがあるときだけ位置と追従を設定して再生 (引数 1) する。
pub fn construct_attach(inp: AttachCtorInput, event: &mut dyn FnMut(&str)) {
    event("base");
    if inp.target_id != 0 {
        event("lookup_target");
        if inp.target_root.is_some() {
            if inp.bone.is_some() {
                event("store_bone");
            }
        }
    }
    event("post");
    let _ = inp.loaded;
    event("attach_loaded");
    event("register");
    if inp.model_path.is_some() {
        if inp.handle_playing {
            event("stop_handle");
        }
        if inp.root_node {
            event("sound");
            event("sound_pos");
            event("sound_follow");
            event("sound_play");
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TargetObj {
    pub inner: Option<u32>,
}

/// 0x006bc300: 2つのリンク先が両方そろい、対象の内部対象があれば
/// それへ適用して applied フラグを 1 にする。
pub fn apply_to_target(obj: Option<TargetObj>, other: Option<u32>, event: &mut dyn FnMut(&str)) -> i32 {
    if let (Some(o), Some(_p)) = (obj, other) {
        if o.inner.is_some() {
            event("apply");
            return 1;
        }
    }
    0
}

#[derive(Clone, Copy, Debug)]
pub struct HealthActor {
    pub value: f32,
    pub key: i32,
}

/// 0x006a5a10: 基底処理の後、リンク先が無ければ戻る。
/// 大域フラグ有効・レベル>=2 なら r=値/100 を [0,1] へ丸め (下限比較は
/// 閾値定数、上限は 1)、>0 なら t=1-d/100 として補間値で設定して return、
/// 0 なら 0 で設定する (この経路では通常処理へ落ちない)。
/// 条件が無ければ通常処理を呼ぶ。
/// 注: 原典の上限比較は d=c>閾値?1:c の形で閾値定数は 1.0 相当として seam 化した。
pub fn actor_health_feedback(
    actor: Option<HealthActor>,
    global_flag: bool,
    level: i32,
    lerp_ends: (f32, f32),
    event: &mut dyn FnMut(&str),
) {
    event("base");
    let a = match actor {
        Some(a) => a,
        None => return,
    };
    if global_flag && level >= 2 {
        let r = a.value / 100.0;
        let c = if r < 0.0 { 0.0 } else { r };
        let d = if c > 1.0 { 1.0 } else { c };
        if d > 0.0 {
            let t = 1.0 - d / 100.0;
            let inv = (t - 0.0) / (1.0 - 0.0);
            let v = lerp_ends.0 + (lerp_ends.1 - lerp_ends.0) * inv;
            event(&format!("set:{}", v));
            return;
        }
        event("set:0");
        return;
    }
    event("fallback");
    let _ = a.key;
}

#[derive(Clone, Copy, Debug)]
pub struct ReanimateInput {
    pub root: bool,
    pub ctrl: bool,
    pub state: i32,
    pub spine_rec: Option<u32>,
}

/// 0x006b9ca0: 基底処理の後、ルートがあればコントローラへ
/// (state<40 なら (true,true)、そうでなければ (false,false)) を設定し、
/// state<30 ならルート更新を呼び、背骨ノードのレコードがあれば
/// そのフィールドを保持して値 6 で呼び出す。
pub fn reanimate_state(inp: ReanimateInput, event: &mut dyn FnMut(&str)) {
    event("base");
    if inp.root {
        if inp.ctrl {
            if inp.state < 40 {
                event("ctrl:true,true");
            } else {
                event("ctrl:false,false");
            }
        }
        if inp.state < 30 {
            event("update_root");
        }
        event("find_spine");
        if inp.spine_rec.is_some() {
            event("rec_set");
        }
    }
}
