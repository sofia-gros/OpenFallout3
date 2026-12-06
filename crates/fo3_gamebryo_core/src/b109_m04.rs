//! Drafts for ledger-G347 lines 595-668 (canon staging block 00c40000),
//! including the HELD row 648 drafted under the trivial-setter precedent.
//! Unmodelled callees are named seam parameters throughout.

use crate::b109_prelude::Mem;
use crate::b109_m01::IniSetting;

/// Line 595: create a copy through the seams and return it.
pub fn create_copy_with_value(alloc: &dyn Fn() -> usize, copy_to: &dyn Fn(usize, usize), source: usize) -> usize {
    let copy = alloc();
    copy_to(copy, source);
    copy
}

/// Line 596: copy forward to the member-data seam.
pub fn copy_member_forward(node: usize, b: usize, copy_member: &dyn Fn(usize, usize)) {
    copy_member(node, b);
}

/// Line 597: return the clone seam's result.
pub fn clone_shell(arg: usize, clone: &dyn Fn(usize) -> usize) -> usize {
    clone(arg)
}

/// Line 600: constructor tail: clear the byte at +4, the int at +8, set
/// the byte at +0xc to 1 and clear the int at +0x10; returns self.
pub fn ctor_string_record(obj: &mut Mem) {
    obj.set_u8(4, 0);
    obj.set_i32(8, 0);
    obj.set_u8(0x0c, 1);
    obj.set_i32(0x10, 0);
}

/// Line 601: forward (member at +0x18, member at +0x1c, 0) to the seam.
pub fn forward_member_call(obj: &Mem, call: &dyn Fn(usize, usize, i32)) {
    let a = obj.ptr_at(0x18);
    let b = obj.ptr_at(0x1c);
    call(a, b, 0);
}

/// Line 604: camera frustum update. Partial draft: the setting reads,
/// device metrics and tile application are seams; the branch structure
/// and the field writes follow the trace.
pub fn update_frustum(
    obj: &mut Mem,
    target: &mut Mem,
    fov: f32,
    flag: u8,
    has_target_arg: bool,
    arg4: u8,
    setting_value: &dyn Fn() -> f32,
    device_metrics: &dyn Fn() -> Option<(f32, f32)>,
    resolution: &dyn Fn() -> Option<(u32, u32)>,
    apply_tile: &dyn Fn(&mut Mem, [f32; 6]),
    update: &dyn Fn(&mut Mem),
    far_plane: &dyn Fn() -> f32,
    near_setting: &dyn Fn() -> f32,
) {
    if !has_target_arg {
        // target defaults to the member at +0xac: modelled by the caller
        // passing that target in.
        let _ = obj;
    }
    if !has_target_arg && flag == 0 && obj.f32_at(0xbc) == fov {
        if arg4 != 0 {
            let p = setting_value();
            let key = fov / p;
            target.set_f32(0x110, key);
        }
        return;
    }
    obj.set_f32(0xbc, fov);
    let half_fov = fov * FRUSTUM_SCALE_A * FRUSTUM_SCALE_B;
    let mut tile = [0.0f32; 6];
    tile[4] = far_plane();
    let near = near_setting();
    tile[5] = near;
    let ratio = tile[4] / near;
    target.set_f32(0xfc, ratio);
    let (mut start, mut len) = match device_metrics() {
        Some((a, b)) => (
            a * (target.f32_at(0x108) - target.f32_at(0x10c)),
            b * (target.f32_at(0x104) - target.f32_at(0x100)),
        ),
        None => (
            target.f32_at(0x108) - target.f32_at(0x10c),
            target.f32_at(0x104) - target.f32_at(0x100),
        ),
    };
    if let Some((w, h)) = resolution() {
        start = w as f32;
        len = h as f32;
    }
    let aspect = start / len;
    let size = if obj.u8_at(0xb8) != 0 && !has_target_arg {
        1.0
    } else {
        0.75 / (start / len)
    };
    let t = half_fov.tan();
    tile[0] = -t * size;
    tile[1] = t * size;
    tile[2] = -t * aspect * size;
    tile[3] = t * aspect * size;
    apply_tile(target, tile);
    update(target);
    if arg4 != 0 {
        let p = setting_value();
        let key = fov / p;
        target.set_f32(0x110, key);
    }
}

/// Frustum scale constants are read from the canon data segment in the
/// original; their values are not fixed by the trace, so they are seams
/// in spirit — exposed here as named constants to be bound at integration.
pub const FRUSTUM_SCALE_A: f32 = 0.0;
pub const FRUSTUM_SCALE_B: f32 = 0.0;

/// Node for line 607.
pub struct MaxNode {
    pub active: bool,
    pub children: Vec<MaxNode>,
}

/// Line 607: recursive maximum update over child nodes.
pub fn update_max_value(
    node: &MaxNode,
    max: &mut u32,
    query: &dyn Fn(&MaxNode, &mut u32) -> bool,
    insert: &dyn Fn(&MaxNode, u32),
) {
    let best = *max;
    for child in &node.children {
        if child.active {
            let mut local = best;
            update_max_value(child, &mut local, query, insert);
            if local > *max {
                *max = local;
            }
        }
    }
    let mut local2 = 0u32;
    if query(node, &mut local2) {
        if local2 > *max {
            *max = local2;
        }
    } else {
        insert(node, *max);
    }
}

/// Line 611: bind the owner, then attach the two member objects.
pub fn bind_and_attach(obj: &Mem, a1: i32, bind: &dyn Fn(&Mem, i32), attach: &dyn Fn(&Mem, usize, i32)) {
    bind(obj, a1);
    attach(obj, 0x0c, a1);
    attach(obj, 0x18, a1);
}

/// Line 612: link-object forward to the extra-data seam.
pub fn link_object_extra(obj: &Mem, stream: &mut Mem, link: &dyn Fn(&Mem, &mut Mem)) {
    link(obj, stream);
}

/// Line 613: return the negation of the check seam.
pub fn negated_check(arg: i32, check: &dyn Fn(i32) -> bool) -> i32 {
    (!check(arg)) as i32
}

/// Line 614: save-binary: base seam, then the two colour members at
/// +0xc and +0x18.
pub fn save_binary_colors(obj: &Mem, stream: &mut Mem, base: &dyn Fn(&Mem, &mut Mem), save_color: &dyn Fn(&Mem, &mut Mem, usize)) {
    base(obj, stream);
    save_color(obj, stream, 0x0c);
    save_color(obj, stream, 0x18);
}

/// Line 615: equality over two vec3 fields gated by the base seam.
pub fn equality_vec_fields(obj: &Mem, other: &Mem, base_eq: &dyn Fn(&Mem, &Mem) -> bool) -> bool {
    let mut result = base_eq(obj, other);
    if result {
        let eq1 = obj.f32_at(0x0c) == other.f32_at(0x0c)
            && obj.f32_at(0x10) == other.f32_at(0x10)
            && obj.f32_at(0x14) == other.f32_at(0x14);
        result = eq1;
        let eq2 = obj.f32_at(0x18) == other.f32_at(0x18)
            && obj.f32_at(0x1c) == other.f32_at(0x1c)
            && obj.f32_at(0x20) == other.f32_at(0x20);
        result = result && eq2;
    }
    result
}

/// Line 616: append the global string and the two sub-object strings.
pub fn append_sub_strings(
    obj: &Mem,
    arr: &mut Mem,
    global: usize,
    base: &dyn Fn(&Mem, &mut Mem),
    intern: &dyn Fn(usize) -> u32,
    append: &dyn Fn(&mut Mem, u32),
    sub_string: &dyn Fn(&Mem, usize, usize) -> u32,
    sub_a_arg: usize,
    sub_b_arg: usize,
) {
    base(obj, arr);
    let p = intern(global);
    append(arr, p);
    let r1 = sub_string(obj, 0, sub_a_arg);
    append(arr, r1);
    let r2 = sub_string(obj, 0x18, sub_b_arg);
    append(arr, r2);
}

/// Line 619: draw a box around the centre: only the y extent changes,
/// by plus/minus the size; all four size arguments repeat the size.
pub fn draw_centred_box(
    center: [f32; 3],
    size: f32,
    color: u32,
    draw_box: &dyn Fn([f32; 3], [f32; 3], f32, f32, f32, f32, u32, u32),
) {
    let mut min = center;
    min[1] -= size;
    let mut max = center;
    max[1] += size;
    draw_box(min, max, size, size, size, size, color, color);
}

/// Line 621: when the value is non-zero, insert it into the member set
/// at +8 through the seam.
pub fn insert_member_value(obj: &Mem, ai_value: i32, insert: &dyn Fn(&Mem, usize, &i32)) {
    if ai_value != 0 {
        insert(obj, 8, &ai_value);
    }
}

/// Line 622: pool insert: allocate a node from the pool at +0x14, store
/// the value into its +8 field, push it through the seam.
pub fn pool_insert(obj: &Mem, value: usize, alloc_node: &dyn Fn(&Mem) -> usize, set_field: &dyn Fn(usize, usize, usize), push: &dyn Fn(&Mem, usize)) {
    if value != 0 {
        let node = alloc_node(obj);
        set_field(node, 8, value);
        push(obj, node);
    }
}

/// Line 623: when the value is non-zero, process it through the member
/// at +0x14.
pub fn process_member_value(obj: &Mem, ai_value: i32, process: &dyn Fn(&Mem, usize, &i32)) {
    if ai_value != 0 {
        process(obj, 0x14, &ai_value);
    }
}

/// Line 624: return the ushort at +0x48, zero-extended.
pub fn get_ushort_field(obj: &Mem) -> u32 {
    obj.u16_at(0x48) as u32
}

/// Line 625: drain both object lists under the critical-section seams:
/// process each non-null element in order, then clear the list.
pub fn drain_object_lists(
    list_a: &mut Vec<usize>,
    list_b: &mut Vec<usize>,
    enter: &dyn Fn(),
    leave: &dyn Fn(),
    process_a: &dyn Fn(usize),
    process_b: &dyn Fn(usize),
) {
    enter();
    let snapshot_a: Vec<usize> = list_a.clone();
    for value in snapshot_a {
        if value != 0 {
            process_a(value);
        }
    }
    list_a.clear();
    let snapshot_b: Vec<usize> = list_b.clone();
    for value in snapshot_b {
        if value != 0 {
            process_b(value);
        }
    }
    list_b.clear();
    leave();
}

/// Line 627: remove a range: destroy `b` elements from the start, shift
/// the tail through the seam, shrink the count by `b`.
pub fn remove_range(
    data: &mut Vec<u32>,
    count: &mut u32,
    start: u32,
    b: u32,
    destroy_elem: &dyn Fn(u32),
    shift: &dyn Fn(&mut Vec<u32>, u32, u32, u32),
) {
    let a_limit = *count - start - b;
    let cnt = if a_limit < b { a_limit } else { b };
    let mut i = 0u32;
    while i < b {
        destroy_elem(data[(start + i) as usize]);
        i += 1;
    }
    shift(data, start, *count - cnt, cnt);
    *count -= b;
}

/// Line 628: initialise with parameters: base seam, vtable seam value,
/// the int at +0x5c and the ushort at +0x60; returns the self handle.
pub fn init_with_params(obj: &mut Mem, self_handle: usize, vtable: usize, arg: i32, value: i32, us_value: u16, base: &dyn Fn(&mut Mem, i32)) -> usize {
    base(obj, arg);
    obj.set_ptr(0, vtable);
    obj.set_i32(0x5c, value);
    obj.set_u16(0x60, us_value);
    self_handle
}

/// Line 631: clone shell: allocate, copy through the seam, return.
pub fn clone_emitter_ctlr(alloc: &dyn Fn() -> usize, copy: &dyn Fn(usize, usize), process: usize) -> usize {
    let clone = alloc();
    copy(clone, process);
    clone
}

/// Line 632: copy member data, then the ushort at +0x60.
pub fn copy_member_and_short(obj: &Mem, target: &mut Mem, arg: usize, copy_member: &dyn Fn(&Mem, &mut Mem, usize)) {
    copy_member(obj, target, arg);
    let v = obj.u16_at(0x60);
    target.set_u16(0x60, v);
}

/// Line 633: post-load fixup through the cloning-context seam: two
/// lookups, the second result stored into the first object's +0x5c.
pub fn fixup_clone_refs(
    obj: &Mem,
    ctx: usize,
    base: &dyn Fn(&Mem, usize),
    lookup: &dyn Fn(usize, usize, &mut usize) -> bool,
    store: &dyn Fn(usize, usize, usize),
) {
    base(obj, ctx);
    let mut value = 0usize;
    let _ = lookup(ctx, obj.ptr_at(0), &mut value);
    let found = value;
    let mut value2 = 0usize;
    let _ = lookup(ctx, obj.ptr_at(0x5c), &mut value2);
    store(found, 0x5c, value2);
}

/// Line 635: load-binary: base seam, read the ushort at +0x60 (clamped
/// to at least 1), then store the deserialised object at +0x5c.
pub fn load_binary_ctlr(
    obj: &mut Mem,
    stream: &mut Mem,
    base: &dyn Fn(&mut Mem, &mut Mem),
    read_short: &dyn Fn(&mut Mem, &mut Mem, usize),
    deserialize: &dyn Fn(&mut Mem) -> usize,
) {
    base(obj, stream);
    read_short(stream, obj, 0x60);
    if obj.u16_at(0x60) < 1 {
        obj.set_u16(0x60, 1);
    }
    let o = deserialize(stream);
    obj.set_ptr(0x5c, o);
}

/// Line 636: link-object forward.
pub fn link_object_ctlr(obj: &Mem, stream: &mut Mem, link: &dyn Fn(&Mem, &mut Mem)) {
    link(obj, stream);
}

/// Line 637: return 0 when the register seam fails, else 1.
pub fn register_emitter_streamables(obj: &Mem, stream: &mut Mem, register: &dyn Fn(&Mem, &mut Mem) -> bool) -> i8 {
    if !register(obj, stream) {
        return 0;
    }
    1
}

/// Line 640: append the master-system strings: base seam, interned
/// global, the named value for +0x5c, the named slot for +0x60.
pub fn append_master_strings(
    obj: &Mem,
    arr: &mut Mem,
    global: usize,
    base: &dyn Fn(&Mem, &mut Mem),
    intern: &dyn Fn(usize) -> u32,
    add: &dyn Fn(&mut Mem, u32),
    named_value: &dyn Fn(&str, i32) -> u32,
    named_slot: &dyn Fn(&str, u16) -> u32,
) {
    base(obj, arr);
    let full = intern(global);
    add(arr, full);
    let named = named_value("Master Particle System", obj.i32_at(0x5c));
    add(arr, named);
    let slot = named_slot("Max Full Emitters", obj.u16_at(0x60));
    add(arr, slot);
}

/// Line 642: pop the front list node: the head at +0xc0 advances to the
/// node's next handle; the node's value at +8 is returned; an emptied
/// list restores the head from +0xac.
pub fn pop_front_node(obj: &mut Mem, arena: &mut [Mem]) -> i32 {
    let head = obj.ptr_at(0xc0);
    let node = &arena[head];
    let next = node.ptr_at(0);
    let result = node.i32_at(8);
    obj.set_ptr(0xc0, next);
    if obj.ptr_at(0xc0) == 0 {
        let v = obj.ptr_at(0xac);
        obj.set_ptr(0xc0, v);
    }
    result
}

/// Line 645: constructor: vtable seam value and the four ints at
/// +0xc4..+0xd0.
pub fn ctor_bounds(obj: &mut Mem, vtable: usize, a: i32, b: i32, c: i32, d: i32) {
    obj.set_ptr(0, vtable);
    obj.set_i32(0xc4, a);
    obj.set_i32(0xc8, b);
    obj.set_i32(0xcc, c);
    obj.set_i32(0xd0, d);
}

/// Geometry parameters for line 646's base constructor seam.
pub struct ShapeParams {
    pub vertices: u16,
    pub triangles: u16,
    pub texture_sets: u16,
    pub flags: i32,
}

/// Line 646: constructor with base: base seam first, then the vtable
/// seam value and the four bounds ints.
pub fn ctor_shape_with_bounds(obj: &mut Mem, vtable: usize, params: &ShapeParams, a: i32, b: i32, c: i32, d: i32, base_ctor: &dyn Fn(&mut Mem, &ShapeParams)) {
    base_ctor(obj, params);
    obj.set_ptr(0, vtable);
    obj.set_i32(0xc4, a);
    obj.set_i32(0xc8, b);
    obj.set_i32(0xcc, c);
    obj.set_i32(0xd0, d);
}

/// Line 648 (HELD, drafted under the trivial-setter precedent: four
/// plain field stores, no callees): store the four bounds ints.
pub fn set_bounds_fields(obj: &mut Mem, a: i32, b: i32, c: i32, d: i32) {
    obj.set_i32(0xc4, a);
    obj.set_i32(0xc8, b);
    obj.set_i32(0xcc, c);
    obj.set_i32(0xd0, d);
}

/// Line 649: create an emitter object and attach it.
pub fn create_and_attach_emitter(obj: &Mem, param: i32, alloc: &dyn Fn() -> usize, attach: &dyn Fn(&Mem, usize, i32)) -> usize {
    let pk = alloc();
    attach(obj, pk, param);
    pk
}

/// Line 650: copy the vec4 at +0xc4 to the other object, then run the
/// helper seam.
pub fn copy_vec4_and_helper(obj: &Mem, other: &mut Mem, arg: i32, helper: &dyn Fn(&Mem, &mut Mem, i32)) {
    let mut buf = [0u8; 16];
    buf.copy_from_slice(&obj.b[0xc4..0xc4 + 16]);
    other.b[0xc4..0xc4 + 16].copy_from_slice(&buf);
    helper(obj, other, arg);
}

/// Line 651: forward the string array to the seam.
pub fn forward_to_seam_651(arr: usize, seam: &dyn Fn(usize)) {
    seam(arr);
}

/// Line 654: quintic polynomial: x^5*c1 - x^4*c2 + x^3*10, where c1 and
/// c2 are data-segment constants supplied as seams.
pub fn evaluate_quintic(x: f32, c1: f64, c2: f64) -> f32 {
    let xd = x as f64;
    let result = xd * xd * xd * xd * xd * c1 - xd * xd * xd * xd * c2 + xd * xd * xd * 10.0;
    result as f32
}

/// Line 655: linear interpolation.
pub fn lerp(factor: f32, start: f32, end: f32) -> f32 {
    factor * (end - start) + start
}

/// Line 656: one-time module initialisation: seven seam calls in trace
/// order, then the flag is set.
pub fn init_module_once(globals: &mut Mem, steps: &dyn Fn()) {
    if globals.i32_at(0) == 0 {
        for _ in 0..7 {
            steps();
        }
        globals.set_i32(0, 1);
    }
}

/// Line 658: append the "RegSettings" header and total strings; returns
/// the count taken between the appends.
pub fn add_reg_settings_strings(
    arr: &mut crate::b109_m01::IdArr,
    intern: &dyn Fn(&str) -> u32,
    format_total: &dyn Fn(&str, u32) -> u32,
    count_of: &dyn Fn(&crate::b109_m01::IdArr) -> u32,
) -> u32 {
    let p = intern("RegSettings");
    arr.items.push(p);
    let v = count_of(arr);
    let p2 = format_total("Total RegSettings", v);
    arr.items.push(p2);
    v
}

/// Line 659: registry write of one setting. The key is opened on demand
/// and closed afterwards only when this call opened it; type 1 rewrites
/// the name's first character to 's'.
pub fn write_reg_setting(
    obj: &mut Mem,
    setting: &IniSetting,
    open: &dyn Fn(&mut Mem, bool),
    close: &dyn Fn(&mut Mem),
    size_of: &dyn Fn(&IniSetting) -> u32,
    kind_of: &dyn Fn(&[u8]) -> i32,
    set_value: &dyn Fn(&Mem, &[u8], i32, &[u8]) -> bool,
) -> bool {
    let mut result = false;
    let name = match setting.name {
        Some(n) => n,
        None => return false,
    };
    let opened = obj.ptr_at(0) == 0;
    if opened {
        open(obj, true);
    }
    if obj.ptr_at(0) != 0 {
        let _size = size_of(setting);
        let ty = kind_of(name);
        let mut value_buf: Vec<u8> = Vec::new();
        let mut use_name: Vec<u8> = name.to_vec();
        if ty == 1 {
            value_buf = setting.data_s.unwrap_or(b"").to_vec();
            if !use_name.is_empty() {
                use_name[0] = b's';
            }
        } else {
            value_buf = setting.data_i.to_le_bytes().to_vec();
        }
        result = set_value(obj, &use_name, ty, &value_buf);
    }
    if opened {
        close(obj);
    }
    result
}

/// Line 660: registry read of one setting, mirroring line 659's
/// open/close and type-1 name handling; a successful string read is
/// parsed back through the seam.
pub fn read_reg_setting(
    obj: &mut Mem,
    setting: &mut IniSetting,
    open: &dyn Fn(&mut Mem, bool),
    close: &dyn Fn(&mut Mem),
    format_size: &dyn Fn(&IniSetting) -> u32,
    state_result: &dyn Fn(&IniSetting) -> i32,
    query_value: &dyn Fn(&Mem, &[u8], &mut i32, &mut [u8]) -> bool,
    parse_string: &dyn Fn(&mut IniSetting, &[u8]),
) -> bool {
    let mut result = false;
    let name = match setting.name {
        Some(n) => n,
        None => return false,
    };
    let opened = obj.ptr_at(0) == 0;
    if opened {
        open(obj, false);
    }
    if obj.ptr_at(0) != 0 {
        let mut size = format_size(setting);
        let mut ty = state_result(setting);
        let mut buf = vec![0u8; 0x104];
        let mut use_name: Vec<u8> = name.to_vec();
        let data: &mut [u8] = if ty == 1 {
            if !use_name.is_empty() {
                use_name[0] = b's';
            }
            size = 0x104;
            &mut buf
        } else {
            &mut buf
        };
        result = query_value(obj, &use_name, &mut ty, data);
        if result && ty == 1 {
            let text: Vec<u8> = buf.iter().take_while(|&&c| c != 0).cloned().collect();
            parse_string(setting, &text);
        }
    }
    if opened {
        close(obj);
    }
    result
}

/// Line 661: open the registry key: create when asked, else open; both
/// go through seams and report success as equality with zero.
pub fn open_registry_key(obj: &mut Mem, create: bool, create_key: &dyn Fn(&mut Mem) -> i32, open_key: &dyn Fn(&mut Mem) -> i32) -> bool {
    if create {
        create_key(obj) == 0
    } else {
        open_key(obj) == 0
    }
}

/// Line 663: state result from the parameter block: the kind of the
/// third parameter maps 0 -> 3, 6 -> 1, anything else -> 4.
pub fn get_state_result(params: &[i32], kind_of: &dyn Fn(i32) -> i32) -> i32 {
    let state = kind_of(params[2]);
    match state {
        0 => 3,
        6 => 1,
        _ => 4,
    }
}

/// Line 665: reset: clear the two scalar fields, reset the member at
/// +0xac through the seam.
pub fn reset_owner(obj: &mut Mem, reset_member: &dyn Fn(&mut Mem, usize)) {
    obj.set_u8(8, 0);
    obj.set_i32(0xc0, 0);
    reset_member(obj, 0xac);
}

/// Line 666: initialise the member at +0xcc, then walk the tree.
pub fn init_and_walk(obj: &Mem, init_member: &dyn Fn(&Mem, usize), walk: &dyn Fn(&Mem, usize)) {
    init_member(obj, 0xcc);
    walk(obj, 0xcc);
}

/// Line 667: mark every present entry's byte at +0xd8.
pub fn mark_entries(entries: &mut [Option<&mut Mem>]) {
    for e in entries.iter_mut() {
        if let Some(m) = e {
            m.set_u8(0xd8, 1);
        }
    }
}

/// Mesh info for line 668.
#[derive(Clone, Copy)]
pub struct MeshInfo {
    pub triangles: u16,
    pub vertices: u16,
    pub bytes: i32,
}

/// Statistics record for line 668.
#[derive(Default)]
pub struct Statistics {
    pub triangles: i32,
    pub vertices: i32,
    pub bytes: i32,
    pub materials: i32,
    pub other: i32,
    pub meshes: i32,
}

/// Line 668: accumulate mesh statistics; the totals are rewritten into
/// the stats record on every iteration as in the trace.
pub fn accumulate_statistics(meshes: &[Option<MeshInfo>], used: i32, materials: i32, other: i32, stats: &mut Statistics) {
    let mut cf = 0i32;
    let mut eb = 0i32;
    let mut f = 0i32;
    let mut q = 0i32;
    while q < used {
        if let Some(b) = meshes[q as usize] {
            cf += b.triangles as i32;
            eb += b.vertices as i32;
            f += b.bytes;
        }
        stats.triangles = cf;
        stats.vertices = eb;
        stats.bytes = f;
        stats.materials = materials;
        stats.other = other;
        stats.meshes = used;
        q += 1;
    }
}
