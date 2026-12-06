// Group A: copy / append / create-and-register bodies.

/// 005d9080: owner record copy. Scalar fields are copied in source order
/// (nav id, parent id, flags, path flags, position, parent space, location),
/// then the three arrays are copied in order (connected, preferred, doors),
/// then bounds: if source has bounds, destination bounds is allocated when
/// missing (seam) and copied into; if source has none, destination bounds is
/// freed when present (seam) and set to none. `unk20` is never copied.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }

#[derive(Debug, Clone, PartialEq, Default)]
pub struct NavOwner {
    pub nav_id: u32, pub parent_id: u32, pub flags: u32, pub path_flags: u32,
    pub position: Vec3, pub parent_space: u32, pub unk20: u32,
    pub connected: Vec<u32>, pub preferred: Vec<u32>, pub doors: Vec<u32>,
    pub location: u32, pub bounds: Option<[u32; 14]>,
}

pub fn v005d9080(src: &NavOwner, dst: &mut NavOwner, log: &mut Vec<&'static str>) {
    dst.nav_id = src.nav_id;
    dst.parent_id = src.parent_id;
    dst.flags = src.flags;
    dst.path_flags = src.path_flags;
    dst.position = src.position;
    dst.parent_space = src.parent_space;
    dst.location = src.location;
    dst.connected = src.connected.clone(); log.push("copy_connected");
    dst.preferred = src.preferred.clone(); log.push("copy_preferred");
    dst.doors = src.doors.clone(); log.push("copy_doors");
    match &src.bounds {
        Some(b) => {
            if dst.bounds.is_none() { dst.bounds = Some([0; 14]); log.push("alloc_bounds"); }
            *dst.bounds.as_mut().unwrap() = *b; log.push("copy_bounds");
        }
        None => {
            if dst.bounds.is_some() { log.push("free_bounds"); }
            dst.bounds = None;
        }
    }
}

/// 005c3ca0: grid record copy. Destination items are freed first when present;
/// destination tail float is set from the named global seam, count is zeroed
/// then set from source count, f04/f08 and the whole tail are copied, then
/// count*count items are allocated (seam count recorded) and each item is
/// copied in index order.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CopyTail { pub f0c: f32, pub n10: i32, pub n14: i32, pub n18: i32, pub n1c: i32, pub n20: i32 }

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CopyRecord {
    pub n: i32, pub f04: f32, pub f08: f32, pub tail: CopyTail,
    pub items: Option<Vec<[i32; 3]>>,
}

pub fn v005c3ca0(src: &CopyRecord, dst: &mut CopyRecord, tail_float_seam: f32, log: &mut Vec<&'static str>) {
    if dst.items.is_some() { dst.items = None; log.push("free_items"); }
    dst.tail.f0c = tail_float_seam;
    dst.n = 0;
    dst.n = src.n;
    dst.f04 = src.f04;
    dst.f08 = src.f08;
    dst.tail = src.tail;
    let count = (dst.n * dst.n) as usize;
    log.push("alloc_items");
    let mut items = vec![[0i32; 3]; count];
    if let Some(si) = &src.items {
        for i in 0..count { items[i] = si[i]; log.push("copy_item"); }
    }
    dst.items = Some(items);
}

/// 005d4b00: search append. An entry is built from key and link with the
/// queue-state generation and the queue's current count as prior count, next
/// is -1 (set by entry construction), then the entry is appended through the
/// grow seam which returns the slot index used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SearchKey { pub object: u32, pub index: u16 }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SearchLink { pub object: u32, pub index: u16, pub parent: u32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchEntry {
    pub key: SearchKey, pub link: SearchLink,
    pub generation: u32, pub prior_count: u32, pub next: i32,
}

pub fn v005d4b00(
    key: &SearchKey, link: &SearchLink, generation: u32,
    queue: &mut Vec<SearchEntry>, grow_seam: &mut impl FnMut(&mut Vec<SearchEntry>, SearchEntry) -> usize,
) -> usize {
    let entry = SearchEntry { key: *key, link: *link, generation, prior_count: queue.len() as u32, next: -1 };
    grow_seam(queue, entry)
}

/// 005c4d50: create-and-register. The factory seam is called with argument
/// order (a1, a3, a2, a3, 1) — note a3 is passed twice and a2 third. The
/// created object is reference-counted on entry (seam log), then setup and
/// configure-with-default-options run in order, then the manager seam adds
/// the object with flag 1. On scope exit the reference is released (seam log);
/// release-to-zero destruction is the seam's business.
pub fn v005c4d50(
    a1: i32, a2: i32, a3: i32,
    factory_seam: &mut impl FnMut(i32, i32, i32, i32, i32) -> u32,
    log: &mut Vec<String>,
) -> u32 {
    let obj = factory_seam(a1, a3, a2, a3, 1);
    log.push(format!("addref:{obj}"));
    log.push(format!("setup:{obj}"));
    log.push(format!("configure_default:{obj}"));
    log.push(format!("manager_add:{obj}:1"));
    log.push(format!("release:{obj}"));
    obj
}
