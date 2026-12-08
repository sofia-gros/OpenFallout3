//! 006edbe0: main frame loop body. Every callee is a seam recorded in
//! trace order; flag refresh happens twice, exactly as in the canon body.

#[derive(Default)]
pub struct FrameState {
    pub frame: u32,
    pub counter2: u32,
    pub f2a62: i32,
    pub f2c74: f32,
    pub ac8c: i32,
    pub mode4: i32,
    pub flag_6f4f3: bool,
    pub flag_a0f7: bool,
}

pub struct FrameIn {
    pub tab_down: bool,
    pub alt_down: bool,
    pub sky_mode: i32,
    pub different_menu: bool,
    pub paused: bool,
    pub f3: bool,
    pub f5: bool,
    pub f6: bool,
    pub f3_b: bool,
    pub f5_b: bool,
    pub f6_b: bool,
    pub has_cell_flag: bool,
    pub start_menu_hidden: bool,
    pub start_menu_active: bool,
    pub alt_menu_check: bool,
    pub tes_flag: bool,
    pub tes_busy: bool,
    pub havok_mode: i32,
    pub scene_mode: i32,
    pub flag_8f061: bool,
    pub has_mgr: bool,
    pub mgr_active: bool,
    pub check19160: bool,
    pub code_191a0: i32,
    pub code_19d10: bool,
    pub iface_present: bool,
    pub cursor_flag: bool,
    pub cursor_obj_present: bool,
    pub cursor_value: bool,
    pub flag_74864: bool,
    pub mode_value: i32,
    pub flag_6f4f3: bool,
    pub flag_a0f7: bool,
}

pub fn run_frame(inp: &FrameIn, st: &mut FrameState) -> Vec<&'static str> {
    let mut log: Vec<&'static str> = Vec::new();
    if inp.tab_down && inp.alt_down {
        return log;
    }
    log.push("updater_update");
    log.push("refresh_flags1");
    if inp.sky_mode == 3 && !inp.different_menu {
        log.push("sky_special");
    }
    log.push("step_6e46e0");
    log.push(if !inp.f3 && !inp.paused { "step_ea9b0_on" } else { "step_ea9b0_off" });
    log.push("refresh_flags2");
    if inp.has_cell_flag {
        log.push("cell_fade");
    }
    log.push("cell_update");
    st.f2a62 = 0;
    st.f2c74 = 0.0;
    log.push("step_6e57b0");
    log.push("step_492fe0");
    st.frame += 1;
    st.ac8c = 0;
    if !inp.f3_b {
        st.counter2 += 1;
    }
    log.push("step_6e4390");
    log.push("step_6e4430");
    log.push("step_aa49c0");
    if !inp.start_menu_hidden {
        if inp.start_menu_active {
            log.push("pause_menu");
        } else if inp.alt_menu_check {
            log.push("tes_433a30");
        }
    }
    log.push("step_6e42c0");
    log.push("render_list_update");
    log.push("step_6ed400");
    log.push("iface_update");
    if !inp.f3_b && !inp.paused {
        log.push("step_4918f0");
    }
    if inp.has_mgr {
        log.push("step_84c110");
    }
    if !inp.f3_b && !inp.paused {
        if inp.tes_flag && !inp.tes_busy {
            log.push("tes_43ac20");
        }
        log.push("world_advance");
        log.push("step_6e28b0");
        if inp.havok_mode == 1 {
            log.push("tes_4338d0");
        }
    }
    log.push("step_78e270");
    let update = (!inp.f3_b || inp.f5_b) && !inp.f6_b && !inp.paused;
    if update {
        log.push("step_78de60");
        if inp.havok_mode == 1 {
            log.push("step_634f80");
        }
        log.push("step_78ed50");
        log.push("step_78cb00");
    }
    log.push("step_78c030");
    if inp.flag_8f061 {
        log.push("step_8294a0");
    }
    log.push("step_6e3640");
    log.push("step_6e3970");
    log.push("step_59bd60");
    log.push("step_6e4890");
    if inp.havok_mode == 1 {
        log.push("havok_stats");
    }
    log.push("step_46c070");
    log.push("camera_set_viewport");
    if inp.scene_mode != 4 {
        log.push("scene_aaf0");
    }
    log.push("step_ada410");
    log.push("tes_436b40");
    log.push("step_ae1630");
    log.push("tes_437dc0");
    if update {
        if inp.havok_mode > 1 {
            log.push("step_7244b0");
            log.push("step_724350");
        } else {
            log.push("step_725a00");
        }
    }
    log.push("step_6e5830");
    if inp.havok_mode > 1 && !update {
        log.push("havok_stats");
        if inp.check19160 {
            log.push("step_619e30");
        }
    }
    if !inp.paused {
        log.push("step_608bd0");
    }
    log.push("step_5c89c0");
    if inp.havok_mode == 1 {
        if inp.flag_74864 {
            log.push("step_5e8fd0");
        }
        log.push("step_7a74a0");
    }
    if inp.mgr_active {
        log.push("step_84c170");
    }
    if inp.code_191a0 == 0x3f4 && inp.code_19d10 {
        log.push("step_6ecc50");
    }
    log.push("step_4ef9b0");
    log.push("step_ae6870");
    if !inp.iface_present {
        log.push("step_61f260");
    }
    log.push("iface_6f3f70");
    if inp.iface_present && inp.cursor_flag {
        log.push("set_cursor_visible");
    }
    if !inp.cursor_obj_present {
        log.push("create_cursor_obj");
    }
    log.push("cursor_set_unk074");
    let mut mode4 = inp.mode_value;
    if mode4 > 2 {
        mode4 = if mode4 == 3 { 0 } else { 2 };
    }
    st.mode4 = mode4;
    log.push("cursor_set_unk078");
    if inp.cursor_flag {
        log.push("cursor_7820");
    }
    log.push("step_6ed560");
    log.push("step_6e4900");
    st.flag_6f4f3 = inp.flag_6f4f3;
    if st.flag_6f4f3 {
        log.push("step_48fba0");
        st.flag_6f4f3 = false;
    }
    if update {
        if inp.havok_mode > 1 {
            log.push("step_7243b0");
        } else {
            log.push("step_724fb0");
        }
    }
    log.push("step_6e4510");
    log.push("step_6e4960");
    st.flag_a0f7 = inp.flag_a0f7;
    if st.flag_a0f7 {
        st.flag_a0f7 = false;
        log.push("step_6196b0");
    }
    log.push("step_c24b70");
    log.push("step_5167b0");
    log.push("step_516580");
    log
}