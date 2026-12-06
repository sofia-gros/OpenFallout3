//! Bundle B096, part 4: entry tables, handle manager, field
//! accessors and diagnostic name builders of the 0x00CA
//! staging block.
//!
//! Null-this handling of the original (its member reads are
//! guarded by explicit `this != 0` tests in several bodies)
//! is modelled with raw pointers and explicit null checks in
//! the same places the traces show them.

use std::ptr;

// ---------------------------------------------------------------------------
// Line 238: refcounted pointer assignment (VA 00910440).
// ---------------------------------------------------------------------------

/// Two-word holder of a refcounted pointer.
#[repr(C)]
pub struct RefHolder {
    pub ptr_0x00: *mut RefCounted,
    pub word_0x04: u32,
}

/// Refcounted object: the counter lives at offset 0x04.
#[repr(C)]
pub struct RefCounted {
    pub _word_0x00: u32,
    pub count_0x04: i32,
}

/// Assigns the other's pointer: when it differs, the old
/// pointer is destroyed through its slot-4 virtual unless the
/// release-check seam reports it still held; the new pointer
/// is add-refed through the seam. The second word is copied
/// unconditionally and `this` is returned.
pub unsafe fn ref_holder_assign_from(
    this: *mut RefHolder,
    other: *const RefHolder,
    release_check: fn(*mut u8) -> bool,
    destroy_slot4: fn(*mut RefCounted),
    add_ref: fn(*mut u8),
) -> *mut RefHolder {
    unsafe {
        let p = (*this).ptr_0x00;
        if p != (*other).ptr_0x00 {
            if !p.is_null() {
                if !release_check((p as *mut u8).add(4)) {
                    destroy_slot4(p);
                }
            }
            (*this).ptr_0x00 = (*other).ptr_0x00;
            if !(*this).ptr_0x00.is_null() {
                add_ref(((*this).ptr_0x00 as *mut u8).add(4));
            }
        }
        (*this).word_0x04 = (*other).word_0x04;
        this
    }
}

// ---------------------------------------------------------------------------
// Line 241: degenerate triangle test (VA 00910760).
// ---------------------------------------------------------------------------

/// Run-length data seam bundle for line 241.
pub struct DegenerateSeams {
    pub get_data: fn(u32) -> *mut u8,
    pub get_count: fn(*mut u8) -> u32,
    pub get_points: fn(*mut u8) -> *const u32,
    pub get_lengths: fn(*mut u8) -> *const i32,
}

/// Splits the key into slot (low bits) and index via the
/// seam-provided fields, walks the run lengths subtracting
/// `len - 2` from the index until the run containing it is
/// found, then reports whether the three point indices at
/// that position contain a repeat.
pub unsafe fn is_degenerate(
    key: u32,
    key_slot: u32,
    seams: &DegenerateSeams,
) -> bool {
    unsafe {
        let mut result = false;
        let e = (seams.get_data)(key_slot);
        let count = (seams.get_count)(e);
        let mut p = (seams.get_points)(e);
        let runs = (seams.get_lengths)(e);
        let mut i: u32 = 0;
        let mut idx = key & 0x000f_ffff;
        while i < count {
            let run = *runs.add(i as usize);
            if idx < (run - 2) as u32 {
                break;
            }
            idx = idx.wrapping_add((2 - run) as u32);
            p = p.add(run as usize);
            i += 1;
        }
        let mut q = p.add(idx as usize);
        let a = *q;
        q = q.add(1);
        let b = *q;
        q = q.add(1);
        let c = *q;
        if a == b || a == c || b == c {
            result = true;
        }
        result
    }
}

// ---------------------------------------------------------------------------
// Line 244: copy entries to argument (VA 00910c50).
// ---------------------------------------------------------------------------

/// Source of the line 244 copy: a 16-byte vector at 0x80, a
/// count word at 0x90, the entry array at 0x98 and its count
/// at 0xa0.
#[repr(C)]
pub struct EntrySource {
    pub _pad_0x00: [u8; 0x80],
    pub vec_0x80: [u32; 4],
    pub word_0x90: u32,
    pub _pad_0x94: [u8; 0x04],
    pub entries_0x98: *const u8,
    pub count_0xa0: i32,
}

/// Destination: header word at 0x04, the growable list at
/// 0x08 and the vector at 0x20.
#[repr(C)]
pub struct EntryDest {
    pub _word_0x00: u32,
    pub word_0x04: u32,
    pub list_0x08: GrowList,
    pub _pad_0x1c: [u8; 0x04],
    pub vec_0x20: [u32; 4],
}

/// Growable list header: capacity at 0x08 (relative), count
/// at 0x0c, buffer at 0x14 in the original's list layout —
/// modelled here with plain fields.
#[repr(C)]
pub struct GrowList {
    pub capacity: u32,
    pub count: u32,
    pub buffer: *mut u8,
}

/// Copies the header word, resets the list, copies the four
/// vector words, then stores each entry, growing through the
/// seam when the next index reaches capacity.
pub unsafe fn copy_entries_to_arg(
    src: *const EntrySource,
    dest: *mut EntryDest,
    entry_words: usize,
    reset: fn(*mut GrowList),
    grow: fn(*mut GrowList, *mut u8),
    store: fn(*mut GrowList, u32, *const u8),
) {
    unsafe {
        let s = ptr::addr_of_mut!((*dest).list_0x08);
        (*dest).word_0x04 = (*src).word_0x90;
        reset(s);
        (*dest).vec_0x20 = (*src).vec_0x80;
        let mut i: i32 = 0;
        while i < (*src).count_0xa0 {
            let e = (*src).entries_0x98.add((i as usize) * entry_words * 4);
            let idx = (*s).count;
            if idx >= (*s).capacity {
                grow(s, ((*s).buffer).add(idx as usize));
            }
            store(s, idx, e);
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 245: next free handle scan (VA 00910cf0).
// ---------------------------------------------------------------------------

/// One handle page: the handle-page pointer whose word at
/// 0x40 is the page count.
#[repr(C)]
pub struct HandlePageSlot {
    pub page: *const HandlePage,
}

/// Page header with count at 0x40.
#[repr(C)]
pub struct HandlePage {
    pub _pad_0x00: [u8; 0x40],
    pub count_0x40: u32,
}

/// Handle manager: page slots at 0x88, page count at 0x90.
#[repr(C)]
pub struct HandleManager {
    pub _pad_0x00: [u8; 0x88],
    pub pages_0x88: *const HandlePageSlot,
    pub page_count_0x90: i32,
}

/// Scans forward from `handle + 1`: when the low part reaches
/// the page's count the scan jumps to the next page start;
/// when the page index reaches the page count the result is
/// -1; the first handle the owner seam does not call
/// degenerate is returned. The owner is `this - 0x10` in the
/// original; here the owner is a separate seam argument.
pub unsafe fn next_handle(
    this: *const HandleManager,
    handle: i32,
    is_degenerate: fn(u32) -> bool,
) -> i32 {
    unsafe {
        let mut cur: u32 = handle as u32;
        loop {
            cur = cur.wrapping_add(1);
            let page = cur >> 0x14;
            let lo = (cur & 0xfffff) as i32;
            let page_count = (*(*(*this).pages_0x88.add(page as usize)).page).count_0x40 as i32;
            if lo >= page_count {
                cur = (page + 1) << 0x14;
            }
            let page_index = (cur >> 0x14) as i32;
            if page_index >= (*this).page_count_0x90 {
                return -1;
            }
            if !is_degenerate(cur) {
                return cur as i32;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Line 249: field 0x24 float with default (VA 009111a0).
// ---------------------------------------------------------------------------

/// Class whose pointer member holds the float array.
#[repr(C)]
pub struct FloatFieldClass {
    pub data: *const f32,
}

/// Returns element 0x24 of the float array when both the
/// class and its pointer are non-null, else 1.0.
pub unsafe fn get_field24_float(class: *const FloatFieldClass) -> f32 {
    unsafe {
        if !class.is_null() && !(*class).data.is_null() {
            *(*class).data.add(0x24)
        } else {
            1.0
        }
    }
}

// ---------------------------------------------------------------------------
// Line 259: nested field float with default (VA 009123e0).
// ---------------------------------------------------------------------------

/// Returns the float at offset 0x80 of the object pointed to
/// by the word at offset 0x08, when both are non-null, else
/// 1.0.
pub unsafe fn get_nested_field_float(p: *const u8) -> f32 {
    unsafe {
        if !p.is_null() {
            let inner = *(p.add(0x08) as *const *const u8);
            if !inner.is_null() {
                return *(inner.add(0x80) as *const f32);
            }
        }
        1.0
    }
}

// ---------------------------------------------------------------------------
// Line 252: stream forward through offset-8 object (VA 00911700).
// ---------------------------------------------------------------------------

/// Reads the object pointer at offset 8 (0 when null-this),
/// calls its slot-0x54 virtual with the stream, then returns
/// the tail call's result.
pub unsafe fn stream_forward(
    this: *const u8,
    stream: *mut u8,
    v54: fn(*mut u8, *mut u8),
    tail: fn(*mut u8) -> bool,
) -> bool {
    unsafe {
        let s: *mut u8 = if this.is_null() {
            ptr::null_mut()
        } else {
            *(this.add(8) as *const *mut u8)
        };
        let target = *(s.add(0x84) as *const *mut u8);
        v54(target, stream);
        tail(stream)
    }
}

// ---------------------------------------------------------------------------
// Line 253: equality with value at 0x84 (VA 00911730).
// ---------------------------------------------------------------------------

/// Object with a data pointer and the compared word inside.
#[repr(C)]
pub struct MatchObject {
    pub data: *const MatchData,
}

/// Compared data: the word at 0x84.
#[repr(C)]
pub struct MatchData {
    pub _pad_0x00: [u8; 0x84],
    pub value_0x84: u32,
}

/// When the base equality seam passes, compares the two
/// objects' value-at-0x84 words (null objects read as null
/// data in the original's guarded form).
pub unsafe fn match_equals(
    this: *const MatchObject,
    rhs: *const MatchObject,
    base_equals: fn(*const MatchObject) -> bool,
) -> bool {
    unsafe {
        let mut result = base_equals(rhs);
        if result {
            let right: *const MatchData = if rhs.is_null() { ptr::null() } else { (*rhs).data };
            let left: *const MatchData = if this.is_null() { ptr::null() } else { (*this).data };
            result = (*left).value_0x84 == (*right).value_0x84;
        }
        result
    }
}

// ---------------------------------------------------------------------------
// Line 254: entry value with fallback (VA 00911780).
// ---------------------------------------------------------------------------

/// Owner of the line 254 lookup: pointer word at 0x08 and
/// the fallback word at 0x10.
#[repr(C)]
pub struct EntryValueOwner {
    pub _pad_0x00: [u8; 0x08],
    pub inner_0x08: *const u8,
    pub _pad_0x0c: [u8; 0x04],
    pub fallback_0x10: u32,
}

/// When `i != -1` and the top-byte index is below the count
/// word (u16 at table+0x10), the value is the word at
/// `entries + index*12 + 8`; otherwise the fallback word.
/// The result is masked with 0x1f either way.
pub unsafe fn get_entry_value(this: *const EntryValueOwner, i: i32) -> u32 {
    unsafe {
        let p: *const u8 = if this.is_null() {
            ptr::null()
        } else {
            (*this).inner_0x08
        };
        let index = (i as u32) >> 24;
        let table = *(p.add(0x84) as *const *const u8);
        let value: u32 = if i != -1 && (index as i32) < (*(table.add(0x10) as *const u16)) as i32 {
            let entries = *(table.add(0x24) as *const *const u8);
            *(entries.add((index as usize) * 12 + 8) as *const u32)
        } else {
            *(this.add(0x10) as *const u32)
        };
        value & 0x1f
    }
}

// ---------------------------------------------------------------------------
// Line 263: equivalence via seam value (VA 009127d0).
// ---------------------------------------------------------------------------

/// When the base check seam returns non-zero, the result is
/// the equality of the two seam values; otherwise the base
/// result itself (as a byte).
pub fn is_equivalent(
    this: *const u8,
    other: *const u8,
    base_check: fn(*const u8) -> u8,
    value_of: fn(*const u8) -> u32,
) -> u8 {
    let mut r = base_check(other);
    if r != 0 {
        r = (value_of(this) == value_of(other)) as u8;
    }
    r
}

// ---------------------------------------------------------------------------
// Line 264: field value from associated record (VA 00912a00).
// ---------------------------------------------------------------------------

/// Entry: the associated record pointer is the first word.
#[repr(C)]
pub struct AssocEntry {
    pub record: *const AssocRecord,
}

/// Associated record: the source word at 0x0c.
#[repr(C)]
pub struct AssocRecord {
    pub _pad_0x00: [u8; 0x0c],
    pub word_0x0c: u32,
}

/// Owner whose word at 0x08 holds the entry array base at
/// 0x98 within the inner object, and whose word at 0x10 is
/// the sentinel source.
#[repr(C)]
pub struct FieldValueOwner {
    pub _pad_0x00: [u8; 0x08],
    pub inner_0x08: *const u8,
    pub _pad_0x0c: [u8; 0x04],
    pub word_0x10: u32,
}

/// Index 0xffffffff returns `word_0x10 & 0x1f`. Otherwise the
/// entry at `(index >> 20)` of the inner array at 0x98 (or
/// the shared empty entry seam when this/inner is null) is
/// consulted: a non-null record yields `(word >> 6) & 0x1f`,
/// else 0.
pub unsafe fn get_field_value(
    this: *const FieldValueOwner,
    index: u32,
    empty_entry: *const AssocEntry,
) -> u32 {
    unsafe {
        if index == 0xffff_ffff {
            return (*this).word_0x10 & 0x1f;
        }
        let e: *const AssocEntry = if !this.is_null() && !(*this).inner_0x08.is_null() {
            ((*this).inner_0x08.add(0x98) as *const AssocEntry).add((index >> 20) as usize)
        } else {
            empty_entry
        };
        let rec = (*e).record;
        if !rec.is_null() {
            return ((*rec).word_0x0c >> 6) & 0x1f;
        }
        0
    }
}

// ---------------------------------------------------------------------------
// Line 265: flag bit from record (VA 00912a50).
// ---------------------------------------------------------------------------

/// Owner of the line 265 flag read.
#[repr(C)]
pub struct FlagOwner {
    pub _pad_0x00: [u8; 0x08],
    pub inner_0x08: *const u8,
    pub _pad_0x0c: [u8; 0x04],
    pub word_0x10: u32,
}

/// Record with the bit source word at 0x0c.
#[repr(C)]
pub struct FlagRecord {
    pub _pad_0x00: [u8; 0x0c],
    pub word_0x0c: u32,
}

/// Entry holding the record pointer.
#[repr(C)]
pub struct FlagEntry {
    pub record: *const FlagRecord,
}

/// Id 0xffffffff tests `word_0x10 & mask`. Otherwise the
/// entry's record is read: mask 0x20 yields bit 5 of the
/// word, mask 0x40 yields bit 11, any other mask yields 0,
/// as does a null record.
pub unsafe fn get_flag(
    this: *const FlagOwner,
    id: u32,
    mask: u32,
    empty_entry: *const FlagEntry,
) -> u8 {
    unsafe {
        if id == 0xffff_ffff {
            return (((*this).word_0x10 & mask) != 0) as u8;
        }
        let entry: *const FlagEntry = if !this.is_null() && !(*this).inner_0x08.is_null() {
            ((*this).inner_0x08.add(0x98) as *const FlagEntry).add((id >> 20) as usize)
        } else {
            empty_entry
        };
        let mut r: u8 = 0;
        let rec = (*entry).record;
        if !rec.is_null() {
            match mask {
                0x20 => r = (((*rec).word_0x0c >> 5) & 1) as u8,
                0x40 => r = (((*rec).word_0x0c >> 11) & 1) as u8,
                _ => {}
            }
        }
        r
    }
}

// ---------------------------------------------------------------------------
// Line 266: get-or-create shape data (VA 00912ac0).
// ---------------------------------------------------------------------------

/// Owner with the source at 0x08 and the cached data at 0x0c.
#[repr(C)]
pub struct ShapeDataOwner {
    pub _pad_0x00: [u8; 0x08],
    pub source_0x08: *mut u8,
    pub data_0x0c: *mut u8,
}

/// When the cache is empty: allocate through the seam, store
/// it, and — when a source exists — run the register call and
/// then either the source copy or, if the source vanished,
/// the default scale call; mark `created` true. Otherwise
/// mark it false. Returns the cached pointer.
pub unsafe fn get_or_create_shape_data(
    this: *mut ShapeDataOwner,
    created: *mut bool,
    allocate: fn() -> *mut u8,
    register: fn(*mut u8),
    copy_entries: fn(*mut u8, *mut u8),
    set_scale: fn(*mut u8),
) -> *mut u8 {
    unsafe {
        if (*this).data_0x0c.is_null() {
            let data = allocate();
            (*this).data_0x0c = data;
            if !(*this).source_0x08.is_null() {
                register(data);
                if !(*this).source_0x08.is_null() {
                    copy_entries((*this).source_0x08, data);
                } else {
                    set_scale(data);
                }
            }
            *created = true;
        } else {
            *created = false;
        }
        (*this).data_0x0c
    }
}

// ---------------------------------------------------------------------------
// Line 267: empty constructor (VA 00912c00).
// ---------------------------------------------------------------------------

/// The constructor body is empty in the trace: the object is
/// entirely produced by its base/member initialisation,
/// modelled here as the zeroed state.
#[derive(Debug, PartialEq)]
pub struct EmptyCtorState {
    pub words: [u32; 4],
}

/// Returns the default state; the body performs no stores.
pub fn empty_ctor() -> EmptyCtorState {
    EmptyCtorState { words: [0; 4] }
}

// ---------------------------------------------------------------------------
// Line 269: manager reset entries (VA 00917240).
// ---------------------------------------------------------------------------

/// One manager entry: flag byte at 0x0c and the world pointer.
#[repr(C)]
pub struct ManagerEntry {
    pub _pad_0x00: [u8; 0x0c],
    pub flag_0x0c: bool,
    pub _pad_0x0d: [u8; 0x03],
    pub world: *mut u8,
}

/// Manager: entry pointer array and count, plus the timing
/// words written at the end.
#[repr(C)]
pub struct EntryManager {
    pub entries: *const *mut ManagerEntry,
    pub count: u32,
    pub start_time: i64,
    pub duration: i64,
}

/// For each entry: set its flag byte true, then reset its
/// world. Afterwards the step milliseconds are the global
/// step seam times 1000.0, the start time is the counter
/// seam, and the duration is the seam constant times the
/// step milliseconds, truncated to i64.
pub unsafe fn reset_entries(
    this: *mut EntryManager,
    world_reset: fn(*mut u8),
    step_seconds: f32,
    performance_counter: fn() -> i64,
    duration_factor: f64,
) {
    unsafe {
        let mut i: u32 = 0;
        while i < (*this).count {
            let entry = *(*this).entries.add(i as usize);
            (*entry).flag_0x0c = true;
            world_reset((*entry).world);
            i += 1;
        }
        let step_ms = step_seconds * 1000.0;
        (*this).start_time = performance_counter();
        (*this).duration = (duration_factor * (step_ms as f64)) as i64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field24_default_and_value() {
        assert_eq!(unsafe { get_field24_float(ptr::null()) }, 1.0);
        let data = [0.0f32; 0x25];
        let mut data = data;
        data[0x24] = 2.5;
        let class = FloatFieldClass { data: data.as_ptr() };
        assert_eq!(unsafe { get_field24_float(&class) }, 2.5);
    }

    #[test]
    fn nested_field_float_default() {
        assert_eq!(unsafe { get_nested_field_float(ptr::null()) }, 1.0);
        let mut inner = [0u8; 0x84];
        inner[0x80..0x84].copy_from_slice(&3.25f32.to_ne_bytes());
        let inner_ptr = inner.as_ptr();
        let mut outer = [0usize; 2];
        outer[1] = inner_ptr as usize;
        let p = outer.as_ptr() as *const u8;
        assert_eq!(unsafe { get_nested_field_float(p) }, 3.25);
    }

    #[test]
    fn flag_sentinel_and_record_bits() {
        let owner = FlagOwner {
            _pad_0x00: [0; 8],
            inner_0x08: ptr::null(),
            _pad_0x0c: [0; 4],
            word_0x10: 0x40,
        };
        let empty = FlagEntry { record: ptr::null() };
        assert_eq!(unsafe { get_flag(&owner, 0xffff_ffff, 0x40, &empty) }, 1);
        assert_eq!(unsafe { get_flag(&owner, 0xffff_ffff, 0x20, &empty) }, 0);
        assert_eq!(unsafe { get_flag(&owner, 0, 0x20, &empty) }, 0);
        let rec = FlagRecord { _pad_0x00: [0; 0x0c], word_0x0c: 1 << 11 };
        let entry = FlagEntry { record: &rec };
        assert_eq!(unsafe { get_flag(&owner, 0, 0x40, &entry) }, 1);
        assert_eq!(unsafe { get_flag(&owner, 0, 0x20, &entry) }, 0);
    }

    #[test]
    fn field_value_sentinel() {
        let owner = FieldValueOwner {
            _pad_0x00: [0; 8],
            inner_0x08: ptr::null(),
            _pad_0x0c: [0; 4],
            word_0x10: 0x3f,
        };
        let empty = AssocEntry { record: ptr::null() };
        assert_eq!(unsafe { get_field_value(&owner, 0xffff_ffff, &empty) }, 0x1f);
        assert_eq!(unsafe { get_field_value(&owner, 0, &empty) }, 0);
    }

    #[test]
    fn pack_handle_scan_skips_degenerate() {
        // Two pages of capacity 2 each; handle 0 is degenerate,
        // handle 1 is not.
        let page = HandlePage { _pad_0x00: [0; 0x40], count_0x40: 2 };
        let slots = [HandlePageSlot { page: &page }, HandlePageSlot { page: &page }];
        let mgr = HandleManager {
            _pad_0x00: [0; 0x88],
            pages_0x88: slots.as_ptr(),
            page_count_0x90: 2,
        };
        let r = unsafe { next_handle(&mgr, -1, |h| h == 0) };
        assert_eq!(r, 1);
    }

    #[test]
    fn equivalence_short_circuits() {
        assert_eq!(is_equivalent(ptr::null(), ptr::null(), |_| 0, |_| 9), 0);
        assert_eq!(is_equivalent(ptr::null(), ptr::null(), |_| 1, |_| 9), 1);
    }
}
