//! 006ee300 (first half): WinMain-style startup sequence up to the
//! message loop. Callees are seams recorded in trace order.

#[derive(PartialEq, Debug)]
pub enum StartupResult {
    Early(i32),
    Continue,
}

pub struct StartupIn {
    pub last_error_b7: bool,
    pub remote_session: bool,
    pub processors: u32,
    pub existing_window: bool,
    pub launcher_needed: bool,
    pub shell_nonzero: bool,
    pub player_not_ready: bool,
    pub flag_74860: bool,
}

pub fn startup_default() -> StartupIn {
    StartupIn { last_error_b7: false, remote_session: false, processors: 4,
        existing_window: false, launcher_needed: false, shell_nonzero: false,
        player_not_ready: false, flag_74860: false }
}

pub fn run_startup(inp: &StartupIn) -> (StartupResult, Vec<&'static str>) {
    let mut log: Vec<&'static str> = Vec::new();
    let mut processors = inp.processors;
    log.push("create_mutex");
    if inp.last_error_b7 {
        log.push("msgbox_already");
        return (StartupResult::Early(0), log);
    }
    if inp.remote_session {
        log.push("msgbox_remote");
        return (StartupResult::Early(0), log);
    }
    log.push("config_aa5e70");
    log.push("config_aa5d90");
    log.push("config_aa5dc0");
    log.push("config_aa5df0");
    log.push("config_aa5e20");
    log.push("get_system_info");
    log.push("build_path");
    if processors == 1 {
        processors = 2;
        log.push("processors_bumped");
    }
    log.push("find_window");
    if inp.existing_window {
        log.push("set_foreground");
        return (StartupResult::Early(0), log);
    }
    for s in ["step_4766a0", "set_exit_callback", "set_callback", "step_89f850",
        "step_ab5c60", "step_476920", "step_bfc3f0", "step_b458d0", "step_4340c0",
        "alloc_tag3b", "set_cb_6e4080", "set_cb_ad28e0", "flag_8f208", "step_aa65e0",
        "set_cb_bce500", "memctx_eb0", "step_432f70", "memctx_f70", "memctx_f00_f",
        "step_829290", "memctx_f70", "set_str_e8", "set_path_obj2", "build_path_a",
        "build_path_b", "set_path_obj3", "build_path_a", "build_path_c", "set_path_obj4",
        "set_path_obj3"] {
        log.push(s);
    }
    if processors == 1 {
        processors = 2;
        log.push("processors_bumped");
    }
    if inp.launcher_needed {
        log.push("step_48fb40");
        log.push("manager_stop");
        log.push("build_launch_path");
        log.push("append_launch_path");
        log.push("shell_execute");
        if inp.shell_nonzero {
            log.push("memctx_end");
            return (StartupResult::Early(0), log);
        }
    }
    for s in ["manager_bce5f0", "alloc_file", "construct_file", "fs_bc7cc0",
        "config_aa5e70", "config_aa5d90", "config_aa5dc0", "config_aa5df0", "config_aa5e20",
        "memctx_f00_18", "update_state", "memctx_f70", "memctx_f00_13", "step_6e4e40",
        "memctx_f70", "register_class", "adjust_rect", "create_window", "alloc_globals",
        "construct_globals", "memctx_f00_d", "alloc_iface", "construct_iface", "memctx_f70",
        "globals_6e4240", "flag_8ee09", "dev_4a0370", "dev_eb130", "dev_eb0c0",
        "step_6e4170", "globals_6e9ba0", "step_61ab60", "step_58ee80", "globals_6e49d0",
        "step_5cc010", "step_6e5720", "dev_4a03c0", "step_6e2570", "step_7facb0",
        "memctx_f70", "globals_eb1a0", "store_fieldac"] {
        log.push(s);
    }
    if processors > 1 {
        log.push("step_724a80");
    }
    log.push("step_5f1140");
    log.push("step_609220");
    if inp.flag_74860 {
        log.push("step_5e31d0");
    }
    for s in ["step_491a90", "set_position", "tes_435fb0", "player_772750", "set_loading",
        "step_78cf20", "step_43bbe0", "clear_flag", "step_6e7db0", "step_6e80e0",
        "step_61abe0", "player_c24b70", "set_running1", "step_bc8600"] {
        log.push(s);
    }
    if inp.player_not_ready {
        for s in ["step_43cd60", "step_619c40", "step_7f9d50", "step_7fb230", "step_c24b70"] {
            log.push(s);
        }
    } else {
        log.push("step_7f9d50");
    }
    log.push("step_aa4b30");
    (StartupResult::Continue, log)
}
