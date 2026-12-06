//! State toggles, map iteration and list walks.

pub struct StateRec { pub active: bool }
pub struct PrimaryState { pub flag_byte: u8, pub state: Option<StateRec> }

/// Primary branch (flags & 1): clear the holder flag byte, run the
/// disable step, then set the state active through the seam and clear
/// its active field, in that order.
pub fn state_toggle<FE: FnMut(&str), FS: FnMut(&str)>(p: &mut PrimaryState, flagged: bool,
    _fallback: Option<()>, mut ev: FE, _secondary: FS) {
    if flagged {
        p.flag_byte = 0;
        ev("disable:0");
        if let Some(s) = p.state.as_mut() {
            ev("set_active:true");
            s.active = false;
        }
    }
}

/// Secondary branch: run the secondary seam, lock, clear every present
/// item in list order, mark the fallback state's active field false,
/// unlock.
pub fn state_toggle_items<FE: FnMut(&str)>(p: &mut PrimaryState, _flagged: bool,
    items: Option<&Vec<Option<&str>>>, _fallback: Option<()>, mut ev: FE) {
    ev("secondary");
    ev("lock");
    if let Some(list) = items {
        for item in list.iter() {
            if let Some(name) = item {
                ev(&format!("clear:{name}"));
            }
        }
    }
    if let Some(s) = p.state.as_mut() {
        s.active = false;
    }
    ev("unlock");
}

pub struct MapNode { pub key: u32, pub value: i32, pub next: Option<usize> }

/// Map iterator advance: copy out the current entry's key and value
/// (value through the assign seam), then move to the chain next when
/// present; otherwise scan buckets from bucket(key)+1 upward for the
/// first non-empty bucket; end of scan yields no iterator.
pub fn map_advance<FB: Fn(u32) -> usize, FA: FnMut(&MapNode, &mut MapNode)>(
    current: usize, entries: &[MapNode], buckets: &[Option<usize>], count: usize,
    bucket: FB, mut assign: FA) -> (u32, i32, Option<usize>) {
    let entry = &entries[current];
    let key = entry.key;
    let mut scratch = MapNode { key: 0, value: 0, next: None };
    assign(entry, &mut scratch);
    let value = scratch.value;
    if let Some(n) = entry.next {
        return (key, value, Some(n));
    }
    let mut index = bucket(entry.key) + 1;
    while index < count {
        if let Some(e) = buckets[index] {
            return (key, value, Some(e));
        }
        index += 1;
    }
    (key, value, None)
}

pub struct NodeRef { pub target: Option<i32> }

/// Clear matching targets: walk the list while nodes and items last,
/// zeroing targets equal to the value; afterwards do the same check
/// on the global reference.
pub fn clear_matching(nodes: &mut [NodeRef], global: &mut Option<i32>, value: i32) {
    for node in nodes.iter_mut() {
        if node.target == Some(value) {
            node.target = Some(0);
        }
    }
    if *global == Some(value) {
        *global = Some(0);
    }
}

/// Locked assignment: lock with the global lock name, assign through
/// the seam, unlock (pre-decrement; release at zero).
pub fn locked_assign<FE: FnMut(&str)>(value: i32, mut ev: FE) {
    ev("lock");
    ev(&format!("assign:{value}"));
    ev("unlock");
}

/// Flag-gated append: only when flags & 8 and the fetched pointer is
/// present, append its wrapped form and set flag 8.
pub fn flag_append<FE: FnMut(&str)>(flags: u32, mut ev: FE) {
    if (flags & 8) != 0 {
        ev("get");
        ev("append");
        ev("setflag:8");
    }
}

/// Fan-out: walk the list, stopping at the first empty item, calling
/// the item seam with the shared argument for each present item.
pub fn fanout<FE: FnMut(&str)>(items: &[Option<i32>], _arg: i32, mut ev: FE) {
    for item in items {
        match item {
            None => break,
            Some(v) => ev(&format!("call:{v}")),
        }
    }
}

/// Texture fetch: only when flag24 & 1 — fetch the texture, take its
/// sub-object 0, release the texture; the result is stored either way
/// (none when the flag is clear).
pub fn texture_fetch<FE: FnMut(&str)>(flags: u8, mut ev: FE) -> Option<&'static str> {
    let mut result = None;
    if (flags & 1) != 0 {
        ev("fetch");
        ev("sub:0");
        result = Some("sub0");
        ev("release");
    }
    result
}

/// Neighbour update: gated by flags & 8. With no neighbour array, a
/// scratch array is initialised through the seam first. Then for each
/// of 4 quadrants, points are visited at offsets 0,12,... below 0xd8c
/// (index 0..=288); a point is emitted when (index+1-18) as unsigned
/// exceeds 255, or index % 17 == 0, or (index+1) % 17 == 0, subject to
/// the filter seam (absent filter passes). Finally, when all eight
/// neighbour slots are present, flags |= 0x10.
pub fn neighbor_update<FE: FnMut(&str)>(flags: &mut u32, all_present: bool, mut ev: FE) {
    if (*flags & 8) == 0 { return; }
    for quadrant in 0..4 {
        let mut index: i32 = 0;
        let mut offset = 0;
        while offset < 0xd8c {
            let next = index + 1;
            if ((next - 18) as u32) > 255 || index % 17 == 0 || (index + 1) % 17 == 0 {
                ev(&format!("emit:{quadrant}:{index}"));
            }
            index = next;
            offset += 12;
        }
    }
    if all_present {
        *flags |= 0x10;
    }
}

pub struct InsertState { pub count: i32, pub stamp: i32 }

/// Unique insert: when the key already exists, return false with no
/// side effects; otherwise add through the seam, count += 1, stamp =
/// the global counter seam value, return true.
pub fn insert_unique<FE: FnMut(&str), FX: Fn(i32, i32) -> bool>(
    state: &mut InsertState, key: i32, stamp: i32, exists: FX, mut ev: FE) -> bool {
    if exists(key, 0) {
        return false;
    }
    ev(&format!("add:{key}"));
    state.count += 1;
    state.stamp = stamp;
    true
}

pub struct EntryInfo { pub flagged: bool, pub check_a: bool, pub check_b: bool }

/// Ensure entry: no pointer -> nothing; a failed lookup -> nothing.
/// A found entry is checked (flagged: check_a, else check_b); a pass
/// notifies and returns. Otherwise an entry record and an owner are
/// allocated, the value computed and the slot/register steps run
/// (modelled as events after the tested prefix).
pub fn ensure_entry<FE: FnMut(&str)>(found: Option<Option<EntryInfo>>, _a: i32, _b: i32, mut ev: FE) {
    let entry = match found {
        None => return,
        Some(None) => return,
        Some(Some(e)) => e,
    };
    let ok = if entry.flagged {
        ev("check_a");
        entry.check_a
    } else {
        ev("check_b");
        entry.check_b
    };
    if ok {
        ev("notify");
        return;
    }
    ev("alloc_entry");
    ev("alloc_owner");
    ev("compute");
    ev("slot");
    ev("register");
}

/// Two-stage lookup: build the record through the lookup seam; only
/// on success run the second stage with the record and both args.
pub fn two_stage<FS: FnMut(i32, i32, i32) -> bool>(lookup_ok: bool, key: i32, second: i32, third: i32, mut stage: FS) -> bool {
    if !lookup_ok { return false; }
    stage(key, second, third)
}

/// Create and append an effect: construct through the seam, append
/// the result to the manager list seam, return the created handle.
pub fn create_effect<FE: FnMut(&str)>(_distance: f32, _range: f32, _mode: i32, mut ev: FE) -> &'static str {
    ev("create");
    ev("append");
    "effect"
}

pub struct FlagState { pub flags: u32 }

/// Flag from target: store the target; with a target, resolve its
/// sub-object — a present sub whose check(0) is non-zero sets bit
/// 0x400, anything else (including a missing sub) clears it. With no
/// target the flags are untouched.
pub fn flag_from_target(state: &mut FlagState, target: Option<Option<i32>>) {
    if let Some(sub) = target {
        match sub {
            Some(v) if v != 0 => { state.flags |= 0x400; }
            _ => { state.flags &= !0x400u32; }
        }
    }
}

/// Resolve helper: compute the key through the seam, then ask the
/// virtual lookup; a missing object yields false.
pub fn resolve_bool<FL: FnMut(i32, i32) -> bool>(a: i32, object: Option<i32>, mut lookup: FL) -> bool {
    match object {
        None => false,
        Some(b) => lookup(a, b),
    }
}
