//! Drafts for ledger-G347 lines 385-459 (canon staging block 00c40000).
//! Every unmodelled callee is a named seam parameter; no constant whose
//! value the trace does not fix is invented.

use crate::b109_prelude::Mem;

/// Line 385: store both callback arguments, then store the result of the
/// hash seam called with (a, 0xe04940) at +0x14.
pub fn call_stored_callback(obj: &mut Mem, a: usize, b: usize, hash: &dyn Fn(usize, i32) -> i32) {
    obj.set_ptr(0xc, a);
    obj.set_ptr(0x18, b);
    let r = hash(a, 0xe04940);
    obj.set_i32(0x14, r);
}

/// Line 395: if the member pointer is non-null, call through the seam.
pub fn call_obj_a(obj: &Mem, call: &dyn Fn(usize)) {
    let p = obj.ptr_at(0);
    if p != 0 {
        call(p);
    }
}

/// Line 401: reset the elapsed-time field to zero.
pub fn timer_reset_elapsed(obj: &mut Mem) {
    obj.set_u32(0, 0);
}

/// Line 403: reference assignment. On change: release the old pointee,
/// store the new pointer, then add-ref through the seam at pointee+8.
pub fn assign_ref(obj: &mut Mem, other: usize, release: &dyn Fn(usize), add_ref: &dyn Fn(usize)) {
    let cur = obj.ptr_at(0);
    if cur != other {
        if cur != 0 {
            release(cur);
        }
        obj.set_ptr(0, other);
        let now = obj.ptr_at(0);
        if now != 0 {
            add_ref(now + 8);
        }
    }
}

/// Line 405: set-argument. Order: virtual-call seam, store the argument at
/// +8, then two constant-false tests clear flag bits 1 and 2 at +0x18.
pub fn set_arg(obj: &mut Mem, arg: i32, vcall: &dyn Fn(&mut Mem)) {
    vcall(obj);
    obj.set_i32(8, arg);
    let cond_a = false;
    if cond_a {
        let f = obj.u32_at(0x18) | 1;
        obj.set_u32(0x18, f);
    } else {
        let f = obj.u32_at(0x18) & !1u32;
        obj.set_u32(0x18, f);
    }
    let cond_b = false;
    if cond_b {
        let f = obj.u32_at(0x18) | 2;
        obj.set_u32(0x18, f);
    } else {
        let f = obj.u32_at(0x18) & !2u32;
        obj.set_u32(0x18, f);
    }
}

/// Line 406: destroy entries. For each entry object: destroy it, then free
/// it through the heap seam; afterwards free the entry array itself and the
/// +4 field through the global-free seam.
pub fn destroy_entries(
    obj: &Mem,
    entries: &[usize],
    destroy: &dyn Fn(usize),
    heap_free: &dyn Fn(usize),
    global_free: &dyn Fn(usize),
) {
    for &item in entries {
        if item != 0 {
            destroy(item);
            heap_free(item);
        }
    }
    heap_free(obj.ptr_at(8));
    global_free(obj.ptr_at(4));
}

/// Line 408: while the +0x20 field is non-zero, step through the seam.
pub fn drain_steps(obj: &mut Mem, step: &dyn Fn(&mut Mem)) {
    while obj.i32_at(0x20) != 0 {
        step(obj);
    }
}

/// Line 409: while the int at +0xc is non-zero, call the step seam.
pub fn drain_steps_c(obj: &mut Mem, step: &dyn Fn(&mut Mem)) {
    while obj.i32_at(0xc) != 0 {
        step(obj);
    }
}

/// Line 410: ensure the arena at p+0x24, call the virtual seam, return 0.
pub fn create_and_reset(p: usize, ensure_arena: &dyn Fn(usize), vcall: &dyn Fn(usize)) -> i32 {
    ensure_arena(p + 0x24);
    vcall(p);
    0
}

/// Line 415: forward both constructor arguments to the base seam.
pub fn forward_ctor(a1: i32, a2: i32, base: &dyn Fn(i32, i32)) {
    base(a1, a2);
}

/// Line 416: load-binary that only forwards to the base-class seam.
pub fn load_binary_integer_extra(stream: &mut Mem, base_load: &dyn Fn(&mut Mem)) {
    base_load(stream);
}

/// Line 417: forward the object argument to the registration seam.
pub fn binary_extra_set_object(ap_object: usize, register: &dyn Fn(usize)) {
    register(ap_object);
}

/// Line 419: forward the integer argument to the base seam.
pub fn standin_forward(ai_value: i32, base: &dyn Fn(i32)) {
    base(ai_value);
}

/// Line 420: return the equality seam's result for the other string.
pub fn string_extra_is_equal(other: &[u8], is_equal: &dyn Fn(&[u8]) -> i8) -> i8 {
    let result = is_equal(other);
    result
}

/// Line 421: allocate through the seam, initialise with the global-table
/// handle seam value, return the new object handle.
pub fn create_spawned(alloc: &dyn Fn() -> usize, init: &dyn Fn(usize, usize), table: usize) -> usize {
    let obj = alloc();
    init(obj, table);
    obj
}

/// Growable unsigned-int array used by the keyword/settings appenders.
#[derive(Default)]
pub struct IdArr {
    pub items: Vec<u32>,
}

/// Line 422: append keyword flags. Base-append seam first, then the global
/// string id appended by index, then one entry per flag bit: the first
/// entry goes through the by-index append, the rest through the plain
/// append seam.
pub fn append_keyword_flags(
    obj: &Mem,
    arr: &mut IdArr,
    base_append: &dyn Fn(&mut IdArr),
    global_str: usize,
    intern_by_handle: &dyn Fn(usize) -> u32,
    make_entry: &dyn Fn(&str, bool) -> u32,
) {
    base_append(arr);
    let v6 = intern_by_handle(global_str);
    let idx = arr.items.len() as u32;
    let _ = idx;
    arr.items.push(v6);
    let flags = obj.u32_at(0);
    let names: [&str; 9] = [
        "bAnimated",
        "bHavok",
        "bRagDoll",
        "bComplex",
        "bAddon",
        "bEditorMarker",
        "bDynamic",
        "bArticulated",
        "bIKTarget",
    ];
    for (i, name) in names.iter().enumerate() {
        let bit = (flags & (1u32 << i)) != 0;
        let e = make_entry(name, bit);
        arr.items.push(e);
    }
}

/// Line 423: set the name to the dereferenced global name handle.
pub fn set_name_to_global(obj: &Mem, name_handle: usize, set_name: &dyn Fn(&Mem, usize)) {
    set_name(obj, name_handle);
}

/// Line 424: checked extra-data fetch. Null object -> 0; missing extra
/// data -> 0; type seam mismatch -> 0; otherwise the extra data handle.
pub fn get_extra_data_checked(
    obj: usize,
    name: usize,
    expected_type: usize,
    get_extra: &dyn Fn(usize, usize) -> usize,
    type_of: &dyn Fn(usize) -> usize,
) -> usize {
    let mut result = 0usize;
    if obj != 0 {
        let extra = get_extra(obj, name);
        if extra != 0 && type_of(extra) == expected_type {
            result = extra;
        }
    }
    result
}

/// Line 428: allocate through the seam, initialise with (new, stream),
/// return the new object.
pub fn create_object_with_stream(
    obj: &Mem,
    stream: u32,
    alloc: &dyn Fn() -> usize,
    init: &dyn Fn(&Mem, usize, u32),
) -> usize {
    let p = alloc();
    init(obj, p, stream);
    p
}

/// Line 429: forward to base, then copy the int at +0xb0 and the byte at
/// +0xac into the destination.
pub fn copy_state_forward(obj: &Mem, dst: &mut Mem, size: u32, forward: &dyn Fn(&Mem, &mut Mem, u32)) {
    forward(obj, dst, size);
    let v = obj.i32_at(0xb0);
    dst.set_i32(0xb0, v);
    let c = obj.u8_at(0xac);
    dst.set_u8(0xac, c);
}

/// Line 430: value-node load. Base load, read a value into the +0xb0
/// field; if the stream version field at +4 exceeds 0x18, read the +0xac
/// field through the seam as well.
pub fn value_node_load(
    obj: &mut Mem,
    stream: &mut Mem,
    base_load: &dyn Fn(&mut Mem, &mut Mem),
    read_value: &dyn Fn(&mut Mem) -> i32,
    read_extra: &dyn Fn(&mut Mem, &mut Mem, usize),
) {
    base_load(obj, stream);
    let val = read_value(stream);
    obj.set_i32(0xb0, val);
    if stream.u32_at(4) > 0x18 {
        read_extra(stream, obj, 0xac);
    }
}

/// Line 431: forward the parameter to the child-list reader seam.
pub fn read_child_list(obj: &Mem, param: usize, read: &dyn Fn(&Mem, usize)) {
    read(obj, param);
}

/// Line 432: return 0 when the registration seam fails, else 1.
pub fn register_child_streamables_wrap(obj: &Mem, stream: &mut Mem, register: &dyn Fn(&Mem, &mut Mem) -> bool) -> i8 {
    if !register(obj, stream) {
        return 0;
    }
    1
}

/// Line 433: load with animation callback. Base seam, copy +0xb0 into a
/// local, call the callback seam with it, then write the +0xac byte field
/// through the stream seam.
pub fn load_with_anim_callback(
    obj: &Mem,
    stream: &mut Mem,
    base: &dyn Fn(&mut Mem),
    anim_callback: &dyn Fn(&mut Mem, i32),
    write_byte_field: &dyn Fn(&mut Mem, &Mem, usize),
) {
    base(stream);
    let a = obj.i32_at(0xb0);
    anim_callback(stream, a);
    write_byte_field(stream, obj, 0xac);
}

/// Line 434: equality. Base seam result gates a comparison of the pointer
/// field at +0 and the byte at +0xac.
pub fn equality_with_base(obj: &Mem, other: &Mem, base_eq: &dyn Fn(&Mem, &Mem) -> i8) -> i8 {
    let mut result = base_eq(obj, other);
    if result != 0 {
        result = if obj.ptr_at(0) == other.ptr_at(0) && obj.u8_at(0xac) == other.u8_at(0xac) {
            1
        } else {
            0
        };
    }
    result
}

/// Line 436: trailing-suffix scan over the name at the field modelled here
/// as the `name` argument. Returns whether a non-empty suffix remains and
/// stores its parsed value at +0xb0.
pub fn has_trailing_suffix(
    obj: &mut Mem,
    name: &[u8],
    str_len: &dyn Fn(&[u8]) -> usize,
    parse_int: &dyn Fn(&[u8]) -> i32,
) -> bool {
    let mut found = false;
    let len = str_len(name) as i32;
    let mut i: i32 = 1;
    // Guard order in the trace reads the character before the bound check;
    // for every input where the canon read is in bounds the two orders
    // agree, and the bound-first form avoids the out-of-bounds read.
    while i <= len {
        let c = name[(len - i) as usize];
        if !((0x30..=0x39).contains(&c) || c == 0x23 || c == 0x40) {
            break;
        }
        i += 1;
    }
    let start = (len - i + 1) as usize;
    if start < name.len() {
        found = true;
        obj.set_i32(0xb0, parse_int(&name[start..]));
    }
    found
}

/// Line 439: append the "INISettings" header and total-count strings;
/// returns the array count taken between the two appends.
pub fn add_ini_settings_strings(
    arr: &mut IdArr,
    intern: &dyn Fn(&str) -> u32,
    format_total: &dyn Fn(&str, u32) -> u32,
    count_of: &dyn Fn(&IdArr) -> u32,
) -> u32 {
    let key = intern("INISettings");
    arr.items.push(key);
    let count = count_of(arr);
    let msg = format_total("Total INISettings", count);
    arr.items.push(msg);
    count
}

/// Line 440: store the self handle into the self-pointer field, return 1.
pub fn init_self_pointer(obj: &mut Mem, self_handle: usize) -> i8 {
    obj.set_ptr(0, self_handle);
    1
}

/// Line 441: copy the main name derived from the path at the holder into a
/// 0x40 destination: the text after the first ':' when present, else the
/// literal "MAIN". A null destination makes the whole call a no-op.
pub fn copy_main_name_from_path(_holder: Option<&Mem>, path: Option<&[u8]>, dest: Option<&mut [u8; 0x40]>) {
    let dest = match dest {
        Some(d) => d,
        None => return,
    };
    let mut name: &[u8] = b"MAIN";
    if let Some(p) = path {
        if let Some(colon) = p.iter().position(|&c| c == b':') {
            name = &p[colon + 1..];
        }
    }
    let n = name.len().min(0x3f);
    dest[..n].copy_from_slice(&name[..n]);
    dest[n] = 0;
}

/// Line 442: copy the source text up to (not including) the first ':' into
/// the destination and NUL-terminate at that length.
pub fn copy_string_before_colon(src: Option<&[u8]>, dest: Option<&mut [u8; 0x40]>) {
    let dest = match dest {
        Some(d) => d,
        None => return,
    };
    dest[0] = 0;
    if let Some(p) = src {
        let n = p.iter().position(|&c| c == b':').unwrap_or(p.len());
        let cap = n.min(0x3f);
        dest[..cap].copy_from_slice(&p[..cap]);
        dest[n.min(0x3f)] = 0;
    }
}

/// Setting record for the INI/registry writers (lines 443, 659, 660).
pub struct IniSetting<'a> {
    pub name: Option<&'a [u8]>,
    pub path_after_owner: Option<&'a [u8]>,
    pub data_i: i32,
    pub data_f: f32,
    pub data_u: u32,
    pub data_s: Option<&'a [u8]>,
}

/// Line 443: write one setting through the profile-string seam. The file
/// is opened only when it was closed on entry and closed again afterwards
/// in that case. Formatting follows the kind switch exactly.
pub fn ini_write_setting(
    obj: &mut Mem,
    setting: &IniSetting,
    path: &[u8],
    kind_of: &dyn Fn(&[u8]) -> i32,
    open: &dyn Fn(&mut Mem, i32),
    close: &dyn Fn(&mut Mem),
    write: &dyn Fn(&[u8], &[u8], &[u8], &[u8]) -> bool,
) -> bool {
    let mut result = false;
    let name = match setting.name {
        Some(n) => n,
        None => return false,
    };
    let handle = obj.ptr_at(0) == 0;
    if handle {
        open(obj, 1);
    }
    if obj.ptr_at(0) != 0 {
        let kind = kind_of(name);
        let mut section = [0u8; 0x40];
        copy_main_name_from_path(None, setting.path_after_owner, Some(&mut section));
        let mut key = [0u8; 0x40];
        copy_string_before_colon(Some(name), Some(&mut key));
        let section_s = cstr(&section);
        let key_s = cstr(&key);
        let mut buf = String::new();
        let value: &[u8] = match kind {
            6 => setting.data_s.unwrap_or(b""),
            1 | 3 => {
                buf = format!("{}", setting.data_i);
                buf.as_bytes()
            }
            5 => {
                buf = format!("{:.4}", setting.data_f);
                buf.as_bytes()
            }
            7 => {
                let u = setting.data_u;
                buf = format!("{}, {}, {}", (u >> 24) & 0xff, (u >> 16) & 0xff, (u >> 8) & 0xff);
                buf = buf.replace(", ", ",");
                buf.as_bytes()
            }
            8 => {
                let u = setting.data_u;
                buf = format!(
                    "{},{},{},{}",
                    (u >> 24) & 0xff,
                    (u >> 16) & 0xff,
                    (u >> 8) & 0xff,
                    u & 0xff
                );
                buf.as_bytes()
            }
            _ => {
                buf = format!("{}", setting.data_u);
                buf.as_bytes()
            }
        };
        result = write(section_s, key_s, value, path);
    }
    if handle {
        close(obj);
    }
    result
}

fn cstr(b: &[u8]) -> &[u8] {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    &b[..n]
}

/// Line 444: zero +0x50 and +0x54, copy +0x24 into +0x58, then ensure the
/// arena at +0x50 through the seam.
pub fn reset_arena_fields(obj: &mut Mem, ensure_arena: &dyn Fn(&mut Mem, usize)) {
    obj.set_i32(0x50, 0);
    obj.set_i32(0x54, 0);
    let tmp = obj.i32_at(0x24);
    obj.set_i32(0x58, tmp);
    ensure_arena(obj, 0x50);
}

/// Line 445: forward (object + 0x50) to the sub-object seam.
pub fn forward_offset50(obj_handle: usize, seam: &dyn Fn(usize)) {
    seam(obj_handle + 0x50);
}

/// Line 446: call the stored-callback seam on the child at +0x4c.
pub fn call_stored_callback_on_child(obj: &Mem, call: &dyn Fn(usize)) {
    let child = obj.ptr_at(0x4c);
    call(child);
}

/// Line 453: constructor tail. Base-constructor seam, install the vtable
/// handle seam value, then the four flag bytes in trace order.
pub fn ctor_flag_bytes(obj: &mut Mem, vtable: usize, base_ctor: &dyn Fn(&mut Mem)) {
    base_ctor(obj);
    obj.set_ptr(0, vtable);
    obj.set_u8(0xae, 0);
    obj.set_u8(0xaf, 0xff);
    obj.set_u8(0xad, 0);
    obj.set_u8(0xac, 1);
}

/// Line 454: clone. Allocate through the seam, copy member data through
/// the seam, return the clone.
pub fn clone_object(alloc: &dyn Fn() -> usize, copy_member: &dyn Fn(usize, usize), cloning: usize) -> usize {
    let clone = alloc();
    copy_member(clone, cloning);
    clone
}

/// Line 455: copy state to a target. Forward seam first, then byte +0xae,
/// byte +0xaf, then byte +0xad delivered through the setter seam.
pub fn copy_state_to(
    obj: &Mem,
    target: &mut Mem,
    b: i32,
    forward: &dyn Fn(&Mem, &mut Mem, i32),
    setter: &dyn Fn(&mut Mem, u8),
) {
    forward(obj, target, b);
    let c3 = obj.u8_at(0xae);
    target.set_u8(0xae, c3);
    let c1 = obj.u8_at(0xaf);
    target.set_u8(0xaf, c1);
    let c2 = obj.u8_at(0xad);
    setter(target, c2);
}

/// Line 456: load three booleans from the stream: the first two land in
/// the +0xae / +0xaf flag fields, the third goes to the flag seam.
pub fn load_binary_flags(
    obj: &mut Mem,
    stream: &mut Mem,
    base_load: &dyn Fn(&mut Mem, &mut Mem),
    read_bool: &dyn Fn(&mut Mem) -> bool,
    set_flag: &dyn Fn(&mut Mem, bool),
) {
    base_load(obj, stream);
    let b_first = read_bool(stream);
    obj.set_u8(0xae, b_first as u8);
    let b_second = read_bool(stream);
    obj.set_u8(0xaf, b_second as u8);
    let b_third = read_bool(stream);
    set_flag(obj, b_third);
}

/// Line 458: return 0 when the registration seam fails, else 1 (byte).
pub fn register_child_streamables_byte(obj: &Mem, stream: &mut Mem, register: &dyn Fn(&Mem, &mut Mem) -> bool) -> u8 {
    if !register(obj, stream) {
        return 0;
    }
    1
}

/// Line 459: save the three flag bytes in ae, af, ad order, each staged
/// through a local before the write seam.
pub fn save_flag_fields(obj: &Mem, stream: &mut Mem, base_save: &dyn Fn(&Mem, &mut Mem), write_value: &dyn Fn(&mut Mem, u8)) {
    base_save(obj, stream);
    let value_ae = obj.u8_at(0xae);
    write_value(stream, value_ae);
    let value_af = obj.u8_at(0xaf);
    write_value(stream, value_af);
    let value_ad = obj.u8_at(0xad);
    write_value(stream, value_ad);
}
