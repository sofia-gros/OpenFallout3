//! Drafts for ledger-G347 lines 670-716 (canon staging block 00c40000).
//! Unmodelled callees are named seam parameters throughout.

use crate::b109_prelude::Mem;

/// Line 670: reference sweep over the map. Partial draft: the map
/// iteration internals are seams; the refcount/delete and wrap-around
/// bookkeeping follow the trace's structure.
pub fn sweep_references(
    obj: &mut Mem,
    next_entry: &dyn Fn(&mut Mem, usize) -> usize,
    dec_ref: &dyn Fn(usize) -> i32,
    delete_this: &dyn Fn(usize),
    remove_entry: &dyn Fn(&mut Mem, usize, usize) -> usize,
) {
    obj.set_i32(0xb8, 0);
    if obj.ptr_at(0xc0) == 0 {
        let head = obj.ptr_at(0xac);
        obj.set_ptr(0xc0, head);
    }
    let mut saved = 0usize;
    let mut budget = obj.i32_at(0xb4);
    while obj.ptr_at(0xc0) != 0 && budget > 0 {
        budget -= 1;
        let cur = obj.ptr_at(0xc0);
        let entry_obj = next_entry(obj, cur);
        if entry_obj != 0 {
            let target = entry_obj;
            let flag = obj.i32_at(0xb8);
            let _ = flag;
            if dec_ref(target) == 0 {
                delete_this(target);
            } else {
                let removed = remove_entry(obj, cur, target);
                if removed != 0 {
                    saved = cur;
                    let n = obj.i32_at(0xb8) + 1;
                    obj.set_i32(0xb8, n);
                }
            }
        }
        let cur2 = obj.ptr_at(0xc0);
        let nxt = if cur2 != 0 { next_entry(obj, cur2) } else { 0 };
        obj.set_ptr(0xc0, nxt);
        if obj.ptr_at(0xc0) == 0 {
            let head = obj.ptr_at(0xac);
            obj.set_ptr(0xc0, head);
        }
    }
    if saved != 0 {
        obj.set_ptr(0xc0, saved);
    }
    let max_count = obj.i32_at(0xba);
    let cur_count = obj.i32_at(0xb8);
    let clamped = if cur_count < max_count { cur_count } else { max_count };
    obj.set_i32(0xb8, clamped);
    if obj.i32_at(0xb8) == 0 {
        obj.set_ptr(0xc0, 0);
    }
}

/// Node for line 671.
pub struct WalkNode {
    pub marked: bool,
    pub container: Option<Box<WalkNode>>,
    pub children: Vec<WalkNode>,
}

/// Line 671: recursive tree walk: null stops; a marked node is visited
/// and stops; otherwise the container's children are walked in order.
pub fn walk_tree(node: Option<&WalkNode>, helper: usize, visit: &dyn Fn(usize, &WalkNode)) {
    let node = match node {
        Some(n) => n,
        None => return,
    };
    if node.marked {
        visit(helper, node);
        return;
    }
    if let Some(container) = &node.container {
        for child in &container.children {
            walk_tree(Some(child), helper, visit);
        }
    }
}

/// Line 672: timed update (owner variant): sweep first; when entries
/// remain or the ready seam passes, accumulate the elapsed field and
/// run the update seam with the accumulated time, restoring the
/// caller's value afterwards.
pub fn update_timed(
    obj: &mut Mem,
    time: &mut f32,
    arg: i32,
    sweep: &dyn Fn(),
    ready: &dyn Fn() -> bool,
    update: &dyn Fn(&mut f32, i32),
) {
    sweep();
    if obj.i32_at(0xb8) > 0 || ready() {
        let acc = obj.f32_at(0xdc) + *time;
        obj.set_f32(0xdc, acc);
        let saved = *time;
        *time = acc;
        update(time, arg);
        *time = saved;
    }
}

/// Line 673: timed update (second variant, same shape as line 672).
pub fn update_timed_like(
    obj: &mut Mem,
    time: &mut f32,
    arg: i32,
    sweep: &dyn Fn(),
    ready: &dyn Fn() -> bool,
    update: &dyn Fn(&mut f32, i32),
) {
    sweep();
    if obj.i32_at(0xb8) > 0 || ready() {
        let acc = obj.f32_at(0xdc) + *time;
        obj.set_f32(0xdc, acc);
        let saved = *time;
        *time = acc;
        update(time, arg);
        *time = saved;
    }
}

/// Line 674: timed update (third variant, same shape).
pub fn update_timed_third(
    obj: &mut Mem,
    time: &mut f32,
    arg: i32,
    sweep: &dyn Fn(),
    ready: &dyn Fn() -> bool,
    update: &dyn Fn(&mut f32, i32),
) {
    sweep();
    if obj.i32_at(0xb8) > 0 || ready() {
        let acc = obj.f32_at(0xdc) + *time;
        obj.set_f32(0xdc, acc);
        let saved = *time;
        *time = acc;
        update(time, arg);
        *time = saved;
    }
}

/// Line 675: create a node through the seams and return it.
pub fn create_node(obj: &Mem, arg: usize, alloc: &dyn Fn() -> usize, init: &dyn Fn(&Mem, usize, usize)) -> usize {
    let object = alloc();
    init(obj, object, arg);
    object
}

/// Line 676: copy member data, then the ushort at +0xba.
pub fn copy_member_and_short_ba(obj: &Mem, node: &mut Mem, arg: usize, copy_member: &dyn Fn(&Mem, &mut Mem, usize)) {
    copy_member(obj, node, arg);
    let v = obj.u16_at(0xba);
    node.set_u16(0xba, v);
}

/// Line 678: load-binary: base seam, read at +0xba, and when the stream
/// version at +4 exceeds 0xf read another uint through the seam.
pub fn load_binary_node(obj: &mut Mem, stream: &mut Mem, base: &dyn Fn(&mut Mem, &mut Mem), read_field: &dyn Fn(&mut Mem, &mut Mem, usize), read_uint: &dyn Fn(&mut Mem)) {
    base(obj, stream);
    read_field(stream, obj, 0xba);
    if stream.u32_at(4) > 0xf {
        read_uint(stream);
    }
}

/// Line 679: register with the stream seam; when the stream's count
/// field at +4 is below 0x10, rebuild through the seam.
pub fn register_and_rebuild(obj: &Mem, stream: &Mem, register: &dyn Fn(&Mem, &Mem), rebuild: &dyn Fn(&Mem)) {
    register(obj, stream);
    if stream.u32_at(4) < 0x10 {
        rebuild(obj);
    }
}

/// Line 680: register streamables, then visit each non-null entry
/// through the seam; returns 1 on success, 0 on register failure.
pub fn register_streamables_with_entries(
    obj: &Mem,
    stream: &mut Mem,
    entries: &[usize],
    register: &dyn Fn(&Mem, &mut Mem) -> bool,
    visit: &dyn Fn(usize, &mut Mem),
) -> u8 {
    if !register(obj, stream) {
        return 0;
    }
    let count = obj.u16_at(0xd6) as usize;
    let mut i = 0usize;
    while i < count {
        let entry = entries[i];
        if entry != 0 {
            visit(entry, stream);
        }
        i += 1;
    }
    1
}

/// Line 681: save a switch node: base seam, save the flags ushort, save
/// the child count as a uint, then a link id per child.
pub fn save_switch_node(
    obj: &Mem,
    stream: &mut Mem,
    children: &[usize],
    base: &dyn Fn(&Mem, &mut Mem),
    save_short: &dyn Fn(&mut Mem, u16),
    save_uint: &dyn Fn(&mut Mem, u32),
    save_link: &dyn Fn(&mut Mem, usize),
) {
    base(obj, stream);
    save_short(stream, obj.u16_at(0));
    let count = children.len() as u32;
    save_uint(stream, count);
    for &child in children {
        save_link(stream, child);
    }
}

/// Line 689: add an animation; returns the seam's index.
pub fn add_animation(list: &mut Vec<usize>, anim: usize, add: &dyn Fn(&mut Vec<usize>, usize) -> u32) -> u32 {
    add(list, anim)
}

/// Line 690: return the entry at the index.
pub fn get_entry_at(entries: &[i32], index: usize) -> i32 {
    entries[index]
}

/// Line 691: create an object with a value through the seams.
pub fn create_object_with_value(obj: &Mem, value: i32, alloc: &dyn Fn() -> usize, init: &dyn Fn(&Mem, usize, i32)) -> usize {
    let object = alloc();
    init(obj, object, value);
    object
}

/// Line 692: copy extra data: base seam into the destination, then the
/// destination member's copy seam.
pub fn copy_extra_data(obj: &Mem, dest: usize, cloning: usize, base: &dyn Fn(&Mem, usize, usize), member_copy: &dyn Fn(usize, &Mem)) {
    base(obj, dest, cloning);
    member_copy(dest, obj);
}

/// Line 694: load keys: base seam, read the count, read that many keys,
/// then build the member array with (count, 1).
pub fn load_keys(
    obj: &Mem,
    target: usize,
    base: &dyn Fn(&Mem, usize),
    read_count: &dyn Fn(usize) -> i32,
    read_one: &dyn Fn(usize),
    build: &dyn Fn(&Mem, usize, i32, bool),
) {
    base(obj, target);
    let n = read_count(target);
    let mut i = 0;
    while i < n {
        read_one(target);
        i += 1;
    }
    build(obj, 0x0c, n, true);
}

/// Line 695: link object, then fill each slot from the stream seam;
/// the count comes from the field at +0x14.
pub fn link_and_fill_slots(obj: &Mem, stream: &mut Mem, slots: &mut [usize], link: &dyn Fn(&Mem, &mut Mem), resolve: &dyn Fn(&mut Mem) -> usize) {
    link(obj, stream);
    let count = obj.i32_at(0x14) as usize;
    let mut i = 0usize;
    while i < count {
        slots[i] = resolve(stream);
        i += 1;
    }
}

/// Line 696: save items: base seam, write the count, then a link id per
/// item (the iteration re-reads the count as in the trace).
pub fn save_items(
    obj: &Mem,
    stream: &mut Mem,
    items: &[usize],
    base: &dyn Fn(&Mem, &mut Mem),
    save_uint: &dyn Fn(&mut Mem, u32),
    save_link: &dyn Fn(&mut Mem, usize),
) {
    base(obj, stream);
    let count = items.len() as u32;
    save_uint(stream, count);
    let mut i = 0usize;
    while i < items.len() {
        save_link(stream, items[i]);
        i += 1;
    }
}

/// Line 698: copy the item array: resize the other's array through the
/// seam with (count, 1), then copy element by element.
pub fn copy_item_array(src: &[i32], dst: &mut Vec<i32>, resize: &dyn Fn(&mut Vec<i32>, usize, bool)) {
    resize(dst, src.len(), true);
    for i in 0..src.len() {
        dst[i] = src[i];
    }
}

/// Line 701: clone an owner object: allocate, forward, post-init seam,
/// return the clone.
pub fn clone_owner(obj: &Mem, context: usize, alloc: &dyn Fn() -> usize, forward: &dyn Fn(&Mem, usize, usize), post_init: &dyn Fn(usize)) -> usize {
    let clone = alloc();
    forward(obj, clone, context);
    post_init(clone);
    clone
}

/// Line 702: forward to the base copy seam.
pub fn forward_to_base_copy(obj: &Mem, node: usize, arg: usize, copy_member: &dyn Fn(&Mem, usize, usize)) {
    copy_member(obj, node, arg);
}

/// Line 703: concatenate prefix and suffix into a freshly allocated
/// buffer sized prefix + suffix + 1 through the seams.
pub fn concat_prefix_and_suffix(
    prefix: Option<&[u8]>,
    suffix: &[u8],
    alloc: &dyn Fn(usize) -> Vec<u8>,
    copy_prefix: &dyn Fn(&mut [u8], usize, &[u8]),
    append_tail: &dyn Fn(&mut [u8], usize, &[u8]),
) -> Vec<u8> {
    let prefix_len = prefix.map(|p| p.len()).unwrap_or(0);
    let total = prefix_len + suffix.len() + 1;
    let mut buf = alloc(total);
    if let Some(p) = prefix {
        copy_prefix(&mut buf, total, p);
    }
    append_tail(&mut buf, total, suffix);
    buf
}

/// Line 708: forward the reset-entry call to the target seam.
pub fn reset_entry_forward(target: usize, us_value: u16, reset: &dyn Fn(usize, u16)) {
    reset(target, us_value);
}

/// Line 710: create morph data through the seams.
pub fn create_morph_data(arg: i32, alloc: &dyn Fn() -> usize, init: &dyn Fn(usize, i32)) -> usize {
    let m = alloc();
    init(m, arg);
    m
}

/// Line 711: copy member data forward.
pub fn copy_member_forward_b(obj: &Mem, dest: usize, proc_: usize, copy_member: &dyn Fn(&Mem, usize, usize)) {
    copy_member(obj, dest, proc_);
}

/// Line 713: load: base seam, then the field-read seam (twin of line
/// 485 on a second class shape).
pub fn load_two_stage_b(obj: &Mem, stream: &mut Mem, base_load: &dyn Fn(&Mem, &mut Mem), read_field: &dyn Fn(&Mem, &mut Mem)) {
    base_load(obj, stream);
    read_field(obj, stream);
}

/// Line 715: forward the integer to the base seam (twin of line 487).
pub fn forward_int_b(obj: &Mem, param: i32, base: &dyn Fn(&Mem, i32)) {
    base(obj, param);
}

/// Line 716: load: base seam, then the animation-callback seam at
/// +0x18 (twin of line 488).
pub fn load_with_field_callback_b(obj: &Mem, stream: &mut Mem, base: &dyn Fn(&Mem, &mut Mem), callback: &dyn Fn(&Mem, &mut Mem, usize)) {
    base(obj, stream);
    callback(obj, stream, 0x18);
}
