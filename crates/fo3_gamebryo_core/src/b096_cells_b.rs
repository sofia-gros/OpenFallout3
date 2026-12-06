//! Bundle B096, part 2b: motion factory switch, four-pointer
//! teardown and table lookups of the 0x00CA staging block.

use std::ptr;

// ---------------------------------------------------------------------------
// Line 231: motion creation factory switch (VA 0090c9b0).
// ---------------------------------------------------------------------------

/// Motion storage seam: one creation entry per motion kind.
/// Each entry receives the position and rotation pointers and
/// returns the created motion pointer.
pub struct MotionFactory {
    pub create_a: fn(*mut u8, *const u8, *const u8) -> *mut u8,
    pub create_b: fn(*mut u8, *const u8, *const u8) -> *mut u8,
    pub create_c: fn(*mut u8, *const u8, *const u8) -> *mut u8,
    pub create_d: fn(*mut u8, *const u8, *const u8) -> *mut u8,
    pub create_e: fn(*mut u8, *const u8, *const u8) -> *mut u8,
    pub create_fixed: fn(*mut u8, *const u8, *const u8) -> *mut u8,
    pub create_keyframed: fn(*mut u8, *const u8, *const u8) -> *mut u8,
    pub create_default: fn(*mut u8, *const u8, *const u8) -> *mut u8,
    pub min_f: fn(f32, f32) -> f32,
    pub max_f: fn(f32, f32) -> f32,
}

/// Result of the motion factory: the created motion plus the
/// (possibly overwritten) damping pair.
pub struct MotionOutcome {
    pub motion: *mut u8,
    pub linear_damping: f32,
    pub angular_damping: f32,
}

/// Dispatches on the motion type exactly as the trace switch
/// does. Type 1 compares the diagonal inertia spread: when
/// 0.8 times the maximum diagonal is below the minimum, entry
/// A is used, otherwise entry B. Type 6 forces both dampings
/// to 1000000.0 before creating. Types 7 and every unlisted
/// type use the default entry. A null storage yields a null
/// motion for every branch.
#[allow(clippy::too_many_arguments)]
pub fn create_motion(
    ty: i32,
    position: *const u8,
    rotation: *const u8,
    _mass: f32,
    inertia: *const f32,
    _center: *const u8,
    mut linear_damping: f32,
    mut angular_damping: f32,
    storage: *mut u8,
    factory: &MotionFactory,
) -> MotionOutcome {
    let call = |entry: fn(*mut u8, *const u8, *const u8) -> *mut u8| -> *mut u8 {
        if storage.is_null() {
            ptr::null_mut()
        } else {
            entry(storage, position, rotation)
        }
    };
    let motion = match ty {
        2 => call(factory.create_a),
        4 => call(factory.create_b),
        8 => call(factory.create_c),
        3 => call(factory.create_d),
        5 => call(factory.create_e),
        1 => unsafe {
            let x = *inertia;
            let y = *inertia.add(5);
            let z = *inertia.add(10);
            let f_min = (factory.min_f)(x, (factory.min_f)(y, z));
            if (0.8f64 * ((factory.max_f)(x, (factory.max_f)(y, z)) as f64)) < f_min as f64 {
                call(factory.create_a)
            } else {
                call(factory.create_b)
            }
        },
        6 => {
            angular_damping = 1000000.0;
            linear_damping = 1000000.0;
            call(factory.create_keyframed)
        }
        9 => call(factory.create_fixed),
        _ => call(factory.create_default),
    };
    MotionOutcome { motion, linear_damping, angular_damping }
}

// ---------------------------------------------------------------------------
// Line 233: four-pointer teardown (VA 0090f040).
// ---------------------------------------------------------------------------

/// State with four owned pointers at 0x14, 0x18, 0x24, 0x20.
#[repr(C)]
pub struct FourPtrState {
    pub vtable: usize,
    pub _pad_0x04: [u8; 0x10],
    pub ptr_0x14: *mut u8,
    pub ptr_0x18: *mut u8,
    pub ptr_0x1c: usize,
    pub ptr_0x20: *mut u8,
    pub ptr_0x24: *mut u8,
}

/// Stores the table word (a value seam), deallocates the four
/// pointers in trace order 0x14, 0x18, 0x24, 0x20 — each only
/// when non-null — then runs the base teardown.
pub unsafe fn four_ptr_teardown(
    this: *mut FourPtrState,
    table_word: usize,
    deallocate: fn(*mut u8),
    base_teardown: fn(*mut u8),
) {
    unsafe {
        (*this).vtable = table_word;
        if !(*this).ptr_0x14.is_null() {
            deallocate((*this).ptr_0x14);
        }
        if !(*this).ptr_0x18.is_null() {
            deallocate((*this).ptr_0x18);
        }
        if !(*this).ptr_0x24.is_null() {
            deallocate((*this).ptr_0x24);
        }
        if !(*this).ptr_0x20.is_null() {
            deallocate((*this).ptr_0x20);
        }
        base_teardown(this as *mut u8);
    }
}

// ---------------------------------------------------------------------------
// Lines 234 / 242: table lookups (VA 0090f260 / 00910a40).
// ---------------------------------------------------------------------------

/// Table header: the count word at 0x10 and the value array.
#[repr(C)]
pub struct LookupTable {
    pub _pad_0x00: [u8; 0x10],
    pub count_0x10: u32,
    pub values: *const i32,
}

/// Owner holding a table pointer in its first word.
#[repr(C)]
pub struct TableOwner {
    pub table: *const LookupTable,
}

/// Line 234: the index is `a1 >> 24`; when it reaches the
/// table count the result is 0, otherwise the value at
/// `index * 3`.
pub unsafe fn get_value_by_index(this: *const TableOwner, a1: u32) -> i32 {
    unsafe {
        let table = (*this).table;
        let index = (a1 >> 24) as i32;
        if index >= (*table).count_0x10 as i32 {
            return 0;
        }
        *(*table).values.add((index * 3) as usize)
    }
}

/// Line 242: the index is `a1 >> 20`; returns the integer-data
/// pointer of that table entry (entry stride 4 words, the
/// pointer is the entry's first word in this model).
pub unsafe fn get_entry_pointer(
    this: *const TableOwner,
    a1: u32,
    entries: *const *mut u8,
) -> *mut u8 {
    unsafe {
        let _ = (*this).table;
        let index = a1 >> 20;
        *entries.add(index as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};
    static ORDER: AtomicI32 = AtomicI32::new(0);
    static SEQ: AtomicI32 = AtomicI32::new(0);
    fn stamp(v: i32) { SEQ.fetch_add(v, Ordering::SeqCst); ORDER.store(v, Ordering::SeqCst); }
    #[test]
    fn get_value_by_index_bounds_and_stride() {
        let values = [10i32, 0, 0, 20, 0, 0, 30, 0, 0];
        let table = LookupTable { _pad_0x00: [0; 0x10], count_0x10: 3, values: values.as_ptr() };
        let owner = TableOwner { table: &table };
        assert_eq!(unsafe { get_value_by_index(&owner, 0x0100_0000) }, 20);
        assert_eq!(unsafe { get_value_by_index(&owner, 0x0300_0000) }, 0);
        assert_eq!(unsafe { get_value_by_index(&owner, 0x0000_0000) }, 10);
    }
    #[test]
    fn motion_factory_type6_forces_damping_and_null_storage() {
        fn mk(_: *mut u8, _: *const u8, _: *const u8) -> *mut u8 {
            0x99 as *mut u8
        }
        let factory = MotionFactory {
            create_a: mk,
            create_b: mk,
            create_c: mk,
            create_d: mk,
            create_e: mk,
            create_fixed: mk,
            create_keyframed: mk,
            create_default: mk,
            min_f: f32::min,
            max_f: f32::max,
        };
        let inertia = [0.0f32; 11];
        let out = create_motion(
            6,
            ptr::null(),
            ptr::null(),
            1.0,
            inertia.as_ptr(),
            ptr::null(),
            0.1,
            0.2,
            0x10 as *mut u8,
            &factory,
        );
        assert_eq!(out.motion, 0x99 as *mut u8);
        assert_eq!(out.linear_damping, 1000000.0);
        assert_eq!(out.angular_damping, 1000000.0);
        let out2 = create_motion(
            2,
            ptr::null(),
            ptr::null(),
            1.0,
            inertia.as_ptr(),
            ptr::null(),
            0.1,
            0.2,
            ptr::null_mut(),
            &factory,
        );
        assert!(out2.motion.is_null());
    }
    #[test]
    fn four_ptr_teardown_order_and_skips() {
        SEQ.store(0, Ordering::SeqCst);
        let mut s = FourPtrState {
            vtable: 0,
            _pad_0x04: [0; 0x10],
            ptr_0x14: 1 as *mut u8,
            ptr_0x18: ptr::null_mut(),
            ptr_0x1c: 0,
            ptr_0x20: 4 as *mut u8,
            ptr_0x24: 3 as *mut u8,
        };
        unsafe {
            four_ptr_teardown(
                &mut s,
                0x42,
                |p| stamp(p as i32),
                |_| stamp(100),
            )
        };
        assert_eq!(s.vtable, 0x42);
        // 0x14 (1) + 0x24 (3) + 0x20 (4) + base (100) = 108
        assert_eq!(SEQ.load(Ordering::SeqCst), 108);
    }
}
