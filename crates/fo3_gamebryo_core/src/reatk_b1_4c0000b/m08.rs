//! Batch 8 drafts (addresses in MAPPING.md).

/// 0x004da6a0: with data present, forward the item to its storage
/// seam A. (0x004de440 below is the same shape with storage seam B.)
pub fn forward_to_storage_a<FS>(has_data: bool, item: i32, mut store: FS)
where FS: FnMut(i32) {
    if has_data { store(item); }
}

/// 0x004de440: with data present, forward the item to its storage
/// seam B.
pub fn forward_to_storage_b<FS>(has_data: bool, item: i32, mut store: FS)
where FS: FnMut(i32) {
    if has_data { store(item); }
}

/// 0x004db230: a null worker returns before any locking; under the
/// lock, items whose type equals the global seam value and whose
/// check returns non-zero are processed in list order.
pub fn locked_process_typed<FC, FP>(has_worker: bool,
    items: &[Option<(i32, i32)>], target_type: i32, lock_count: &mut i32,
    events: &mut Vec<String>, mut check: FC, mut process: FP)
where FC: FnMut(i32) -> i32, FP: FnMut(i32) {
    if !has_worker { return; }
    events.push("lock".into());
    for item in items {
        if let Some((id, ty)) = item {
            if *ty == target_type && check(*id) != 0 {
                process(*id);
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}

pub struct CellSer {
    pub flags: u8, pub light_template: Option<i32>, pub light_flags: u32,
    pub water: f32, pub name: String, pub name_len_is_sentinel: bool,
}

/// 0x004d4770: cell serialisation with the exact tag order. The
/// interior branch writes the 0x2c block between two data swap seams
/// (only when the global byte is set) and finishes an optional result;
/// the exterior branch byteswaps x/y around the 0xc block write under
/// the same condition.
pub fn serialize_cell<FS, FG, FF>(cell: &CellSer, global_on: bool,
    events: &mut Vec<String>, mut swap: FS, mut result_of: FG, mut finish_result: FF) -> bool
where FS: FnMut(&str), FG: FnMut() -> Option<i32>, FF: FnMut() -> bool {
    events.push("init".into());
    events.push("comp18".into());
    events.push(format!("wb:41544144:{}", cell.flags));
    if (cell.flags & 1) != 0 {
        if global_on { swap("data"); }
        events.push("wblock:4c4c4358:44".into());
        if global_on { swap("data"); }
        if let Some(r) = result_of() {
            events.push(format!("result-finish:{}", r));
        }
    } else {
        if global_on { swap("xy"); }
        events.push("wblock:434c4358:12".into());
        if global_on { swap("xy"); }
    }
    events.push(format!("wi:504d544c:{}", cell.light_template.unwrap_or(0)));
    events.push(format!("wi:4d414e4c:{}", cell.light_flags));
    events.push(format!("wf:574c4358:{}", cell.water));
    let len = if cell.name_len_is_sentinel { cell.name.len() } else { cell.name.len() } + 1;
    events.push(format!("ws:4d414e58:{}", len));
    events.push("comp28-clean".into());
    finish_result()
}

/// 0x004d4de0: gated node access: with flag bit0 and data present,
/// the model seam wins when flag DC bit5 is set and a model exists;
/// otherwise the data's node; otherwise nothing.
pub fn get_node<FM>(flags24: u32, data_node: Option<i32>, flags_dc: u32,
    model: Option<i32>, mut model_node: FM) -> Option<i32>
where FM: FnMut(i32) -> i32 {
    if (flags24 & 1) != 0 {
        if let Some(node) = data_node {
            if ((flags_dc >> 5) & 1) != 0 {
                if let Some(m) = model {
                    return Some(model_node(m));
                }
            }
            return Some(node);
        }
    }
    None
}

/// 0x004de460: register an object under a key: both the form and its
/// resolved object (TLS-aware seam, consulted twice as in the body)
/// must exist; under the static semaphore seam, a matching key
/// removes the object, a different key inserts the pair (a := object,
/// b := key).
pub fn register_obj<FG, FR, FI>(form: Option<i32>, key: i32, events: &mut Vec<String>,
    mut get_obj: FG, mut remove: FR, mut insert: FI)
where FG: FnMut(i32) -> Option<(i32, i32)>, FR: FnMut(i32), FI: FnMut(i32, i32) {
    let Some(f) = form else { return };
    if get_obj(f).is_none() { return; }
    events.push("wait".into());
    if let Some((obj, obj_key)) = get_obj(f) {
        if obj_key == key {
            remove(obj);
        } else {
            insert(obj, key);
        }
    }
    events.push("signal".into());
}

pub struct CreatedObj { pub f0c: f32, pub f14: f32, pub i10: i32, pub f1c: f32,
    pub f20: f32, pub f24: f32, pub f28: f32, pub f2c: f32, pub p30: u32, pub p34: u32 }

/// 0x004c2ac0: construct the object (f14 from the global constant
/// seam, i10 zeroed, pair fields from the argument pair) and append
/// it to the owner map list with the shared append trace.
pub fn create_obj_registered(a: [f32; 6], pair: (u32, u32), global_const: f32,
    id: i32, list: &mut Vec<Option<i32>>, events: &mut Vec<String>) -> CreatedObj {
    let obj = CreatedObj { f0c: a[0], f14: global_const, i10: 0, f1c: a[5],
        f20: a[1], f24: a[2], f28: a[3], f2c: a[4], p30: pair.0, p34: pair.1 };
    crate::reatk_b1_4c0000b::m01::list_append(list, id, events);
    obj
}

/// 0x004ce5e0: parse a block: all three pointers/values must be
/// present; the object is created and stored out first; only a size
/// over 0x10 with a non-zero remainder fills the value (first 16
/// bytes) and byte tail and succeeds; any failure deletes the object
/// and clears the output.
pub fn parse_block(data: Option<&[u8]>, out: &mut Option<(Vec<u8>, Vec<u8>)>) -> bool {
    let mut result = false;
    if let Some(bytes) = data {
        if !bytes.is_empty() {
            let mut object: Option<(Vec<u8>, Vec<u8>)> = Some((Vec::new(), Vec::new()));
            if bytes.len() > 0x10 {
                let remaining = bytes.len() - 0x10;
                let value = bytes[..0x10].to_vec();
                if remaining > 0 {
                    let tail = bytes[0x10..].to_vec();
                    object = Some((value, tail));
                    result = true;
                }
            }
            if !result {
                object = None;
            }
            *out = object;
        }
    }
    result
}

/// 0x004d36f0: lock, run the scope seam with the stored field and the
/// address argument, unlock.
pub fn locked_scope_call(lock_count: &mut i32, address: i32, events: &mut Vec<String>) {
    events.push("lock".into());
    events.push(format!("scope:{}", address));
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}

pub struct CellEntry { pub x: i32, pub y: i32, pub cell: Option<i32>, pub done: bool }
pub struct CellState { pub flag50: bool, pub flags: u8 }

/// 0x004c0fe0: ensure a cell for the entry: fetch from the world seam,
/// falling back to the handler create seam (arg 0); initialise the
/// cell; run its lazy land helper: load(true) and apply the global
/// flag byte; when the cell is not yet finalised, compute the range
/// through the helper again, set the water flag (bit1 of flags) from
/// range.low < water seam, notify the global seam when enabled and
/// the water flag is set, and mark finalised. Done is always set.
pub fn ensure_cell<FW, FC, FL, FR, FG>(entry: &mut CellEntry, cell: &mut CellState,
    events: &mut Vec<String>, mut world_get: FW, mut create: FC,
    mut land: FL, mut range_of: FR, mut water_of: FG, global_flag: u8, global_notify_on: bool)
where FW: FnMut(i32, i32) -> Option<i32>, FC: FnMut(i32, i32) -> Option<i32>,
      FL: FnMut(i32) -> Option<i32>, FR: FnMut(i32) -> f32, FG: FnMut(i32) -> f32 {
    if entry.cell.is_none() {
        entry.cell = world_get(entry.x, entry.y);
        if entry.cell.is_none() {
            entry.cell = create(entry.x, entry.y);
        }
    }
    let cid = entry.cell.unwrap_or(0);
    events.push(format!("cell-init:{}", cid));
    if let Some(l) = land(cid) {
        events.push(format!("land-load:{}", l));
        events.push(format!("land-apply:{}", global_flag));
    }
    if !cell.flag50 {
        let low = range_of(cid);
        let water = water_of(cid);
        if low < water { cell.flags |= 2; } else { cell.flags &= !2; }
        if global_notify_on && (cell.flags & 2) != 0 && !cell.flag50 {
            events.push(format!("notify:{}", cid));
        }
        cell.flag50 = true;
    }
    entry.done = true;
}

pub struct TeardownData {
    pub lists: [Option<i32>; 4],
    pub list1: [Option<i32>; 4],
    pub list3: [Option<i32>; 4],
    pub list2: [Option<i32>; 4],
    pub has_list0: bool,
    pub ref94: Option<i32>,
    pub child: Option<(i32, Option<i32>)>,
}

/// 0x004ce0d0: teardown in body order: drop the held reference; with
/// data and a list0, hand ref94 to the chosen target (owner-flagged
/// target seam or the global) when both exist, clear it, then per
/// slot clear list1/list3, free list2, unregister and call the item;
/// free list0 itself; finally notify the child's sink and drop it.
pub fn teardown<FT, FF, FM>(has_owner: bool, owner_flagged: bool,
    data: &mut TeardownData, events: &mut Vec<String>,
    mut owner_target: FT, mut free: FF, mut mgr: FM)
where FT: FnMut() -> Option<i32>, FF: FnMut(i32), FM: FnMut(i32) {
    events.push("drop-ref24".into());
    if data.has_list0 {
        if has_owner {
            let t = if owner_flagged { owner_target() } else { Some(-1) };
            if let (Some(tv), Some(r)) = (t, data.ref94) {
                events.push(format!("assign:{}:{}", tv, r));
            }
        }
        data.ref94 = None;
        for i in 0..4 {
            if let Some(item) = data.lists[i] {
                data.list1[i] = None;
                data.list3[i] = None;
                if let Some(b) = data.list2[i] { free(b); }
                data.list2[i] = None;
                mgr(item);
                events.push(format!("call0:{}", item));
            }
            data.lists[i] = None;
        }
        events.push("free-list0".into());
        data.has_list0 = false;
    }
    if let Some((child, sink)) = data.child {
        if let Some(s) = sink {
            events.push(format!("sink:{}:{}", s, child));
        }
        data.child = None;
    }
}

/// Weight lookup for 0x004cb250 (bounds exactly as the body).
pub fn get_weight(weights: &Option<Vec<Vec<Vec<f32>>>>, group: usize,
    slot: usize, index: usize) -> f32 {
    if group < 4 && slot < 0x121 && index < 6 {
        if let Some(w) = weights {
            if let Some(rows) = w.get(group) {
                if let Some(row) = rows.get(slot) {
                    return row[index];
                }
            }
        }
    }
    0.0
}

/// 0x004cb250: per group: drop ids whose weight ratio falls below
/// 0.001, compact out zero ids with the shift seam, accumulate the
/// per-vertex weight sums into a fresh zeroed buffer (the remainder
/// to 1.0 goes to the extra slot), pick the strictly greatest slot
/// (ties keep the extra slot, i.e. no pick) and select it.
pub fn normalize_weights<FS, FH, FC>(ids: &mut [[i32; 6]; 4],
    weights: &Option<Vec<Vec<Vec<f32>>>>, events: &mut Vec<String>,
    mut sum_of: FS, mut shift: FH, mut select: FC)
where FS: FnMut(usize, usize) -> f32, FH: FnMut(usize, usize), FC: FnMut(usize, i32) {
    for q in 0..4 {
        for l in 0..6 {
            if ids[q][l] != 0 {
                let ratio = sum_of(q, l) / 289.0;
                if ratio < 0.001 { ids[q][l] = 0; }
            }
        }
        let mut count: usize = 6;
        let mut l: usize = 0;
        while l < count {
            while ids[q][l] == 0 && l < count {
                shift(q, l);
                count -= 1;
            }
            l += 1;
        }
        let mut values = vec![0.0f32; count + 1];
        for j in 0..0x121usize {
            let mut total = 0.0f32;
            for i in 0..count {
                let w = get_weight(weights, q, j, i);
                values[i] += w;
                total += w;
            }
            if total < 1.0 { values[count] += 1.0 - total; }
        }
        let mut best: i32 = -1;
        let mut best_value = values[count];
        for i in 0..count {
            if values[i] > best_value {
                best_value = values[i];
                best = i as i32;
            }
        }
        if best != -1 { select(q, best); }
    }
    let _ = events;
}
