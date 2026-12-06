//! Group A drafts: 0x005bb300, 0x005bd410, 0x005baff0, 0x005a6960, 0x005b4590.
//! Addresses in comments are evidence only.

// ---------- 0x005bb300 ----------
pub struct NeighborInfo {
    pub flags: u32,
    pub mesh_present: bool,
    pub mesh_is_set: bool,
}

/// Returns true when the info and mesh exist. `events` records seam calls in order.
pub fn set_neighbor_enabled(
    lookup: impl Fn(u32) -> Option<Option<NeighborInfo>>,
    key: u32,
    enable: bool,
    events: &mut Vec<String>,
) -> (bool, Option<NeighborInfo>) {
    let found = match lookup(key) {
        None => return (false, None),
        Some(v) => v,
    };
    let mut info = match found {
        None => return (false, None),
        Some(i) => i,
    };
    if !info.mesh_present {
        return (false, Some(info));
    }
    if info.mesh_is_set != enable {
        events.push(format!("set_flag:{enable}"));
        info.mesh_is_set = enable;
        if enable {
            info.flags |= 0x10;
        } else {
            info.flags &= !0x10u32;
            events.push("refresh".into());
        }
    }
    (true, Some(info))
}

