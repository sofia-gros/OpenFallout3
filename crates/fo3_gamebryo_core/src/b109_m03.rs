//! Drafts for ledger-G347 lines 524-594 (canon staging block 00c40000).
//! Unmodelled callees are named seam parameters throughout.

use crate::b109_prelude::Mem;

/// Line 524: cached-reference update.
pub fn update_cached_ref(
    cached: &mut usize,
    key: &mut u32,
    ui_key: u32,
    a2: u32,
    create: &dyn Fn(u32) -> usize,
    transform: &dyn Fn(usize, u32) -> usize,
    destroy: &dyn Fn(usize),
    copy_range: &dyn Fn(usize, usize, u32),
) {
    if *cached != 0 {
        if a2 == *key {
            *cached = transform(*cached, ui_key);
        } else {
            let tmp = create(ui_key);
            copy_range(tmp, *cached, a2);
            destroy(*cached);
            *cached = 0;
            *cached = tmp;
        }
    } else {
        *cached = create(ui_key);
        *key = ui_key;
    }
}

/// Line 525: filtered cached-object update (twin of line 524 with the
/// filter value stored from `a` in the empty branch).
pub fn update_filtered_ref(
    p: &mut usize,
    filter: &mut u32,
    a: u32,
    b: u32,
    create: &dyn Fn(u32) -> usize,
    transform: &dyn Fn(usize, u32) -> usize,
    destroy: &dyn Fn(usize),
    combine: &dyn Fn(usize, usize, u32),
) {
    if *p != 0 {
        if b == *filter {
            *p = transform(*p, a);
        } else {
            let got = create(a);
            combine(got, *p, b);
            destroy(*p);
            *p = 0;
            *p = got;
        }
    } else {
        *p = create(a);
        *filter = a;
    }
}

/// Line 526: set the array capacity: reset the three fields, raise the
/// capacity to `b` when larger, allocate through the seam, and stage the
/// element count.
pub fn set_array_capacity(obj: &mut Mem, data: &mut Vec<u8>, ui_capacity: u32, b: u32, alloc: &dyn Fn(u32) -> Vec<u8>) {
    obj.set_ptr(0, 0);
    obj.set_u32(8, 0);
    obj.set_u32(0x10, 0);
    let mut cap = ui_capacity;
    if b > cap {
        cap = b;
    }
    if cap > 0 {
        *data = alloc(cap);
        obj.set_ptr(0, 1);
        obj.set_u32(0x10, cap);
        if b > 0 {
            obj.set_u32(8, b);
        }
    }
}

/// Line 527: copy 100-byte records, forwards when the destination lies
/// before the source, backwards when after. `rel` < 0 means dst < src.
pub fn copy_records_directional(dst: &mut [u8], src: &[u8], count: i32, rel: i32, copy_record: &dyn Fn(&mut [u8], &[u8])) {
    if count <= 0 {
        return;
    }
    if rel < 0 {
        let mut i = 0i32;
        while i < count {
            let at = (i * 100) as usize;
            copy_record(&mut dst[at..at + 100], &src[at..at + 100]);
            i += 1;
        }
    } else if rel > 0 {
        let mut i = count - 1;
        while i >= 0 {
            let at = (i * 100) as usize;
            copy_record(&mut dst[at..at + 100], &src[at..at + 100]);
            i -= 1;
        }
    }
}

/// Line 528: process plane entries. A zero mask passes at once; each set
/// bit is classified: 2 breaks (fail), 1 clears the bit; completing all
/// six bits passes.
pub fn process_entries(entries: &mut Mem, classify: &dyn Fn(&Mem, usize) -> i32) -> bool {
    if entries.u32_at(0x60) == 0 {
        return true;
    }
    let mut i = 0usize;
    let mut broke = false;
    while i < 6 {
        if entries.u32_at(0x60) & (1u32 << i) != 0 {
            let code = classify(entries, i);
            if code == 2 {
                broke = true;
                break;
            }
            if code == 1 {
                let m = entries.u32_at(0x60) & !(1u32 << i);
                entries.set_u32(0x60, m);
            }
        }
        i += 1;
    }
    if !broke && i == 6 {
        return true;
    }
    false
}

/// Line 529: twin of line 528 with inverted outcomes: a zero mask fails,
/// a non-1 classification breaks (pass), completing the loop fails.
pub fn process_planes_inverted(planes: &mut Mem, mask_off: usize, classify: &dyn Fn(&Mem, usize) -> i32) -> bool {
    if planes.u32_at(mask_off) == 0 {
        return false;
    }
    let mut i = 0usize;
    let mut broke = false;
    while i < 6 {
        if planes.u32_at(mask_off) & (1u32 << i) != 0 {
            let result = classify(planes, i);
            if result != 1 {
                broke = true;
                break;
            }
            let m = planes.u32_at(mask_off) & !(1u32 << i);
            planes.set_u32(mask_off, m);
        }
        i += 1;
    }
    if !broke && i == 6 {
        return false;
    }
    true
}

/// Line 530: install the vtable seam value, then release the buffer.
pub fn destroy_with_release(obj: &mut Mem, vtable: usize, release: &dyn Fn(&mut Mem, u8)) {
    obj.set_ptr(0, vtable);
    release(obj, 1);
}

/// Line 539: release the buffer: destroy each element through the seam
/// when the flag byte is set, then clear pointer, keys and count.
pub fn release_buffer(obj: &mut Mem, a: u8, destroy_elem: &dyn Fn(usize)) {
    let p = obj.ptr_at(0);
    if p != 0 {
        let count = obj.i32_at(0x10);
        let mut i = 0;
        while i < count {
            if a != 0 {
                destroy_elem(p);
            }
            i += 1;
        }
        obj.set_ptr(0, 0);
    }
    obj.set_ptr(0, 0);
    obj.set_ptr(8, 0);
    obj.set_i32(0x10, 0);
}

/// Line 540: forward to the copy-state seam.
pub fn forward_copy_state(obj: &Mem, a: i32, b: i32, copy_state: &dyn Fn(&Mem, i32, i32)) {
    copy_state(obj, a, b);
}

/// Line 541: describe into the array, then append the interned global.
pub fn describe_and_append_global(
    obj: &Mem,
    array: &mut Mem,
    global: usize,
    describe: &dyn Fn(&Mem, &mut Mem),
    intern: &dyn Fn(usize) -> u32,
    add_first_empty: &dyn Fn(&mut Mem, u32),
) {
    describe(obj, array);
    let x = intern(global);
    add_first_empty(array, x);
}

/// Line 542: forward to the load-binary seam (line 456's body).
pub fn forward_load_binary(obj: &Mem, a: i32, load: &dyn Fn(&Mem, i32)) {
    load(obj, a);
}

/// Line 543: forward to the base save seam.
pub fn forward_save(obj: &Mem, a: i32, save: &dyn Fn(&Mem, i32)) {
    save(obj, a);
}

/// Line 544: return 0 when the register seam (line 458) fails, else 1.
pub fn forward_register_byte(obj: &Mem, a: i32, register: &dyn Fn(&Mem, i32) -> bool) -> i8 {
    if !register(obj, a) {
        return 0;
    }
    1
}

/// Line 545: forward to the save-fields seam (line 459).
pub fn forward_save_fields(obj: &Mem, a: i32, save: &dyn Fn(&Mem, i32)) {
    save(obj, a);
}

/// Line 546: return the equality seam's result (line 460's body, held
/// there; this row is its forwarding twin).
pub fn forward_equality(obj: &Mem, a: u32, eq: &dyn Fn(&Mem, u32) -> i8) -> i8 {
    eq(obj, a)
}

/// Line 548: forward to the copy-state seam.
pub fn forward_copy_state_b(obj: &Mem, a: i32, b: i32, copy_state: &dyn Fn(&Mem, i32, i32)) {
    copy_state(obj, a, b);
}

/// Line 549: describe into the array, then append the interned global
/// (twin of line 541 with a different global).
pub fn describe_and_append_global_b(
    obj: &Mem,
    array: &mut Mem,
    global: usize,
    describe: &dyn Fn(&Mem, &mut Mem),
    intern: &dyn Fn(usize) -> u32,
    add_first_empty: &dyn Fn(&mut Mem, u32),
) {
    describe(obj, array);
    let x = intern(global);
    add_first_empty(array, x);
}

/// Line 550: forward to the load-binary seam through a cast.
pub fn forward_load_binary_cast(obj: &Mem, a: i32, load: &dyn Fn(&Mem, i32)) {
    load(obj, a);
}

/// Line 552: byte-returning register forward (twin of line 544).
pub fn forward_register_byte_b(obj: &Mem, a: i32, register: &dyn Fn(&Mem, i32) -> bool) -> u8 {
    if !register(obj, a) {
        return 0;
    }
    1
}

/// Line 553: forward to the save-fields seam.
pub fn forward_save_fields_b(obj: &Mem, a: i32, save: &dyn Fn(&Mem, i32)) {
    save(obj, a);
}

/// Line 554: return the equality seam's result as a byte.
pub fn forward_equality_byte(obj: &Mem, a: u32, eq: &dyn Fn(&Mem, u32) -> u8) -> u8 {
    eq(obj, a)
}

/// Line 556: forward both arguments to the copy-state seam.
pub fn forward_copy_state_c(obj: &Mem, a1: i32, a2: i32, copy_state: &dyn Fn(&Mem, i32, i32)) {
    copy_state(obj, a1, a2);
}

/// Line 557: describe, intern the global pointer value, append.
pub fn add_value_to_array(
    obj: &Mem,
    array: &mut Mem,
    global: usize,
    describe: &dyn Fn(&Mem, &mut Mem),
    intern: &dyn Fn(usize) -> u32,
    add_first_empty: &dyn Fn(&mut Mem, u32),
) {
    describe(obj, array);
    let p = intern(global);
    add_first_empty(array, p);
}

/// Line 558: forward to the load-binary seam.
pub fn forward_load_binary_b(obj: &Mem, ai_value: i32, load: &dyn Fn(&Mem, i32)) {
    load(obj, ai_value);
}

/// Line 559: forward to the base save seam.
pub fn forward_save_b(obj: &Mem, ai_value: i32, save: &dyn Fn(&Mem, i32)) {
    save(obj, ai_value);
}

/// Line 560: non-zero check through the register seam.
pub fn is_non_zero(obj: &Mem, ai_value: i32, register: &dyn Fn(&Mem, i32) -> bool) -> i8 {
    if !register(obj, ai_value) {
        return 0;
    }
    1
}

/// Line 561: forward to the save-fields seam through a cast.
pub fn forward_save_fields_cast(obj: &Mem, a1: i32, save: &dyn Fn(&Mem, i32)) {
    save(obj, a1);
}

/// Line 562: return the equality seam's result through a cast.
pub fn forward_equality_cast(obj: &Mem, a1: i32, eq: &dyn Fn(&Mem, i32) -> i8) -> i8 {
    eq(obj, a1)
}

/// Line 564: call the base seam only when flag bit 0 at +0x30 is clear.
pub fn call_base_if_flag_clear(obj: &Mem, a: i32, b: i32, base: &dyn Fn(i32, i32)) {
    if obj.u32_at(0x30) & 1 == 0 {
        base(a, b);
    }
}

/// Line 565: call the base seam only when the flags bit 0 is clear.
pub fn call_base_if_flag_clear_b(obj: &Mem, a: i32, b: i32, base: &dyn Fn(i32, i32)) {
    if obj.u32_at(0) & 1 == 0 {
        base(a, b);
    }
}

/// Line 567: owner/node lookup with fallback. Null owner or null head
/// pointer returns 0; a found node's delegate result wins when non-zero;
/// otherwise the fallback seam runs when requested.
pub fn lookup_with_fallback(
    owner: usize,
    head: usize,
    fallback: u8,
    find_node: &dyn Fn(usize) -> usize,
    field78: &dyn Fn(usize) -> usize,
    delegate: &dyn Fn(usize, usize) -> i32,
    fallback_call: &dyn Fn(usize, usize) -> i32,
) -> i32 {
    if owner == 0 || head == 0 {
        return 0;
    }
    let node = find_node(owner);
    if node != 0 {
        let obj = field78(node);
        let r = delegate(obj, head);
        if r != 0 {
            return r;
        }
    }
    if fallback != 0 {
        return fallback_call(owner, head);
    }
    0
}

/// Node for line 568.
pub struct FlagNode {
    pub flags: u32,
    pub children: Vec<FlagNode>,
}

/// Line 568: set flags 2 and 4, clear flag 0x10, then recurse into each
/// child of the resolved node list.
pub fn set_node_flags_recursive(node: &mut FlagNode) {
    if true {
        node.flags |= 2;
    } else {
        node.flags &= !2;
    }
    if true {
        node.flags |= 4;
    } else {
        node.flags &= !4;
    }
    if false {
        node.flags |= 0x10;
    } else {
        node.flags &= !0x10;
    }
    for child in node.children.iter_mut() {
        set_node_flags_recursive(child);
    }
}

/// Line 570: when the area seam reaches the threshold, reverse the child
/// elements; the follow-up seam always runs.
pub fn maybe_reverse_children(obj: &Mem, threshold: f32, area: &dyn Fn(&Mem) -> f32, reverse: &dyn Fn(&Mem), follow_up: &dyn Fn(&Mem)) {
    if area(obj) >= threshold {
        reverse(obj);
    }
    follow_up(obj);
}

/// Item for line 571.
#[derive(Clone, Copy)]
pub struct ZeroableItem {
    pub fc: f32,
    pub other: i32,
}

/// Line 571: zero the float field of every item, staging each through a
/// local copy as the trace does.
pub fn zero_item_fields(items: &mut [ZeroableItem]) {
    for i in 0..items.len() {
        let mut tmp = items[i];
        tmp.fc = 0.0;
        items[i] = tmp;
    }
}

/// Line 572: polygon area by the shoelace sum; the second product goes
/// through f64 as in the trace.
pub fn polygon_area(pts: &[[f32; 2]]) -> f32 {
    let n = pts.len();
    if n == 0 {
        return 0.0;
    }
    let mut area = 0.0f32;
    for i in 0..n {
        let j = (i + 1) % n;
        area += pts[i][0] * pts[j][1];
        area -= (pts[i][1] as f64 * pts[j][0] as f64) as f32;
    }
    area * 0.5
}

/// Line 573: point side test. The unused components are accepted and
/// ignored exactly as the signature shows.
pub fn get_point_side(x1: f32, y1: f32, _u1: f32, x2: f32, y2: f32, _u2: f32, x3: f32, y3: f32, _u3: f32) -> i32 {
    let r = (x1 - x2) * (y3 - y1) - (y1 - y2) * (x3 - x1);
    if r < 0.0 {
        1
    } else if r > 0.0 {
        -1
    } else {
        0
    }
}

/// Line 574: key validity. Partial draft: the word-list membership and
/// the geometric helper are seams.
pub fn is_key_valid(
    words: &[i32],
    table: &[[f32; 2]],
    key: i32,
    exclude_a: i32,
    exclude_b: i32,
    contains: &dyn Fn(&[i32], u16) -> bool,
    helper: &dyn Fn(f32, f32, i32, i32, i32) -> bool,
) -> bool {
    if words.is_empty() {
        return true;
    }
    if !contains(words, key as u16) {
        for &w in words {
            if w == exclude_a || w == exclude_b {
                continue;
            }
            let pos = table[w as usize];
            if helper(pos[0], pos[1], exclude_a, key, exclude_b) {
                return false;
            }
        }
        return true;
    }
    false
}

/// Line 575: point-in-triangle via the trace's three cross products
/// (all computed in f64 from the table points A, B, C).
pub fn point_in_triangle(pts: &[[f32; 2]], x: f32, y: f32, a: usize, b: usize, c: usize) -> bool {
    let pa = pts[a];
    let pb = pts[b];
    let pc = pts[c];
    let eb = pc[0] as f64 - pb[0] as f64;
    let aa = pc[1] as f64 - pb[1] as f64;
    let cf = pa[0] as f64 - pc[0] as f64;
    let e = pa[1] as f64 - pc[1] as f64;
    let h = pb[0] as f64 - pa[0] as f64;
    let k = pb[1] as f64 - pa[1] as f64;
    let p = x as f64 - pa[0] as f64;
    let f = y as f64 - pa[1] as f64;
    let ba = x as f64 - pb[0] as f64;
    let bb = y as f64 - pb[1] as f64;
    let q = x as f64 - pc[0] as f64;
    let cc = y as f64 - pc[1] as f64;
    let l = eb * bb - aa * ba;
    let i = h * f - k * p;
    let s = cf * cc - e * q;
    l <= 0.0 && s <= 0.0 && i <= 0.0
}

/// Line 576: true when any stored triple contains the point, tested
/// through the line-575 seam.
pub fn contains_matching_triple(values: &[i32], count: i32, x: i32, y: i32, test: &dyn Fn(i32, i32, i32, i32, i32) -> bool) -> bool {
    let mut i = 0i32;
    while i < count {
        let v0 = values[(i * 3) as usize];
        let v1 = values[(i * 3 + 1) as usize];
        let v2 = values[(i * 3 + 2) as usize];
        if test(x, y, v0, v1, v2) {
            return true;
        }
        i += 1;
    }
    false
}

/// Line 579: one-shot guard on the global flag word: already set ->
/// false; otherwise set it, fire the seam with 2, return true.
pub fn acquire_global_guard(globals: &mut Mem, obj: &Mem, fire: &dyn Fn(&Mem, i32)) -> bool {
    if globals.i32_at(0) != 0 {
        return false;
    }
    globals.set_i32(0, 1);
    fire(obj, 2);
    true
}

/// Line 580: release the global guard: when set, clear it and fire the
/// seam with 1.
pub fn release_global_guard(globals: &mut Mem, obj: &Mem, fire: &dyn Fn(&Mem, i32)) {
    if globals.i32_at(0) != 0 {
        globals.set_i32(0, 0);
        fire(obj, 1);
    }
}

/// Line 581: dispatch with the flag normalised to 0/1 and code 4; the
/// call succeeds exactly when the seam returns 0.
pub fn dispatch_flagged(obj: &Mem, a1: i32, flag: bool, execute: &dyn Fn(&Mem, i32, i32, i32) -> i32) -> bool {
    let f = if flag { 1 } else { 0 };
    let r = execute(obj, a1, 4, f);
    r == 0
}

/// Line 582: twin of line 581 on a second owner shape.
pub fn dispatch_flagged_b(obj: &Mem, code: i32, enabled: bool, execute: &dyn Fn(&Mem, i32, i32, i32) -> i32) -> bool {
    let f = if enabled { 1 } else { 0 };
    let r = execute(obj, code, 4, f);
    if r == 0 {
        return true;
    }
    false
}

/// Line 583: push the current type onto the array at +0x94 and install
/// the new type.
pub fn push_type(obj: &mut Mem, arr: &mut [i32], count: &mut usize, new_type: i32) {
    let saved = obj.i32_at(0);
    arr[*count] = saved;
    *count += 1;
    obj.set_i32(0, new_type);
}

/// Line 584: pop: decrement the count at +0xbc, then load the stored
/// type from the array at +0x94 into the current field at +0x90.
pub fn pop_type(obj: &mut Mem) {
    let n = obj.i32_at(0xbc) - 1;
    obj.set_i32(0xbc, n);
    let item = obj.i32_at(0x94 + (n as usize) * 4);
    obj.set_i32(0x90, item);
}

/// Line 586: add an emitter to the entry for the index, or warn through
/// the seam when the entry is missing.
pub fn add_emitter_to_entry(
    obj: &Mem,
    index: i32,
    emitter: &Mem,
    get_entry: &dyn Fn(&Mem, i32) -> usize,
    add: &dyn Fn(usize, &Mem),
    warn: &dyn Fn(usize, i32),
) {
    let p = get_entry(obj, index);
    if p != 0 {
        add(p, emitter);
    } else {
        let s = emitter.ptr_at(8);
        warn(s, index);
    }
}

/// Line 587: process the entry for the index, or report through the
/// seam when it is missing.
pub fn process_entry_or_report(obj: &Mem, a: i32, get_entry: &dyn Fn(&Mem, i32) -> usize, process: &dyn Fn(usize), report: &dyn Fn(i32)) {
    let p = get_entry(obj, a);
    if p != 0 {
        process(p);
    } else {
        report(a);
    }
}

/// Line 588: forward a zero call to the holder seam.
pub fn forward_holder_zero(holder: usize, call: &dyn Fn(usize, i32)) {
    call(holder, 0);
}

/// Line 589: forward a zero call to the target seam.
pub fn forward_target_zero(target: usize, call: &dyn Fn(usize, i32)) {
    call(target, 0);
}

/// Line 590: linear search for the key in the item list.
pub fn find_item_index(items: &[i32], key: i32) -> i32 {
    let n = items.len() as i32;
    let mut i = 0i32;
    while i < n {
        if items[i as usize] == key {
            return i;
        }
        i += 1;
    }
    -1
}

/// Line 591: entry value lookup through the index table; out-of-range
/// indices and -1 entries yield 0.
pub fn get_entry_value(obj: &Mem, index: i32, index_table: &[i32], entries: &[i32]) -> i32 {
    let mut r = 0i32;
    if (index as u32) < obj.u32_at(0xb0) {
        let v = index_table[index as usize];
        if v != -1 {
            r = entries[v as usize];
        }
    }
    r
}

/// Line 592: gated check: null object fails; the RTTI seam must match
/// the sentinel before the deeper check seam runs.
pub fn gated_check(obj: usize, sentinel: usize, rtti_of: &dyn Fn(usize) -> usize, check: &dyn Fn(usize, usize) -> bool) -> bool {
    let mut result = false;
    if obj != 0 {
        let gate = rtti_of(obj) == sentinel;
        if gate {
            result = check(obj, obj);
        }
    }
    result
}

/// Modifier record for line 593.
pub struct ModTarget {
    pub rtti: usize,
    pub target: i32,
}

/// Scene node for line 593.
pub struct SceneNode593 {
    pub is_psys: bool,
    pub rtti: usize,
    pub flag: bool,
    pub name: usize,
    pub modifiers: Vec<ModTarget>,
    pub children: Vec<SceneNode593>,
}

/// Line 593: set the particle-system target. Master systems scan their
/// modifier list for an emitter; scene nodes recurse into children and
/// propagate failure.
pub fn set_particle_system_target(
    node: &mut SceneNode593,
    target: i32,
    master_rtti: usize,
    emitter_rtti: usize,
    warn: &dyn Fn(usize),
) -> bool {
    if node.is_psys {
        if node.rtti == master_rtti {
            node.flag = true;
            let mut idx = 0usize;
            while idx < node.modifiers.len() {
                if node.modifiers[idx].rtti == emitter_rtti {
                    node.modifiers[idx].target = target;
                    return true;
                }
                idx += 1;
            }
            warn(node.name);
            return false;
        }
    }
    for child in node.children.iter_mut() {
        if !set_particle_system_target(child, target, master_rtti, emitter_rtti, warn) {
            return false;
        }
    }
    true
}

/// Line 594: create and initialise an object when the gate seam passes.
pub fn create_and_init_object(
    a: usize,
    gate: &dyn Fn(usize, usize) -> bool,
    alloc: &dyn Fn() -> usize,
    set_target: &dyn Fn(usize, usize),
    init: &dyn Fn(usize, usize, i32),
    finish: &dyn Fn(usize),
) -> usize {
    let mut result = 0usize;
    if gate(a, 0) {
        result = alloc();
        set_target(a, result);
        init(result, a, 1);
        finish(result);
    }
    result
}
