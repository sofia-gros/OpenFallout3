//! Drafts for ledger-G347 lines 462-521 (canon staging block 00c40000).
//! Unmodelled callees are named seam parameters throughout.

use crate::b109_prelude::{Mem, Vec3};
use crate::b109_m01::IdArr;

/// Line 462: append four named values to the stream array: three float
/// fields (+0xae, +0xaf, +0xad) under name-handle seams, then the +0xac
/// field as a boolean under its name-handle seam.
pub fn append_named_fields(
    obj: &Mem,
    stream: &mut Mem,
    name_ae: usize,
    name_af: usize,
    name_ad: usize,
    name_ac: usize,
    base: &dyn Fn(&mut Mem),
    make_float: &dyn Fn(usize, f32) -> u32,
    make_bool: &dyn Fn(usize, bool) -> u32,
    append: &dyn Fn(&mut Mem, &u32),
) {
    base(stream);
    let a = make_float(name_ae, obj.f32_at(0xae));
    append(stream, &a);
    let b = make_float(name_af, obj.f32_at(0xaf));
    append(stream, &b);
    let c = make_float(name_ad, obj.f32_at(0xad));
    append(stream, &c);
    let d = make_bool(name_ac, obj.u8_at(0xac) != 0);
    append(stream, &d);
}

/// Line 463: parse the trailing range in a name into the min/max bytes.
/// The scan walks back over digits and '-'; the suffix after the scan is
/// split at its first '-'.
pub fn parse_range_name(obj: &mut Mem, name: &[u8]) {
    let ui_len = name.len() as i32;
    let mut i: i32 = 1;
    while i <= ui_len {
        let c = name[(ui_len - i) as usize];
        if !((0x30..=0x39).contains(&c) || c == b'-') {
            break;
        }
        i += 1;
    }
    let mut pc_str: &[u8] = &name[(ui_len - i + 1) as usize..];
    let mut i_min: i32 = 0;
    let mut i_max: i32 = 0xff;
    if let Some(dash) = pc_str.iter().position(|&c| c == b'-') {
        if dash != 0 {
            i_min = atoi_c(pc_str);
        }
        pc_str = &pc_str[dash + 1..];
        if !pc_str.is_empty() && pc_str[0] != 0 {
            i_max = atoi_c(pc_str);
        }
    } else if !pc_str.is_empty() && pc_str[0] != 0 {
        i_min = atoi_c(pc_str);
        i_max = i_min;
    }
    let low = if i_min < i_max { i_min } else { i_max };
    obj.set_u8(0, low as u8);
    let high = if i_min > i_max { i_min } else { i_max };
    obj.set_u8(1, high as u8);
}

fn atoi_c(s: &[u8]) -> i32 {
    let mut v: i32 = 0;
    for &c in s {
        if c.is_ascii_digit() {
            v = v.wrapping_mul(10).wrapping_add((c - b'0') as i32);
        } else {
            break;
        }
    }
    v
}

/// Line 466: store the value into the global word (modelled at +0).
pub fn set_global_value(globals: &mut Mem, value: i32) {
    globals.set_i32(0, value);
}

/// Line 467: guarded global-string refresh. Partial draft: the trace's
/// two counter-decrement sites are preserved, but the lock and manager
/// objects are seams. `globals` layout: active object at +0 (word),
/// counter at +0x44.
pub fn refresh_global_string(
    globals: &mut Mem,
    a1: u8,
    is_active: &dyn Fn(&Mem) -> bool,
    deactivate: &dyn Fn(&mut Mem, i32),
    try_enter: &dyn Fn() -> bool,
    leave: &dyn Fn(),
    refresh: &dyn Fn(&mut Mem),
) {
    let mut flag = true;
    if a1 != 0 {
        flag = is_active(globals);
    } else {
        deactivate(globals, 0);
    }
    if flag {
        let got = try_enter();
        if !got {
            let c = globals.i32_at(0x44) - 1;
            globals.set_i32(0x44, c);
            if c == 0 {
                globals.set_i32(0, 0);
            }
            return;
        }
    }
    if flag {
        refresh(globals);
        truncate_string_to_max(globals, &|g, want| {
            let _ = (g, want);
        });
        leave();
        let c = globals.i32_at(0x44) - 1;
        globals.set_i32(0x44, c);
        if c == 0 {
            globals.set_i32(0, 0);
        }
    }
}

/// Line 468: when the length word at +0x2a exceeds 100, resize to 100
/// through the seam.
pub fn truncate_string_to_max(globals: &Mem, resize: &dyn Fn(&Mem, u32)) {
    if (globals.u16_at(0x2a) as u32) > 100 {
        resize(globals, 100);
    }
}

/// Line 469: true exactly when the flag word at +0x2c is zero.
pub fn global_word_is_empty(globals: &Mem) -> bool {
    if globals.i32_at(0x2c) != 0 {
        return false;
    }
    true
}

/// Line 470: return the flag word at +0x2c.
pub fn get_global_word(globals: &Mem) -> i32 {
    globals.i32_at(0x2c)
}

/// Line 471: grow the global string to `value` when its length word at
/// +0x2a is smaller.
pub fn ensure_global_capacity(globals: &Mem, value: u32, grow: &dyn Fn(&Mem, u32)) {
    if (globals.u16_at(0x2a) as u32) < value {
        grow(globals, value);
    }
}

/// Growable array for line 473.
pub struct AppendArr {
    pub size: u32,
    pub max_size: u32,
    pub grow_by: u32,
    pub slots: Vec<u32>,
}

/// Line 473: append an element, growing by grow_by when full; the slot
/// write itself goes through the same storage the grow seam maintains.
/// Returns the index used.
pub fn append_element(arr: &mut AppendArr, element: u32, grow: &dyn Fn(&mut AppendArr, u32)) -> u32 {
    let index = arr.size;
    if index >= arr.max_size {
        let want = arr.grow_by + index;
        grow(arr, want);
    }
    if (index as usize) < arr.slots.len() {
        arr.slots[index as usize] = element;
    }
    index
}

/// Line 474: zero the member pointer, then (never taken in the canon
/// body, preserved for trace fidelity) add-ref it through the seam.
pub fn reset_member_ref(obj: &mut Mem, add_ref: &dyn Fn(usize)) {
    obj.set_ptr(0, 0);
    let tmp = obj.ptr_at(0);
    if tmp != 0 {
        add_ref(tmp + 4);
    }
}

/// Line 475: refcounted assignment. On change: decrement the old
/// pointee's count (destroying it at zero through the seam), store the
/// new pointer, increment the new pointee's count. Counts live at +4 of
/// each pointee.
pub fn assign_ref_counted(
    obj: &mut Mem,
    other: &Mem,
    old_pointee: Option<&mut Mem>,
    new_pointee: Option<&mut Mem>,
    destroy: &dyn Fn(usize),
) {
    if obj.ptr_at(0) != other.ptr_at(0) {
        if obj.ptr_at(0) != 0 {
            if let Some(old) = old_pointee {
                let c = old.i32_at(4) - 1;
                old.set_i32(4, c);
                if c == 0 {
                    destroy(obj.ptr_at(0));
                }
            }
        }
        obj.set_ptr(0, other.ptr_at(0));
        if obj.ptr_at(0) != 0 {
            if let Some(new) = new_pointee {
                let c = new.i32_at(4) + 1;
                new.set_i32(4, c);
            }
        }
    }
}

/// Slot record for line 476.
#[derive(Clone, Copy, Default)]
pub struct SlotRef {
    pub p: usize,
    pub ref_count: i32,
}

/// Line 476: set a slot in the global string table. Partial draft: the
/// one-time singleton initialisation is a seam; the count bookkeeping
/// follows the trace exactly.
pub fn set_slot(
    globals: &mut Mem,
    slots: &mut Vec<SlotRef>,
    size: &mut u32,
    count: &mut u32,
    index: u32,
    slot: SlotRef,
    init_singleton: &dyn Fn(&mut Mem),
    assign: &dyn Fn(&mut SlotRef, SlotRef),
) {
    if globals.u32_at(0x18) & 1 == 0 {
        globals.set_u32(0x18, globals.u32_at(0x18) | 1);
        globals.set_ptr(0x14, 0);
        init_singleton(globals);
    }
    let singleton = globals.ptr_at(0x14);
    if index >= *size {
        *size = index + 1;
        if slot.p != singleton {
            *count += 1;
        }
        while slots.len() <= index as usize {
            slots.push(SlotRef::default());
        }
    } else {
        if slot.p != singleton {
            if slots[index as usize].p == singleton {
                *count += 1;
            }
        } else if slots[index as usize].p != singleton {
            *count -= 1;
        }
    }
    assign(&mut slots[index as usize], slot);
}

/// Line 479: constructor. Install the vtable seam value, store the item
/// count and the two fields, allocate the result array when the count is
/// positive.
pub fn ctor_item_array(obj: &mut Mem, vtable: usize, param1: u16, us_value: u16, alloc: &dyn Fn(u16) -> usize) {
    obj.set_ptr(0, vtable);
    obj.set_u16(8, param1);
    obj.set_u16(0x0e, us_value);
    obj.set_u16(0x0a, 0);
    obj.set_u16(0x0c, 0);
    if param1 > 0 {
        let r = alloc(param1);
        obj.set_ptr(0x10, r);
    } else {
        obj.set_ptr(0x10, 0);
    }
}

/// Line 480: constructor. Base-init seam, vtable seam value, the float
/// field set to 1.0 and the short field to 4000 (offsets modelled).
pub fn ctor_modifier(obj: &mut Mem, vtable: usize, base_init: &dyn Fn(&mut Mem)) {
    base_init(obj);
    obj.set_ptr(0, vtable);
    obj.set_f32(8, 1.0);
    obj.set_u16(0x0c, 4000);
}

/// Point record for line 481.
#[derive(Clone, Copy)]
pub struct TimedPoint {
    pub time: f32,
}

/// Line 481: apply the scaled transform to each timed point. When the
/// scale/count field at the argument's +0x50 is zero nothing happens.
pub fn apply_to_points(
    obj: &Mem,
    value: f32,
    scale_count: i32,
    points: &[TimedPoint],
    apply_scaled: &dyn Fn(f32) -> [f32; 3],
    transform_point: &dyn Fn(usize, [f32; 3]),
) {
    if scale_count == 0 {
        return;
    }
    let factor = obj.f32_at(0x18);
    let mut w = scale_count;
    let mut idx = 0usize;
    while w != 0 {
        w -= 1;
        let h = &points[idx];
        let x = apply_scaled((value - h.time) * factor);
        transform_point(idx, x);
        idx += 1;
    }
}

/// Line 482: clone a modifier: allocate through the seam, copy through
/// the seam, return the clone handle.
pub fn clone_modifier(obj: &Mem, process: usize, alloc: &dyn Fn() -> usize, copy: &dyn Fn(&Mem, usize, usize)) -> usize {
    let p = alloc();
    copy(obj, p, process);
    p
}

/// Line 483: copy a modifier: base copy seam, then copy the float field.
pub fn copy_modifier(obj: &Mem, dst: &mut Mem, proc_: usize, base_copy: &dyn Fn(&Mem, &mut Mem, usize)) {
    base_copy(obj, dst, proc_);
    let f = obj.f32_at(0);
    dst.set_f32(0, f);
}

/// Line 485: load: two seam calls in order (base load, then field read).
pub fn load_two_stage(obj: &Mem, stream: &mut Mem, base_load: &dyn Fn(&Mem, &mut Mem), read_field: &dyn Fn(&Mem, &mut Mem)) {
    base_load(obj, stream);
    read_field(obj, stream);
}

/// Line 486: link-object forward.
pub fn link_object(obj: &Mem, stream: &mut Mem, link: &dyn Fn(&Mem, &mut Mem)) {
    link(obj, stream);
}

/// Line 487: forward the integer to the base seam.
pub fn forward_int(obj: &Mem, ai_value: i32, base: &dyn Fn(&Mem, i32)) {
    base(obj, ai_value);
}

/// Line 488: load: base seam, then the animation-callback seam aimed at
/// the field at +0x18.
pub fn load_with_field_callback(obj: &Mem, stream: &mut Mem, base: &dyn Fn(&Mem, &mut Mem), callback: &dyn Fn(&Mem, &mut Mem, usize)) {
    base(obj, stream);
    callback(obj, stream, 0x18);
}

/// Line 489: equality: base check seam, then compare the +0x18 fields.
pub fn equality_check_18(obj: &Mem, other: &Mem, base_check: &dyn Fn(&Mem, &Mem) -> bool) -> bool {
    let mut ok = base_check(obj, other);
    if ok {
        ok = obj.i32_at(0x18) == other.i32_at(0x18);
    }
    ok
}

/// Line 490: build the global orientation vector: scale a1 by the
/// constant seam value, form (0, a1, 0), initialise the second vector
/// from a2 through the seam, combine into the global through the seam.
pub fn build_global_orientation(a1: f32, a2: f32, scale_const: f64, init: &dyn Fn(f32) -> Vec3, combine: &dyn Fn(&Vec3, &Vec3) -> Vec3, global: &mut Vec3) {
    let scaled = (a1 as f64 * scale_const) as f32;
    let da = Vec3 { x: 0.0, y: scaled, z: 0.0 };
    let er = init(a2);
    *global = combine(&da, &er);
}

/// Line 493: create a copy object through the seams and return it.
pub fn create_copy(alloc: &dyn Fn() -> usize, init: &dyn Fn(usize, i32), ai_value: i32) -> usize {
    let copy = alloc();
    init(copy, ai_value);
    copy
}

/// Line 494: node load-binary followed by a stream reset.
pub fn node_load_binary(obj: &Mem, stream: &mut Mem, load: &dyn Fn(&Mem, &mut Mem), reset: &dyn Fn(&mut Mem)) {
    load(obj, stream);
    reset(stream);
}

/// Line 495: read the child list from the stream, then store the loaded
/// object handle from the seam into the field at +0.
pub fn load_from_stream(obj: &mut Mem, stream: &mut Mem, read_children: &dyn Fn(&Mem, &mut Mem), get_loaded: &dyn Fn(&mut Mem) -> usize) {
    read_children(obj, stream);
    let go = get_loaded(stream);
    obj.set_ptr(0, go);
}

/// Line 496: base save seam, then save a link id for the child field.
pub fn save_node_with_child(obj: &Mem, stream: &mut Mem, base: &dyn Fn(&Mem, &mut Mem), save_link: &dyn Fn(&mut Mem, usize)) {
    base(obj, stream);
    let child = obj.ptr_at(0);
    save_link(stream, child);
}

/// Line 497: equality (canon-recovered): the base seam runs for its side
/// effects; the result is exactly the equality of the int fields at
/// +0xac of both objects.
pub fn equality_field_ac(obj: &Mem, other: &Mem, base: &dyn Fn(&Mem, &Mem) -> bool) -> bool {
    let _ = base(obj, other);
    (obj.i32_at(0xac) == other.i32_at(0xac)) as u8 != 0
}

/// Line 499: append the global-name entry and a selected value entry,
/// then notify the linked object through the seam when both links are
/// present.
pub fn append_owner_strings(
    obj: &Mem,
    stream: &mut Mem,
    global_name: usize,
    base: &dyn Fn(&mut Mem),
    intern: &dyn Fn(usize) -> u32,
    add_first_empty: &dyn Fn(&mut Mem, u32),
    select_value: &dyn Fn(&Mem) -> u32,
    notify: &dyn Fn(&mut Mem, usize),
) {
    base(stream);
    let name = intern(global_name);
    add_first_empty(stream, name);
    let value = select_value(obj);
    add_first_empty(stream, value);
    let link = obj.ptr_at(0);
    if link != 0 {
        let target = obj.ptr_at(8);
        if target != 0 {
            notify(stream, target);
        }
    }
}

/// Line 500: context-state update over children. Seams resolve the
/// reference's object, its state, and its test; children update through
/// the child seam.
pub fn update_owner_context(
    obj: &Mem,
    ctx: &mut Mem,
    children: &[usize],
    object_of: &dyn Fn(usize) -> usize,
    state_of: &dyn Fn(usize) -> i32,
    set_state: &dyn Fn(usize, i32),
    test: &dyn Fn(usize, usize) -> bool,
    update_child: &dyn Fn(usize, &mut Mem),
) {
    if obj.u8_at(0) == 0 {
        return;
    }
    let old_state = ctx.i32_at(0);
    let mut accepted = true;
    if old_state != 3 && old_state != 1 {
        let reference = obj.ptr_at(8);
        if reference != 0 {
            let read_object = object_of(reference);
            let mut state2 = state_of(read_object);
            if ctx.i32_at(0) == 4 {
                accepted = test(read_object, 0x2c);
                state2 = if accepted { 1 } else { 2 };
            }
            match state2 {
                0 => {
                    accepted = test(read_object, 0x2c);
                    set_state(read_object, if accepted { 1 } else { 2 });
                }
                1 => {
                    accepted = true;
                }
                _ => {
                    accepted = false;
                }
            }
        }
    }
    if !accepted {
        return;
    }
    if old_state != 3 {
        ctx.set_i32(0, obj.i32_at(0x10));
    }
    for &child in children {
        if child != 0 {
            update_child(child, ctx);
        }
    }
    ctx.set_i32(0, old_state);
}

/// Line 501: check procedure state and plane. A procedure in state 3 or
/// 1 passes immediately; otherwise the plane test may veto and mark the
/// inner object (field +8 set to 2).
pub fn check_proc_state_and_plane(
    proc_: &Mem,
    plane: Option<&Mem>,
    point: Vec3,
    inner: &mut Mem,
    init_local: &dyn Fn(&mut Mem),
    plane_to_local: &dyn Fn(&Mem, Vec3, &mut Mem),
    test_local: &dyn Fn(&Mem, &Mem) -> bool,
) -> bool {
    let state = proc_.i32_at(0x90);
    if state == 3 || state == 1 {
        return true;
    }
    if let Some(pl) = plane {
        let mut local = Mem::new(0x64);
        init_local(&mut local);
        plane_to_local(pl, point, &mut local);
        if test_local(inner, &local) {
            inner.set_i32(8, 2);
            return false;
        }
    }
    true
}

/// Child record for line 502.
pub struct Child502<'a> {
    pub present: bool,
    pub bound: Option<&'a Mem>,
}

/// Line 502 (canon-recovered): refresh this node's bound from its
/// provider or from the first children with a non-zero bound height.
pub fn update_bound_from_children(
    provider_present: bool,
    own_present: bool,
    own_bound: &mut Mem,
    flags30: i32,
    children: &[Child502],
    prepare: &dyn Fn(),
    provider_apply: &dyn Fn(&mut Mem),
    apply_bound: &dyn Fn(&mut Mem, &Mem),
) {
    let mut still = true;
    if provider_present {
        prepare();
        provider_apply(own_bound);
        still = false;
    }
    if still {
        if own_present && (flags30 & 0x80000) != 0 {
            own_bound.set_f32(0x0c, 0.0);
        }
        let count = children.len();
        let mut idx = 0usize;
        while idx < count {
            let child = &children[idx];
            if child.present {
                if let Some(b) = child.bound {
                    if b.f32_at(0x0c) != 0.0 {
                        prepare();
                        let lo = b.f32_at(0x0c);
                        own_bound.b[0..12].copy_from_slice(&b.b[0..12]);
                        own_bound.set_f32(0x0c, lo);
                        idx += 1;
                        break;
                    }
                }
            }
            idx += 1;
        }
        while idx < count {
            let child = &children[idx];
            if child.present {
                if let Some(b) = child.bound {
                    if b.f32_at(0x0c) != 0.0 {
                        apply_bound(own_bound, b);
                    }
                }
            }
            idx += 1;
        }
    }
}

/// Line 503: call the virtual seam on the flag-target field.
pub fn call_virtual35(obj: &Mem, ai_value: i32, vcall: &dyn Fn(usize, i32)) {
    let target = obj.ptr_at(0);
    vcall(target, ai_value);
}

/// Data bundle for line 506.
pub struct CopyBundle {
    pub i28: i32,
    pub i24: i32,
    pub i2c: i32,
    pub vec94: [u8; 16],
    pub rec30: [u8; 0x64],
    pub arr14: Vec<[i32; 3]>,
    pub arr04: Vec<[u8; 32]>,
}

impl Default for CopyBundle {
    fn default() -> Self {
        CopyBundle {
            i28: 0,
            i24: 0,
            i2c: 0,
            vec94: [0; 16],
            rec30: [0; 0x64],
            arr14: Vec::new(),
            arr04: Vec::new(),
        }
    }
}

/// Line 506: copy-to. Scalar and block fields copy directly; the two
/// arrays are resized through seams and copied element by element.
pub fn copy_bundle_to(
    src: &CopyBundle,
    dst: &mut CopyBundle,
    resize14: &dyn Fn(&mut Vec<[i32; 3]>, usize),
    set_size04: &dyn Fn(&mut Vec<[u8; 32]>, usize),
) {
    dst.i28 = src.i28;
    dst.i24 = src.i24;
    dst.i2c = src.i2c;
    dst.vec94 = src.vec94;
    dst.rec30 = src.rec30;
    resize14(&mut dst.arr14, src.arr14.len());
    for i in 0..src.arr14.len() {
        dst.arr14[i] = src.arr14[i];
    }
    set_size04(&mut dst.arr04, src.arr04.len());
    for j in 0..src.arr04.len() {
        dst.arr04[j] = src.arr04[j];
    }
}

/// Line 507: initialise from an argument object when it is non-null:
/// frustum seam from its +0xdc/+0x68 fields, copy its +0x8c vector into
/// +0x94, then zero the five scalar fields in trace order.
pub fn init_from_arg(
    obj: &mut Mem,
    arg: Option<&Mem>,
    set_from_frustum: &dyn Fn(&mut Mem, usize, usize),
) {
    if let Some(a) = arg {
        set_from_frustum(obj, 0xdc, 0x68);
        obj.b[0x94..0x94 + 12].copy_from_slice(&a.b[0x8c..0x8c + 12]);
        obj.set_i32(0x24, 0);
        obj.set_i32(0x28, 0);
        obj.set_i32(0x00, 0);
        obj.set_i32(0x2c, 0);
        obj.set_i32(0xa0, 0);
    }
}

/// Line 508: append a type-4 record, growing the array (capacity + 10)
/// when the count would exceed it. Records are 12 bytes in `data`.
pub fn append_record4(obj: &mut Mem, data: &mut Vec<u8>, grow: &dyn Fn(&mut Mem, i32, bool)) {
    let count = obj.i32_at(0x20);
    if !(obj.i32_at(0x28) + 1 < count) {
        let c = obj.i32_at(0x20);
        grow(obj, c + 0xa, true);
    }
    let at = (obj.i32_at(0x28) * 0xc) as usize;
    if data.len() < at + 4 {
        data.resize(at + 4, 0);
    }
    data[at..at + 4].copy_from_slice(&4i32.to_le_bytes());
    let n = obj.i32_at(0x28);
    obj.set_i32(0x28, n + 1);
}

/// Line 509: append a type-5 record; also clears the first byte of the
/// object before storing.
pub fn append_record5(obj: &mut Mem, data: &mut Vec<u8>, grow: &dyn Fn(&mut Mem, i32, bool)) {
    let cap = obj.i32_at(0x20);
    if obj.i32_at(0x28) + 1 >= cap {
        let c = obj.i32_at(0x20);
        grow(obj, c + 0xa, true);
    }
    obj.set_u8(0, 0);
    let at = (obj.i32_at(0x28) * 0xc) as usize;
    if data.len() < at + 4 {
        data.resize(at + 4, 0);
    }
    data[at..at + 4].copy_from_slice(&5i32.to_le_bytes());
    let n = obj.i32_at(0x28);
    obj.set_i32(0x28, n + 1);
}

/// Line 510: append a type-6 record (named-field twin of line 509).
pub fn append_record6(obj: &mut Mem, data: &mut Vec<u8>, grow: &dyn Fn(&mut Mem, i32, bool)) {
    let cap = obj.i32_at(0x20);
    if obj.i32_at(0x28) + 1 >= cap {
        let a = obj.i32_at(0x20);
        grow(obj, a + 10, true);
    }
    obj.set_i32(0, 0);
    let at = (obj.i32_at(0x28) * 12) as usize;
    if data.len() < at + 4 {
        data.resize(at + 4, 0);
    }
    data[at..at + 4].copy_from_slice(&6i32.to_le_bytes());
    let n = obj.i32_at(0x28);
    obj.set_i32(0x28, n + 1);
}

/// Line 511: update records. Partial draft: the capacity growth, matrix
/// build and dot-product are seams; the record writes and the 5.0
/// threshold branch follow the trace.
pub fn update_records(
    items: &mut Vec<i32>,
    items_capacity: &mut i32,
    records: &mut Vec<Mem>,
    records_capacity: &mut i32,
    count: &mut i32,
    index: &mut i32,
    grow_items: &dyn Fn(&mut Vec<i32>, &mut i32, i32),
    grow_records: &dyn Fn(&mut Vec<Mem>, &mut i32, i32),
    build_value: &dyn Fn(&mut [i32; 4]),
    dot_and_plane: &dyn Fn(&[i32; 4], &Mem) -> (f32, f32),
    abs_f: &dyn Fn(f64) -> f64,
) {
    if *count + 2 >= *items_capacity {
        let cap = *items_capacity;
        grow_items(items, items_capacity, cap + 10);
    }
    if 1 + *index >= *records_capacity {
        let cap = *records_capacity;
        grow_records(records, records_capacity, cap + 4);
    }
    let mut v1 = [0i32; 4];
    build_value(&mut v1);
    while items.len() <= (*count + 1) as usize {
        items.push(0);
    }
    items[*count as usize] = 7;
    *count += 1;
    items[*count as usize] = *index;
    *count += 1;
    let (dot, plane) = dot_and_plane(&v1, &records[*index as usize]);
    let records_val = dot - plane;
    if abs_f(records_val as f64) > 5.0 {
        records[*index as usize].set_i32(0x60, 0x3f);
    } else {
        records[*index as usize].set_i32(0x60, 0);
    }
    *index += 1;
}

/// Line 512 array model.
pub struct ShiftArr {
    pub data: Vec<usize>,
    pub length: i32,
    pub capacity: i32,
}

/// Line 512: shift elements by delta. Positive: grow when needed, copy
/// backwards, optionally clear the vacated head (indices shift-1 down to
/// 1, per the trace), length += shift. Negative: copy forwards or zero
/// the length when the shift covers it.
pub fn shift_elements(arr: &mut ShiftArr, delta: i32, clear: bool, grow: &dyn Fn(&mut ShiftArr, i32)) {
    if delta > 0 {
        let shift = delta;
        if arr.length + shift >= arr.capacity {
            let old_cap = arr.capacity;
            let grow_by = if shift > 10 { shift } else { 10 };
            grow(arr, old_cap + grow_by);
        }
        if (arr.length + shift) as usize > arr.data.len() {
            arr.data.resize((arr.length + shift) as usize, 0);
        }
        let mut i = arr.length + shift - 1;
        while i >= shift {
            let src = arr.data[(i - shift) as usize];
            arr.data[i as usize] = src;
            i -= 1;
        }
        if clear {
            let mut j = i;
            while j > 0 {
                arr.data[j as usize] = 0;
                j -= 1;
            }
        }
        arr.length += shift;
    } else if delta < 0 {
        let neg = -delta;
        if arr.length > neg {
            let mut j = 0;
            while j < arr.length - neg {
                let src = arr.data[(j + neg) as usize];
                arr.data[j as usize] = src;
                j += 1;
            }
            arr.length -= neg;
        } else {
            arr.length = 0;
        }
    }
}

/// Line 513: build entries from a source object. Partial draft: the
/// per-entry test and packed-flags query are seams; the compaction
/// bookkeeping follows the trace.
pub fn build_entries_from(
    dst_types: &mut Vec<i32>,
    dst_records: &mut Vec<Mem>,
    src_types: &[i32],
    src_records: &[Mem],
    dst_count: &mut i32,
    dst_rec_count: &mut i32,
    grow_types: &dyn Fn(&mut Vec<i32>, i32),
    grow_records: &dyn Fn(&mut Vec<Mem>, i32),
    test_entry: &dyn Fn(&Mem) -> bool,
    packed_zero_flags: &dyn Fn() -> i32,
) {
    let bn = src_types.len() as i32;
    let removed: i32 = 0;
    grow_types(dst_types, bn);
    grow_records(dst_records, src_records.len() as i32);
    while dst_types.len() < src_types.len() {
        dst_types.push(0);
    }
    while dst_records.len() < src_records.len() {
        dst_records.push(Mem::new(0x64));
    }
    let mut pin = 0i32;
    while pin < bn {
        let mut ok = true;
        match src_types[pin as usize] {
            7 | 8 => {
                let next = src_types[(pin + 1) as usize];
                let rec = &src_records[next as usize];
                ok = test_entry(rec);
                dst_types[(pin - removed) as usize] = src_types[pin as usize];
                *dst_count += 1;
                dst_types[(pin - removed + 1) as usize] = *dst_rec_count;
                *dst_rec_count += 1;
                let next2 = src_types[(pin + 1) as usize];
                let rec2 = src_records[next2 as usize].clone();
                dst_records[(next2 - 0) as usize] = rec2;
                if ok && packed_zero_flags() == 0xf {
                    let t = src_types[(pin + 1) as usize];
                    dst_records[t as usize].set_i32(0x60, 0);
                }
                pin += 1;
            }
            _ => {
                dst_types[(pin - removed) as usize] = src_types[pin as usize];
                *dst_count += 1;
            }
        }
        pin += 1;
    }
    *dst_count = bn - removed;
}

/// Line 514: count entries of type 7 or 8; a match also consumes the
/// following slot.
pub fn count_typed_entries(types: &[i32]) -> i32 {
    let mut count = 0i32;
    let mut i = 0i32;
    while i < types.len() as i32 {
        if types[i as usize] == 7 || types[i as usize] == 8 {
            count += 1;
            i += 1;
        }
        i += 1;
    }
    count
}

/// Line 515: build the entry value array: first slot from the head field,
/// then each entry's +0x60 value while both bounds hold.
pub fn build_entry_value_array(head: i32, limit_a: i32, total: i32, entry_values: &[i32]) -> Vec<i32> {
    let mut result = vec![0i32; total.max(0) as usize];
    if !result.is_empty() {
        result[0] = head;
    }
    let mut i = 1i32;
    while i < limit_a + 1 && i < total {
        result[i as usize] = entry_values[(i - 1) as usize];
        i += 1;
    }
    result
}

/// Line 516: set the actor list: head from list[0], per-entry values at
/// stride 100 / offset 0x60, then the holder-store seam.
pub fn set_actor_list(obj: &mut Mem, entries: &mut [u8], list: &[i32], store: &dyn Fn(&[i32])) {
    obj.set_i32(0x90, list[0]);
    let limit_a = obj.i32_at(0x24);
    let total = obj.i32_at(0x10);
    let mut i = 1i32;
    while i < limit_a + 1 && i < total {
        let at = ((i - 1) * 100 + 0x60) as usize;
        entries[at..at + 4].copy_from_slice(&list[i as usize].to_le_bytes());
        i += 1;
    }
    store(list);
}

/// Tree node for lines 517/518.
#[derive(Clone, Copy)]
pub struct TreeNode {
    pub kind: i32,
    pub true_index: i32,
    pub false_index: i32,
}

/// Line 517: decision-tree query. Bounds test first unless skipped; then
/// walk from the root: type 7 tests the next node's volume with the
/// first seam, type 8 negates the second seam's test.
pub fn decision_tree_query(
    obj: &Mem,
    nodes: &[TreeNode],
    volumes: &[usize],
    target: usize,
    bounds_test: &dyn Fn(usize) -> bool,
    test_b: &dyn Fn(usize, usize) -> bool,
    test_a: &dyn Fn(usize, usize) -> bool,
) -> bool {
    let mut result = true;
    if obj.u8_at(0) == 0 {
        result = bounds_test(target);
    }
    if result && obj.i32_at(4) > 0 {
        let mut idx = obj.i32_at(8);
        while nodes[idx as usize].kind != 2 && nodes[idx as usize].kind != 3 {
            let mut branch = false;
            match nodes[idx as usize].kind {
                7 => {
                    let next = &nodes[(idx + 1) as usize];
                    let vol = volumes[next.kind as usize];
                    branch = test_b(target, vol);
                }
                8 => {
                    let next = &nodes[(idx + 1) as usize];
                    let vol = volumes[next.kind as usize];
                    branch = !test_a(target, vol);
                }
                _ => {}
            }
            idx = if branch {
                nodes[idx as usize].true_index
            } else {
                nodes[idx as usize].false_index
            };
        }
        result = nodes[idx as usize].kind == 2;
    }
    result
}

/// Line 518: second decision-tree evaluation shape, with its own bounds
/// and volume-test seams.
pub fn evaluate_query(
    obj: &Mem,
    nodes: &[TreeNode],
    volumes: &[usize],
    bounds_test: &dyn Fn(&Mem) -> bool,
    test7: &dyn Fn(usize, i32) -> bool,
    test8: &dyn Fn(usize) -> bool,
    volume_arg: i32,
) -> bool {
    let mut result = true;
    if obj.u8_at(0) == 0 {
        result = bounds_test(obj);
    }
    if result && obj.i32_at(4) > 0 {
        let mut idx = obj.i32_at(8);
        while nodes[idx as usize].kind != 2 && nodes[idx as usize].kind != 3 {
            let mut passed = false;
            match nodes[idx as usize].kind {
                7 => {
                    let next = &nodes[(idx + 1) as usize];
                    let vol = volumes[next.kind as usize];
                    passed = test7(vol, volume_arg);
                }
                8 => {
                    let next = &nodes[(idx + 1) as usize];
                    let vol = volumes[next.kind as usize];
                    passed = !test8(vol);
                }
                _ => {}
            }
            idx = if passed {
                nodes[idx as usize].true_index
            } else {
                nodes[idx as usize].false_index
            };
        }
        result = nodes[idx as usize].kind == 2;
    }
    result
}

/// Line 519: compact entries in place: (4|5, 6) pairs are dropped,
/// 7/8 entries carry their following slot with them.
pub fn compact_entries(types: &mut Vec<i32>, count: &mut i32) {
    let mut original = 0i32;
    let removed = *count;
    let mut i = 0i32;
    while i < *count {
        while i < *count
            && *count > 0
            && (i + original + 1) < types.len() as i32
            && (types[(i + original) as usize] == 4 || types[(i + original) as usize] == 5)
            && types[(i + original + 1) as usize] == 6
        {
            original += 2;
            *count -= 2;
        }
        if i + original < removed {
            let source = types[(i + original) as usize];
            types[i as usize] = source;
            if types[i as usize] == 7 || types[i as usize] == 8 {
                let next = types[(i + original + 1) as usize];
                types[(i + 1) as usize] = next;
                i += 1;
            }
        }
        i += 1;
    }
}

/// Record for line 520.
#[derive(Clone, Copy, Default)]
pub struct GraphRecord {
    pub kind: i32,
    pub yes: i32,
    pub no: i32,
}

/// Line 520: build the control graph. Partial draft: the three passes
/// follow the trace; heap arrays are modelled as Vec allocations and the
/// allocation/report calls are seams.
pub fn build_control_graph(
    records: &mut Vec<GraphRecord>,
    count: &mut i32,
    ready: &mut bool,
    first: &mut i32,
    grow: &dyn Fn(&mut Vec<GraphRecord>, i32),
    report_missing: &dyn Fn(),
) {
    if *ready || *count <= 0 {
        return;
    }
    let n = *count;
    let end_index = n + 1;
    let local19 = n + 2;
    if n + 3 >= records.len() as i32 {
        grow(records, n + 10);
    }
    while records.len() < (n + 3) as usize {
        records.push(GraphRecord::default());
    }
    records[n as usize].kind = 1;
    records[(n + 1) as usize].kind = 2;
    records[(n + 2) as usize].kind = 3;
    let stack_cap = (n / 2).max(1) as usize;
    let mut stack = vec![0i32; stack_cap];
    let mut ends = vec![0i32; stack_cap];
    let mut groups = vec![0i32; stack_cap];
    ends[0] = 0;
    let mut depth = 0i32;
    let mut local8 = 1i32;
    // Pass 1: match openers (4/5) with closers (6); 7/8 consume a slot.
    let mut i = 0i32;
    while i < n + 1 {
        match records[i as usize].kind {
            1 => {
                ends[0] = i;
                if depth != 0 {
                    *count = 0;
                    return;
                }
            }
            4 | 5 => {
                depth += 1;
                stack[depth as usize] = local8;
                local8 += 1;
            }
            6 => {
                ends[stack[depth as usize] as usize] = i;
                depth -= 1;
            }
            7 | 8 => {
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    // Pass 2: wire yes/no branches.
    for v in stack.iter_mut() {
        *v = 0;
    }
    groups[0] = 0;
    depth = 1;
    local8 = 1;
    let mut found = false;
    let mut j = 0i32;
    while j < n + 1 {
        match records[j as usize].kind {
            1 => {
                records[j as usize].yes = end_index;
                records[j as usize].no = local19;
            }
            6 => {
                depth -= 1;
                match stack[(depth - 1) as usize] {
                    0 => {
                        records[j as usize].yes = j + 1;
                        records[j as usize].no = j + 1;
                    }
                    5 => {
                        records[j as usize].yes = ends[groups[(depth - 1) as usize] as usize];
                        records[j as usize].no = j + 1;
                    }
                    4 => {
                        records[j as usize].yes = j + 1;
                        records[j as usize].no = ends[groups[(depth - 1) as usize] as usize];
                    }
                    _ => {}
                }
            }
            7 | 8 => {
                if !found {
                    *first = j;
                    found = true;
                }
                match stack[(depth - 1) as usize] {
                    0 => {
                        records[j as usize].yes = n;
                        records[j as usize].no = n;
                    }
                    5 => {
                        records[j as usize].yes = ends[groups[(depth - 1) as usize] as usize];
                        records[j as usize].no = j + 2;
                    }
                    4 => {
                        records[j as usize].yes = j + 2;
                        records[j as usize].no = ends[groups[(depth - 1) as usize] as usize];
                    }
                    _ => {}
                }
                j += 1;
            }
            4 | 5 => {
                stack[depth as usize] = records[j as usize].kind;
                groups[depth as usize] = local8;
                local8 += 1;
                depth += 1;
                records[j as usize].yes = j + 1;
                records[j as usize].no = j + 1;
            }
            _ => {}
        }
        j += 1;
    }
    if !found {
        report_missing();
        *first = end_index;
        *ready = true;
        return;
    }
    // Pass 3: shortcut 7/8 branches through intermediate records.
    let mut kd = *first;
    while kd < n {
        match records[kd as usize].kind {
            7 | 8 => {
                loop {
                    let k = records[records[kd as usize].yes as usize].kind;
                    if k == 7 || k == 8 || k == 2 || k == 3 {
                        break;
                    }
                    let next_yes = records[records[kd as usize].yes as usize].yes;
                    records[kd as usize].yes = next_yes;
                }
                loop {
                    let k = records[records[kd as usize].no as usize].kind;
                    if k == 7 || k == 8 || k == 2 || k == 3 {
                        break;
                    }
                    let next_no = records[records[kd as usize].no as usize].no;
                    records[kd as usize].no = next_no;
                }
            }
            _ => {}
        }
        kd += 1;
    }
    *ready = true;
}

/// Line 521: balance check over entry kinds: 4/5 open, 6 closes, 7/8
/// consume the next slot; a negative balance or a non-zero final balance
/// triggers the debug-break seam.
pub fn check_entry_balance(kinds: &[i32], debug_break: &dyn Fn()) {
    let mut balance = 0i32;
    let mut index = 0usize;
    while index < kinds.len() {
        let k = kinds[index];
        if k == 4 || k == 5 {
            balance += 1;
        } else if k == 6 {
            balance -= 1;
        } else if k == 7 || k == 8 {
            index += 1;
        }
        if balance < 0 {
            debug_break();
        }
        index += 1;
    }
    if balance != 0 {
        debug_break();
    }
}

/// Re-export so callers in this bundle can share the id-array type.
pub type SharedIdArr = IdArr;
