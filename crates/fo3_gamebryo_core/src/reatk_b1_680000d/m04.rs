//! 描画パスとパーツ制御: 0069ff10 / 0069a8a0 / 0069ecb0。

#[derive(Clone, Copy, Debug)]
pub struct PassIn {
    pub blocked: bool,
    pub has_rt_state: bool,
    pub enabled: bool,
    pub mode: i32,
    pub unk000: bool,
    pub flush: bool,
    pub pass_present: bool,
}

/// 0x0069ff10: 背景退避→黒化→シャドウ描画→（生成したパスの後処理）→復元の順序。
pub fn shadow_render_pass(inp: &PassIn) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if inp.blocked {
        return ev;
    }
    ev.push("save_bg");
    ev.push("set_bg_zero");
    if !inp.has_rt_state {
        ev.push("setup_target");
    }
    ev.push("flags_on");
    let mut created = false;
    if inp.enabled {
        if inp.mode == 2 {
            ev.push("create_pass_a");
            ev.push("init_pass");
            created = true;
        } else if inp.mode == 1 {
            ev.push("create_pass_b");
            ev.push("init_pass");
            created = true;
        }
    }
    ev.push("shadow8");
    if !inp.unk000 {
        ev.push("render_a");
    } else {
        ev.push("render_b");
    }
    ev.push("shadow0");
    if created {
        if inp.mode == 2 {
            if inp.pass_present {
                ev.push("finish_pass");
                ev.push("done_flag");
            }
        } else if inp.mode == 1 && inp.pass_present {
            ev.push("finish_pass");
        }
    }
    if inp.flush {
        ev.push("flush");
    }
    ev.push("flags_off");
    ev.push("restore_bg");
    ev
}

#[derive(Clone, Copy, Debug)]
pub struct IfacePassIn {
    pub ready: bool,
    pub has_node: bool,
    pub menu_mode: bool,
    pub is_current: bool,
    pub has_target: bool,
    pub shadow_flag: bool,
    pub holder1_present: bool,
    pub node2_present: bool,
    pub im_flag7c: bool,
    pub frustum_right: f32,
    pub frustum_top: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IfacePassOut {
    pub events: Vec<&'static str>,
    /// (left, right, top, bottom, near, far, ortho)
    pub frustum: (f32, f32, f32, f32, f32, f32, bool),
}

/// 0x0069a8a0: カリング退避→正射影 frustum 差し替え→描画→逆順復元。
pub fn interface_render_pass(inp: &IfacePassIn) -> IfacePassOut {
    let mut ev = Vec::new();
    let empty_frustum = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, false);
    if !inp.ready || !inp.has_node {
        return IfacePassOut { events: ev, frustum: empty_frustum };
    }
    if inp.menu_mode {
        ev.push("cull_menu_node_on");
    }
    ev.push("set_mode");
    ev.push("save_viewport");
    ev.push("set_viewport");
    if inp.has_target {
        ev.push("use_target");
    } else {
        ev.push("create_texture");
    }
    ev.push("setup_group");
    ev.push("camera_port");
    let frustum = (0.0, inp.frustum_right, inp.frustum_top, 0.0, 0.0, 10000.0, true);
    ev.push("set_frustum_ortho");
    ev.push("set_camera");
    if inp.holder1_present {
        ev.push("cull_holder1_on");
    }
    if inp.node2_present {
        ev.push("cull_node2_on");
    }
    ev.push("cull_owner_on");
    if !inp.is_current {
        ev.push("cull_self_off");
    }
    ev.push("prepare");
    ev.push("render_scene");
    ev.push("render_finish");
    if !inp.is_current {
        ev.push("cull_self_on");
    }
    ev.push("cull_owner_restore");
    if inp.holder1_present {
        ev.push("cull_holder1_restore");
    }
    if inp.node2_present {
        ev.push("cull_node2_restore");
    }
    ev.push("flush");
    ev.push("render50");
    if !inp.has_target {
        ev.push("add_texture");
    }
    ev.push("restore_viewport");
    ev.push("restore_frustum");
    if inp.shadow_flag {
        ev.push("clear_shadow");
    }
    ev.push("render10");
    if inp.im_flag7c {
        ev.push("cull_menu_node_off");
    }
    IfacePassOut { events: ev, frustum }
}

/// 0x0069ecb0 の入口ゲート: 利用不可・mode 14/15 では何もしない。
pub fn controller_gate(available: bool, mode: i32) -> bool {
    available && mode != 14 && mode != 15
}

/// 0x0069ecb0: 部位 0..15 について (id, 有効) と (id*1000, 有効) を出し、
/// 選択中部位は後から有効で上書きする（呼び出し列として記録）。
pub fn part_enables(mode: i32, selected: &[i32]) -> Vec<(u32, bool)> {
    let mut out = Vec::new();
    for part in 0..15i32 {
        let enabled = part == mode;
        let id = part as u32;
        out.push((id, enabled));
        out.push((id * 1000, enabled));
        for sel in selected {
            if part == *sel {
                out.push((id, true));
                out.push((id * 1000, true));
            }
        }
    }
    out
}

/// 0x0069ecb0: mode の組み合わせで隠す胴体ノード群（正典の出現順）。
pub fn hidden_body_nodes(mode: i32) -> Vec<&'static str> {
    let mut out = Vec::new();
    if mode != 3 && mode != 4 {
        out.push("node064");
    }
    if mode != 5 && mode != 6 {
        out.push("node074");
    }
    if mode != 1 && mode != 2 {
        out.extend([
            "node0D4", "node0E4", "node0F4", "node104", "node0C4", "node114", "node124", "node134",
            "node044", "node034",
        ]);
    }
    out
}
