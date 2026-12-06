//! ガード付き仮想ディスパッチのモデル。
//!
//! 各本体は対象ポインタフィールドを調べ、非ヌルなら対象の仮想表の
//! 指定スロットへ処理を委ね (引数がある本体は引数をそのまま渡し、
//! 戻り値がある本体はその戻り値を返す)、ヌルなら何もせず既定値
//! (戻り値がある本体は 0) を返す。スロットのオフセットは本体ごとに違う。

/// ガード付きディスパッチの所有者。証明済みフィールドはオフセット 0x60 の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00760000O2State {
    _pad_0x0: [u8; 96],
    /// バイトオフセット 0x60 の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for Block00760000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}
impl Block00760000O2State {
    /// 仮想表スロットのバイトオフセット (+0x288)。
    pub const SLOT_OFFSET: usize = 0x288;
    /// 対象が非ヌルならスロット関数へ委ね、ヌルなら既定値を返す。
    pub fn dispatch_if_target_present(&self, slot_function: fn(*mut u8) -> i32) -> i32 {
        if !self.target_object.is_null() {
            slot_function(self.target_object)
        } else {
            0
        }
    }
}

/// ガード付きディスパッチの所有者。証明済みフィールドはオフセット 0x24 の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block007c0000O2State {
    _pad_0x0: [u8; 36],
    /// バイトオフセット 0x24 の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for Block007c0000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}
impl Block007c0000O2State {
    /// 仮想表スロットのバイトオフセット (+0x5c)。
    pub const SLOT_OFFSET: usize = 0x5c;
    /// 対象が非ヌルならスロット関数へ委ね、ヌルなら既定値を返す。
    pub fn dispatch_if_target_present(&self, slot_function: fn(*mut u8, i32) -> (), value: i32) -> () {
        if !self.target_object.is_null() {
            slot_function(self.target_object, value);
        }
    }
}

/// ガード付きディスパッチの所有者。証明済みフィールドはオフセット 0x18 の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block00940000O2State {
    _pad_0x0: [u8; 24],
    /// バイトオフセット 0x18 の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for Block00940000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}
impl Block00940000O2State {
    /// 仮想表スロットのバイトオフセット (+0xc)。
    pub const SLOT_OFFSET: usize = 0xc;
    /// 対象が非ヌルならスロット関数へ委ね、ヌルなら既定値を返す。
    pub fn dispatch_if_target_present(&self, slot_function: fn(*mut u8) -> i32) -> i32 {
        if !self.target_object.is_null() {
            slot_function(self.target_object)
        } else {
            0
        }
    }
}

/// ガード付きディスパッチの所有者。証明済みフィールドはオフセット 0x60 の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block006e0000O2State {
    _pad_0x0: [u8; 96],
    /// バイトオフセット 0x60 の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for Block006e0000O2State {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}
impl Block006e0000O2State {
    /// 仮想表スロットのバイトオフセット (+0x120)。
    pub const SLOT_OFFSET: usize = 0x120;
    /// 対象が非ヌルならスロット関数へ委ね、ヌルなら既定値を返す。
    pub fn dispatch_if_target_present(&self, slot_function: fn(*mut u8, i32) -> (), value: i32) -> () {
        if !self.target_object.is_null() {
            slot_function(self.target_object, value);
        }
    }
}

/// ガード付きディスパッチの所有者。証明済みフィールドはオフセット 0x184 の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block006e0000O2State_184_20 {
    _pad_0x0: [u8; 388],
    /// バイトオフセット 0x184 の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for Block006e0000O2State_184_20 {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}
impl Block006e0000O2State_184_20 {
    /// 仮想表スロットのバイトオフセット (+0x20)。
    pub const SLOT_OFFSET: usize = 0x20;
    /// 対象が非ヌルならスロット関数へ委ね、ヌルなら既定値を返す。
    pub fn dispatch_if_target_present(&self, slot_function: fn(*mut u8) -> i32) -> i32 {
        if !self.target_object.is_null() {
            slot_function(self.target_object)
        } else {
            0
        }
    }
}

/// ガード付きディスパッチの所有者。証明済みフィールドはオフセット 0x60 の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block006e0000O2State_60_524 {
    _pad_0x0: [u8; 96],
    /// バイトオフセット 0x60 の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for Block006e0000O2State_60_524 {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}
impl Block006e0000O2State_60_524 {
    /// 仮想表スロットのバイトオフセット (+0x524)。
    pub const SLOT_OFFSET: usize = 0x524;
    /// 対象が非ヌルならスロット関数へ委ね、ヌルなら既定値を返す。
    pub fn dispatch_if_target_present(&self, slot_function: fn(*mut u8) -> ()) -> () {
        if !self.target_object.is_null() {
            slot_function(self.target_object);
        }
    }
}

/// ガード付きディスパッチの所有者。証明済みフィールドはオフセット 0x60 の対象ポインタだけである。
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Block006e0000O2State_60_188 {
    _pad_0x0: [u8; 96],
    /// バイトオフセット 0x60 の対象ポインタ。
    pub target_object: *mut u8,
}

impl Default for Block006e0000O2State_60_188 {
    fn default() -> Self {
        // 全フィールドが数値かバイトブロックなので、全ゼロ値が妥当な既定値である。
        unsafe { std::mem::zeroed() }
    }
}
impl Block006e0000O2State_60_188 {
    /// 仮想表スロットのバイトオフセット (+0x188)。
    pub const SLOT_OFFSET: usize = 0x188;
    /// 対象が非ヌルならスロット関数へ委ね、ヌルなら既定値を返す。
    pub fn dispatch_if_target_present(&self, slot_function: fn(*mut u8) -> ()) -> () {
        if !self.target_object.is_null() {
            slot_function(self.target_object);
        }
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    fn counting_i32(_t: *mut u8) -> i32 { CALLS.fetch_add(1, Ordering::SeqCst); 55 }
    fn counting_i32_arg(_t: *mut u8, v: i32) -> i32 { CALLS.fetch_add(1, Ordering::SeqCst); v + 1 }
    fn counting_usize(_t: *mut u8) -> usize { CALLS.fetch_add(1, Ordering::SeqCst); 99 }
    fn counting_void(_t: *mut u8) { CALLS.fetch_add(1, Ordering::SeqCst); }
    fn counting_void_arg(_t: *mut u8, _v: i32) { CALLS.fetch_add(1, Ordering::SeqCst); }
    #[test]
    fn block00760000o2state_dispatch() {
        let mut s = Block00760000O2State::default();
        CALLS.store(0, Ordering::SeqCst);
        assert_eq!(s.dispatch_if_target_present(counting_i32), 0);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        s.target_object = 0x1000 as *mut u8;
        assert_eq!(s.dispatch_if_target_present(counting_i32), 55);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(Block00760000O2State::SLOT_OFFSET, 0x288);
    }
    #[test]
    fn block007c0000o2state_dispatch() {
        let mut s = Block007c0000O2State::default();
        CALLS.store(0, Ordering::SeqCst);
        s.dispatch_if_target_present(counting_void_arg, 5);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        s.target_object = 0x1000 as *mut u8;
        s.dispatch_if_target_present(counting_void_arg, 5);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(Block007c0000O2State::SLOT_OFFSET, 0x5c);
    }
    #[test]
    fn block00940000o2state_dispatch() {
        let mut s = Block00940000O2State::default();
        CALLS.store(0, Ordering::SeqCst);
        assert_eq!(s.dispatch_if_target_present(counting_i32), 0);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        s.target_object = 0x1000 as *mut u8;
        assert_eq!(s.dispatch_if_target_present(counting_i32), 55);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(Block00940000O2State::SLOT_OFFSET, 0xc);
    }
    #[test]
    fn block006e0000o2state_dispatch() {
        let mut s = Block006e0000O2State::default();
        CALLS.store(0, Ordering::SeqCst);
        s.dispatch_if_target_present(counting_void_arg, 5);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        s.target_object = 0x1000 as *mut u8;
        s.dispatch_if_target_present(counting_void_arg, 5);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(Block006e0000O2State::SLOT_OFFSET, 0x120);
    }
    #[test]
    fn block006e0000o2state_184_20_dispatch() {
        let mut s = Block006e0000O2State_184_20::default();
        CALLS.store(0, Ordering::SeqCst);
        assert_eq!(s.dispatch_if_target_present(counting_i32), 0);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        s.target_object = 0x1000 as *mut u8;
        assert_eq!(s.dispatch_if_target_present(counting_i32), 55);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(Block006e0000O2State_184_20::SLOT_OFFSET, 0x20);
    }
    #[test]
    fn block006e0000o2state_60_524_dispatch() {
        let mut s = Block006e0000O2State_60_524::default();
        CALLS.store(0, Ordering::SeqCst);
        s.dispatch_if_target_present(counting_void);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        s.target_object = 0x1000 as *mut u8;
        s.dispatch_if_target_present(counting_void);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(Block006e0000O2State_60_524::SLOT_OFFSET, 0x524);
    }
    #[test]
    fn block006e0000o2state_60_188_dispatch() {
        let mut s = Block006e0000O2State_60_188::default();
        CALLS.store(0, Ordering::SeqCst);
        s.dispatch_if_target_present(counting_void);
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
        s.target_object = 0x1000 as *mut u8;
        s.dispatch_if_target_present(counting_void);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(Block006e0000O2State_60_188::SLOT_OFFSET, 0x188);
    }
}
