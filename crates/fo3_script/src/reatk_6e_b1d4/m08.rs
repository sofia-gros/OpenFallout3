//! 006ee300 (second half): one message-loop iteration and the shutdown
//! sequence. Callees are seams recorded in trace order.

#[derive(Default)]
pub struct LoopState {
    pub paused: bool,
    pub globals_first_byte: u8,
}

pub struct LoopIn {
    pub messages: Vec<bool>,
    pub foreground: bool,
    pub tes_active: bool,
    pub flag_a1d8: bool,
    pub flag_a54c: bool,
    pub device_status: i32,
    pub quit: bool,
    pub reset: bool,
    pub pause_check: bool,
    pub main_thread: bool,
    pub fullscreen: bool,
}

pub fn loop_default() -> LoopIn {
    LoopIn { messages: Vec::new(), foreground: true, tes_active: false,
        flag_a1d8: false, flag_a54c: false, device_status: 0, quit: false,
        reset: false, pause_check: false, main_thread: false, fullscreen: false }
}

/// Returns (break_loop, log).
pub fn run_iteration(inp: &LoopIn, st: &mut LoopState) -> (bool, Vec<&'static str>) {
    let mut log: Vec<&'static str> = Vec::new();
    for handled in &inp.messages {
        if *handled {
            log.push("msg_handled");
        } else {
            log.push("msg_translate");
            log.push("msg_dispatch");
        }
    }
    let active = inp.foreground || inp.tes_active || inp.flag_a1d8 || inp.flag_a54c;
    if active {
        if inp.device_status < 0 {
            log.push("dev_ba10");
            log.push("dev_ba90");
            log.push("sleep50");
        } else {
            log.push("main_loop_frame");
        }
        if st.paused {
            st.paused = false;
            for s in ["audio_bcf990", "step_be910", "step_6c41f0", "audio_bcfe20"] {
                log.push(s);
            }
            if inp.fullscreen {
                log.push("adjust_ex_active");
                log.push("set_window_pos_active");
            }
        }
        if !st.paused && st.globals_first_byte != 0 && inp.device_status >= 0 {
            log.push("step_657f40");
            st.globals_first_byte = 0;
        }
    } else {
        if !st.paused {
            st.paused = true;
            if !inp.pause_check {
                if inp.main_thread {
                    log.push("step_657ab0");
                    st.globals_first_byte = 1;
                }
            }
            for s in ["audio_bcf970", "step_be8e0", "step_6c41f0", "audio_bcfe20",
                "render_ae6ee0", "step_469ae0", "step_69e430"] {
                log.push(s);
            }
            if inp.fullscreen {
                log.push("adjust_ex_inactive");
                log.push("set_window_pos_inactive");
            }
        }
        log.push("sleep50");
    }
    if inp.quit {
        return (true, log);
    }
    if inp.reset {
        log.push("globals_6e8340");
    }
    (false, log)
}

pub struct ShutdownIn {
    pub targets: [bool; 3],
    pub flag_904f8: bool,
    pub processors: u32,
    pub flag_74860: bool,
    pub tes_child: bool,
    pub file_present: bool,
}

pub fn shutdown_default() -> ShutdownIn {
    ShutdownIn { targets: [false; 3], flag_904f8: false, processors: 4,
        flag_74860: false, tes_child: false, file_present: false }
}

pub fn run_shutdown(inp: &ShutdownIn) -> (i32, Vec<&'static str>) {
    let mut log: Vec<&'static str> = Vec::new();
    log.push("set_running0");
    log.push("step_61aef0");
    log.push("step_61cfd0");
    for (i, present) in inp.targets.iter().enumerate() {
        if *present {
            log.push(["clear_target1", "clear_target2", "clear_target3"][i]);
        }
    }
    log.push("clear_f6e04c");
    if inp.flag_904f8 {
        log.push("step_84c0d0");
    }
    log.push("step_431ba0");
    if inp.processors > 1 {
        log.push("step_7241b0");
    }
    for s in ["step_6e2360", "step_48f980", "step_48f9b0", "step_619140"] {
        log.push(s);
    }
    if inp.tes_child {
        log.push("step_6e4010");
    }
    for s in ["step_491e00", "step_69d7d0", "step_6c3990", "step_6beb00",
        "audio_manager_stop", "step_46b710", "step_56a290", "step_56ca20"] {
        log.push(s);
    }
    if inp.flag_74860 {
        log.push("step_5e9a60");
    }
    for s in ["delete_tes", "step_6e4fd0", "step_609300", "step_58ef20", "step_7a91b0",
        "manager2_stop", "step_59b5f0", "step_4c0cc0", "step_405170", "step_6bd950",
        "delete_iface", "delete_globals", "manager3_stop", "step_539fa0", "dev_6e8670",
        "dev_6e8740", "step_5cc090", "step_829880", "step_b458f0", "step_48fb40"] {
        log.push(s);
    }
    if inp.file_present {
        log.push("delete_file");
    }
    for s in ["step_4340e0", "step_ab5ca0", "step_4792a0", "step_bfc650", "step_89f910",
        "text_6ef370", "heap_6a0250", "text_6ef260", "memctx_end"] {
        log.push(s);
    }
    (0, log)
}


/// 0x006ee300 (whole): startup, then the message loop (PeekMessage-style
/// iterations with foreground / cooperative-level branching and the
/// pause/resume blocks, all inside `run_iteration`) until an iteration
/// reports the termination condition, then the shutdown sequence.
/// Returns the program result (0 after a full run).
pub fn run_main(
    startup: &crate::reatk_6e_b1d4::m07::StartupIn,
    iterations: &[LoopIn],
    shutdown: &ShutdownIn,
) -> (i32, Vec<&'static str>) {
    let (result, mut log) = crate::reatk_6e_b1d4::m07::run_startup(startup);
    if let crate::reatk_6e_b1d4::m07::StartupResult::Early(v) = result {
        return (v, log);
    }
    let mut st = LoopState::default();
    for inp in iterations {
        let (break_loop, mut part) = run_iteration(inp, &mut st);
        log.append(&mut part);
        if break_loop {
            break;
        }
    }
    let (code, mut tail) = run_shutdown(shutdown);
    log.append(&mut tail);
    (code, log)
}