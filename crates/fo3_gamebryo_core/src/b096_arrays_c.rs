//! Bundle B096, part 1c: pointer entry array resize, indexed
//! element set and record clear bodies of the 0x00CA staging
//! block.

use std::ptr;
use super::b096_arrays::FreeFn;

// ---------------------------------------------------------------------------
// Line 239: pointer entry array Resize (VA 00910490).
// ---------------------------------------------------------------------------

/// One pointer entry; the empty value is the null pointer.
pub type PtrEntry = *mut u8;

/// Pointer entry array header.
#[repr(C)]
pub struct PtrEntryArray {
    pub base: *mut PtrEntry,
    pub size: u32,
    pub esize: u32,
    pub max_size: u32,
}

/// Resizes following the trace: shrinking clears each dropped
/// non-empty entry (decrementing the effective size) before
/// the size store; a fresh buffer is allocated through the
/// seam when the new maximum is positive, old entries are
/// copied, the tail is emptied, and the old buffer is freed.
pub unsafe fn ptr_entry_array_resize(
    this: *mut PtrEntryArray,
    new_max: u32,
    malloc: fn(usize) -> *mut u8,
    free: FreeFn,
) {
    unsafe {
        if new_max == (*this).max_size {
            return;
        }
        if new_max < (*this).size {
            let mut i = new_max;
            while i < (*this).size {
                if !(*(*this).base.add(i as usize)).is_null() {
                    *(*this).base.add(i as usize) = ptr::null_mut();
                    (*this).esize -= 1;
                }
                i += 1;
            }
            (*this).size = new_max;
        }
        let old_entries = (*this).base;
        (*this).max_size = new_max;
        if new_max > 0 {
            (*this).base = malloc((new_max as usize) * std::mem::size_of::<PtrEntry>())
                as *mut PtrEntry;
            let mut i = 0;
            while i < (*this).size {
                *(*this).base.add(i as usize) = *old_entries.add(i as usize);
                i += 1;
            }
            let mut i = (*this).size;
            while i < new_max {
                *(*this).base.add(i as usize) = ptr::null_mut();
                i += 1;
            }
        } else {
            (*this).base = ptr::null_mut();
        }
        free(old_entries as *mut u8);
    }
}

// ---------------------------------------------------------------------------
// Line 240: indexed set with count bookkeeping (VA 00910640).
// ---------------------------------------------------------------------------

/// Word entry array header used by line 240.
#[repr(C)]
pub struct ElemArray {
    pub base: *mut u32,
    pub esize: u32,
    pub count: u32,
}

/// Stores `elem` at `index`, maintaining the effective size
/// and the non-zero count exactly as the trace branches do.
pub unsafe fn elem_array_set(this: *mut ElemArray, index: u32, elem: u32) {
    unsafe {
        if index >= (*this).esize {
            (*this).esize = index + 1;
            if elem != 0 {
                (*this).count += 1;
            }
        } else {
            if elem != 0 {
                if *(*this).base.add(index as usize) == 0 {
                    (*this).count += 1;
                }
            } else if *(*this).base.add(index as usize) != 0 {
                (*this).count -= 1;
            }
        }
        *(*this).base.add(index as usize) = elem;
    }
}

// ---------------------------------------------------------------------------
// Line 243: record array clear (VA 00910a60).
// ---------------------------------------------------------------------------

/// Record array header used by line 243.
#[repr(C)]
pub struct RecordArray {
    pub records: *mut u32,
    pub count: u32,
    pub element_size: u32,
}

/// Replaces every record with the empty value, then zeroes
/// the count and the element size, in that order.
pub unsafe fn record_array_clear(this: *mut RecordArray, record_words: usize) {
    unsafe {
        let mut i: u32 = 0;
        while i < (*this).count {
            let rec = (*this).records.add((i as usize) * record_words);
            for w in 0..record_words {
                *rec.add(w) = 0;
            }
            i += 1;
        }
        (*this).count = 0;
        (*this).element_size = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elem_array_set_count_bookkeeping() {
        let mut backing = [0u32; 4];
        let mut arr = ElemArray { base: backing.as_mut_ptr(), esize: 0, count: 0 };
        unsafe { elem_array_set(&mut arr, 2, 7) };
        assert_eq!(arr.esize, 3);
        assert_eq!(arr.count, 1);
        unsafe { elem_array_set(&mut arr, 2, 0) };
        assert_eq!(arr.count, 0);
        unsafe { elem_array_set(&mut arr, 0, 0) };
        assert_eq!(arr.count, 0);
        assert_eq!(backing[2], 0);
    }
}
