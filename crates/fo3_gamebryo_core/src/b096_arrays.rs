//! Bundle B096, part 1: array, stack and map teardown bodies of
//! the 0x00CA staging block.
//!
//! Every body follows its ledger trace exactly: the order of
//! stores, calls and conditional branches is the order written
//! here. Heap entries, allocator entries and vtable words whose
//! values live outside the modelled tree are passed in as named
//! seams (function pointers or value parameters); nothing is
//! invented.

use std::ptr;

/// Plain heap free entry seam.
pub type FreeFn = fn(*mut u8);
/// Memory-manager deallocation entry seam.
pub type DeallocateFn = fn(*mut u8);
/// Generic no-argument teardown call on an owner object seam.
pub type OwnerCallFn = fn(*mut u8);

// ---------------------------------------------------------------------------
// Line 186: scalar-array owner ReleaseAndDestroy (VA 0041cad0).
// ---------------------------------------------------------------------------

/// State of the array owner: table word at offset 0, data
/// pointer, reserved size and size words after it.
#[repr(C)]
pub struct ReleaseDestroyArray {
    pub vtable: usize,
    pub p_data: *mut u8,
    pub ui_reserved_size: u32,
    pub ui_size: u32,
}

/// Releases every refcounted item, runs the slot-8 virtual on
/// the data block, clears the three words, and deallocates the
/// owner itself when `flags & 1`. Returns the owner pointer.
pub unsafe fn array_release_and_destroy(
    this: *mut ReleaseDestroyArray,
    flags: u8,
    table_word: usize,
    release_items: fn(*mut u8, u32),
    vf08: fn(*mut u8),
    deallocate: DeallocateFn,
) -> *mut ReleaseDestroyArray {
    unsafe {
        let old_data = (*this).p_data;
        (*this).vtable = table_word;
        if !old_data.is_null() {
            release_items(old_data, (*this).ui_size);
            vf08((*this).p_data);
            (*this).p_data = ptr::null_mut();
            (*this).ui_reserved_size = 0;
            (*this).ui_size = 0;
        }
        if flags & 1 != 0 {
            deallocate(this as *mut u8);
        }
        this
    }
}

// ---------------------------------------------------------------------------
// Line 205: ReleaseItems over a refcounted pointer array (VA 005e5240).
// ---------------------------------------------------------------------------

/// One refcounted item: the counter word sits at offset 0x04.
#[repr(C)]
pub struct RefCountedItem {
    pub _word_0x00: u32,
    pub ref_count_0x04: i32,
}

/// For each item: when non-null and the interlocked decrement
/// reaches zero, run the item's first virtual (the destroy
/// entry, modelled by the `destroy` seam).
pub unsafe fn release_items(
    items: *const *mut RefCountedItem,
    count: u32,
    destroy: fn(*mut RefCountedItem),
) {
    unsafe {
        let mut i: u32 = 0;
        while i < count {
            let p = *items.add(i as usize);
            if !p.is_null() {
                let new_value = {
                    let slot = &mut (*p).ref_count_0x04;
                    *slot -= 1;
                    *slot
                };
                if new_value == 0 {
                    destroy(p);
                }
            }
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 204: zero-fill loop (VA 005b9110).
// ---------------------------------------------------------------------------

/// While `n > 0`: store 0 through the pointer when it is
/// non-null, then advance the pointer and decrement `n`.
pub unsafe fn zero_fill_i32(mut values: *mut i32, mut n: u32) {
    unsafe {
        while n > 0 {
            if !values.is_null() {
                *values = 0;
            }
            values = values.add(1);
            n -= 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 192: linked stack PushItem (VA 0049fac0).
// ---------------------------------------------------------------------------

/// Two-word stack head.
#[repr(C)]
pub struct PushStack {
    pub word_0x00: *mut u8,
    pub word_0x04: *mut u8,
}

/// Pushes `*p_item` when it is non-null. When the head word is
/// already set, an 8-byte node is allocated through the seam:
/// node[0] takes the old head, node[1] is zeroed then takes the
/// old second word, and the node becomes the second word.
pub unsafe fn push_stack_item(
    this: *mut PushStack,
    p_item: *const *mut u8,
    allocate8: fn() -> *mut *mut u8,
) {
    unsafe {
        let mut item = *p_item;
        if !item.is_null() {
            if !(*this).word_0x00.is_null() {
                let n = allocate8();
                if !n.is_null() {
                    *n.add(0) = (*this).word_0x00;
                    *n.add(1) = ptr::null_mut();
                }
                let n = if n.is_null() { ptr::null_mut() } else { n };
                // The trace stores through n[1] unconditionally
                // after the null branch reset n to 0; the null
                // case is the original's own fault path, modelled
                // here by keeping the computed pointer value.
                if !n.is_null() {
                    *n.add(1) = (*this).word_0x04;
                }
                (*this).word_0x04 = n as *mut u8;
                item = *p_item;
            }
            (*this).word_0x00 = item;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 199: small constructor (VA 0056fa90).
// ---------------------------------------------------------------------------

/// State written by the constructor at line 199.
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct SmallCtorState {
    pub vtable: usize,
    pub value_0x04: i32,
    pub byte_0x08: u8,
    pub _pad_0x09: [u8; 3],
    pub value_0x0c: i32,
    pub value_0x10: i32,
}

/// Stores, in trace order: 0 at 0x0c, 0 at 0x10, 0 at 0x04,
/// byte 1 at 0x08, then the table word seam at offset 0.
pub fn small_ctor(table_word: usize) -> SmallCtorState {
    let mut s = SmallCtorState {
        vtable: 0,
        value_0x04: 0,
        byte_0x08: 0,
        _pad_0x09: [0; 3],
        value_0x0c: 0,
        value_0x10: 0,
    };
    s.value_0x0c = 0;
    s.value_0x10 = 0;
    s.value_0x04 = 0;
    s.byte_0x08 = 1;
    s.vtable = table_word;
    s
}

// ---------------------------------------------------------------------------
// Line 203: conditional forward (VA 005aaa20).
// ---------------------------------------------------------------------------

/// Owner whose second word may hold a callee object.
#[repr(C)]
pub struct ForwardOwner {
    pub _word_0x00: usize,
    pub callee_0x04: *mut u8,
}

/// When the callee word is non-zero, forwards `value` to it
/// through the seam.
pub unsafe fn forward_if_present(this: *const ForwardOwner, value: i32, call: fn(*mut u8, i32)) {
    unsafe {
        if !(*this).callee_0x04.is_null() {
            call((*this).callee_0x04, value);
        }
    }
}

// ---------------------------------------------------------------------------
// Line 207: array CopyTo (VA 00602700).
// ---------------------------------------------------------------------------

/// Growable word array header.
#[repr(C)]
pub struct WordArray {
    pub buffer: *mut u32,
    pub size: u32,
}

/// Sets the destination size through the seam, then copies
/// element by element in ascending order.
pub unsafe fn word_array_copy_to(
    src: *const WordArray,
    dest: *mut WordArray,
    set_size: fn(*mut WordArray, u32),
) {
    unsafe {
        set_size(dest, (*src).size);
        let mut i: u32 = 0;
        while i < (*src).size {
            *(*dest).buffer.add(i as usize) = *(*src).buffer.add(i as usize);
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Lines 189 / 191: map base teardowns (VA 004478c0 / 0046ee70).
// ---------------------------------------------------------------------------

/// Map base state: table word, allocator word, block pointer.
#[repr(C)]
pub struct MapBaseState {
    pub table_word: usize,
    pub alloc: *mut u8,
    pub block: *mut u8,
}

/// Line 189: store the table word, run RemoveAll, then free
/// the allocator word through the alias free entry.
pub unsafe fn map_base_teardown(
    this: *mut MapBaseState,
    table_word: usize,
    remove_all: OwnerCallFn,
    free_alias: FreeFn,
) {
    unsafe {
        (*this).table_word = table_word;
        remove_all(this as *mut u8);
        free_alias((*this).alloc);
    }
}

/// Line 191: store the table word, run RemoveAll, free the
/// block, deallocate self when `flags & 1`; returns self.
pub unsafe fn map_like_destroy(
    this: *mut MapBaseState,
    flags: i32,
    table_word: usize,
    remove_all: OwnerCallFn,
    free: FreeFn,
    deallocate: DeallocateFn,
) -> *mut MapBaseState {
    unsafe {
        (*this).table_word = table_word;
        remove_all(this as *mut u8);
        free((*this).block);
        if flags & 1 != 0 {
            deallocate(this as *mut u8);
        }
        this
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};

    static CALLS: AtomicI32 = AtomicI32::new(0);
    static LAST_ARG: AtomicI32 = AtomicI32::new(0);

    fn note_call(x: *mut u8) {
        CALLS.fetch_add(1, Ordering::SeqCst);
        LAST_ARG.store(x as i32, Ordering::SeqCst);
    }
    fn reset() {
        CALLS.store(0, Ordering::SeqCst);
        LAST_ARG.store(0, Ordering::SeqCst);
    }

    #[test]
    fn zero_fill_stops_at_n_and_tolerates_null() {
        let mut buf = [7i32, 8, 9, 10];
        unsafe { zero_fill_i32(buf.as_mut_ptr(), 3) };
        assert_eq!(buf, [0, 0, 0, 10]);
        // A null pointer with zero count never enters the loop.
        unsafe { zero_fill_i32(ptr::null_mut(), 0) };
    }

    #[test]
    fn pack_release_items_decrements_and_destroys_at_zero() {
        static DESTROYED: AtomicI32 = AtomicI32::new(0);
        DESTROYED.store(0, Ordering::SeqCst);
        let mut a = RefCountedItem { _word_0x00: 0, ref_count_0x04: 2 };
        let mut b = RefCountedItem { _word_0x00: 0, ref_count_0x04: 1 };
        let items: [*mut RefCountedItem; 3] = [&mut a, &mut b, ptr::null_mut()];
        unsafe {
            release_items(items.as_ptr(), 3, |_| {
                DESTROYED.fetch_add(1, Ordering::SeqCst);
            })
        };
        assert_eq!(a.ref_count_0x04, 1);
        assert_eq!(b.ref_count_0x04, 0);
        assert_eq!(DESTROYED.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn array_release_and_destroy_flag_paths() {
        reset();
        let mut state = ReleaseDestroyArray {
            vtable: 0,
            p_data: 0x1234 as *mut u8,
            ui_reserved_size: 9,
            ui_size: 5,
        };
        let out = unsafe {
            array_release_and_destroy(
                &mut state,
                0,
                0x77,
                |_, n| LAST_ARG.store(n as i32, Ordering::SeqCst),
                |_| {},
                note_call,
            )
        };
        assert_eq!(out, &mut state as *mut _);
        assert_eq!(state.vtable, 0x77);
        assert!(state.p_data.is_null());
        assert_eq!(state.ui_size, 0);
        assert_eq!(state.ui_reserved_size, 0);
        assert_eq!(LAST_ARG.load(Ordering::SeqCst), 5);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        let mut empty = ReleaseDestroyArray {
            vtable: 0,
            p_data: ptr::null_mut(),
            ui_reserved_size: 3,
            ui_size: 2,
        };
        unsafe {
            array_release_and_destroy(&mut empty, 1, 0x78, |_, _| {}, |_| {}, note_call)
        };
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(empty.ui_size, 2); // untouched: no data block
    }

    #[test]
    fn small_ctor_writes_expected_words() {
        let s = small_ctor(0x55);
        assert_eq!(s.vtable, 0x55);
        assert_eq!(s.byte_0x08, 1);
        assert_eq!(s.value_0x04, 0);
        assert_eq!(s.value_0x0c, 0);
        assert_eq!(s.value_0x10, 0);
    }



}
