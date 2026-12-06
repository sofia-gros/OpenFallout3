// OS / window message layer. Hex addresses in comments are evidence anchors.
use std::collections::VecDeque;

// ---------- 006e5080 ----------
pub struct Env5080 {
    pub mgr_present: bool,
    pub mgr_byte1c: u8,
    pub global_ptr_present: bool,
    pub calls: Vec<&'static str>,
}
// 006e5080: only argument 2 runs the shutdown sequence, in exact canon order.
pub fn dispatch_5080(env: &mut Env5080, a: i32) {
    if a != 2 {
        return;
    }
    env.calls.push("pre_shutdown");
    if env.mgr_present {
        env.calls.push("mgr_a");
    }
    env.calls.push("global_g_call");
    env.mgr_byte1c = 1;
    env.calls.push("mgr_b");
    env.calls.push("singleton_b_call");
    env.calls.push("singleton_v2");
    env.calls.push("mid_shutdown");
    env.calls.push("global_c_v2");
    env.calls.push("post_shutdown");
    if env.global_ptr_present {
        env.calls.push("delete_global");
    }
    env.global_ptr_present = false;
    env.calls.push("singleton_d_v2");
    if env.mgr_present {
        env.calls.push("mgr_a");
    }
}

// ---------- 006e5520 ----------
pub struct Env5520 {
    pub early_flag: bool,
    pub seam_bool: bool,
    pub os_present: bool,
    pub svc_present: bool,
    pub svc_flags: u8,
    pub fcc4: bool,
    pub hwnd_present: bool,
    pub g_ddf8: i32,
    pub g_dde0: i32,
    pub g_ddec: i32,
    pub g_bd8: i32,
    pub try_result: bool,
    pub msgbox_result: i32,
    pub thread_id: u32,
    pub os_owner: u32,
    pub calls: Vec<String>,
}
fn release_focus_5520(env: &mut Env5520) {
    if env.os_present {
        if env.thread_id == env.os_owner {
            return;
        }
        if env.svc_present && env.svc_flags & 8 == 0 {
            env.calls.push("svc_call_1".into());
        }
    }
}
// 006e5520: message-box routing with early flag, seam attempt and fallbacks.
pub fn route_5520(env: &mut Env5520, a2: u32) -> i32 {
    let mut result = 6i32;
    if env.early_flag {
        return match a2 & 0xf {
            2 => 5,
            _ => 6,
        };
    }
    env.calls.push("pre".into());
    let t = (a2 & 0xf) as i32;
    if env.seam_bool && env.os_present && env.svc_present {
        env.seam_bool = false;
        let (mut v1, mut v2, mut v3) = (0i32, 0i32, 0i32);
        match t {
            3 => {
                v3 = env.g_ddf8;
                v1 = env.g_dde0;
                v2 = env.g_ddec;
            }
            4 => {
                v1 = env.g_dde0;
                v2 = env.g_ddec;
            }
            _ => {}
        }
        let mut done = false;
        if t != 2 && t != 0 {
            env.calls.push(format!("try_{}_{}_{}", v1, v2, v3));
            if env.try_result {
                done = true;
            }
        }
        if !done {
            if env.fcc4 && env.hwnd_present {
                match t {
                    2 => result = 5,
                    3 | 4 => result = 6,
                    _ => {}
                }
            } else {
                release_focus_5520(env);
                env.calls.push("msgbox".into());
                result = env.msgbox_result;
            }
        }
        env.seam_bool = true;
    } else if !env.fcc4 || !env.hwnd_present {
        release_focus_5520(env);
        env.calls.push("msgbox".into());
        result = env.msgbox_result;
    }
    env.calls.push("post".into());
    result
}

// ---------- 006e5130 ----------
pub struct Env5130 {
    pub gate_present: bool,
    pub gate_enabled: bool,
    pub gate_cursor_visible: bool,
    pub dispatch_result: i32,
    pub info_handled: bool,
    pub info_ret: i64,
    pub cursor_flag: bool,
    pub cursor_returns: VecDeque<i32>,
    pub def_result: i64,
    pub os_present: bool,
    pub os_active: bool,
    pub os_fullscreen: bool,
    pub os_destroyed: bool,
    pub renderer_present: bool,
    pub flag_368: bool,
    pub flag_1d8: bool,
    pub probe_results: VecDeque<bool>,
    pub flag_568: bool,
    pub pos_global_present: bool,
    pub window_pos: [i32; 4],
    pub fcc4: bool,
    pub hwnd_global: i64,
    pub flag_b28: bool,
    pub flag_cac: bool,
    pub mouse_result: bool,
    pub calls: Vec<String>,
}
impl Env5130 {
    fn show_cursor(&mut self, arg: i32) -> i32 {
        self.calls.push(format!("show_cursor_{}", arg));
        self.cursor_returns.pop_front().unwrap_or(0)
    }
    pub fn set_cursor_visible(&mut self, show: bool) {
        if show {
            if !self.cursor_flag {
                self.show_cursor(1);
                self.cursor_flag = true;
            }
        } else if self.cursor_flag {
            while self.show_cursor(0) > 0 {}
            self.cursor_flag = false;
        }
    }
    fn def_proc(&mut self, lparam: i64) -> i64 {
        self.calls.push(format!("def_{}", lparam));
        self.def_result
    }
}
// 006e5130: window procedure. hwnd/msg/wparam/lparam modelled as integers.
pub fn wndproc_5130(env: &mut Env5130, hwnd: i64, msg: u32, wparam: usize, lparam: i64) -> i64 {
    if env.gate_present && env.gate_enabled {
        let visible = env.gate_cursor_visible;
        env.set_cursor_visible(visible);
        env.calls.push("input_dispatch".into());
        if env.dispatch_result >= 0 && env.info_handled {
            return env.info_ret;
        }
    }
    match msg {
        0x281 => return env.def_proc(0),
        6 => {
            match (wparam & 0xffff) as u16 {
                1 | 2 => {
                    if ((wparam >> 16) & 0xffff) as u16 == 0 && env.os_present {
                        env.calls.push("os_activate_1".into());
                        env.calls.push("renderer_0".into());
                    }
                }
                0 => {
                    if env.os_present && env.os_active {
                        if env.os_fullscreen && !env.flag_368 {
                            let p1 = env.probe_results.pop_front().unwrap_or(false);
                            env.calls.push("probe_3f5".into());
                            if !p1 {
                                let p2 = env.probe_results.pop_front().unwrap_or(false);
                                env.calls.push("probe_3ef".into());
                                if !p2 {
                                    env.calls.push("notify_6".into());
                                }
                            }
                        }
                        if env.os_present && !env.flag_1d8 {
                            env.calls.push("os_activate_0".into());
                        }
                    }
                }
                _ => {}
            }
            return 0;
        }
        0x86 => {
            if wparam == 0 {
                env.flag_568 = true;
            }
        }
        0x84 => {
            let r = env.def_proc(lparam);
            if !env.gate_present || !env.gate_enabled {
                if env.os_present && env.renderer_present {
                    let show = r != 1;
                    env.set_cursor_visible(show);
                }
            }
            return r;
        }
        0x200 => {
            if env.os_present {
                env.calls.push("mouse_move".into());
                if env.mouse_result {
                    return 0;
                }
            }
        }
        5 => return 0,
        0x47 => {
            if env.pos_global_present {
                let p = env.window_pos;
                env.calls.push(format!("resize_{}_{}", p[2], p[3]));
            } else if !env.fcc4 {
                return 0;
            }
        }
        0x105 => return 0,
        2 => {
            if env.os_present {
                env.os_destroyed = true;
            }
        }
        0x14 => {
            if env.hwnd_global == hwnd {
                return 1;
            }
        }
        0x112 => {
            if env.flag_b28 && !env.flag_cac {
                match (wparam & 0xffff) as u16 {
                    0xf140 | 0xf170 => return 1,
                    _ => {}
                }
            }
        }
        _ => {}
    }
    env.def_proc(lparam)
}

// ---------- 00429db0 ----------
pub struct Env9db0 {
    pub fcc4: bool,
    pub post_count: i32,
    pub clones_count: i32,
    pub queued: i32,
    pub background: i32,
    pub task_count: i32,
    pub shown: bool,
    pub calls: Vec<String>,
}
// 00429db0: loading status text update.
pub fn update_29db0(env: &mut Env9db0) {
    if env.fcc4 {
        return;
    }
    let i_post = env.post_count;
    let i_refs = env.clones_count + env.queued;
    let i_bg = env.background;
    let i_tasks = env.task_count;
    if i_bg != 0 || i_refs != 0 || i_post != 0 || i_tasks != 0 {
        env.calls.push(format!("format_{}_{}_{}_{}", i_post, i_refs, i_bg, i_tasks));
        env.shown = true;
    } else if env.shown {
        env.shown = false;
        env.calls.push("clear_text".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn t5080() {
        let mut e = Env5080 { mgr_present: true, mgr_byte1c: 0, global_ptr_present: true, calls: vec![] };
        dispatch_5080(&mut e, 1);
        assert!(e.calls.is_empty());
        dispatch_5080(&mut e, 2);
        assert_eq!(e.calls.len(), 12);
        assert_eq!(e.mgr_byte1c, 1);
        assert!(!e.global_ptr_present);
        assert_eq!(e.calls[0], "pre_shutdown");
        assert_eq!(e.calls[11], "mgr_a");
    }
    fn env5520() -> Env5520 {
        Env5520 { early_flag: false, seam_bool: false, os_present: false, svc_present: false, svc_flags: 0, fcc4: false, hwnd_present: false, g_ddf8: 30, g_dde0: 10, g_ddec: 20, g_bd8: 0, try_result: false, msgbox_result: 7, thread_id: 1, os_owner: 2, calls: vec![] }
    }
    #[test]
    fn t5520() {
        let mut e = env5520();
        e.early_flag = true;
        assert_eq!(route_5520(&mut e, 0x12), 5);
        assert_eq!(route_5520(&mut e, 0x13), 6);
        let mut e = env5520();
        assert_eq!(route_5520(&mut e, 0), 7);
        assert_eq!(e.calls, ["pre", "msgbox", "post"]);
        let mut e = env5520();
        e.seam_bool = true;
        e.os_present = true;
        e.svc_present = true;
        e.try_result = true;
        assert_eq!(route_5520(&mut e, 3), 6);
        assert_eq!(e.calls[1], "try_10_20_30");
        assert!(e.seam_bool);
        let mut e = env5520();
        e.seam_bool = true;
        e.os_present = true;
        e.svc_present = true;
        e.fcc4 = true;
        e.hwnd_present = true;
        assert_eq!(route_5520(&mut e, 2), 5);
        let mut e = env5520();
        e.seam_bool = true;
        e.os_present = true;
        e.svc_present = true;
        assert_eq!(route_5520(&mut e, 5), 7);
        assert!(e.calls.iter().any(|c| c == "svc_call_1"));
    }
    fn env5130() -> Env5130 {
        Env5130 { gate_present: false, gate_enabled: false, gate_cursor_visible: false, dispatch_result: -1, info_handled: false, info_ret: 0, cursor_flag: false, cursor_returns: VecDeque::new(), def_result: 42, os_present: false, os_active: false, os_fullscreen: false, os_destroyed: false, renderer_present: false, flag_368: false, flag_1d8: false, probe_results: VecDeque::new(), flag_568: false, pos_global_present: false, window_pos: [0; 4], fcc4: false, hwnd_global: 0, flag_b28: false, flag_cac: false, mouse_result: false, calls: vec![] }
    }
    #[test]
    fn t5130() {
        let mut e = env5130();
        e.gate_present = true;
        e.gate_enabled = true;
        e.gate_cursor_visible = true;
        e.dispatch_result = 0;
        e.info_handled = true;
        e.info_ret = 99;
        assert_eq!(wndproc_5130(&mut e, 1, 0x999, 0, 0), 99);
        let mut e = env5130();
        assert_eq!(wndproc_5130(&mut e, 1, 0x281, 3, 55), 42);
        assert_eq!(e.calls, ["def_0"]);
        let mut e = env5130();
        e.os_present = true;
        assert_eq!(wndproc_5130(&mut e, 1, 6, 1, 0), 0);
        assert_eq!(e.calls, ["os_activate_1", "renderer_0"]);
        let mut e = env5130();
        e.os_present = true;
        assert_eq!(wndproc_5130(&mut e, 1, 6, (1 << 16) | 1, 0), 0);
        assert!(e.calls.is_empty());
        let mut e = env5130();
        assert_eq!(wndproc_5130(&mut e, 1, 5, 0, 0), 0);
        assert_eq!(wndproc_5130(&mut e, 1, 0x105, 0, 0), 0);
        let mut e = env5130();
        e.hwnd_global = 7;
        assert_eq!(wndproc_5130(&mut e, 7, 0x14, 0, 0), 1);
        assert_eq!(wndproc_5130(&mut e, 8, 0x14, 0, 0), 42);
        let mut e = env5130();
        e.flag_b28 = true;
        assert_eq!(wndproc_5130(&mut e, 1, 0x112, 0xf140, 0), 1);
        assert_eq!(wndproc_5130(&mut e, 1, 0x112, 0xf141, 0), 42);
        let mut e = env5130();
        e.os_present = true;
        e.renderer_present = true;
        e.cursor_flag = true;
        e.def_result = 1;
        e.cursor_returns = [2, 1, 0].into();
        assert_eq!(wndproc_5130(&mut e, 1, 0x84, 0, 0), 1);
        assert!(!e.cursor_flag);
        let mut e = env5130();
        assert_eq!(wndproc_5130(&mut e, 1, 0x47, 0, 0), 0);
        e.pos_global_present = true;
        e.window_pos = [0, 0, 640, 480];
        assert_eq!(wndproc_5130(&mut e, 1, 0x47, 0, 0), 42);
        assert!(e.calls.iter().any(|c| c == "resize_640_480"));
        let mut e = env5130();
        e.os_present = true;
        wndproc_5130(&mut e, 1, 2, 0, 0);
        assert!(e.os_destroyed);
    }
    #[test]
    fn t29db0() {
        let mut e = Env9db0 { fcc4: true, post_count: 1, clones_count: 0, queued: 0, background: 0, task_count: 0, shown: false, calls: vec![] };
        update_29db0(&mut e);
        assert!(e.calls.is_empty());
        e.fcc4 = false;
        update_29db0(&mut e);
        assert_eq!(e.calls, ["format_1_0_0_0"]);
        assert!(e.shown);
        e.post_count = 0;
        update_29db0(&mut e);
        assert_eq!(e.calls[1], "clear_text");
        assert!(!e.shown);
        update_29db0(&mut e);
        assert_eq!(e.calls.len(), 2);
    }
}
