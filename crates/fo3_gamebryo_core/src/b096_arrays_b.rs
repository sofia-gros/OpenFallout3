//! Bundle B096, part 1b: reallocation, byte scan and the
//! dynamic array resize body of the 0x00CA staging block.

use std::ptr;
use super::b096_arrays::{FreeFn, RefCountedItem};

// ---------------------------------------------------------------------------
// Line 270: memory-manager reallocate (VA 009172b0).
// ---------------------------------------------------------------------------

/// Returns the seam reallocation of `buffer` with a byte count
/// of `count * 4`.
pub fn reallocate_array(
    buffer: *mut u8,
    count: u32,
    reallocate: fn(*mut u8, usize) -> *mut u8,
) -> *mut u8 {
    reallocate(buffer, (count as usize) * 4)
}

// ---------------------------------------------------------------------------
// Line 334: backward byte scan (VA 0092f8e0).
// ---------------------------------------------------------------------------

/// Byte buffer header: data pointer at 0x0c, length at 0x10.
#[repr(C)]
pub struct ByteScanState {
    pub _pad_0x00: [u8; 0x0c],
    pub data: *const u8,
    pub len: i32,
}

/// Scans from the last byte downwards for `value`; the loop
/// stops on a match or when the index underflows. The body
/// returns nothing; the final index is observable through the
/// seam-free computation reproduced here for testing.
pub unsafe fn byte_scan_last(this: *const ByteScanState, value: i32) -> i32 {
    unsafe {
        let mut count: i32 = (*this).len - 1;
        if count >= 0 {
            let data = (*this).data;
            loop {
                let val = *data.add(count as usize) as i32;
                if val == value {
                    break;
                }
                count -= 1;
                if count < 0 {
                    break;
                }
            }
        }
        count
    }
}

// ---------------------------------------------------------------------------
// Line 330: dynamic array resize (VA 0092dba0).
// ---------------------------------------------------------------------------

/// Dynamic refcounted-array header.
#[repr(C)]
pub struct DynamicArray {
    pub buffer: *mut *mut RefCountedItem,
    pub size: u32,
    pub capacity: u32,
}

/// Seams for the dynamic array resize body.
pub struct DynamicArraySeams {
    pub release_items: fn(*mut *mut RefCountedItem, u32),
    pub free: FreeFn,
    pub allocate: fn(u32) -> *mut *mut RefCountedItem,
    pub regrow: fn(*mut DynamicArray, u32, u32),
    pub zero_range: fn(*mut *mut RefCountedItem, u32),
}

/// Resizes the array following the trace's four branches:
/// zero request, grow beyond capacity, shrink, and grow
/// within capacity.
pub unsafe fn dynamic_array_resize(
    this: *mut DynamicArray,
    requested: u32,
    compact: bool,
    seams: &DynamicArraySeams,
) {
    unsafe {
        if requested == 0 {
            if !(*this).buffer.is_null() {
                (seams.release_items)((*this).buffer, (*this).size);
                if compact {
                    (seams.free)((*this).buffer as *mut u8);
                    (*this).buffer = ptr::null_mut();
                    (*this).capacity = 0;
                }
                (*this).size = 0;
            }
            return;
        }
        if requested > (*this).capacity {
            if (*this).capacity == 0 {
                (*this).buffer = (seams.allocate)(requested);
            } else {
                (seams.regrow)(this, requested, (*this).size);
            }
            let old_size = (*this).size;
            (*this).capacity = requested;
            (seams.zero_range)((*this).buffer.add(old_size as usize), requested - old_size);
            (*this).size = requested;
        } else if requested < (*this).size {
            (seams.release_items)(
                (*this).buffer.add(requested as usize),
                (*this).size - requested,
            );
            (*this).size = requested;
            if compact && requested <= (*this).capacity / 4 {
                (seams.regrow)(this, requested, requested);
                (*this).capacity = requested;
            }
        } else {
            let old_size = (*this).size;
            (seams.zero_range)((*this).buffer.add(old_size as usize), requested - old_size);
            (*this).size = requested;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};
    static LAST_ARG: AtomicI32 = AtomicI32::new(0);

    #[test]
    fn byte_scan_finds_last_match_index() {
        let data = [1u8, 5, 3, 5, 2];
        let state = ByteScanState { _pad_0x00: [0; 0x0c], data: data.as_ptr(), len: 5 };
        assert_eq!(unsafe { byte_scan_last(&state, 5) }, 3);
        assert_eq!(unsafe { byte_scan_last(&state, 9) }, -1);
    }

    #[test]
    fn reallocate_uses_count_times_four() {
        fn fake(_: *mut u8, bytes: usize) -> *mut u8 {
            LAST_ARG.store(bytes as i32, Ordering::SeqCst);
            0x40 as *mut u8
        }
        let p = reallocate_array(ptr::null_mut(), 7, fake);
        assert_eq!(p, 0x40 as *mut u8);
        assert_eq!(LAST_ARG.load(Ordering::SeqCst), 28);
    }

    #[test]
    fn dynamic_resize_zero_request_releases_and_keeps_buffer_without_compact() {
        static REL: AtomicI32 = AtomicI32::new(0);
        fn rel(_: *mut *mut RefCountedItem, n: u32) { REL.store(n as i32, Ordering::SeqCst); }
        let seams = DynamicArraySeams {
            release_items: rel,
            free: |_| {},
            allocate: |_| ptr::null_mut(),
            regrow: |_, _, _| {},
            zero_range: |_, _| {},
        };
        let mut arr = DynamicArray { buffer: 0x30 as *mut *mut RefCountedItem, size: 4, capacity: 8 };
        unsafe { dynamic_array_resize(&mut arr, 0, false, &seams) };
        assert_eq!(REL.load(Ordering::SeqCst), 4);
        assert_eq!(arr.size, 0);
        assert_eq!(arr.capacity, 8);
        assert!(!arr.buffer.is_null());
    }
}
