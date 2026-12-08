//! その4: ウィンドウ手続き（0x006e5130）。
//! OS 呼び出しはイベント列 seam で表し、戻り値は原典の分岐どおりに決める。

#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    CursorShow(bool),
    InputDispatch,
    DefaultProc,
    Activate(bool),
    RendererReset,
    SysCommand(u32),
    MouseMoveHandled,
    SizeNotify(i32, i32),
    Destroyed,
    EraseReturn1,
    ShowMessage(u32),
    DefaultProcZeroLparam,
}

/// 入力情報の処理結果 seam: (戻り値, handled)
pub struct InputOutcome {
    pub code: i64,
    pub handled: bool,
    pub result: i64,
}

/// カーソル表示の原典ヘルパー: 表示状態フラグが目標と違うときだけ切り替える。
pub fn set_cursor_visible(show: bool, currently_visible: bool, events: &mut Vec<Ev>) -> bool {
    if show {
        if !currently_visible {
            events.push(Ev::CursorShow(true));
            return true;
        }
        currently_visible
    } else if currently_visible {
        events.push(Ev::CursorShow(false));
        false
    } else {
        currently_visible
    }
}

#[allow(clippy::too_many_arguments)]
pub fn window_proc(
    msg: u32,
    wparam: usize,
    lparam: isize,
    gate_present: bool,
    gate_enabled: bool,
    gate_cursor: bool,
    cursor_visible: bool,
    input: Option<InputOutcome>,
    os_present: bool,
    renderer_present: bool,
    lparam_struct: Option<[i32; 4]>,
    os_active: bool,
    os_fullscreen: bool,
    counter_a: i32,
    probe_a: bool,
    probe_b: bool,
    flag_1d8: i32,
    nc_flag: bool,
    size_target_present: bool,
    windowed_flag: bool,
    hwnd_is_target: bool,
    sys_block: bool,
    sys_other: bool,
    default_result: i64,
    events: &mut Vec<Ev>,
) -> i64 {
    let mut cursor_visible = cursor_visible;
    if gate_present && gate_enabled {
        cursor_visible = set_cursor_visible(gate_cursor, cursor_visible, events);
        events.push(Ev::InputDispatch);
        if let Some(out) = &input {
            if out.code >= 0 && out.handled {
                return out.result;
            }
        }
    }
    let _ = cursor_visible;
    match msg {
        0x281 => {
            events.push(Ev::DefaultProcZeroLparam);
            default_result
        }
        6 => {
            match (wparam & 0xffff) as u16 {
                1 | 2 => {
                    if ((wparam >> 16) & 0xffff) == 0 && os_present {
                        events.push(Ev::Activate(true));
                        events.push(Ev::RendererReset);
                    }
                }
                0 => {
                    if os_present && os_active {
                        if os_fullscreen && counter_a == 0 && !probe_a && !probe_b {
                            events.push(Ev::ShowMessage(6));
                        }
                        if os_present && flag_1d8 == 0 {
                            events.push(Ev::Activate(false));
                        }
                    }
                }
                _ => {}
            }
            0
        }
        0x86 => {
            if wparam == 0 {
                events.push(Ev::CursorShow(true)); // 大域フラグ設定の記録
            }
            default_result_fallthrough(events, default_result)
        }
        0x84 => {
            events.push(Ev::DefaultProc);
            if !gate_present || !gate_enabled {
                if os_present && renderer_present {
                    set_cursor_visible(default_result != 1, cursor_visible, events);
                }
            }
            default_result
        }
        0x200 => {
            if os_present {
                // 座標変換して照会 seam が真なら処理済み
                let _ = (lparam & 0xffff, (lparam as u32 >> 16) & 0xffff);
                if nc_flag {
                    events.push(Ev::MouseMoveHandled);
                    return 0;
                }
            }
            default_result_fallthrough(events, default_result)
        }
        5 => 0,
        0x47 => {
            if size_target_present {
                let p = lparam_struct.expect("lparam points to a struct");
                events.push(Ev::SizeNotify(p[2], p[3]));
            } else if !windowed_flag {
                return 0;
            }
            default_result_fallthrough(events, default_result)
        }
        0x105 => 0,
        2 => {
            if os_present {
                events.push(Ev::Destroyed);
            }
            default_result_fallthrough(events, default_result)
        }
        0x14 => {
            if hwnd_is_target {
                events.push(Ev::EraseReturn1);
                return 1;
            }
            default_result_fallthrough(events, default_result)
        }
        0x112 => {
            if sys_block && !sys_other {
                match (wparam & 0xffff) as u16 {
                    0xf140 | 0xf170 => return 1,
                    _ => {}
                }
            }
            default_result_fallthrough(events, default_result)
        }
        _ => {
            events.push(Ev::DefaultProc);
            default_result
        }
    }
}

fn default_result_fallthrough(events: &mut Vec<Ev>, default_result: i64) -> i64 {
    events.push(Ev::DefaultProc);
    default_result
}