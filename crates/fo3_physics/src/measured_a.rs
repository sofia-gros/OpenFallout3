// Module A: Havok-side helpers, trace-faithful drafts with named seams.

// --- 0x00946a90: base call, then three slot writes; slots 1/2 carry named values.
pub fn build_params(
    sub: Option<(f32, f32)>, idx: u16, count: u16, grow: u16,
    base: &mut dyn FnMut(), global_handle: &mut dyn FnMut() -> usize,
    ensure: &mut dyn FnMut(u32), set_slot: &mut dyn FnMut(u32, usize),
    named: &mut dyn FnMut(u8, f32) -> usize,
) {
    base();
    let mut slot = global_handle();
    let mut check = |ensure: &mut dyn FnMut(u32), slot: usize| {
        if (idx as u32) >= (count as u32) { ensure(idx as u32 + grow as u32); }
        set_slot(idx as u32, slot);
    };
    check(ensure, slot);
    let v = sub.map(|s| s.0).unwrap_or(0.0);
    slot = named(0, v);
    check(ensure, slot);
    let v = sub.map(|s| s.1).unwrap_or(0.0);
    slot = named(1, v);
    check(ensure, slot);
    let _ = slot;
}

// --- 0x0095b9c0: candidate constructor.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
#[derive(Clone, PartialEq, Debug)]
pub struct Candidate {
    pub vtable: usize, pub flag06: u16, pub block: [u32; 32],
    pub value90: f32, pub value94: f32, pub value_a0: Vec4,
    pub value_b0: f32, pub value_b4: u8,
    pub value_c0: Vec4, pub value_d0: Vec4, pub value_e0: Vec4,
}
pub fn candidate_new(source: &[u32; 32], vtable: usize, default_vec: Vec4) -> Candidate {
    let f = |i: usize| f32::from_bits(source[i]);
    Candidate { vtable, flag06: 1, block: *source, value90: 0.0, value94: 0.0,
        value_a0: Vec4 { x: f(12), y: f(13), z: f(14), w: f(15) },
        value_b0: 0.0, value_b4: 0, value_c0: default_vec, value_d0: default_vec, value_e0: default_vec }
}

// --- 0x0095a060: rotated bases and transformed pivots.
pub type Mat = [[f32; 4]; 3];
pub fn normalize_row(r: &mut [f32; 4]) {
    let l2 = r[0]*r[0] + r[1]*r[1] + r[2]*r[2];
    let s = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    for v in r.iter_mut() { *v *= s; }
}
pub fn cross_row(a: [f32;4], b: [f32;4]) -> [f32;4] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0], 0.0]
}
pub fn rotated_row(copy: &Mat, input: [f32;4]) -> [f32;4] {
    let (a,b,c) = (input[0], input[1], input[2]);
    [copy[0][0]*a+copy[0][1]*b+copy[0][2]*c,
     copy[1][0]*a+copy[1][1]*b+copy[1][2]*c,
     copy[2][0]*a+copy[2][1]*b+copy[2][2]*c, 0.0]
}
pub fn rotate_mat(m: &Mat, source: &Mat) -> Mat {
    let copy = *m; let mut out = [[0.0;4];3];
    let mut i: i32 = 2;
    loop { out[i as usize] = rotated_row(&copy, source[i as usize]); i -= 1; if i < 0 { break; } }
    out
}
pub struct SwingSetup { pub rot_a: Mat, pub pivot_a: Vec4, pub rot_b: Mat, pub pivot_b: Vec4, pub copy_b: Mat }
pub fn swing_setup(rot_a: &Mat, rot_b: &Mat, pivot: Vec4, axis1: [f32;4], axis2: [f32;4],
    transform_point: &mut dyn FnMut(&Mat, Vec4) -> Vec4) -> SwingSetup {
    let mut basis = [[0.0;4];3];
    basis[0] = axis1; normalize_row(&mut basis[0]);
    basis[1] = axis2; normalize_row(&mut basis[1]);
    basis[2] = cross_row(basis[0], basis[1]);
    let ra = rotate_mat(rot_a, &basis);
    let rb = rotate_mat(rot_b, &basis);
    let pa = transform_point(rot_a, pivot);
    let pb = transform_point(rot_b, pivot);
    SwingSetup { rot_a: ra, pivot_a: pa, rot_b: rb, pivot_b: pb, copy_b: rb }
}

// --- 0x009467b0: endian fixup of six words unless native.
pub fn endian_fixup(native: u8, base: &mut dyn FnMut(), data: Option<&mut [u32; 6]>) {
    base();
    if native == 1 { return; }
    if let Some(d) = data { for w in d.iter_mut() { *w = w.swap_bytes(); } }
}

// --- 0x0094d6d0: record event time / counter hit, then base handler.
pub struct Counter { pub active: bool, pub hits: u32 }
pub struct Entry { pub time: f32, pub counter: Option<Counter> }
pub fn record_event(entry: Option<&mut Entry>, event_time: f32, base: &mut dyn FnMut()) {
    if let Some(e) = entry {
        e.time = event_time;
        if let Some(c) = &mut e.counter { if c.active { c.hits += 1; } }
    }
    base();
}

// --- 0x00944c30: name-matched element copy.
pub fn lookup_copy(names: &[&str], entries: &[&str], objs_data: &[[[f32;4];3]], idx: usize, out: &mut Vec<[[f32;4];3]>) {
    out.clear();
    for name in entries {
        let mut found: Option<usize> = None;
        for (j, n) in names.iter().enumerate() { if found.is_some() { break; } if name == n { found = Some(j); } }
        let elem = match found { Some(k) => objs_data[k] , None => [[0.0;4];3] };
        // Canon copies only when found; placeholder slot is advanced regardless (dst++ per entry).
        out.push(if found.is_some() { elem } else { [[f32::NAN;4];3] });
    }
    // Remove the placeholder semantics for callers: entries without a match produce no copy;
    // retained as NaN markers so the dst advance is observable in tests.
}

// --- 0x0094caa0: expand pairs into a vertex array.
pub struct VecArray { pub data: Vec<Vec4>, pub capacity_and_flags: i32 }
impl VecArray {
    pub fn capacity(&self) -> i32 { self.capacity_and_flags & 0x3fff_ffff }
    pub fn reserve(&mut self, n: i32, realloc: &mut dyn FnMut(i32)) {
        let mut cap = self.capacity();
        if cap < n { cap *= 2; if n >= cap { cap = n; } realloc(cap); self.capacity_and_flags = (self.capacity_and_flags & !0x3fff_ffff) | cap; }
    }
    pub fn set_size(&mut self, n: i32, realloc: &mut dyn FnMut(i32)) { self.reserve(n, realloc); self.data.resize(n as usize, Vec4::default()); }
}
pub fn expand_pairs(pairs: &[(Vec4, Vec4)], out: &mut VecArray, base: &mut dyn FnMut(), realloc: &mut dyn FnMut(i32)) {
    base();
    out.data.clear();
    out.set_size((pairs.len() as i32) * 2, realloc);
    let mut j = 0usize;
    for p in pairs { out.data[j] = p.0; j += 1; out.data[j] = p.1; j += 1; }
}

// --- 0x00951170: lazily created child.
#[derive(Clone, PartialEq, Debug)]
pub struct Child { pub f00: i32, pub f04: f32, pub p08: usize, pub p0c: usize, pub f10: u32, pub p14: usize, pub p18: usize, pub f1c: u32 }
pub fn lazy_child(existing: Option<Child>, has_parent: bool, global_float: f32, attach: &mut dyn FnMut(&Child)) -> (Child, bool) {
    if let Some(c) = existing { return (c, false); }
    let c = Child { f00: 0, f04: global_float, p08: 0, p0c: 0, f10: 0x8000_0000, p14: 0, p18: 0, f1c: 0x8000_0000 };
    if has_parent { attach(&c); }
    (c, true)
}

// --- 0x00952530: collect items from an iterator-like impl.
pub struct CollectOut { pub flag08: u8, pub value0c: f32, pub items: Vec<usize> }
pub fn collect_items(has_impl: bool, impl_float: f32, impl_flag: u8, count: i32,
    items: &[usize], base: &mut dyn FnMut(), next: &mut dyn FnMut(usize) -> usize) -> CollectOut {
    base();
    let mut out = CollectOut { flag08: if has_impl { impl_flag } else { 0 }, value0c: if has_impl { impl_float } else { 0.0 }, items: Vec::new() };
    let n = if has_impl { count } else { 0 };
    let mut it = 0usize;
    for i in 0..n.max(0) as usize { out.items.push(items[i]); it = next(it); }
    let _ = it;
    out
}

// --- 0x00959f90: replace a referenced slot.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct RefObj { pub size_and_flags: i32, pub ref_count: i32, pub remove_calls: i32 }
pub fn replace_slot(slots: &mut [Option<usize>], objs: &mut [RefObj], index: usize, replacement: Option<usize>) {
    if let Some(r) = replacement { if objs[r].size_and_flags != 0 { objs[r].ref_count += 1; } }
    if let Some(old) = slots[index] { objs[old].remove_calls += 1; }
    slots[index] = replacement;
}

// --- 0x009479e0: set owner with refcounting and state query.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct RefObj2 { pub active: i16, pub ref_count: i16, pub destroy_calls: i32 }
pub fn inc_ref(o: &mut RefObj2) { if o.active != 0 { o.ref_count += 1; } }
pub fn dec_ref(o: &mut RefObj2) { if o.active != 0 { o.ref_count -= 1; if o.ref_count == 0 { o.destroy_calls += 1; } } }
pub struct OwnerState { pub owner: Option<usize>, pub state: u16, pub substate: u16 }
pub fn set_owner(st: &mut OwnerState, objs: &mut [RefObj2], new_owner: Option<usize>,
    query: &mut dyn FnMut() -> (i32, i32), sub_init: &mut dyn FnMut()) {
    if let Some(n) = new_owner { inc_ref(&mut objs[n]); }
    if let Some(o) = st.owner { dec_ref(&mut objs[o]); }
    st.owner = new_owner;
    if new_owner.is_some() { let r = query(); st.state = r.0 as u16; st.substate = r.1 as u16; }
    sub_init();
}

// --- 0x0094c360: named property list append.
pub struct ListW { pub cap: u16, pub count: u16, pub grow_by: u16, pub items: Vec<String> }
pub fn append_named(list: &mut ListW, value: String, grow: &mut dyn FnMut(u32)) {
    let n = list.count as u32;
    if n >= list.cap as u32 { grow(n + list.grow_by as u32); list.cap = (n + list.grow_by as u32) as u16; }
    list.items.push(value); list.count += 1;
}
pub fn property_list(data: Option<(f32,f32,f32,f32,f32,f32,f32,f32,f32,f32,f32)>, list: &mut ListW,
    prep: &mut dyn FnMut(&mut ListW), grow: &mut dyn FnMut(u32)) {
    prep(list);
    let Some(d) = data else { return; };
    // Tuple order: (30,34,38, 40,44,48, 50,54,58, min_angle, max_angle).
    append_named(list, format!("AxleInB:{}:{}:{}", d.6, d.7, d.8), grow);
    append_named(list, format!("Perp2AxleInA1:{}:{}:{}", d.0, d.1, d.2), grow);
    append_named(list, format!("Perp2AxleInA2:{}:{}:{}", d.3, d.4, d.5), grow);
    append_named(list, format!("MinAngle:{}", d.9), grow);
    append_named(list, format!("MaxAngle:{}", d.10), grow);
}
