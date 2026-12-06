//! その3: 破棄・更新・照明・周期チェック。

#[derive(Clone, Copy, Debug)]
pub struct BoltDtorInput {
    pub target_differs: bool,
    pub global_val: f32,
    pub threshold: f32,
    pub timer: f32,
    pub entries: usize,
    pub sound_playing: bool,
}

/// 0x006ace30: 対象がプレイヤーの対象と異なる場合、大域値が閾値以上なら
/// その値、未満なら 0 を大域タイマから引く。リスト除去、コントローラ/ルート/
/// 付属物の後片付けを順に行い、entry を全件たどって同じ後片付けをして破棄する。
/// 音声が再生中なら停止・解放する。戻り値は更新後のタイマ。
pub fn destroy_bolt_projectile(inp: BoltDtorInput, event: &mut dyn FnMut(&str)) -> f32 {
    let mut timer = inp.timer;
    if inp.target_differs {
        let delta = if inp.global_val < inp.threshold { 0.0 } else { inp.global_val };
        timer -= delta;
    }
    event("remove_from_list");
    event("detach");
    event("clear_controller");
    event("attach_parent");
    event("clear_attachments");
    for _ in 0..inp.entries {
        event("entry");
        event("detach");
        event("clear_controller");
        event("attach_parent");
        event("clear_attachments");
        event("delete_entry");
    }
    if inp.sound_playing {
        event("sound_stop");
        event("sound_release");
    }
    timer
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TickState {
    pub last: f32,
    pub acc: f32,
}

/// 0x006b3560: delta=now-last。last>now か last<0 なら delta=0 に戻し、
/// ただし 0<now<0.30000001192092896 のときは delta=now。last は常に now へ更新。
/// 一時停止量>0 なら加算せず戻る。そうでなければ acc へ加算して更新を呼ぶ。
pub fn projectile_tick(st: &mut TickState, now: f32, pause: f32, event: &mut dyn FnMut(&str)) {
    let mut delta = now - st.last;
    if st.last > now || st.last < 0.0 {
        delta = 0.0;
        if now > 0.0 && now < 0.30000001192092896 {
            delta = now;
        }
    }
    st.last = now;
    if pause > 0.0 {
        return;
    }
    st.acc += delta;
    event("update");
}

#[derive(Clone, Copy, Debug)]
pub struct LightDef {
    pub color: u32,
    pub fade: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightState {
    pub diffuse: (f32, f32, f32),
    pub specular: (f32, f32, f32),
    pub dimmer: f32,
    pub scale: f32,
}

/// 0x006b1fa0: ID からフォームを引き、照明型でなければ何もしない。
/// 点光源を作り scale=1、色はバイト分解 (r=byte0, g=byte1, b=byte2) して /255、
/// diffuse に設定。specular は (500,0,0)。dimmer は fade 値。
/// 管理者があれば登録し、親へ attach する。
pub fn attach_light(
    light: Option<LightDef>,
    manager_present: bool,
    event: &mut dyn FnMut(&str),
) -> Option<LightState> {
    event("lookup");
    let def = light?;
    event("create_light");
    let c = def.color;
    let diffuse = (
        (c as u8) as f32 / 255.0,
        ((c >> 8) as u8) as f32 / 255.0,
        ((c >> 16) as u8) as f32 / 255.0,
    );
    event("set_diffuse");
    event("set_specular");
    event("set_dimmer");
    if manager_present {
        event("add_light");
    }
    event("attach_parent");
    Some(LightState { diffuse, specular: (500.0, 0.0, 0.0), dimmer: def.fade, scale: 1.0 })
}

#[derive(Clone, Copy, Debug)]
pub struct CrippleActor {
    pub value_zero: bool,
    pub handler_blocked: bool,
    pub flag215: bool,
    pub player_blocked: bool,
}

/// 0x006a6650: timer が閾値を超えたときだけ timer=0 に戻して判定する。
/// 対象値が 0 でハンドラ判定が不成立なら、大域フラグを立てたまま
/// 条件付きで演出と音声を出し、処理呼び出し後にフラグを下ろす。
/// 戻り値は更新後の timer。
pub fn cripple_check(
    timer: f32,
    threshold: f32,
    actor: Option<CrippleActor>,
    event: &mut dyn FnMut(&str),
) -> f32 {
    if timer > threshold {
        let timer = 0.0;
        if let Some(a) = actor {
            if a.value_zero && !a.handler_blocked {
                event("global_flag:on");
                if a.flag215 && !a.player_blocked {
                    event("spawn_effect");
                    event("sound:FXCrippleHead");
                }
                event("process");
                event("global_flag:off");
            }
        }
        return timer;
    }
    timer
}
