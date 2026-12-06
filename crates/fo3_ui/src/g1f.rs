// Ctor defaults, fade update, cursor init, interface init, message display,
// dialog open, note click, credits open.

pub fn menu_width_d(sw: f64, sh: f64, default_w: f32) -> f32 {
    if sw > sh {
        (sw / sh * 960.0) as f32
    } else {
        default_w
    }
}

pub fn menu_height_d(sw: f64, sh: f64, default_h: f32) -> f32 {
    if sh > sw {
        (sh / sw * 1280.0) as f32
    } else {
        default_h
    }
}

// 0x006218a0: entry-table masking plus glyph extent.
pub fn ctor_006218a0(table: &mut [u32; 31], width: f64, height: f64, default_w: f32, angle: f64, sin_seam: impl Fn(f64) -> f64, cos_seam: impl Fn(f64) -> f64) -> f32 {
    for i in 0..29 {
        table[i] &= 0xfc;
    }
    table[30] = 0;
    table[29] = 29;
    let w = width as f32;
    let h = height as f32;
    let glyph_extent = ((if w > h { (w / h * 960.0) as f32 } else { default_w }) / 2.0 / sin_seam(angle) as f32) as f32;
    cos_seam(angle) as f32 * glyph_extent
}

// Defaults transcribed from the 0x006218a0 ctor body, in canon order.
pub fn ctor_defaults_006218a0() -> Vec<(&'static str, f64)> {
    vec![
        ("m_4d0", 1.0), ("m_00", 0.0), ("m_01", 0.0), ("m_80", 0.0), ("m_84", 0.0),
        ("m_88", 0.0), ("m_9c", 0.0), ("m_a4", 0.0), ("m_110", 0.0), ("m_fc", 0.0),
        ("m_100", 0.0), ("m_f0", 0.0), ("m_f4", 0.0), ("m_f8", 0.0), ("m_24", 0.0),
        ("m_0c", 1.0), ("m_12", 255.0), ("m_13", 255.0), ("m_14", 255.0), ("m_15", 255.0),
        ("m_18", 80.0), ("m_44", 0.0), ("m_48", 0.0), ("m_c0", 100.0), ("m_ed", 1.0),
        ("m_c8", 1.0), ("m_e4", 255.0),
    ]
}

// Active-menu helper shared by 0x006237e0 (the 0x0061e200 shape).
pub fn active_menu(menus: &[i32; 10]) -> i32 {
    let mut index = 0;
    while index < 10 {
        if menus[index] == 0 {
            break;
        }
        index += 1;
    }
    if index >= 10 {
        menus[9]
    } else if index == 0 {
        0
    } else {
        menus[index - 1]
    }
}

// 0x006237e0: per-item fade step. Returns (busy, events).
pub struct FadeItem {
    pub has_item: bool,
    pub has_tile: bool,
    pub closing: bool,
    pub amount: f32,
    pub state: i32,
    pub tile_trait_1772: bool,
}

pub fn fade_006237e0(items: &[FadeItem], menus: &[i32; 10], field0c: i32, pressed: bool, something: bool, flag7d: bool) -> (bool, Vec<String>) {
    let mut busy = false;
    let mut events: Vec<String> = Vec::new();
    for it in items {
        if it.has_item && it.has_tile && !it.closing {
            let done = it.amount.abs() == 1.0;
            let active = active_menu(menus);
            let first = menus[0];
            let second = menus[1];
            if it.state == 2 {
                let update = (active == 0 && first == 0) || (first != 0 && second == 0 && first == 1001);
                if done {
                    events.push("state:4".into());
                    if it.tile_trait_1772 {
                        events.push("delete_tile".into());
                    } else {
                        events.push("tile_fa3:0".into());
                        events.push("node_fade:0".into());
                        if update {
                            events.push("fade_set:0".into());
                            events.push("fade_stop".into());
                        }
                    }
                } else {
                    busy = true;
                    events.push("tile_fa3:1".into());
                    events.push(format!("node_fade:{}", 1.0 - it.amount));
                    if update {
                        events.push(format!("fade_set:{}", 1.0 - it.amount));
                    }
                }
            } else if it.state == 8 {
                let update = (active != 0 && first == active && active != 1001) || (second != 0 && second == active && first == 1001);
                if done {
                    events.push("tile_fa3:1".into());
                    events.push("node_fade:1".into());
                    events.push("state:1".into());
                    if update {
                        events.push("fade_set:1".into());
                        events.push("fade_stop".into());
                    }
                } else {
                    busy = true;
                    events.push("tile_fa3:1".into());
                    events.push(format!("node_fade:{}", it.amount));
                    if update {
                        events.push(format!("fade_set:{}", it.amount));
                    }
                }
            }
        }
    }
    if field0c == 4 && (!busy || pressed) {
        events.push("cursor_hide".into());
        if !something || flag7d {
            events.push("cursor_cull".into());
            events.push("cursor_fa3:0".into());
        }
        events.push("cursor_notify:1".into());
    }
    events.push("global:99".into());
    (busy, events)
}

// 0x00625d30: cursor tile creation trait sequence (values in canon order).
pub fn cursor_init_00625d30() -> Vec<(i32, f32)> {
    vec![
        (0xfad, 2000.0), (0xfb1, 32.0), (0xfb0, 32.0), (0xfa1, 0.0), (0xfa2, 0.0),
        (0xfa3, 0.0), (0xfa9, 255.0), (0xfb2, 255.0), (0xfb3, 255.0), (0xfb4, 255.0),
    ]
}

// 0x00629620: aspect globals.
pub fn aspect_00629620(width: f64, height: f64) -> Option<i32> {
    let faspect = width / height;
    if faspect == 1.600000023841858 || 1.0 / faspect == 0.6000000238418579 {
        Some(0x50)
    } else {
        None
    }
}

pub fn screen_pick(flag: bool, a: i32, b: i32) -> i32 {
    if flag {
        a
    } else {
        b
    }
}

pub fn background_alpha(seam_float: f32) -> f32 {
    seam_float * 255.0
}

// 0x006388b0: centered line x positions.
pub fn line_x_006388b0(sub_width: f32, text_len: usize, k: f32) -> f32 {
    (sub_width - (text_len * 17) as f32) * k
}

pub fn rank_line_006388b0<'a>(field9a: i32, table: &'a [Option<&'a str>]) -> Option<&'a str> {
    if field9a >= 0 && (field9a as usize) < 10 {
        table.get(field9a as usize).copied().flatten()
    } else {
        None
    }
}

// 0x006390e0: dialog menu open decision.
pub struct DialogOut {
    pub opened: bool,
    pub branch: Option<&'static str>,
    pub color_call: bool,
}

pub fn dialog_006390e0(has_existing: bool, ref_byte99: u8, menu: Option<(i32, i32)>, prepare_ok: bool, trait_fa7: f32, ref_matches: bool) -> DialogOut {
    let mut out = DialogOut { opened: false, branch: None, color_call: false };
    let _ = has_existing;
    if (ref_byte99 & 4) != 0 {
        out.color_call = true;
    }
    if let Some((id, field04)) = menu {
        if id == 0x421 {
            if !prepare_ok {
                return out;
            }
            let _depth = trait_fa7 == 6006.0 || trait_fa7 == 102.0;
            out.branch = Some(if ref_matches { "show_message" } else { "alt" });
            out.opened = true;
        } else if field04 != 0 {
            out.branch = Some("destroy_menu");
        }
    }
    out
}

// 0x006392e0: note click time computation.
pub fn note_time_006392e0(now: u32, setting: u32) -> u32 {
    now.wrapping_add(setting.wrapping_mul(1000))
}

pub fn note_branch_006392e0(id: i32, mode: i32, state: i32) -> &'static str {
    if id == 2 {
        if state != 0 {
            "show_all"
        } else {
            "list"
        }
    } else if id == 13 && mode < 2 {
        "show_message"
    } else {
        "item"
    }
}

// 0x0063ce90: credits open decision.
pub struct CreditsOut {
    pub opened: bool,
    pub show: Option<bool>,
    pub shift: bool,
}

pub fn credits_0063ce90(menu: Option<(i32, i32)>, has_field28: bool, field0c: i32, player_check: Option<bool>, ratio_a: f64, ratio_b: f64) -> CreditsOut {
    let mut out = CreditsOut { opened: false, show: None, shift: false };
    if let Some((id, field04)) = menu {
        if id == 0x417 {
            if has_field28 {
                let show = field0c != 1 || player_check.unwrap_or(false);
                out.show = Some(show);
                out.shift = (ratio_a / ratio_b) != 0.75;
                out.opened = true;
            }
        } else if field04 != 0 {
            out.show = None;
        }
    }
    out
}
