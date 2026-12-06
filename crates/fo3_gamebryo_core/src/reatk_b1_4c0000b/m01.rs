//! Batch 1 drafts (addresses in MAPPING.md).

/// Effect list append: walk to the tail node; if the tail already holds
/// an item, link a fresh node after it; otherwise store into the tail
/// (with a reference increment, modelled as an event).
pub fn list_append(list: &mut Vec<Option<i32>>, item: i32, events: &mut Vec<String>) {
    if list.is_empty() { list.push(None); }
    let last = list.len() - 1;
    if list[last].is_some() {
        list.push(Some(item));
        events.push("link-new".into());
    } else {
        list[last] = Some(item);
        events.push("incref".into());
    }
}

/// 0x004c2700: with a source, construct the effect (start -10001.0) and
/// append it to the manager list; without one, return nothing.
pub fn create_effect_registered<FC>(source: Option<i32>, value: f32, mode: i32,
    list: &mut Vec<Option<i32>>, events: &mut Vec<String>, mut construct: FC) -> Option<i32>
where FC: FnMut(i32, f32, f32, i32) -> i32 {
    let mut instance = None;
    if let Some(src) = source {
        let id = construct(src, -10001.0, value, mode);
        instance = Some(id);
        list_append(list, id, events);
    }
    instance
}

pub struct LazyOwner { pub flags: u32, pub flags24: u8, pub helper: Option<i32> }

/// 0x004d5270: gated lazy helper creation. The TLS tag guard (0x1b) and
/// the helper init run only on the creation path, in that order.
pub fn lazy_helper<FC, FI>(owner: &mut LazyOwner, events: &mut Vec<String>,
    mut create: FC, mut init: FI) -> Option<i32>
where FC: FnMut() -> i32, FI: FnMut(i32) {
    if (owner.flags24 & 1) == 0 && (owner.flags & 0x400) == 0 {
        if owner.helper.is_none() {
            events.push("tag:27".into());
            let h = create();
            owner.helper = Some(h);
            init(h);
            events.push("tag:restore".into());
        }
        return owner.helper;
    }
    None
}

/// Accepted secondary types for 0x004d73b0.
pub fn accepted_type(t: u8) -> bool {
    matches!(t, 0x3a | 0x3b | 0x3c | 0x3d | 0x3e | 0x3f | 0x40 | 0x42 | 0x43)
}

/// 0x004d73b0: special-tag events accept types 6/8/9 only; other tags go
/// through the tag lookup seam and the accepted-type table.
pub fn event_accepted<FL>(tag: Option<i32>, ty: u32, special_tag: i32, mut lookup: FL) -> bool
where FL: FnMut(i32) -> u8 {
    let mut result = false;
    if let Some(tag) = tag {
        if tag == special_tag {
            match ty { 6 | 8 | 9 => result = true, _ => {} }
        } else {
            result = accepted_type(lookup(tag));
        }
    }
    result
}

pub struct TailState { pub f0c: i32, pub f10: u32, pub f14: u8 }
pub struct Constructed { pub head: u32, pub a: i32, pub b: i32, pub tail: TailState }

/// 0x004c0aa0: head byte from the first argument, store both arguments,
/// construct the tail, zero tail fields 0x0c/0x10/0x14, then run the base
/// initialiser seam. Events record the order.
pub fn construct_with_tail(a_flag: u8, a: i32, b: i32, events: &mut Vec<String>) -> Constructed {
    events.push("tail-construct".into());
    events.push("base-init".into());
    Constructed { head: a_flag as u32, a, b, tail: TailState { f0c: 0, f10: 0, f14: 0 } }
}

/// 0x004c8ff0: cell centre point; grid coords prefer the cell, then the
/// grid seams, then 0; z is the cell water height or 0.
pub fn cell_center<FX, FY>(cell: Option<(i32, i32, f32)>, mut gx: FX, mut gy: FY) -> [f32; 3]
where FX: FnMut() -> i32, FY: FnMut() -> i32 {
    let (x, y, z) = match cell {
        Some((cx, cy, w)) => (cx, cy, w),
        None => (gx(), gy(), 0.0),
    };
    // When a cell exists the grid seams are not called; the match above
    // only calls them in the None arm, matching the body.
    [(x << 12) as f32 + 2048.0, (y << 12) as f32 + 2048.0, z]
}

/// 0x004d6060: under the named lock, walk the list from the head node;
/// each present item passing its check is set from its own getter (get
/// evaluated before set). Then decrement the lock count; on zero, wake.
pub fn locked_refresh<FC, FG, FS>(items: &[Option<i32>], lock_count: &mut i32,
    events: &mut Vec<String>, mut check: FC, mut get: FG, mut set: FS)
where FC: FnMut(i32) -> bool, FG: FnMut(i32) -> u8, FS: FnMut(i32, u8) {
    events.push("lock".into());
    for item in items {
        if let Some(id) = item {
            if check(*id) {
                let v = get(*id);
                set(*id, v);
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("wake".into()); }
}

pub enum TreeNode { Internal(Vec<usize>), Leaf(Option<i32>) }

/// 0x004d6fc0: recursive update; internal nodes recurse over children in
/// order, leaves with a controller receive params {time, true, false,
/// false, false, false}. Null object returns immediately (modelled by
/// the caller passing an empty slice / no root).
pub fn update_tree(nodes: &[TreeNode], root: Option<usize>, time: f32, events: &mut Vec<String>) {
    let Some(idx) = root else { return };
    match &nodes[idx] {
        TreeNode::Internal(children) => {
            let children = children.clone();
            for c in children { update_tree(nodes, Some(c), time, events); }
        }
        TreeNode::Leaf(ctrl) => {
            if let Some(c) = ctrl {
                events.push(format!("update:{}:{}:true:false:false:false:false", c, time));
            }
        }
    }
}

pub struct FinishState { pub target: Option<i32>, pub flag: bool, pub base: i32, pub count: i32 }

/// 0x004c1170: unless kind == 6, a present flagged target passing its
/// check is handed to the manager seam; the flag is always cleared; the
/// sink receives compute(base, count) last.
pub fn finish_state<FC, FM, FS>(kind: i32, state: &mut FinishState,
    mut check: FC, mut mgr: FM, mut compute: FS, events: &mut Vec<String>)
where FC: FnMut(i32) -> bool, FM: FnMut(i32), FS: FnMut(i32, i32) -> i32 {
    if kind != 6 {
        if let Some(t) = state.target {
            if state.flag && check(t) { mgr(t); }
        }
    }
    state.flag = false;
    let value = compute(state.base, state.count);
    events.push(format!("sink:{}", value));
}

pub struct BenchLimits { pub a: u32, pub b: u32, pub c: u32, pub d: u32, pub e: u32, pub f: u32 }
pub struct BenchStats { pub a: u32, pub b: u32, pub c: u32, pub d: u32, pub e: u32, pub f: u32,
    pub arg0: i32, pub pos: [f32; 3], pub rot: [f32; 9] }

/// 0x004d8960: push pos/rot into the first camera and update it, time a
/// flush seam, fill the stats (defaults 0x4b0/0xc3500/0x64/0xf/dt/8 with
/// a, b and d overwritten from the global/ref seams in body order), then
/// compare a,b,c,d,f,e against the limits in that order; on excess, the
/// callback (if any) receives the stats completed with arg0/pos/rot.
/// Returns true when nothing exceeded.
pub fn benchmark_frame<FT, FF, FR, FCB>(arg0: i32, pos: [f32; 3], rot: [f32; 9],
    lim: &BenchLimits, has_cb: bool, global_a: u32, global_b: u32, events: &mut Vec<String>,
    mut clock: FT, mut flush: FF, mut ref_value: FR, mut cb: FCB) -> bool
where FT: FnMut() -> u32, FF: FnMut(), FR: FnMut() -> u32, FCB: FnMut(&BenchStats) {
    events.push("cam-set".into());
    events.push("cam-update".into());
    let t0 = clock();
    flush();
    let dt = clock().wrapping_sub(t0);
    let mut s = BenchStats { a: 0x4b0, b: 0xc3500, c: 0x64, d: 0xf, e: dt, f: 8,
        arg0: 0, pos: [0.0; 3], rot: [0.0; 9] };
    // Body order: a := global1, e := dt (already), b := global2, d := ref.
    // The global values arrive via events-free parameters below.
    s.a = global_a;
    s.b = global_b;
    s.d = ref_value();
    let mut bad = false;
    if s.a > lim.a || s.b > lim.b || s.c > lim.c || s.d > lim.d || s.f > lim.f || s.e > lim.e {
        bad = true;
        if has_cb {
            s.arg0 = arg0;
            s.pos = pos;
            s.rot = rot;
            cb(&s);
        }
    }
    !bad
}

pub struct SerNode { pub f00: i32, pub f04: i32, pub f08: i32, pub f0c: f32 }

/// 0x004d3210: when the node slot is empty, allocate 0x10 bytes (seam),
/// install it through the virtual seam, then fill f00/f04 from the two
/// globals, read the third global, set f0c = 0.0 and f08 = that value,
/// in exactly that order.
pub fn ensure_node<FA, FI>(slot: &mut Option<SerNode>, globals: (i32, i32, i32),
    events: &mut Vec<String>, mut alloc: FA, mut install: FI)
where FA: FnMut(u32), FI: FnMut() {
    if slot.is_none() {
        alloc(0x10);
        install();
        let mut n = SerNode { f00: 0, f04: 0, f08: 0, f0c: 0.0 };
        n.f00 = globals.0;
        n.f04 = globals.1;
        let w = globals.2;
        n.f0c = 0.0;
        n.f08 = w;
        *slot = Some(n);
        events.push("filled".into());
    }
}

/// 0x004d35f0: flag bit0 set returns nothing; otherwise the existing
/// block seam wins; only when missing and forced, a new block (arg 0)
/// is created, stored through the seam, and returned.
pub fn get_or_create_block<FG, FC, FS>(flags: u8, force: bool,
    mut get: FG, mut create: FC, mut store: FS) -> Option<i32>
where FG: FnMut() -> Option<i32>, FC: FnMut(i32) -> i32, FS: FnMut(i32) {
    if (flags & 1) != 0 { return None; }
    let mut result = get();
    if result.is_none() && force {
        let blk = create(0);
        result = Some(blk);
        store(blk);
    }
    result
}

pub struct StreamState { pub tag: i32, pub ty: i32 }

/// 0x004dc6d0: gated stream scan. Order: null -> false; sub tag must
/// equal magic1; advance, event-check, advance, event-check (each
/// failure -> false); sub tag must equal magic2; type 8 runs the skip
/// seam plus another event-check; type must be 9; advance once more;
/// then, while the predicate seam accepts the current code seam value,
/// scan for code 0x42, advancing between reads exactly as the body.
pub fn scan_stream<FA, FE, FS, FP, FR>(present: bool, sub: &StreamState,
    magic1: i32, magic2: i32, mut advance: FA, mut event_ok: FE,
    mut skip: FS, mut pred: FP, mut read: FR) -> bool
where FA: FnMut(bool) -> bool, FE: FnMut() -> bool, FS: FnMut(),
      FP: FnMut(i32) -> bool, FR: FnMut() -> i32 {
    if !present { return false; }
    if sub.tag != magic1 { return false; }
    if !advance(true) { return false; }
    if !event_ok() { return false; }
    if !advance(true) { return false; }
    if !event_ok() { return false; }
    if sub.tag != magic2 { return false; }
    if sub.ty == 8 {
        skip();
        if !event_ok() { return false; }
    }
    if sub.ty != 9 { return false; }
    advance(true);
    let mut result = false;
    if pred(read()) {
        loop {
            if read() == 0x42 { result = true; break; }
            advance(true);
            if !pred(read()) { break; }
        }
    }
    result
}
