// Add-item family (0x0062a2b0, 0x00636250, 0x006380f0, 0x0063e040) and the
// collection walk 0x0062a4e0.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AfterA {
    Refresh,
    ScrollUpdate,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AfterB {
    LayoutRelayout,
    LayoutScroll,
    LayoutPages,
}

pub struct AddCfg {
    pub default_faa: f32,
    pub after_a: AfterA,
    pub after_b: AfterB,
    pub with_clip: bool,
}

pub struct AddIn {
    pub guard_ok: bool,
    pub faa_is_zero: bool,
    pub has_extra: bool,
    pub index: i32,
    pub flags: u8,
    pub count: u16,
    pub list_len_after: i32,
    pub visible_trait: f32,
}

pub struct AddOut {
    pub created: bool,
    pub writes: Vec<(i32, f32)>,
    pub extra_write: bool,
    pub inserted_at: bool,
    pub after_a: Option<AfterA>,
    pub after_b: Option<AfterB>,
    pub new_count: u16,
    pub clip_seq: bool,
}

pub fn add_item(cfg: &AddCfg, inp: &AddIn) -> AddOut {
    let mut out = AddOut { created: false, writes: Vec::new(), extra_write: false, inserted_at: false, after_a: None, after_b: None, new_count: inp.count, clip_seq: false };
    if !inp.guard_ok {
        return out;
    }
    out.created = true;
    if inp.faa_is_zero {
        out.writes.push((0xfaa, cfg.default_faa));
    }
    if inp.has_extra {
        out.extra_write = true;
    }
    if inp.index != 0 {
        out.inserted_at = true;
        if inp.flags & 1 != 0 {
            out.after_a = Some(cfg.after_a);
        }
    } else {
        if inp.flags & 1 != 0 {
            out.after_b = Some(cfg.after_b);
        }
        let c = inp.count;
        out.new_count = inp.count + 1;
        out.writes.push((0xfac, c as f32));
    }
    if cfg.with_clip && inp.list_len_after == 1 && inp.visible_trait > 0.0 {
        out.clip_seq = true;
    }
    out
}

pub fn cfg_0062a2b0(default_d: f32) -> AddCfg {
    AddCfg { default_faa: default_d, after_a: AfterA::Refresh, after_b: AfterB::LayoutRelayout, with_clip: true }
}
pub fn cfg_00636250(default_d: f32) -> AddCfg {
    AddCfg { default_faa: default_d, after_a: AfterA::Refresh, after_b: AfterB::LayoutRelayout, with_clip: true }
}
pub fn cfg_006380f0() -> AddCfg {
    AddCfg { default_faa: -1.0, after_a: AfterA::Refresh, after_b: AfterB::LayoutScroll, with_clip: true }
}
pub fn cfg_0063e040(default_d: f32) -> AddCfg {
    AddCfg { default_faa: default_d, after_a: AfterA::ScrollUpdate, after_b: AfterB::LayoutPages, with_clip: true }
}

// 0x0062a4e0: collection walk with filter/callback/repeat.
pub struct WalkOut {
    pub calls: Vec<(i32, i32)>,
    pub cleanup: bool,
    pub flags: u16,
    pub entered: bool,
}

pub fn walk_0062a4e0(
    has_collection: bool,
    field0c: bool,
    field18: bool,
    flags_in: u16,
    has_key: bool,
    get: &dyn Fn(i32) -> Option<i32>,
    filter: Option<&dyn Fn(i32) -> bool>,
    repeat: bool,
    item_count: &dyn Fn(i32) -> i32,
    has_callback: bool,
) -> WalkOut {
    let mut out = WalkOut { calls: Vec::new(), cleanup: false, flags: flags_in, entered: false };
    if !has_collection || !field0c || !field18 {
        return out;
    }
    out.entered = true;
    let mut flags = flags_in | 2;
    let mut index: i32 = 0;
    let old = (flags & 1) as u8;
    flags &= 0xfffe;
    let mut item = get(0);
    while let Some(mut it) = item {
        let filtered = match filter {
            Some(f) => f(it),
            None => false,
        };
        if !filtered {
            let mut count = 0i32;
            loop {
                out.calls.push((it, index));
                let _ = has_callback;
                if !repeat {
                    break;
                }
                match get(index) {
                    Some(n) => it = n,
                    None => break,
                }
                count += 1;
                if count >= item_count(it) {
                    break;
                }
            }
        }
        index += 1;
        item = get(index);
    }
    if has_key {
        out.cleanup = true;
    }
    if old != 0 {
        flags |= 1;
    } else {
        flags &= 0xfffe;
    }
    out.flags = flags;
    out
}
