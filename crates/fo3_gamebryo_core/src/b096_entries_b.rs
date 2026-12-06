//! Bundle B096, part 5: diagnostic string builders, guarded
//! scope exit, byte-swap read helper, listener fan-out and
//! the node collectors of the 0x00CA staging block.

use std::ptr;

// ---------------------------------------------------------------------------
// Line 256: subpart diagnostics (VA 00912040).
// ---------------------------------------------------------------------------

/// String array seam operations for the diagnostic builders.
pub struct StringArraySeams {
    pub append: fn(*mut u8, *mut u8),
    pub append_reference: fn(*mut u8, *mut u8),
    pub format_name: fn(*const u8) -> *mut u8,
    pub format_count: fn(&str, u32) -> *mut u8,
    pub format_index: fn(&str, u32) -> *mut u8,
    pub format_text: fn(&str, *const u8) -> *mut u8,
    pub format_flag: fn(&str, bool) -> *mut u8,
}

/// One diagnostic entry: float at 0, packed byte at 0x08.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiagEntry {
    pub f0: f32,
    pub _pad_0x04: u32,
    pub f8: u32,
}

/// Entry table: count and entry pointer.
#[repr(C)]
pub struct DiagTable {
    pub count: u32,
    pub entries: *const DiagEntry,
}

/// Sub-object: its table pointer sits at 0x84 in the
/// original's layout, modelled as a direct field here.
#[repr(C)]
pub struct DiagSub {
    pub table: *const DiagTable,
}

/// Owner: the sub-object pointer at 0x08.
#[repr(C)]
pub struct DiagOwner {
    pub _pad_0x00: [u8; 0x08],
    pub sub_0x08: *const DiagSub,
}

/// Appends the header strings, then for at most 5 entries:
/// the part label, the value object, the material name from
/// the seam table indexed by `f8 & 0x1f`, and the two flag
/// strings for bits 5 and 6 of `f8`.
pub unsafe fn append_subpart_diagnostics(
    this: *const DiagOwner,
    output: *mut u8,
    name_word: *const u8,
    material_names: *const *const u8,
    seams: &StringArraySeams,
    base_call: fn(*mut u8),
    value_append: fn(f32, *mut u8),
) {
    unsafe {
        base_call(output);
        let name = (seams.format_name)(name_word);
        (seams.append_reference)(output, name);
        let sub: *const DiagSub = if this.is_null() { ptr::null() } else { (*this).sub_0x08 };
        let mut count = (*(*sub).table).count;
        let text = (seams.format_count)("Subparts", count);
        (seams.append_reference)(output, text);
        if count > 5 {
            count = 5;
        }
        let mut i: u32 = 0;
        while i < count {
            (seams.append)(output, (seams.format_index)("Part", i));
            let entry = *(*(*sub).table).entries.add(i as usize);
            value_append(entry.f0, output);
            let mat_name = *material_names.add((entry.f8 & 0x1f) as usize);
            (seams.append)(output, (seams.format_text)("MATERIAL", mat_name));
            let platform = ((entry.f8 >> 5) & 1) != 0;
            (seams.append)(output, (seams.format_flag)("PLATFORM", platform));
            let stairs = ((entry.f8 >> 6) & 1) != 0;
            (seams.append)(output, (seams.format_flag)("STAIRS", stairs));
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 348: subpart names (VA 00ab0910).
// ---------------------------------------------------------------------------

/// One mark: number, heading and the position string source.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mark {
    pub number: u32,
    pub heading: i32,
    pub pos_source: *const u8,
}

/// Mark list owner.
#[repr(C)]
pub struct MarkList {
    pub count: u32,
    pub marks: *const Mark,
}

/// Seams for the subpart names body.
pub struct MarkSeams {
    pub base_call: fn(*mut u8, *mut u8),
    pub append_reference: fn(*mut u8, *mut u8),
    pub append: fn(*mut u8, *mut u8),
    pub global_string: fn(*const u8) -> *mut u8,
    pub format_pair: fn(&str, u32) -> *mut u8,
    pub format_float: fn(&str, f32) -> *mut u8,
    pub mark_pos: fn(*const Mark, &str) -> *mut u8,
}

/// Appends the header reference, the count reference, then
/// per mark: the label, the number string, the position
/// string and the heading string (heading / 1000.0 as float).
pub unsafe fn append_subpart_names(
    this: *const MarkList,
    strings: *mut u8,
    global_word: *const u8,
    seams: &MarkSeams,
) {
    unsafe {
        (seams.base_call)(this as *mut u8, strings);
        (seams.append_reference)(strings, (seams.global_string)(global_word));
        let count = (*this).count;
        (seams.append_reference)(strings, (seams.format_pair)("iMarks", count));
        let mut i: u32 = 0;
        while i < count {
            (seams.append)(strings, (seams.format_pair)("Mark", i));
            let mark = *(*this).marks.add(i as usize);
            let mark_number = mark.number;
            (seams.append)(strings, (seams.format_pair)(" Number", mark_number));
            (seams.append)(strings, (seams.mark_pos)(&mark, " Pos"));
            (seams.append)(
                strings,
                (seams.format_float)(" Heading", (mark.heading as f64 / 1000.0) as f32),
            );
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 257: guarded scope body (VA 00912360).
// ---------------------------------------------------------------------------

/// Constructs the guard through the seam, runs the body
/// call, then decrements the global counter seam by one.
/// The guard's own teardown is the seam's responsibility,
/// matching the original's stack-guard lifetime.
pub fn guarded_scope(
    this: *mut u8,
    make_guard: fn(*mut u8) -> *mut u8,
    body: fn(),
    counter: &mut i32,
) {
    let _guard = make_guard(this);
    body();
    *counter -= 1;
}

// ---------------------------------------------------------------------------
// Line 261: endian-aware block read (VA 009126d0).
// ---------------------------------------------------------------------------

/// Argument block of line 261.
#[repr(C)]
pub struct ReadArg {
    pub _pad_0x00: [u8; 0x04],
    pub kind_0x04: u32,
    pub _pad_0x08: [u8; 0x1d],
    pub flag_0x1e5: u8,
    pub _pad_0x1e6: [u8; 0x66],
    pub sub_0x24c: *mut ReadSub,
}

/// Sub-object with the read entry and the position word.
#[repr(C)]
pub struct ReadSub {
    pub pos_0x04: i32,
    pub read: fn(*mut ReadSub, *mut u32, i32, i32, i32) -> i32,
}

/// Reads a block through the sub-object: size comes from the
/// seam; when the argument kind is below 4 the size drops by
/// 0x10; the read result is added to the sub position; when
/// the flag byte is not 1 and the kind is at least 4, words
/// 8..11 of the block are byte-swapped. Returns the size.
pub unsafe fn endian_block_read(
    arg: *const ReadArg,
    get_block: fn(&mut *mut u32) -> *mut u32,
    block_size: fn() -> i32,
) -> i32 {
    unsafe {
        let mut c: *mut u32 = ptr::null_mut();
        let p = get_block(&mut c);
        let mut size: i32 = 0;
        if !p.is_null() {
            size = block_size();
            if (*arg).kind_0x04 < 4 {
                size -= 0x10;
            }
            let sub = (*arg).sub_0x24c;
            let r = ((*sub).read)(sub, p, size, 0, 0);
            (*sub).pos_0x04 += r;
            if (*arg).flag_0x1e5 != 1 && (*arg).kind_0x04 >= 4 {
                for k in 8..12 {
                    let slot = p.add(k);
                    *slot = (*slot).swap_bytes();
                }
            }
        }
        size
    }
}

// ---------------------------------------------------------------------------
// Line 262: fan-out to slot-54 callables (VA 00912760).
// ---------------------------------------------------------------------------

/// Inner table: entries at 0x98, count at 0xa0.
#[repr(C)]
pub struct CallableTable {
    pub _pad_0x00: [u8; 0x98],
    pub entries: *const CallableEntry,
    pub count: i32,
}

/// One entry: the callable pointer is its first word.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableEntry {
    pub callable: *mut u8,
}

/// Owner whose word at 0x08 holds the table.
#[repr(C)]
pub struct FanoutOwner {
    pub _pad_0x00: [u8; 0x08],
    pub inner_0x08: *const CallableTable,
}

/// For each entry, re-reads the table through the guarded
/// accessor (the shared empty entry seam stands in when the
/// owner or inner is null) and calls slot-54 on non-null
/// callables; the tail call runs afterwards regardless.
pub unsafe fn fanout_call(
    this: *const FanoutOwner,
    value: i32,
    empty_entry: *const CallableEntry,
    slot54: fn(*mut u8, i32),
    tail: fn(*const FanoutOwner, i32),
) {
    unsafe {
        let count: i32 = if !this.is_null() && !(*this).inner_0x08.is_null() {
            (*(*this).inner_0x08).count
        } else {
            0
        };
        let mut i: i32 = 0;
        while i < count {
            let slot: *const CallableEntry =
                if !this.is_null() && !(*this).inner_0x08.is_null() {
                    (*(*this).inner_0x08).entries.add(i as usize)
                } else {
                    empty_entry
                };
            let callable = (*slot).callable;
            if !callable.is_null() {
                slot54(callable, value);
            }
            i += 1;
        }
        tail(this, value);
    }
}

// ---------------------------------------------------------------------------
// Line 272: shader node collector (VA 00917f90).
// ---------------------------------------------------------------------------

/// Geometry node seam view.
#[repr(C)]
pub struct GeomNode {
    pub shader: *const ShaderObj,
    pub children: *const *mut GeomNode,
    pub child_count: u16,
    pub is_node: bool,
}

/// Shader object: data pointer.
#[repr(C)]
pub struct ShaderObj {
    pub data: *const ShaderData,
}

/// Shader data: pass count, passes, extra count, extras.
#[repr(C)]
pub struct ShaderData {
    pub pass_count: i32,
    pub passes: *const ShaderPass,
    pub extra_count: i32,
    pub extras: *const *const ExtraObj,
}

/// One pass: holder then object.
#[repr(C)]
pub struct ShaderPass {
    pub holder: *const PassHolder,
}

/// Pass holder: the object pointer.
#[repr(C)]
pub struct PassHolder {
    pub object: *const KindObj,
}

/// Extra object: the kinded object pointer.
#[repr(C)]
pub struct ExtraObj {
    pub object: *const KindObj,
}

/// Object with a kind query.
#[repr(C)]
pub struct KindObj {
    pub kind: i32,
}

/// Collects the node when the cast seam yields an object
/// whose shader data exists, every pass object has kind 11
/// and at least one extra object has a kind other than 11;
/// then recurses into the children in order.
pub unsafe fn collect_shader_nodes(
    node: *mut GeomNode,
    array: *mut u8,
    cast: fn(*mut GeomNode) -> *mut GeomNode,
    add: fn(*mut u8, *mut GeomNode),
) {
    unsafe {
        if node.is_null() {
            return;
        }
        let cast_result = cast(node);
        if !cast_result.is_null() && !(*cast_result).shader.is_null() {
            let data = (*(*cast_result).shader).data;
            if !data.is_null() {
                let mut all_kind11 = true;
                let mut i: i32 = 0;
                while i < (*data).pass_count {
                    if !all_kind11 {
                        break;
                    }
                    let pass_obj = (*(*(*data).passes.add(i as usize)).holder).object;
                    all_kind11 = (*pass_obj).kind == 11;
                    i += 1;
                }
                let mut any_other = false;
                let mut j: i32 = 0;
                while j < (*data).extra_count {
                    if any_other {
                        break;
                    }
                    let extra = *(*data).extras.add(j as usize);
                    any_other = (*(*extra).object).kind != 11;
                    j += 1;
                }
                if all_kind11 && any_other {
                    add(array, node);
                }
            }
        }
        if (*node).is_node {
            let mut k: u32 = 0;
            while k < (*node).child_count as u32 {
                collect_shader_nodes(*(*node).children.add(k as usize), array, cast, add);
                k += 1;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Line 273: mixed type node collector (VA 00918100).
// ---------------------------------------------------------------------------

/// List node of line 273: entry count, entries, holder count,
/// holders and the word at 0x0c copied out.
#[repr(C)]
pub struct MixedNode {
    pub word_0x0c: usize,
    pub entry_count: i32,
    pub entries: *const MixedEntry,
    pub holder_count: i32,
    pub holders: *const *const MixedHolder,
}

/// One entry: holder then shape.
#[repr(C)]
pub struct MixedEntry {
    pub holder: *const MixedHolder,
}

/// Holder: the shape pointer.
#[repr(C)]
pub struct MixedHolder {
    pub shape: *const KindObj,
}

/// For each list node: when not all entries have type 11
/// and no holder has a type other than 11, adds the node's
/// word at 0x0c (or 0 for a null node) to the output.
pub unsafe fn collect_mixed_type_nodes(
    nodes: *const *const MixedNode,
    count: i32,
    out: *mut u8,
    add: fn(*mut u8, usize),
) {
    unsafe {
        let mut i: i32 = 0;
        while i < count {
            let node = *nodes.add(i as usize);
            let mut all_type11 = true;
            let mut j: i32 = 0;
            while j < (*node).entry_count && all_type11 {
                let shape = (*(*(*node).entries.add(j as usize)).holder).shape;
                all_type11 = (*shape).kind == 11;
                j += 1;
            }
            let mut other = false;
            let mut k: i32 = 0;
            while k < (*node).holder_count && !other {
                let shape = (*(*(*node).holders.add(k as usize))).shape;
                other = (*shape).kind != 11;
                k += 1;
            }
            if !all_type11 && !other {
                add(out, if node.is_null() { 0 } else { (*node).word_0x0c });
            }
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 274: leaf object collector (VA 00918270).
// ---------------------------------------------------------------------------

/// Leaf link seam state.
#[repr(C)]
pub struct LeafLink {
    pub item: *mut LeafItem,
    pub next: *mut LeafLink,
    pub has_item: bool,
}

/// Leaf item: the body pointer source.
#[repr(C)]
pub struct LeafItem {
    pub body_holder: *const BodyHolder,
}

/// Body holder: body pointer and fallback word pointer.
#[repr(C)]
pub struct BodyHolder {
    pub body: *const BodyObj,
    pub fallback: *const BodyObj,
}

/// Body object: type pointer.
#[repr(C)]
pub struct BodyObj {
    pub ty: *const KindObj,
}

/// Leaf: the object word and the first link.
#[repr(C)]
pub struct Leaf {
    pub object: usize,
    pub links: *mut LeafLink,
}

/// Walks the link chain collecting bodies whose type is not
/// 12; a type-12 body marks the search found and stops the
/// collection for that body. When the cast seam fails or any
/// body was collected, and nothing was found, the leaf object
/// goes to the first output and the bodies to the second.
pub unsafe fn collect_leaf_objects(
    leaf: *const Leaf,
    out_objects: *mut u8,
    out_bodies: *mut u8,
    find_root: fn(usize) -> usize,
    cast: fn(usize) -> bool,
    add: fn(*mut u8, usize),
) {
    unsafe {
        if leaf.is_null() {
            return;
        }
        let root_value = find_root((*leaf).object);
        let cast_ok = cast(root_value);
        let mut found = false;
        let mut bodies: [usize; 64] = [0; 64];
        let mut body_count: usize = 0;
        let mut link = (*leaf).links;
        while !link.is_null() && (*link).has_item && !found {
            let item = (*link).item;
            if !item.is_null() {
                let holder = (*item).body_holder;
                if !holder.is_null() {
                    let ty: *const KindObj = if !(*holder).body.is_null() {
                        (*(*holder).body).ty
                    } else if !(*holder).fallback.is_null() {
                        (*(*holder).fallback).ty
                    } else {
                        ptr::null()
                    };
                    if !ty.is_null() && (*ty).kind == 12 {
                        found = true;
                    } else if !ty.is_null() {
                        if body_count < bodies.len() {
                            bodies[body_count] = (*holder).body as usize;
                            body_count += 1;
                        }
                    }
                }
            }
            link = (*link).next;
        }
        if (!cast_ok || body_count > 0) && !found {
            add(out_objects, (*leaf).object);
            let mut index: usize = 0;
            while index < body_count {
                add(out_bodies, bodies[index]);
                index += 1;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Line 275: clear and free entries (VA 009191f0).
// ---------------------------------------------------------------------------

/// Owner of line 275: array base word at 0x08 relative to
/// the modelled fields, plus the two trailing words.
#[repr(C)]
pub struct ClearFreeOwner {
    pub vtable: usize,
    pub array_base: *mut u8,
    pub count: i32,
    pub _pad_0x0c: [u8; 0x1c],
    pub word_0x28: i32,
    pub word_0x2c: i32,
}

/// Frees each entry (entry call then deallocate), then —
/// when the count word is non-zero — calls the array slot-8
/// virtual with the count and zeroes array words 1, 3, 2 in
/// that order; finally zeroes the words at 0x28 and 0x2c.
pub unsafe fn clear_and_free_entries(
    this: *mut ClearFreeOwner,
    entry_call: fn(*mut u8),
    deallocate: fn(*mut u8),
    array_vf08: fn(*mut u8, i32),
) {
    unsafe {
        let mut i: u32 = 0;
        while i < (*this).count as u32 {
            let p = *((*this).array_base.add((i as usize) * 4) as *const *mut u8);
            if !p.is_null() {
                entry_call(p);
                deallocate(p);
            }
            i += 1;
        }
        let arr = ptr::addr_of_mut!((*this).vtable) as *mut usize;
        if (*this).count != 0 {
            array_vf08(arr as *mut u8, (*this).count);
            *arr.add(1) = 0;
            *arr.add(3) = 0;
            *arr.add(2) = 0;
        }
        (*this).word_0x28 = 0;
        (*this).word_0x2c = 0;
    }
}

// ---------------------------------------------------------------------------
// Line 277: gated notify (VA 0091a280).
// ---------------------------------------------------------------------------

/// When the disabled byte is zero, runs the predicate call;
/// on a true result packs the notification word through the
/// pack seam (bytes 0x1e, 0x82, 0, 0x14) and notifies the
/// target. Returns the predicate result (0 when disabled).
pub fn gated_notify(
    disabled: u8,
    arg: *mut u8,
    this: *mut u8,
    predicate: fn(*mut u8, *mut u8) -> u8,
    pack: fn(u8, u8, u8, u8) -> u32,
    notify: fn(*mut u8, *mut u8, u32),
) -> u8 {
    let mut r: u8 = 0;
    if disabled == 0 {
        let b = predicate(this, arg);
        if b != 0 {
            let p = pack(0x1e, 0x82, 0, 0x14);
            notify(arg, this, p);
        }
        r = b;
    }
    r
}

// ---------------------------------------------------------------------------
// Line 278: notify all in reverse (VA 0091a580).
// ---------------------------------------------------------------------------

/// Context block handed to each item.
#[repr(C)]
pub struct NotifyCtx {
    pub a1: i32,
    pub this_ptr: *mut u8,
    pub a2: u8,
}

/// Iterates the items from the last index down to 0, calling
/// the item virtual seam with the context for non-null
/// items.
pub unsafe fn notify_all(
    items: *const *mut u8,
    count: i32,
    value: i32,
    flag: u8,
    this: *mut u8,
    call: fn(*mut u8, *const NotifyCtx),
) {
    unsafe {
        let ctx = NotifyCtx { a1: value, this_ptr: this, a2: flag };
        let mut i: i32 = count - 1;
        while i >= 0 {
            let p = *items.add(i as usize);
            if !p.is_null() {
                call(p, &ctx);
            }
            i -= 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 279: conditional float store (VA 0091b6d0).
// ---------------------------------------------------------------------------

/// Owner whose word at 0x04 may point at the float slot
/// block (float at +0x1c).
#[repr(C)]
pub struct FloatStoreOwner {
    pub _word_0x00: u32,
    pub target_0x04: *mut u8,
}

/// When the target word is non-zero, stores the value into
/// the float at target + 0x1c.
pub unsafe fn set_field_value(this: *const FloatStoreOwner, value: f32) {
    unsafe {
        if !(*this).target_0x04.is_null() {
            *((*this).target_0x04.add(0x1c) as *mut f32) = value;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 281: dispatch on child kind (VA 0091b810, recovered).
// ---------------------------------------------------------------------------

/// Object whose child pointer is the second word.
#[repr(C)]
pub struct DispatchObj {
    pub _word_0x00: u32,
    pub child: *mut u8,
}

/// When the object and child are non-null and the value is
/// not 1.0, dispatches on the child's kind seam: 0 goes to
/// handler A; 1, 2 and 7 go to handler B; anything else does
/// nothing.
pub unsafe fn dispatch_on_child_kind(
    value: f32,
    obj: *const DispatchObj,
    kind_of: fn(*mut u8) -> u32,
    handler_a: fn(f32, *mut u8),
    handler_b: fn(f32, *mut u8),
) {
    unsafe {
        if !obj.is_null() && !(*obj).child.is_null() && value != 1.0 {
            match kind_of((*obj).child) {
                0 => handler_a(value, (*obj).child),
                1 | 2 | 7 => handler_b(value, (*obj).child),
                _ => {}
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Line 283: record insert with lookup (VA 0091bb00).
// ---------------------------------------------------------------------------

/// Record owner state of line 283.
#[repr(C)]
pub struct InsertOwner {
    pub ctx: *const InsertCtx,
}

/// Insert context: collection pointer and score word.
#[repr(C)]
pub struct InsertCtx {
    pub coll: *mut u8,
    pub score: u32,
}

/// Inserts a record: a null record is allocated through the
/// seam; the collection lookup (when a collection exists)
/// fills the record and drops the item reference; the score
/// is copied; the sub-record init and the owner store calls
/// run last, in that order.
pub unsafe fn record_insert(
    this: *mut InsertOwner,
    record: *mut u8,
    key_value: i32,
    allocate_record: fn() -> *mut u8,
    lookup: fn(*mut u8, i32) -> *mut u8,
    fill_record: fn(*mut u8, *mut u8),
    remove_reference: fn(*mut u8),
    set_score: fn(*mut u8, u32),
    sub_init: fn(*mut u8, *mut u8),
    store: fn(*mut InsertOwner, *mut u8, i32),
) -> *mut u8 {
    unsafe {
        let c = (*this).ctx;
        let mut rec = record;
        if rec.is_null() {
            rec = allocate_record();
        }
        let coll = (*c).coll;
        let k = key_value;
        let item = if !coll.is_null() { lookup(coll, k) } else { ptr::null_mut() };
        if !item.is_null() {
            fill_record(rec, item);
            remove_reference(item);
        }
        set_score(rec, (*c).score);
        sub_init(rec, rec);
        store(this, rec, k);
        rec
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};

    static N: AtomicI32 = AtomicI32::new(0);

    #[test]
    fn gated_notify_paths() {
        fn pack(a: u8, b: u8, c: u8, d: u8) -> u32 {
            ((d as u32) << 24) | ((a as u32) << 16) | ((b as u32) << 8) | c as u32
        }
        let r = gated_notify(1, ptr::null_mut(), ptr::null_mut(), |_, _| 1, pack, |_, _, _| {
            N.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(r, 0);
        N.store(0, Ordering::SeqCst);
        let r = gated_notify(0, ptr::null_mut(), ptr::null_mut(), |_, _| 1, pack, |_, _, p| {
            assert_eq!(p, 0x141e_8200);
            N.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(r, 1);
        assert_eq!(N.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn notify_all_reverse_order() {
        static LAST: AtomicI32 = AtomicI32::new(0);
        let items: [*mut u8; 3] = [1 as *mut u8, ptr::null_mut(), 3 as *mut u8];
        LAST.store(0, Ordering::SeqCst);
        unsafe {
            notify_all(items.as_ptr(), 3, 5, 1, ptr::null_mut(), |p, ctx: *const NotifyCtx| {
                assert_eq!((*ctx).a1, 5);
                LAST.fetch_add(p as i32, Ordering::SeqCst);
            })
        };
        assert_eq!(LAST.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn dispatch_kinds() {
        static A: AtomicI32 = AtomicI32::new(0);
        static B: AtomicI32 = AtomicI32::new(0);
        let obj = DispatchObj { _word_0x00: 0, child: 0x8 as *mut u8 };
        unsafe {
            dispatch_on_child_kind(
                2.0,
                &obj,
                |_| 7,
                |_, _| {
                    A.fetch_add(1, Ordering::SeqCst);
                },
                |_, _| {
                    B.fetch_add(1, Ordering::SeqCst);
                },
            )
        };
        assert_eq!(B.load(Ordering::SeqCst), 1);
        assert_eq!(A.load(Ordering::SeqCst), 0);
        unsafe {
            dispatch_on_child_kind(
                1.0,
                &obj,
                |_| 0,
                |_, _| {
                    A.fetch_add(1, Ordering::SeqCst);
                },
                |_, _| {
                    B.fetch_add(1, Ordering::SeqCst);
                },
            )
        };
        assert_eq!(A.load(Ordering::SeqCst), 0); // value 1.0: no dispatch
    }

    #[test]
    fn guarded_scope_decrements_after_body() {
        let mut counter = 10;
        guarded_scope(ptr::null_mut(), |_| ptr::null_mut(), || {}, &mut counter);
        assert_eq!(counter, 9);
    }
}
