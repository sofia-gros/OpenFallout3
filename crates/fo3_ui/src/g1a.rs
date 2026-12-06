// 0x00621140: composite manager predicate.
pub struct Pred21140 {
    pub has_link: bool,
    pub early: bool,
    pub late: bool,
    pub set_flag: i32,
    pub has_tile: bool,
    pub tile_field: i32,
    pub link_field: i32,
}

pub fn pred_00621140(s: &Pred21140) -> bool {
    if s.has_link {
        if s.early {
            return s.late;
        }
        if s.set_flag <= 0 {
            if s.has_tile {
                let v = s.tile_field;
                if v != 0 && v == s.link_field {
                    return true;
                }
            }
        }
    }
    false
}

// 0x0063dce0: scroll page count and step.
pub struct PagesOut {
    pub pages: i32,
    pub step_write: Option<f32>,
    pub highlighted_write: Option<i32>,
}

pub fn pages_0063dce0(total: f32, height: f32, count: f32, has_list: bool, has_highlighted: bool, ceil_seam: impl Fn(f32) -> f32) -> PagesOut {
    let mut out = PagesOut { pages: 1, step_write: None, highlighted_write: None };
    if has_list {
        let mut pages = 1i32;
        if total > 0.0 && height > 0.0 {
            if total > height {
                let v = (ceil_seam(count * (total - height) / total) as i32) + 1;
                pages = if v > 2 { v } else { 2 };
            }
            if pages > 1 {
                out.step_write = Some((total - height) / (pages - 1) as f32);
            }
        }
        out.pages = pages;
        if has_highlighted {
            out.highlighted_write = Some(pages);
        }
    }
    out
}

// 0x00634e60: timed tile value, only for id 0xc. now() is called twice, in order.
pub fn timed_00634e60(id: i32, now: &mut impl FnMut() -> f64, k: f64, ui_origin: f32, tile_value: f32) -> Option<f32> {
    if id == 0xc {
        let start = now();
        let iv = (start - (now() * k + ui_origin as f64)) as i32;
        return Some(tile_value - iv as f32);
    }
    None
}

// 0x00634eb0: like the above, three writes to trait 0x1009 in order.
pub struct Ev34eb0 {
    pub writes: Vec<(i32, f32)>,
}

pub fn timed_00634eb0(event: i32, now: &mut impl FnMut() -> f64, k: f64, ui_origin: f32, value_field: f32, tile_value: f64, style_divisor: f64, seam_const: f32) -> Ev34eb0 {
    let mut out = Ev34eb0 { writes: Vec::new() };
    if event == 12 {
        let offset = (now() - (now() * k + ui_origin as f64)) as i32;
        let baseline = value_field as f64 + offset as f64;
        let distance = baseline - tile_value;
        let amount = (distance / style_divisor) as f32;
        out.writes.push((0x1009, seam_const));
        out.writes.push((0x1009, amount as i32 as f32));
        out.writes.push((0x1009, 0.0));
    }
    out
}

// 0x006322c0: reference usability predicate; clause order is the canon order.
pub struct Ref322 {
    pub has_base: bool,
    pub has_component: bool,
    pub component_ok: bool,
    pub v94: bool,
    pub host_pred: bool,
    pub has_name: bool,
    pub name_ok: bool,
    pub type_id: u32,
    pub flag100: u8,
    pub flag_a0: u8,
}

pub fn pred_006322c0(s: &Ref322) -> bool {
    let mut result = false;
    if !s.has_base
        || (s.has_component && !s.component_ok)
        || s.v94
        || s.host_pred
        || !s.has_name
        || !s.name_ok
        || (s.type_id == 0x28 && ((!(s.flag100 >> 7)) & 1) == 0)
        || (s.type_id == 0x29 && ((!(s.flag_a0 >> 1)) & 1) == 0)
        || s.type_id == 0x2e
    {
        result = true;
    }
    result
}

// 0x0063f670: first matching entry among 46.
#[derive(Clone, Copy)]
pub struct EntryF670 {
    pub has_value: bool,
    pub trait_check: bool,
    pub trait_fac: f32,
    pub trait_1004: f32,
}

pub fn find_0063f670(entries: &[EntryF670; 46], a: f32, b: f32) -> Option<usize> {
    for i in 0..46 {
        let e = &entries[i];
        if e.has_value && e.trait_check && e.trait_fac == a && e.trait_1004 == b {
            return Some(i);
        }
    }
    None
}

// 0x00635be0: speaker tile flag clear. The counter increment sits behind a
// condition that is always false on that path in the canon body; preserved.
pub struct Out35be0 {
    pub clears: Vec<i32>,
    pub counter_incremented: bool,
    pub refreshed: bool,
}

pub fn tile_00635be0(has_trait: bool, owner_flag: bool, form: Option<[u32; 4]>, id: u32, trait_a: i32, trait_b: i32) -> Out35be0 {
    let mut out = Out35be0 { clears: Vec::new(), counter_incremented: false, refreshed: false };
    if has_trait {
        let mut done = false;
        if owner_flag {
            if let Some(f) = form {
                if f[0] == id || f[1] == id || f[2] == id || f[3] == id {
                    if !owner_flag {
                        out.counter_incremented = true;
                    }
                    done = true;
                }
            }
        }
        if !done {
            out.clears.push(trait_a);
            out.clears.push(trait_b);
        }
    }
    out.refreshed = true;
    out
}
