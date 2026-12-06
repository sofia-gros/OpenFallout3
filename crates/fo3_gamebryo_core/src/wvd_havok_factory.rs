// Havok-side locked factory family (DX3, 12 rows).
//
// Canon trace shared by the family: enter the global critical section,
// construct a new object, run the per-class initialise call with the
// caller's argument, leave the critical section, return the new object.
// Construction is two seam steps (heap allocation at 0x0089eb90, then the
// class constructor as the named SEAM_CONSTRUCT seam) because the canon
// bodies show the constructor inline with no separate address. The class
// size passed to the allocator is a caller premise (MAPPING.md).

use crate::wvd_model::{
    seam_call, Obj, Seam, SEAM_CONSTRUCT, SEAM_ENTER_CRITICAL_SECTION,
    SEAM_LEAVE_CRITICAL_SECTION, SEAM_UNRESOLVED,
};

/// Address of the global critical section object used by every factory.
pub const GLOBAL_LOCK: i64 = 0x010f_3194;
/// Heap allocation entry used by the class `operator new` bodies.
pub const HEAP_ALLOC: u32 = 0x0089_eb90;
/// Indirect lock entry points (function pointers read by some bodies).
pub const LOCK_ENTER_INDIRECT: u32 = 0x00d9_b09c;
pub const LOCK_LEAVE_INDIRECT: u32 = 0x00d9_b0a0;

fn locked_factory(
    seam: Seam,
    obj: &mut Obj,
    enter: u32,
    leave: u32,
    class_size: i64,
    init_callee: u32,
    arg: i64,
) -> i64 {
    seam_call(seam, enter, obj, &[GLOBAL_LOCK]);
    let id = seam_call(seam, HEAP_ALLOC, obj, &[class_size]);
    seam_call(seam, SEAM_CONSTRUCT, obj, &[id]);
    seam_call(seam, init_callee, obj, &[id, arg]);
    seam_call(seam, leave, obj, &[GLOBAL_LOCK]);
    id
}

/// 0x009466f0 - locked factory, initialise call 0x008f8870.
pub fn factory_9466f0(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        SEAM_ENTER_CRITICAL_SECTION,
        SEAM_LEAVE_CRITICAL_SECTION,
        class_size,
        0x008f_8870,
        arg,
    )
}

/// 0x00947af0 - locked factory, initialise call 0x008fbc00.
pub fn factory_947af0(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        SEAM_ENTER_CRITICAL_SECTION,
        SEAM_LEAVE_CRITICAL_SECTION,
        class_size,
        0x008f_bc00,
        arg,
    )
}

/// 0x009482d0 - locked factory (wheel constraint), initialise 0x008fbc00.
pub fn factory_9482d0(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        SEAM_ENTER_CRITICAL_SECTION,
        SEAM_LEAVE_CRITICAL_SECTION,
        class_size,
        0x008f_bc00,
        arg,
    )
}

/// 0x00948cf0 - locked factory, initialise call 0x008fbc00.
pub fn factory_948cf0(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        SEAM_ENTER_CRITICAL_SECTION,
        SEAM_LEAVE_CRITICAL_SECTION,
        class_size,
        0x008f_bc00,
        arg,
    )
}

/// 0x0094b090 - locked factory, initialise call 0x008fbc00.
pub fn factory_94b090(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        SEAM_ENTER_CRITICAL_SECTION,
        SEAM_LEAVE_CRITICAL_SECTION,
        class_size,
        0x008f_bc00,
        arg,
    )
}

/// 0x0094cf30 - locked factory, initialise call 0x008fbc00.
pub fn factory_94cf30(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        SEAM_ENTER_CRITICAL_SECTION,
        SEAM_LEAVE_CRITICAL_SECTION,
        class_size,
        0x008f_bc00,
        arg,
    )
}

/// 0x0094c710 - locked factory, initialise call 0x009e1350 with a pointer.
pub fn factory_94c710(seam: Seam, obj: &mut Obj, class_size: i64, input: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        SEAM_ENTER_CRITICAL_SECTION,
        SEAM_LEAVE_CRITICAL_SECTION,
        class_size,
        0x009e_1350,
        input,
    )
}

/// 0x0094bf20 - factory using the indirect lock entries, initialise
/// 0x008fbc00.
pub fn factory_94bf20(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        LOCK_ENTER_INDIRECT,
        LOCK_LEAVE_INDIRECT,
        class_size,
        0x008f_bc00,
        arg,
    )
}

/// 0x0094b960 - factory using the indirect lock entries, initialise
/// 0x008fbc00.
pub fn factory_94b960(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    locked_factory(
        seam,
        obj,
        LOCK_ENTER_INDIRECT,
        LOCK_LEAVE_INDIRECT,
        class_size,
        0x008f_bc00,
        arg,
    )
}

/// 0x00946dd0 - indirect lock, construct, then virtual dispatch through
/// this object's vtable at byte offset 0xcc with (new object, arg).
pub fn factory_946dd0(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    seam_call(seam, LOCK_ENTER_INDIRECT, obj, &[GLOBAL_LOCK]);
    let id = seam_call(seam, HEAP_ALLOC, obj, &[class_size]);
    seam_call(seam, SEAM_CONSTRUCT, obj, &[id]);
    crate::wvd_model::vdispatch(seam, obj, 0xcc, &[id, arg]);
    seam_call(seam, LOCK_LEAVE_INDIRECT, obj, &[GLOBAL_LOCK]);
    id
}

/// 0x00950a60 - indirect lock, construct, then virtual call at byte
/// offset 0xc0 with (new object, arg).
pub fn factory_950a60(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    seam_call(seam, LOCK_ENTER_INDIRECT, obj, &[GLOBAL_LOCK]);
    let id = seam_call(seam, HEAP_ALLOC, obj, &[class_size]);
    seam_call(seam, SEAM_CONSTRUCT, obj, &[id]);
    crate::wvd_model::vdispatch(seam, obj, 0xc0, &[id, arg]);
    seam_call(seam, LOCK_LEAVE_INDIRECT, obj, &[GLOBAL_LOCK]);
    id
}

/// 0x00952410 - indirect lock, construct, then the owner's notify method
/// (named in the canon body, no address given: SEAM_UNRESOLVED).
pub fn factory_952410(seam: Seam, obj: &mut Obj, class_size: i64, arg: i64) -> i64 {
    seam_call(seam, LOCK_ENTER_INDIRECT, obj, &[GLOBAL_LOCK]);
    let id = seam_call(seam, HEAP_ALLOC, obj, &[class_size]);
    seam_call(seam, SEAM_CONSTRUCT, obj, &[id]);
    seam_call(seam, SEAM_UNRESOLVED, obj, &[id, arg]);
    seam_call(seam, LOCK_LEAVE_INDIRECT, obj, &[GLOBAL_LOCK]);
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn record(f: impl Fn(Seam, &mut Obj) -> i64) -> Vec<(u32, Vec<i64>)> {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push((c, a.to_vec()));
            if c == HEAP_ALLOC {
                0x5000
            } else {
                0
            }
        };
        let mut o = Obj::new(None);
        let r = f(&mut seam, &mut o);
        assert_eq!(r, 0x5000);
        log.into_inner()
    }

    #[test]
    fn factory_order_is_lock_alloc_construct_init_unlock() {
        let log = record(|s, o| factory_9466f0(s, o, 0x30, 7));
        let callees: Vec<u32> = log.iter().map(|e| e.0).collect();
        assert_eq!(
            callees,
            vec![
                SEAM_ENTER_CRITICAL_SECTION,
                HEAP_ALLOC,
                SEAM_CONSTRUCT,
                0x008f_8870,
                SEAM_LEAVE_CRITICAL_SECTION
            ]
        );
        assert_eq!(log[3].1, vec![0x5000, 7]);
    }

    #[test]
    fn factory_946dd0_dispatches_at_cc_between_locks() {
        let log = record(|s, o| factory_946dd0(s, o, 0x10, 3));
        assert_eq!(log[0].0, LOCK_ENTER_INDIRECT);
        assert_eq!(log[log.len() - 1].0, LOCK_LEAVE_INDIRECT);
        // vdispatch with no proven layout calls the seam with target 0.
        assert_eq!(log[3].0, 0);
        assert_eq!(log[3].1, vec![0x5000, 3]);
    }
}
