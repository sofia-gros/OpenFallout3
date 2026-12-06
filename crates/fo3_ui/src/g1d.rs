// Cursor, controller refresh, focus search, dual-list menus, text pages.

pub fn menu_width(sw: f32, sh: f32, default_w: f32) -> f32 {
    if sw > sh {
        (sw / sh * 960.0) as f32
    } else {
        default_w
    }
}

pub fn menu_height(sw: f32, sh: f32, default_h: f32) -> f32 {
    if sh > sw {
        (sh / sw * 1280.0) as f32
    } else {
        default_h
    }
}

// 0x00620590: cursor world/screen position update.
pub struct CursorIn {
    pub sw: f32,
    pub sh: f32,
    pub default_w: f32,
    pub default_h: f32,
    pub node_pos: [f32; 3],
    pub nx: f32,
    pub ny: f32,
    pub prev_static: [f32; 3],
    pub screen: [f32; 3],
    pub tile_fad: f32,
    pub const_480: f32,
    pub const_e8: f64,
    pub host_mode: bool,
    pub flag7d: bool,
    pub mode: i32,
    pub seam_sw2: f32,
    pub seam_mh2: f32,
}

pub struct CursorOut {
    pub world: [f32; 3],
    pub screen: [f32; 3],
    pub prev_static: [f32; 3],
    pub flag_ed: bool,
    pub showed: bool,
}

pub fn cursor_00620590(inp: &CursorIn) -> CursorOut {
    let mut world = inp.node_pos;
    let size = menu_width(inp.sw, inp.sh, inp.default_w);
    world[0] = size * inp.nx - menu_width(inp.sw, inp.sh, inp.default_w) * 0.5;
    let height_for_y = menu_height(inp.sw, inp.sh, inp.default_h);
    let height_for_center = menu_height(inp.sw, inp.sh, inp.default_h);
    world[2] = height_for_center * 0.5 - height_for_y * inp.ny;
    let mut point = [0.0f32; 3];
    let width_scale = inp.sw as f64 / menu_width(inp.sw, inp.sh, inp.default_w) as f64;
    point[0] = (width_scale * (world[0] + inp.const_480) as f64 + inp.sw as f64 * 0.5) as f32;
    point[1] = 0.0;
    point[2] = (inp.sh as f64 * 0.5 - inp.sh as f64 / menu_height(inp.sw, inp.sh, inp.default_h) as f64 * world[2] as f64) as f32;
    let mut screen = inp.screen;
    let mut prev = inp.prev_static;
    let mut flag_ed = false;
    let mut showed = false;
    if point != prev {
        prev = point;
        point[1] = (inp.tile_fad as f64 * inp.const_e8) as f32;
        screen = point;
        if !inp.host_mode || inp.flag7d {
            flag_ed = true;
            if (inp.mode as u8) == 2 {
                showed = true;
            }
        }
    }
    if screen[0] != point[0] || screen[2] != point[2] {
        flag_ed = true;
        let size2 = inp.sw;
        screen[0] = (size2 as f64 / inp.seam_sw2 as f64 * screen[0] as f64 + size2 as f64 * 0.5) as f32;
        screen[1] = (inp.tile_fad as f64 * inp.const_e8) as f32;
        let size3 = inp.sh;
        screen[2] = (size3 as f64 * 0.5 - size3 as f64 / inp.seam_mh2 as f64 * screen[2] as f64) as f32;
    }
    CursorOut { world, screen, prev_static: prev, flag_ed, showed }
}

// 0x00621760: controller refresh over root children.
pub fn refresh_00621760(children: &[Option<bool>], controller_calls: usize) -> Vec<bool> {
    let _ = controller_calls;
    let mut out = Vec::new();
    for c in children {
        if let Some(has_menu) = c {
            if *has_menu {
                out.push(true);
            }
        }
    }
    out
}

// 0x00620de0: recursive focus search.
pub struct TileNode {
    pub trait_fa3: bool,
    pub trait_faf: bool,
    pub value_fd6: Option<f32>,
    pub value_fac: Option<f32>,
    pub node_type: i32,
    pub menu_field24: i32,
    pub children: Vec<TileNode>,
}

pub fn focus_00620de0(prio: &mut i32, t: Option<&TileNode>, root: Option<&TileNode>) -> Option<*const TileNode> {
    fn rec(prio: &mut i32, t: &TileNode) -> Option<*const TileNode> {
        let mut best = *prio;
        let mut result: Option<*const TileNode> = None;
        let mut order = i32::MAX;
        *prio = i32::MIN;
        if !t.trait_fa3 {
            return None;
        }
        for c in &t.children {
            let mut sub = i32::MIN;
            let r = rec(&mut sub, c);
            if r.is_some() {
                if sub > best {
                    best = sub;
                    result = r;
                } else if sub == best {
                    if let Some(v) = c.value_fac {
                        let k = v as i32;
                        if k < order {
                            order = k;
                            result = r;
                        }
                    }
                }
            }
        }
        if t.trait_faf && t.trait_fa3 {
            if let Some(v) = t.value_fd6 {
                let sub = v as i32;
                if sub > best {
                    best = sub;
                    result = Some(t as *const TileNode);
                } else if sub == best {
                    if let Some(w) = t.value_fac {
                        if (w as i32) < order {
                            result = Some(t as *const TileNode);
                        }
                    }
                }
            }
        }
        *prio = best;
        result
    }
    let tile = match t {
        Some(x) => x,
        None => match root {
            None => return None,
            Some(r) => {
                if r.node_type == 0x389 && r.menu_field24 != 1 && r.menu_field24 != 8 {
                    return None;
                }
                r
            }
        },
    };
    if !tile.trait_fa3 {
        return None;
    }
    rec(prio, tile)
}

// 0x00633290 dual-list menu.
pub struct DualOut {
    pub selected: Option<bool>,
    pub events: Vec<String>,
    pub global_set: bool,
}

pub fn dual_00633290(index: i32, has_tile_arg: bool, selected: Option<bool>, right_probe: bool, has_global: bool) -> DualOut {
    let mut out = DualOut { selected, events: Vec::new(), global_set: false };
    match index {
        0 => {
            out.events.push("v14:18:0".into());
            out.events.push("right_clear".into());
            out.events.push("set_trait:0".into());
            out.selected = Some(false);
        }
        1 => {
            out.events.push("v14:18:0".into());
            out.events.push("left_clear".into());
            out.events.push("set_trait:1".into());
            out.selected = Some(true);
        }
        18 => {
            if out.selected.is_none() {
                out.events.push(format!("v10:{}", if right_probe { 1 } else { 0 }));
            }
            out.global_set = true;
            if has_global {
                out.events.push("show16".into());
                out.events.push("tile16_fa3:1".into());
                out.events.push("tile15_text".into());
                out.events.push("tile15_fa3:1".into());
            }
            let _ = has_tile_arg;
        }
        _ => {}
    }
    out
}

// 0x0063ab60 dual-list menu (17/16/15 form).
pub fn dual_0063ab60(index: i32, has_tile: bool, tile_parent: i32, selected: Option<bool>, has_global: bool) -> DualOut {
    let mut out = DualOut { selected, events: Vec::new(), global_set: false };
    match index {
        17 => {
            out.events.push("v14:15:0".into());
            out.events.push("left_clear".into());
            out.selected = Some(true);
        }
        16 => {
            out.events.push("v14:15:0".into());
            out.events.push("right_clear".into());
            out.selected = Some(false);
        }
        15 => {
            if has_tile {
                if out.selected != Some(false) && tile_parent == 4 {
                    out.events.push("v10:16".into());
                } else if out.selected != Some(true) && tile_parent == 8 {
                    out.events.push("v10:17".into());
                }
                out.global_set = true;
                if has_global {
                    out.events.push("show13".into());
                    out.events.push("tile13_fa3:1".into());
                    out.events.push("tile12_text".into());
                    out.events.push("tile12_fa3:1".into());
                    out.events.push(format!("tile9_1004:{}", if out.selected != Some(false) { 2 } else { 1 }));
                    out.events.push("tile9_fa3:1".into());
                }
            }
        }
        _ => {}
    }
    out
}

// 0x006370b0: text menu reset; returns the text written to the second tile.
pub fn reset_006370b0(state_flags: u8, source_text: Option<String>, default_text: String, events: &mut Vec<String>) -> String {
    events.push("destroy_all".into());
    events.push("first_fa3:0".into());
    events.push("second_fa9:const".into());
    events.push("second_fa3:1".into());
    events.push("fourth_fa3:0".into());
    if state_flags & 8 != 0 {
        events.push("third_fa3:0".into());
        events.push("fifth_fa3:0".into());
    }
    let text = source_text.unwrap_or(default_text);
    events.push("second_text".into());
    text
}

// 0x00638b80: note text paging.
pub struct PageIn {
    pub rate_in: u32,
    pub has_cursor: bool,
    pub source_text_len: u32,
    pub tile_e_fbc: f32,
    pub tile_d_fb0: f32,
    pub line_height: f32,
    pub layout_count: u32,
    pub text_len: u32,
}

pub struct PageOut {
    pub rate: u32,
    pub rows: i32,
    pub advance: u32,
    pub cursor_cleared: bool,
}

pub fn page_00638b80(inp: &PageIn) -> PageOut {
    let rate = if inp.rate_in > 0 { 1000 / inp.rate_in } else { 1000 };
    let rows = (inp.tile_e_fbc - inp.tile_d_fb0 / inp.line_height) as i32 + 1;
    let mut len = inp.text_len;
    if inp.layout_count < len {
        len = inp.layout_count;
    }
    let _ = inp.has_cursor;
    let _ = inp.source_text_len;
    PageOut { rate, rows, advance: len, cursor_cleared: len >= inp.text_len }
}
