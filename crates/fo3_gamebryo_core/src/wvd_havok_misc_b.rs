// Havok-side remaining DX3 rows, part 2. See havok_misc.rs
// for the family note and MAPPING.md.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_UNRESOLVED};

pub use crate::wvd_havok_misc::{HEAP_ALLOC, HEAP_FREE, HEAP_FREE_SIZED};

/// 0x009528c0 - notify fan-out: the count comes from the virtual at
/// byte offset 0x04 of the sub-object at holder +0x14 (caller binds
/// `count_obj` to it; holder at this +0x08). For each index, re-read
/// the holder, take the child pointer at holder +0x44 + 4*i, then its
/// target at +0x08, and run the target's notify method (named seam)
/// with the argument. Null this yields a count of 0.
#[allow(clippy::too_many_arguments)]
pub fn misc_9528c0(
    seam: Seam,
    obj: &mut Obj,
    count_obj: &mut Obj,
    holder: &Obj,
    children: &mut [Obj],
    targets: &mut [Obj],
    this_present: bool,
    arg: i64,
) {
    let holder_id = if this_present { obj.word(0x08) } else { 0 };
    let count = if holder_id != 0 {
        vdispatch(seam, count_obj, 0x04, &[]) as usize
    } else {
        0
    };
    let mut i = 0usize;
    if count > 0 {
        loop {
            if this_present {
                let h = obj.word(0x08);
                if h != 0 {
                    let c = holder.word(0x44 + i * 4);
                    if c != 0 {
                        if let (Some(child), Some(target)) =
                            (children.get_mut(i), targets.get_mut(i))
                        {
                            let d = child.word(0x08);
                            if d != 0 {
                                seam_call(seam, SEAM_UNRESOLVED, target, &[arg]);
                            }
                        }
                    }
                }
            }
            i += 1;
            if i >= count {
                break;
            }
        }
    }
}

/// 0x00952990 - flag query with optional child delegation: when the
/// index is not !0 and does not exceed the counted entries, answer
/// from the child entry when one exists, else from this object's
/// flags at +0x0c. Data block at this +0x08; its count object sits at
/// data +0x14 (count via the named seam), its entry array at +0x44;
/// each entry's object pointer is at entry +0x08 and flags at +0x0c.
#[allow(clippy::too_many_arguments)]
pub fn misc_952990(
    seam: Seam,
    obj: &mut Obj,
    data: &mut Obj,
    entries: &Obj,
    entry_objs: &[Obj],
    index: u32,
    mask: u32,
) -> bool {
    let has = |flags: u32| flags & mask != 0;
    if index != u32::MAX && (index as i64) <= seam_call(seam, SEAM_UNRESOLVED, data, &[]) {
        let entry_id = entries.word((index as usize) * 4);
        if entry_id != 0 {
            if let Some(entry) = entry_objs.get(index as usize) {
                let child_flags = entry.word(0x0c);
                let child_obj = entry.word(0x08);
                if child_obj != 0 {
                    return has(child_flags);
                }
            }
        }
        return has(obj.word(0x0c));
    }
    has(obj.word(0x0c))
}

/// 0x00952e20 - output building: base call 0x0090c5a0; append the
/// global value from 0x00847b50; append the formatted count from
/// 0x00847d30 (count via the link sub-object at this +0x08, named
/// seam); then format once per count through 0x00403230 (buffer and
/// format string are caller premises, ids 0 and `format_id`).
pub fn misc_952e20(
    seam: Seam,
    obj: &mut Obj,
    out: &mut Obj,
    link: &mut Obj,
    out_id: i64,
    table_id: i64,
    format_id: i64,
) {
    seam_call(seam, 0x0090_c5a0, obj, &[out_id]);
    let value = seam_call(seam, 0x0084_7b50, obj, &[table_id]);
    seam_call(seam, SEAM_UNRESOLVED, out, &[value]);
    let count = if obj.word(0x08) != 0 {
        seam_call(seam, SEAM_UNRESOLVED, link, &[])
    } else {
        0
    };
    let text = seam_call(seam, 0x0084_7d30, obj, &[0x00e3_2750, count]);
    seam_call(seam, SEAM_UNRESOLVED, out, &[text]);
    let mut i = 0;
    while i < count {
        seam_call(seam, 0x0040_3230, obj, &[0, 32, format_id, i]);
        i += 1;
    }
}

/// 0x00952f10 - when freeing and the sub-object at +0x00 exists: when
/// its flags word at +0x18 has the high bit clear, free its buffer
/// (at sub +0x00, premise) sized (flags & 0x3fffffff) * 4 with tag
/// 0x17 through 0x008f6d90; free the sub-object; clear the field.
pub fn misc_952f10(seam: Seam, obj: &mut Obj, sub: &mut Obj, free: bool) {
    if free {
        let p = obj.word(0x00) as i64;
        if p != 0 {
            let flags = sub.word(0x18);
            if flags & 0x8000_0000 == 0 {
                let count = (flags & 0x3fff_ffff) as i64;
                let buffer = sub.word(0x00) as i64;
                seam_call(seam, HEAP_FREE_SIZED, sub, &[buffer, count * 4, 0x17]);
            }
            seam_call(seam, HEAP_FREE, obj, &[p]);
        }
        obj.set_word(0x00, 0);
    }
}

/// Shared shape of 0x00954310 / 0x00954340 / 0x009543e0: the service
/// pointer is read from the containing object at a negative offset
/// (caller binds `service` and its id); when it exists, run
/// 0x00953550 with (arg, global slot, global name).
fn service_dispatch(
    seam: Seam,
    obj: &mut Obj,
    service: &mut Obj,
    service_id: i64,
    arg: i64,
    slot: i64,
    name: i64,
) {
    if service_id != 0 {
        seam_call(seam, 0x0095_3550, service, &[arg, slot, name]);
        let _ = obj;
    }
}

/// 0x00954310 - service at this -0x50; globals 0x011698e4 / 0x00e32764.
pub fn misc_954310(seam: Seam, obj: &mut Obj, service: &mut Obj, service_id: i64, arg: i64) {
    service_dispatch(seam, obj, service, service_id, arg, 0x0116_98e4, 0x00e3_2764);
}

/// 0x00954340 - service at this -0x54; globals 0x01169914 / 0x00e32744.
pub fn misc_954340(seam: Seam, obj: &mut Obj, service: &mut Obj, service_id: i64, arg: i64) {
    service_dispatch(seam, obj, service, service_id, arg, 0x0116_9914, 0x00e3_2744);
}

/// 0x009543e0 - service at this -0x5c; globals 0x01169984 / 0x00e3277c.
pub fn misc_9543e0(seam: Seam, obj: &mut Obj, service: &mut Obj, service_id: i64, arg: i64) {
    service_dispatch(seam, obj, service, service_id, arg, 0x0116_9984, 0x00e3_277c);
}

/// 0x009543b0 - host is this -0x58 (caller binds `host`); when the
/// host's owner at +0x00 exists and the event's object at +0x0c exists
/// with a type other than 11 (type via the named seam), forward the
/// event to the owner through 0x00953330.
pub fn misc_9543b0(
    seam: Seam,
    obj: &mut Obj,
    host: &Obj,
    owner: &mut Obj,
    event: &Obj,
    event_obj: &mut Obj,
    event_id: i64,
) {
    let _ = obj;
    if host.word(0x00) != 0 {
        let object_id = event.word(0x0c);
        if object_id != 0 {
            let ty = seam_call(seam, SEAM_UNRESOLVED, event_obj, &[]);
            if ty != 11 {
                seam_call(seam, 0x0095_3330, owner, &[event_id]);
            }
        }
    }
}

/// 0x00959c40 - forward the field at +0x10 with the constant 0x12a and
/// the value through 0x009a1770.
pub fn misc_959c40(seam: Seam, obj: &mut Obj, value: i64) {
    let field = obj.word(0x10) as i64;
    seam_call(seam, 0x009a_1770, obj, &[field, 0x12a, value]);
}

/// 0x0095b0c0 - dispatch byte offset 0x0c on the object at this +0x0c
/// with the argument; return the argument unchanged.
pub fn misc_95b0c0(seam: Seam, obj: &mut Obj, target: &mut Obj, arg: i64) -> i64 {
    let _ = obj.word(0x0c);
    vdispatch(seam, target, 0x0c, &[arg]);
    arg
}

/// 0x00950c20 - convex shape creation: when the input exists, build
/// the points view (points at input +0x08, count at +0x0c, stride
/// 0x10), allocate the shape through the context allocator (tag 0x27)
/// and construct it via 0x009e8750 with the global tolerance premise;
/// set its radius at +0x10 from the global premise; attach through
/// the table function (premise `attach_fn`), release the shape
/// reference inline (size u16 at +0x04 gates it; references i16 at
/// +0x06 decrement; on zero the destroy function premise runs), then
/// notify through the table function premise.
#[allow(clippy::too_many_arguments)]
pub fn misc_950c20(
    seam: Seam,
    obj: &mut Obj,
    input: &Obj,
    input_id: i64,
    shape: &mut Obj,
    shape_size: i64,
    tolerance: f32,
    radius: f32,
    attach_fn: u32,
    destroy_fn: u32,
    notify_fn: u32,
) {
    if input_id == 0 {
        return;
    }
    let points = input.word(0x08) as i64;
    let count = input.word(0x0c) as i64;
    let options = input.word(0x14) as i64;
    let shape_id = seam_call(seam, 0x008f_6d30, obj, &[shape_size, 0x27]);
    seam_call(
        seam,
        0x009e_8750,
        shape,
        &[points, count, 0x10, options, tolerance.to_bits() as i64],
    );
    shape.set_f32(0x10, radius);
    seam_call(seam, attach_fn, obj, &[shape_id]);
    if shape.u16_at(0x04) != 0 {
        let refs = (shape.u16_at(0x06) as i16).wrapping_sub(1);
        shape.set_u16(0x06, refs as u16);
        if refs == 0 {
            seam_call(seam, destroy_fn, shape, &[1]);
        }
    }
    seam_call(seam, notify_fn, obj, &[input_id]);
}

/// 0x00951ed0 - argument building: base call 0x0090c5a0; append the
/// global value (0x00847b50); pick the transform (node at this +0x08,
/// its transform at node +0x20; the global transform premise when
/// absent); build the local matrix through 0x0056ac90 and the scaled
/// position (components at transform +0x30..+0x3c times the global
/// scale premise); append the position value (0x00823dc0) and the
/// matrix value (0x00823bc0); finally, when this, node, its chain at
/// node +0x18 and the chain callback at +0x08 all exist, dispatch
/// byte offset 0x60 on the callback. Appends grow via 0x00555790
/// (capacity u16 at args +0x08, count u16 at +0x0a, growth u16 at
/// +0x0e) and store via 0x005b3880.
#[allow(clippy::too_many_arguments)]
pub fn misc_951ed0(
    seam: Seam,
    obj: &mut Obj,
    args_obj: &mut Obj,
    local: &mut Obj,
    transform: &Obj,
    callback: &mut Obj,
    args_id: i64,
    table_id: i64,
    scale: f64,
    this_present: bool,
    node_present: bool,
    chain_present: bool,
) {
    fn append(seam: Seam, args_obj: &mut Obj, v: i64) {
        let index = args_obj.u16_at(0x0a) as i64;
        if index >= args_obj.u16_at(0x08) as i64 {
            let grown = index + args_obj.u16_at(0x0e) as i64;
            seam_call(seam, 0x0055_5790, args_obj, &[grown]);
        }
        seam_call(seam, 0x005b_3880, args_obj, &[index, v]);
    }
    seam_call(seam, 0x0090_c5a0, obj, &[args_id]);
    let v = seam_call(seam, 0x0084_7b50, obj, &[table_id]);
    append(seam, args_obj, v);
    seam_call(seam, 0x0056_ac90, local, &[0]);
    for i in 0..3 {
        let c = transform.f32_at(0x30 + i * 4) as f64;
        local.set_f32(0x24 + i * 4, (c * scale) as f32);
    }
    let v = seam_call(seam, 0x0082_3dc0, local, &[0x00e3_47dc]);
    append(seam, args_obj, v);
    let v = seam_call(seam, 0x0082_3bc0, local, &[0x00e3_47d8]);
    append(seam, args_obj, v);
    if this_present && node_present && chain_present {
        vdispatch(seam, callback, 0x60, &[args_id]);
    }
}

/// 0x0094d910 - chained creation call: run the sibling call
/// 0x00910e70 with the argument; resolve the result through this
/// object's virtual at byte offset 0xb4 (slot 45 of the shared base
/// layout, identified from the sibling canon body that declares it)
/// with the argument pointer; when a result exists, fill the state
/// cell through the free call 0x00979ae0 (the seam owner writes the
/// state word at cell +0x00); when the argument's version word at
/// +0x04 is below 2, clear the result word at +0x08 and release the
/// state object (named remove-reference seam), otherwise store the
/// state into the result word at +0x08.
pub fn misc_94d910(
    seam: Seam,
    obj: &mut Obj,
    arg: &Obj,
    result: &mut Obj,
    state_obj: &mut Obj,
    cell: &mut Obj,
    arg_id: i64,
) {
    seam_call(seam, 0x0091_0e70, obj, &[arg_id]);
    let result_id = vdispatch(seam, obj, 0xb4, &[arg_id]);
    if result_id != 0 {
        seam_call(seam, 0x0097_9ae0, obj, &[arg_id]);
        let state = cell.word(0x00);
        if arg.word(0x04) < 2 {
            result.set_word(0x08, 0);
            seam_call(seam, SEAM_UNRESOLVED, state_obj, &[]);
        } else {
            result.set_word(0x08, state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn misc_94d910_version_branches() {
        let mut seam = |c: u32, o: &mut Obj, _a: &[i64]| -> i64 {
            if c == 0x0097_9ae0 {
                // the callee fills the state cell through its pointer;
                // the test seam cannot see the cell, so emulate via obj
                let _ = o;
                0
            } else {
                0x500
            }
        };
        let mut o = Obj::new(None);
        let mut arg = Obj::new(None);
        let mut result = Obj::new(None);
        let mut state_obj = Obj::new(None);
        let mut cell = Obj::new(None);
        cell.set_word(0x00, 0x777);
        arg.set_word(0x04, 3);
        misc_94d910(&mut seam, &mut o, &arg, &mut result, &mut state_obj, &mut cell, 0x10);
        assert_eq!(result.word(0x08), 0x777, "version >= 2 stores the state");
        arg.set_word(0x04, 1);
        result.set_word(0x08, 0x999);
        misc_94d910(&mut seam, &mut o, &arg, &mut result, &mut state_obj, &mut cell, 0x10);
        assert_eq!(result.word(0x08), 0, "version < 2 clears the result word");
    }

    #[test]
}