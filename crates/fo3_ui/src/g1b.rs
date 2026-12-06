// Blink pair and list/scroll helpers.

// 0x00636bd0: blink toggle driven by a millisecond seam.
pub struct BlinkState {
    pub next: u32,
    pub has_blink: bool,
    pub blink_field: f32,
    pub adopted: bool,
}

pub fn blink_00636bd0(st: &mut BlinkState, now: u32, interval: f32) -> Option<f32> {
    if now > st.next && st.has_blink {
        let alpha = if st.blink_field == 1.0 { 0.0 } else { 1.0 };
        st.next = (now as f32 + interval) as u32;
        return Some(alpha);
    } else if !st.has_blink {
        st.adopted = true;
        st.has_blink = true;
    }
    None
}

// 0x0063f9a0: same shape, plus the mode early-return; deadline is global state.
pub struct BlinkState9a0 {
    pub next: u32,
    pub has_blink: bool,
    pub blink_field: f32,
    pub adopted: bool,
}

pub fn blink_0063f9a0(st: &mut BlinkState9a0, field_1c4: i32, tile_trait_1006: bool, now: u32, interval: f32) -> Option<f32> {
    if field_1c4 == 4 && tile_trait_1006 {
        return None;
    }
    if now > st.next && st.has_blink {
        let alpha = if st.blink_field == 1.0 { 0.0 } else { 1.0 };
        st.next = (now as f32 + interval) as u32;
        return Some(alpha);
    } else if !st.has_blink {
        st.adopted = true;
        st.has_blink = true;
    }
    None
}

// 0x00633af0: filter a list, renumber visible items.
pub struct ItemAf0 {
    pub data: i32,
    pub is_selected_tile: bool,
    pub tile_index_trait: f32,
}

pub struct OutAf0 {
    pub hidden_flags: Vec<bool>,
    pub writes: Vec<(usize, f32)>,
    pub count: u32,
    pub hidden_count: u32,
    pub selected: Option<usize>,
    pub root_write: f32,
}

pub fn filter_00633af0(items: &[ItemAf0], pred: Option<&dyn Fn(i32) -> bool>, selected: Option<usize>, find: &dyn Fn(i32) -> Option<usize>, list_count_seam: i32) -> OutAf0 {
    let mut out = OutAf0 { hidden_flags: Vec::new(), writes: Vec::new(), count: 0, hidden_count: 0, selected, root_write: 0.0 };
    let mut selected_index: i32 = -1;
    for (i, it) in items.iter().enumerate() {
        let hidden = match pred {
            Some(p) => p(it.data),
            None => false,
        };
        out.hidden_flags.push(hidden);
        if hidden {
            if it.is_selected_tile {
                selected_index = it.tile_index_trait as i32;
                out.selected = None;
            }
            out.writes.push((i, -1.0));
            out.hidden_count += 1;
        } else {
            if selected_index >= 0 && out.count as i32 == selected_index {
                out.selected = Some(i);
            }
            let idx = out.count;
            out.count += 1;
            out.writes.push((i, idx as f32));
        }
    }
    out.root_write = out.hidden_count as f32;
    if out.selected.is_none() {
        if selected_index >= 0 {
            out.selected = find(selected_index);
        }
        if out.selected.is_none() && selected_index >= 0 {
            out.selected = find(list_count_seam - 1);
        }
    }
    out
}

// 0x0062f020: scroll correction loop.
pub struct ScrollF020 {
    pub content_y: f32,
    pub content_h: f32,
    pub content_index: f32,
    pub viewport_h: f32,
    pub control_value: f32,
    pub stuck: bool,
}

pub struct OutF020 {
    pub steps: Vec<f32>,
    pub notified: bool,
}

pub fn scroll_0062f020(s: &ScrollF020, present: bool) -> OutF020 {
    let mut out = OutF020 { steps: Vec::new(), notified: false };
    if !present || !(s.viewport_h > 0.0) {
        return out;
    }
    let mut below = s.content_y < 0.0;
    let mut end = s.content_h as f64 + s.content_y as f64;
    let mut above = (s.viewport_h as f64) < end;
    let needs = below || above;
    let mut value = s.control_value;
    while s.content_index >= 0.0 && (below || above) {
        let previous = value;
        let step: f32 = if below { -1.0 } else { 1.0 };
        value = previous + step;
        out.steps.push(value);
        if s.stuck || previous as f64 == value as f64 {
            break;
        }
        below = s.content_y < 0.0;
        end = s.content_h as f64 + s.content_y as f64;
        above = (s.viewport_h as f64) < end;
    }
    if needs {
        out.notified = true;
    }
    out
}

// Scroll navigation shared by 0x0062f2f0 and 0x0063d990 (identical traces).
pub fn nav_delta(key: i32, content: Option<(f32, f32)>, round_seam: impl Fn(f32) -> f32) -> i32 {
    match key {
        2 => 1,
        1 => -1,
        15 => match content {
            Some((h, d)) => round_seam(-h / d) as i32,
            None => 0,
        },
        16 => match content {
            Some((h, d)) => round_seam(h / d) as i32,
            None => 0,
        },
        _ => 0,
    }
}

pub struct NavItem {
    pub index_trait: f32,
    pub enabled: bool,
}

pub fn nav_0062f2f0(key: i32, content: Option<(f32, f32)>, host_ok: bool, count: u16, current: Option<usize>, items: &[NavItem], get_item: &dyn Fn(i32) -> Option<usize>, round_seam: impl Fn(f32) -> f32) -> Option<usize> {
    let delta = nav_delta(key, content, round_seam);
    let mut found: Option<usize> = None;
    if host_ok && delta != 0 && count != 0 {
        let max_index = count as i32 - 1;
        let mut cur: i32;
        if let Some(c) = current {
            cur = items[c].index_trait as i32 + delta;
            if cur < 0 {
                cur = 0;
            } else if cur > max_index {
                cur = max_index;
            }
        } else {
            cur = if delta > 0 { 0 } else { max_index };
        }
        'outer: loop {
            for (i, it) in items.iter().enumerate() {
                if found.is_some() {
                    break;
                }
                if it.index_trait == cur as f32 {
                    found = Some(i);
                }
            }
            if found.is_none() || items[found.unwrap()].enabled {
                break 'outer;
            }
            found = None;
            if delta > 0 {
                cur += 1;
                if cur > max_index {
                    let mut i = max_index - 1;
                    while found.is_none() || !items[found.unwrap()].enabled {
                        if i < 0 {
                            break;
                        }
                        found = get_item(i);
                        i -= 1;
                    }
                    break 'outer;
                }
                continue 'outer;
            }
            cur -= 1;
            if cur >= 0 {
                continue 'outer;
            }
            let mut i = 1;
            while found.is_none() || !items[found.unwrap()].enabled {
                if i > max_index {
                    break;
                }
                found = get_item(i);
                i += 1;
            }
            break 'outer;
        }
    }
    if found != current {
        found
    } else {
        None
    }
}

// 0x00635220: book description tile fill.
pub struct Out35220 {
    pub writes: Vec<(i32, f32)>,
    pub text_write: Option<i32>,
    pub item_set: bool,
}

pub fn fill_00635220(flags: u8, has_arg: bool) -> Out35220 {
    let mut out = Out35220 { writes: Vec::new(), text_write: None, item_set: has_arg };
    out.writes.push((0x1004, if flags & 1 != 0 { 0.0 } else { 1.0 }));
    out.text_write = Some(0x1006);
    out.writes.push((0x1007, if has_arg && (flags & 2) == 0 { 1.0 } else { 0.0 }));
    out.writes.push((0x100a, -99999.0));
    out.writes.push((0x100a, 0.0));
    out
}

// 0x00638dc0: note entry tile.
pub struct Out38dc0 {
    pub state: i32,
    pub show: bool,
    pub text: String,
    pub seen_cleared: bool,
    pub first_write: bool,
}

pub fn entry_00638dc0(has_tile: bool, entry: Option<(bool, u8, &str)>, prefix: &str, global_str: &str) -> Option<Out38dc0> {
    if !has_tile {
        return None;
    }
    let mut text = prefix.to_string();
    let mut state = 1i32;
    let mut show = true;
    let mut seen_cleared = false;
    match entry {
        Some((cond, flags, name)) if cond => {
            let completed = ((flags as u32) >> 2) & 1 == 1;
            if completed && show {
                state = 2;
                seen_cleared = true;
            }
            text.push_str(name);
        }
        None => {
            text.push_str(global_str);
        }
        Some(_) => {
            show = false;
        }
    }
    Some(Out38dc0 { state, show, text, seen_cleared, first_write: true })
}

// 0x00634f90: book menu mouse-wheel handler.
pub struct WheelOut {
    pub writes: Vec<(i32, i32)>,
    pub v5_called: bool,
    pub seam_arg: Option<i32>,
}

pub fn wheel_00634f90(tile_trait_1004: bool, highlighted_100b_first: f32, highlighted_100b_second: f32, wheel: i32, tile_100d_first: f32, tile_100d_second: f32, tile_100c: f32) -> WheelOut {
    let mut out = WheelOut { writes: Vec::new(), v5_called: false, seam_arg: None };
    if !tile_trait_1004 {
        let i_var1 = highlighted_100b_first as i32;
        let i_var6 = wheel / 120;
        out.writes.push((0x100d, -i_var6));
        out.writes.push((0x100d, 0));
        if i_var1 != highlighted_100b_second as i32 {
            out.v5_called = true;
        }
    } else {
        let i_var3 = tile_100d_first as i32;
        if wheel > 0 {
            out.writes.push((0x100a, -2));
        } else {
            out.writes.push((0x100a, 2));
        }
        out.writes.push((0x100a, 0));
        if tile_100d_second as i32 != i_var3 {
            let i_var5 = tile_100c as i32;
            if i_var5 != 0 {
                out.seam_arg = Some(i_var5);
            }
        }
    }
    out
}
