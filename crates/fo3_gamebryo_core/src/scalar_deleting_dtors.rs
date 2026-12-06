//! スカラ削除デストラクタのモデル (マネージャ全域削除形)。
//!
//! 各本体は順序どおりに: オブジェクト先頭へ自身の仮想表ワードを書き戻し、
//! 本体デストラクタを呼び、フラグ引数のビット 0 が立っている場合だけ
//! マネージャの削除関数へオブジェクトを渡し、最後にオブジェクト自身を返す。
//! 仮想表ワードだけが本体ごとに違う。

/// 本体デストラクタのシグネチャ: オブジェクト自身を受ける。
pub type DtorBodyFn = fn(*mut u8);

/// マネージャ削除関数のシグネチャ: マネージャとオブジェクトを受ける。
pub type ManagerDeleteFn = fn(*mut u8, *mut u8);

/// マネージャオブジェクトのアドレス。
pub const MEMORY_MANAGER_GLOBAL: usize = 0x0109_0a78;

/// スカラ削除デストラクタの共通本体。
pub fn scalar_deleting_destroy(object: *mut u8, own_vtable: usize, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    // 仮想表ワードの書き戻しは無条件で最初に行われる。
    unsafe { *(object as *mut usize) = own_vtable; }
    body(object);
    if flags & 1 != 0 {
        manager_delete(MEMORY_MANAGER_GLOBAL as *mut u8, object);
    }
    object
}

/// 仮想表ワード 0xe1ee04 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xe1ee04(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xe1ee04, body, manager_delete, flags)
}

/// 仮想表ワード 0xe20180 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xe20180(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xe20180, body, manager_delete, flags)
}

/// 仮想表ワード 0xdbd304 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xdbd304(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xdbd304, body, manager_delete, flags)
}

/// 仮想表ワード 0xdcb654 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xdcb654(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xdcb654, body, manager_delete, flags)
}

/// 仮想表ワード 0xdcb804 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xdcb804(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xdcb804, body, manager_delete, flags)
}

/// 仮想表ワード 0xde4820 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xde4820(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xde4820, body, manager_delete, flags)
}

/// 仮想表ワード 0xe0a484 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xe0a484(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xe0a484, body, manager_delete, flags)
}

/// 仮想表ワード 0xea8424 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xea8424(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xea8424, body, manager_delete, flags)
}

/// 仮想表ワード 0xea8564 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xea8564(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xea8564, body, manager_delete, flags)
}

/// 仮想表ワード 0xea8998 を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xea8998(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xea8998, body, manager_delete, flags)
}

/// 仮想表ワード 0xea972c を持つ所有者のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_with_vtable_0xea972c(object: *mut u8, body: DtorBodyFn, manager_delete: ManagerDeleteFn, flags: u32) -> *mut u8 {
    scalar_deleting_destroy(object, 0xea972c, body, manager_delete, flags)
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static ORDER: AtomicUsize = AtomicUsize::new(0);
    static BODY_ORDER: AtomicUsize = AtomicUsize::new(0);
    static DELETE_ORDER: AtomicUsize = AtomicUsize::new(0);
    fn fake_body(_o: *mut u8) { BODY_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    fn fake_delete(_m: *mut u8, _o: *mut u8) { DELETE_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xe1ee04_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xe1ee04(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xe1ee04);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xe1ee04(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xe20180_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xe20180(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xe20180);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xe20180(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xdbd304_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xdbd304(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xdbd304);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xdbd304(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xdcb654_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xdcb654(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xdcb654);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xdcb654(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xdcb804_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xdcb804(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xdcb804);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xdcb804(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xde4820_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xde4820(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xde4820);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xde4820(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xe0a484_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xe0a484(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xe0a484);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xe0a484(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xea8424_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xea8424(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xea8424);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xea8424(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xea8564_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xea8564(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xea8564);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xea8564(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xea8998_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xea8998(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xea8998);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xea8998(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn scalar_deleting_destroy_with_vtable_0xea972c_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0usize; 4];
        let obj = buf.as_mut_ptr() as *mut u8;
        let returned = scalar_deleting_destroy_with_vtable_0xea972c(obj, fake_body, fake_delete, 0);
        assert_eq!(returned, obj);
        assert_eq!(buf[0], 0xea972c);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        let returned = scalar_deleting_destroy_with_vtable_0xea972c(obj, fake_body, fake_delete, 1);
        assert_eq!(returned, obj);
        assert_eq!(ORDER.load(Ordering::SeqCst), 3);
        assert!(BODY_ORDER.load(Ordering::SeqCst) < DELETE_ORDER.load(Ordering::SeqCst));
    }
}
