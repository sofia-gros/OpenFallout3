//! その10: 通知処理・名前取得・姿勢更新・音声再生・パッケージ導入。

#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    Notify(u32),
    TimerCall(u32),
    SignInRefresh,
    ShowMessage,
    PlaySound(u32),
    ResultPlay(f32),
    Install(u32),
    Refresh,
    /// A single package-construction step (step codes documented at the
    /// construction site).
    Step(u32),
}

/// 0x006f3cc0: 通知キューを捌く。大域フラグが無ければ即 false。
/// 通知列は (id, param) の seam 入力。状態はフィールド束で受け、戻り値は result フィールド。
#[allow(clippy::too_many_arguments)]
pub fn poll_notifications(
    enabled: bool,
    notifications: &[(u32, u32)],
    signed_in_before: bool,
    signed_in_after: bool,
    xuid_ok: bool,
    updating: bool,
    os_flag: bool,
    difficulty_flag: &mut bool,
    service_counter: &mut i32,
    state: &mut LiveState,
    events: &mut Vec<Ev>,
) -> bool {
    if !enabled {
        return false;
    }
    for &(id, param) in notifications {
        match id {
            9 => {
                state.ui_open = param == 1;
                if state.ui_open {
                    events.push(Ev::Notify(0x1a040));
                    // 原典: 照会 seam が真なら unk40=true（結果は gate_a として受ける）
                    state.unk40 = state.gate_a;
                } else {
                    state.unk40 = false;
                }
                state.result = param == 0;
                if state.gate_b || state.gate_c {
                    if state.ui_open {
                        events.push(Ev::TimerCall(0x3760));
                    } else {
                        if state.gate_d {
                            events.push(Ev::Notify(0x809b0));
                        }
                        events.push(Ev::TimerCall(0x3780));
                    }
                }
            }
            10 => {
                let was = signed_in_before;
                events.push(Ev::SignInRefresh);
                let now = signed_in_after;
                state.unk3c = true;
                events.push(Ev::Notify(0xed140));
                // The shared difficulty flag is set unconditionally here.
                *difficulty_flag = true;
                if now && !was {
                    state.unk3a = true;
                }
                if was && !now {
                    if state.gate_b {
                        events.push(Ev::Notify(0x83f70));
                    } else if os_flag {
                        state.unk30 = 10;
                    }
                    // The service object's counter field is zeroed.
                    *service_counter = 0;
                }
                if !was && now && state.unk30 == -1 {
                    events.push(Ev::Notify(0xbe7470));
                }
            }
            14 => {
                // This notification only sets the shared difficulty flag.
                *difficulty_flag = true;
            }
            18 => {
                if xuid_ok {
                    state.unk09 = true;
                    state.result = false;
                } else {
                    state.unk09 = false;
                    state.result = true;
                }
            }
            0x15 => events.push(Ev::Notify(0x3820)),
            0x16 => {
                if !updating {
                    events.push(Ev::Notify(0x7f3776));
                    state.updating = true;
                }
            }
            0x2000001 => {
                // Fresh local each time: online is true only for the one
                // parameter value, never sticky from an earlier message.
                let connected = param == 0x1510f0;
                state.online = connected;
            }
            0x2000007 => events.push(Ev::ShowMessage),
            _ => {}
        }
    }
    if state.unk38 && state.count != 0 && state.modes[state.count as usize] == 2 {
        if !state.ui_open {
            state.result = true;
        }
        state.unk38 = false;
    }
    state.result
}

#[derive(Debug, Clone, Default)]
pub struct LiveState {
    pub ui_open: bool,
    pub unk40: bool,
    pub result: bool,
    pub unk3c: bool,
    pub unk3a: bool,
    pub unk30: i32,
    pub unk09: bool,
    pub updating: bool,
    pub connected: bool,
    pub online: bool,
    pub unk38: bool,
    pub count: u32,
    pub modes: [i32; 6],
    pub gate_a: bool,
    pub gate_b: bool,
    pub gate_c: bool,
    pub gate_d: bool,
}

/// 0x006fa9f0: 仮想判定→中間→フォーム→名前文字列と辿り、長さが正なら文字列を返す。
/// 長さ 0xFFFF の場合は文字列長 seam で測る。
pub fn full_name(
    virt_ok: bool,
    chain: Option<Option<Option<(u16, Option<Option<String>>)>>>,
    strlen: &mut dyn FnMut(&str) -> usize,
) -> Option<String> {
    if !virt_ok {
        return None;
    }
    let mid = chain??;
    let form = mid?;
    let (slen, text) = form;
    // The length is computed first (measuring through the seam when the
    // stored length is the 0xFFFF sentinel, against an empty stand-in when
    // the text pointer is null); only then, when the length is positive,
    // is the text returned — with a null text becoming the empty string.
    let len = if slen == 0xFFFF {
        strlen(text.as_ref().and_then(|inner| inner.as_deref()).unwrap_or(""))
    } else {
        slen as usize
    };
    if len > 0 {
        return Some(text.flatten().unwrap_or_default());
    }
    None
}

/// 0x006fae30: 部品があり追加フラグがあれば、部品判定か自己判定で内部結果を返し、
/// それ以外は部品の仮想取得値を返す。部品が無ければ0。
pub fn nested_value(
    has_part: bool,
    extra: bool,
    part_check: &mut dyn FnMut() -> bool,
    self_check: &mut dyn FnMut() -> bool,
    self_value: &mut dyn FnMut() -> i32,
    part_value: &mut dyn FnMut() -> i32,
) -> i32 {
    if has_part {
        if extra {
            // Short-circuit: the self check runs only when the part check
            // fails; the self value is fetched only inside this gate.
            if !part_check() || self_check() {
                let r = self_value();
                if r != 0 {
                    return r;
                }
            }
        }
        return part_value();
    }
    0
}

/// 0x006faf20: 述語のいずれかが真なら偽、それ以外は state!=3。
pub fn state_check(p1: bool, p2: bool, p3: bool, state: i32) -> bool {
    if p1 || p2 || p3 {
        return false;
    }
    state != 3
}

/// 0x006fba60: 制御へ通知し、ハンドラ結果があれば制御の有効状態で座標を書き込み、
/// 最後に制御フラグが無ければ蓄積値を0にする。
pub fn controller_update(
    controller: &mut (bool, f32, f32, bool, f32), // active, x, y, flag222, f23c
    handler_result: Option<&mut (f32, f32)>,
    events: &mut Vec<Ev>,
) {
    events.push(Ev::Notify(1));
    if let Some(r) = handler_result {
        if controller.0 {
            // Both coordinates come from the controller itself (VV-143).
            r.0 = controller.1;
            r.1 = controller.2;
        } else {
            r.0 = 0.0;
            r.1 = 0.0;
        }
    }
    if !controller.3 {
        controller.4 = 0.0;
    }
}

/// 0x006fbae0: ノード姿勢の更新。回転行列を角度から作り、追加回転を合成し正規化 seam を通す。行列は [f32;9]。
#[allow(clippy::too_many_arguments)]
pub fn pose_update(
    node_present: bool,
    is_global: bool,
    angle_self: f32,
    angle_other: f32,
    pos: [f32; 3],
    node_pos_locked: bool,
    extra: Option<(f32, f32)>, // rx, ry（0 でない成分だけ合成）
    rot_x: &mut dyn FnMut(f32) -> [f32; 9],
    rot_y: &mut dyn FnMut(f32) -> [f32; 9],
    normalize: &mut dyn FnMut([f32; 9]) -> [f32; 9],
    global_busy: bool,
    node_again: bool,
    list_nonempty: bool,
    path_a: bool,
    path_b: bool,
    child_ok: bool,
    flag182: bool,
    events: &mut Vec<Ev>,
) -> Option<([f32; 3], [f32; 9])> {
    if !node_present {
        return None;
    }
    let a = if is_global { angle_self } else { angle_other };
    let out_pos = if node_pos_locked { None } else { Some(pos) };
    let (s, c) = a.sin_cos();
    let mut rot = [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0];
    if let Some((rx, ry)) = extra {
        if rx != 0.0 {
            rot = mat_mul(rot, rot_x(rx));
        }
        if ry != 0.0 {
            rot = mat_mul(rot, rot_y(ry));
        }
    }
    let rot = normalize(rot);
    if is_global {
        return Some((out_pos.unwrap_or(pos), rot));
    }
    if global_busy {
        return Some((out_pos.unwrap_or(pos), rot));
    }
    if !node_again {
        return Some((out_pos.unwrap_or(pos), rot));
    }
    events.push(Ev::Notify(if list_nonempty { 1 } else { 0 }));
    let mut b = false;
    let mut flag = flag182;
    if path_a {
        events.push(Ev::Install(1));
        flag = 0 != 0;
        return Some((out_pos.unwrap_or(pos), rot));
    }
    if path_b && child_ok {
        events.push(Ev::Install(1));
        flag = false;
        b = true;
    }
    if !flag && !b {
        events.push(Ev::Install(0));
        flag = true;
    }
    let _ = flag;
    Some((out_pos.unwrap_or(pos), rot))
}

fn mat_mul(a: [f32; 9], b: [f32; 9]) -> [f32; 9] {
    let mut r = [0.0; 9];
    for i in 0..3 {
        for j in 0..3 {
            r[i * 3 + j] = a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j];
        }
    }
    r
}

/// 0x006fccd0: 対象→ID解決→部品→値取得の連鎖。どこかで欠ければ初期値0。
pub fn chained_value(target: Option<(u16, Option<f32>)>) -> f32 {
    let mut result = 0.0;
    if let Some((id, sub)) = target {
        if id != 0 {
            if let Some(v) = sub {
                result = v;
            }
        }
    }
    result
}

/// 0x006fdb80: 話題への応答を作り、音声データがあれば再生ハンドルを組み立てる。
/// 副作用と分岐はイベント列＋戻りハンドル識別子で表す。
#[allow(clippy::too_many_arguments)]
pub fn play_sound_on_object(
    response: Option<(Option<SoundInfo>, Option<SoundData>)>,
    flag77: bool,
    flag78: bool,
    positional: bool,
    notify: bool,
    log_enabled: bool,
    no_log: bool,
    pos: [f32; 3],
    volume_setting: f32,
    self_id: u32,
    events: &mut Vec<Ev>,
) -> (u32, bool, bool) {
    let mut handle = 0u32;
    let mut flag77 = flag77;
    // The pending flag is a local that starts true inside the body; the
    // second returned flag is the owner field that the name branch clears
    // (both were previously folded into caller inputs / a discarded local)
    // (VV-143). The field's incoming value is an input: the body writes it
    // only in the name branch, everywhere else it is preserved (VV-145).
    let mut pending = true;
    let mut flag78 = flag78;
    // Both calls run unconditionally right after the response is obtained,
    // before the response is tested for absence (VV-145).
    events.push(Ev::Notify(0x765ee0));
    events.push(Ev::Notify(0x4e9050));
    if let Some((info, data)) = response {
        if let Some(info) = &info {
            events.push(Ev::PlaySound(info.id));
        }
        // The response call happens before the data block is fetched.
        events.push(Ev::Notify(0x6c65c0));
        if let Some(data) = &data {
            if data.has_text && flag77 {
                events.push(Ev::PlaySound(0x40000102));
                flag77 = false;
                pending = false;
            }
            if pending && flag77 {
                if data.has_name {
                    events.push(Ev::Notify(if positional { 0x105 } else { 0x106 }));
                    if !positional {
                        events.push(Ev::ResultPlay(pos[0]));
                    } else {
                        let _ = volume_setting;
                        events.push(Ev::ResultPlay(volume_setting));
                    }
                    if notify {
                        events.push(Ev::Notify(0x7664d0));
                    }
                    flag78 = false;
                    events.push(Ev::Install(handle));
                } else if info.is_some() && notify {
                    events.push(Ev::Notify(0x7664d0));
                }
            }
            if log_enabled && !no_log {
                events.push(Ev::Notify(data.id));
            }
        }
    }
    let _ = self_id;
    (handle, flag77, flag78)
}

#[derive(Debug, Clone)]
pub struct SoundInfo {
    pub id: u32,
}
#[derive(Debug, Clone)]
pub struct SoundData {
    pub id: u32,
    pub has_text: bool,
    pub has_name: bool,
}

/// 0x006fe7d0: ハンドラ結果があれば固定パラメータで再生する。
/// The speed argument is the float constant 0.75 (stored in .rdata at file
/// offset 0x9ffad8, bytes 00 00 40 3f = 0.75f) (VV-143).
pub fn play_result(handler_result: bool, events: &mut Vec<Ev>) {
    if handler_result {
        events.push(Ev::ResultPlay(0.75));
    }
}

/// 0x006ff160: 状態5/3、対象種別0x1a で即帰る。プロセス値0x7f なら委譲呼び出し。
/// それ以外は種別0x1aのパッケージを組み立て（flags から2を落とし4を立てる、種別0x15）、
/// プロセスをリフレッシュして導入する。
pub fn install_package(
    state: i32,
    target_kind: Option<u8>,
    process_code: i32,
    events: &mut Vec<Ev>,
) {
    if state == 5 {
        return;
    }
    if state == 3 {
        return;
    }
    if let Some(k) = target_kind {
        if k == 0x1a {
            return;
        }
    }
    if process_code == 0x7f {
        events.push(Ev::Notify(0x7f));
        return;
    }
    // Full construction sequence (VV-143): create kind 0x1a, init kind 0x1a,
    // clear flag bit 2, set flag bit 4, build a descriptor bound to self,
    // attach it to the package, drop the descriptor, set the package type
    // to 0x15, refresh the process, install with (true, true).
    events.push(Ev::Step(0x1a01));
    events.push(Ev::Step(0x1a02));
    events.push(Ev::Step(0x1a03));
    events.push(Ev::Step(0x1a04));
    events.push(Ev::Step(0x1a05));
    events.push(Ev::Step(0x1a06));
    events.push(Ev::Step(0x1a07));
    events.push(Ev::Step(0x1a08));
    events.push(Ev::Refresh);
    events.push(Ev::Install(0x15));
}