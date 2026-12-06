//! 第一群その6: 拡散・再生制御・終了処理・確保系。大域状態は構造体で受け取る。

/// 0x006bc590: selected!=-1 なら通常分と残量分、そうでなければ -1 と 25..32 へ拡散する。
pub fn fanout(selected: i32, value: f32, global_a: f32, global_b: f32, mut emit: impl FnMut(f32, i32)) {
    if selected != -1 {
        let remaining = global_a * value;
        emit(value, selected);
        emit(remaining, -1);
    } else {
        emit(value, -1);
        let scaled = value * global_b;
        for i in 25..32 {
            emit(scaled, i);
        }
    }
}

/// 0x006bf300 の大域状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct MusicState {
    pub flag_a: u32,
    pub flag_b: u32,
    pub flags: u32,
    pub last_id: u16,
    pub other_id: u16,
    pub saved_rate: f32,
    pub fade: f32,
    pub next_time: u32,
    pub last_time: u32,
}

/// 0x006bf300: 同一 id の再入は早期終了。時刻を記録し、flags&2 で分岐する。
pub fn music_trigger(state: &mut MusicState, id: u16, now: u32, interval: i32, rate: f32, mut event: impl FnMut(&str)) {
    if (state.flag_a != 0 || state.flag_b != 0) && state.last_id == id {
        return;
    }
    state.next_time = now.wrapping_add((interval / 2) as u32);
    state.flag_b = state.next_time;
    state.last_time = now;
    state.flag_a = now;
    state.last_id = id;
    if state.flags & 2 == 0 {
        state.saved_rate = rate;
        state.fade = 0.0;
        state.flags = (state.flags & !8) | 0x10;
        event("play");
        event("refresh");
    } else if state.other_id != id {
        state.flags |= 8;
    }
}

/// 0x006bd6f0 の大域状態。
#[derive(Clone, Copy, Debug)]
pub struct StopState {
    pub disabled: bool,
    pub current: Option<i32>,
    pub rate: f32,
}

/// 0x006bd6f0: 対象が現在のもの（または無指定）で有効なときだけ停止処理を行い、通知する。
pub fn stop_sound(state: &mut StopState, object: Option<i32>, check: bool, mult: f64, mut event: impl FnMut(&str)) {
    if !state.disabled && (object.is_none() || object == state.current) && state.current.is_some() {
        if check {
            event("sndA");
            event("sndB");
        } else {
            let label = format!("sndC{}", (state.rate as f64 * mult) as u32);
            event(&label);
        }
        state.current = None;
        event("mgr0");
    }
}

/// 0x006beb00 の大域インターフェース群。
#[derive(Clone, Copy, Debug, Default)]
pub struct ShutdownState {
    pub flags: u32,
    pub a: Option<i32>,
    pub b: Option<i32>,
    pub c: Option<i32>,
    pub d: Option<i32>,
    pub res: Option<i32>,
    pub e: Option<i32>,
    pub f: Option<i32>,
}

/// 0x006beb00: flags&1 のときだけ、stop と release 群を原典順に実行する。
pub fn shutdown(state: &mut ShutdownState, mut event: impl FnMut(&str)) {
    if state.flags & 1 != 0 {
        if state.flags & 2 != 0 && state.a.is_some() && state.b.is_some() {
            event("stopB");
            state.flags &= !2;
        }
        if state.b.is_some() {
            event("relB");
            state.b = None;
        }
        if state.c.is_some() {
            event("relC");
            state.c = None;
        }
        if state.d.is_some() {
            event("relD");
            state.d = None;
        }
        if state.res.is_some() {
            event("relRes");
            state.res = None;
        }
        if state.e.is_some() {
            event("relE");
            state.e = None;
        }
        if state.a.is_some() {
            event("relA");
            state.a = None;
        }
        if state.f.is_some() {
            event("relF");
            state.f = None;
        }
        state.flags &= !1;
    }
}

/// 0x006be970: 有効かつ時刻取得が成功したとき (time*1000) を u32 化して返す。
pub fn playback_ms(flags: u32, time: Option<f64>, status: i32) -> u32 {
    if flags & 1 != 0 {
        if let Some(time) = time {
            if status >= 0 {
                return (time * 1000.0) as u32;
            }
        }
    }
    0
}

/// 0x006b9f60: manager があれば除去し、data があれば後片付けと解放をして消す。
pub fn cleanup_owned(has_manager: bool, data: Option<i32>, mut event: impl FnMut(&str)) -> Option<i32> {
    if has_manager {
        event("remove");
    }
    if data.is_some() {
        event("clean");
        event("free");
    }
    None
}

/// 0x006bab90（0x74）／0x006bbd90（0x60）: 確保できたときだけ構築する。
/// 原典の一時保持は成功時に解除されるため、通常経路で解放は起きない。
pub fn alloc_construct(size: usize, allocated: bool, mut event: impl FnMut(&str)) -> Option<usize> {
    if allocated {
        event("construct");
        Some(size)
    } else {
        None
    }
}

/// 0x006bd640: 最後の区切りの位置に置換文字列（7文字の seam）を差し込み、
/// 元の末尾（区切り以降）をその後ろへ戻す。区切りが無い場合は原典では未定義動作。
pub fn replace_last_segment(path: &str, replacement: &str) -> String {
    let pos = path.rfind('\\').expect("path separator required");
    format!("{}{}{}", &path[..pos], replacement, &path[pos..])
}
