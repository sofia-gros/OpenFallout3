//! Scalar deleting destructors held at the identification gate, now
//! drafted from their canon bodies: the body destructor runs first; only
//! when flag bit 0 is set is the object released; the object pointer is
//! returned either way.

/// Body destructor signature: receives the object.
pub type DtorBodyFn = fn(*mut u8);

/// Sized delete signature: receives the object and its size in bytes.
pub type SizedDeleteFn = fn(*mut u8, usize);

/// Manager delete signature: receives the object.
pub type ManagerDeleteFn = fn(*mut u8);
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_1(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_2(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_3(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_4(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 24). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_5(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 24);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_6(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 160). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_7(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 160);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_8(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 80). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_9(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 80);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_10(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 268). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_11(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 268);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_12(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 68). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_13(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 68);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_14(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, pass the object to the manager delete function.
/// Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_15(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 276). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_16(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 276);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 180). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_17(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 180);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 224). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_18(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 224);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 88). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_19(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 88);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 592). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_20(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 592);
    }
    object
}
/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the sized delete
/// function (size 32). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_21(object: *mut u8, body_destructor: DtorBodyFn, sized_delete: SizedDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        sized_delete(object, 32);
    }
    object
}

/// Scalar deleting destructor: run the body destructor first, then, only
/// when flag bit 0 is set, release the object through the heap free
/// function (unsized). Returns the object pointer either way.
pub fn held_scalar_deleting_destroy_22(object: *mut u8, body_destructor: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    body_destructor(object);
    if flags & 1 != 0 {
        manager_delete(object);
    }
    object
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static ORDER: AtomicUsize = AtomicUsize::new(0);
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    fn mark_body(_p: *mut u8) { ORDER.fetch_add(1, Ordering::SeqCst); }
    fn mark_delete(_p: *mut u8, _size: usize) { ORDER.fetch_add(2, Ordering::SeqCst); }
    fn mark_delete_mgr(_p: *mut u8) { ORDER.fetch_add(2, Ordering::SeqCst); }
    #[test]
    fn held_scalar_deleting_destroy_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_1_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_1(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_1(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_2_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_2(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_2(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_3_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_3(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_3(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_4_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_4(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_4(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_5_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_5(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_5(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_6_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_6(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_6(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_7_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_7(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_7(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_8_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_8(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_8(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_9_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_9(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_9(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_10_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_10(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_10(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_11_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_11(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_11(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_12_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_12(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_12(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_13_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_13(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_13(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_14_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_14(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_14(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_15_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_15(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_15(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_16_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_16(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_16(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_17_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_17(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_17(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_18_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_18(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_18(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_19_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_19(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_19(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_20_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_20(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_20(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_21_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        let r = held_scalar_deleting_destroy_21(p, mark_body, mark_delete, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let r2 = held_scalar_deleting_destroy_21(p, mark_body, mark_delete, 1);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 4);}
    #[test]
    fn held_scalar_deleting_destroy_22_order_and_flag() {
        let _guard = LOCK.lock().unwrap();
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0u8; 8];
        let p = buf.as_mut_ptr();
        // flags = 0: body destructor only, no free, pointer returned.
        let r = held_scalar_deleting_destroy_22(p, mark_body, mark_delete_mgr, 0);
        assert_eq!(r, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        // flags = 2: bit 0 clear, so still no free (a "flags != 0" model
        // would wrongly free here).
        let r2 = held_scalar_deleting_destroy_22(p, mark_body, mark_delete_mgr, 2);
        assert_eq!(r2, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
        // flags = 1: body destructor then the unsized heap free, in order.
        let r3 = held_scalar_deleting_destroy_22(p, mark_body, mark_delete_mgr, 1);
        assert_eq!(r3, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 5);
        // flags = 3: bit 0 set, so the free runs as well.
        let r4 = held_scalar_deleting_destroy_22(p, mark_body, mark_delete_mgr, 3);
        assert_eq!(r4, p);
        assert_eq!(ORDER.load(Ordering::SeqCst), 8);}
}
