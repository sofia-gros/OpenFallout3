//! 登録ストア初期化のモデル。
//!
//! 2 つの形がある。登録形はマネージャオブジェクトへキーと
//! コールバックの組を登録し、返されたハンドルを共有スロットへ格納する。
//! 生成形は 4 つの整数引数で生成関数を呼び、返されたハンドルを
//! 共有スロットへ格納する。どちらも呼び出しは 1 回で、格納はその後である。

/// マネージャへの登録関数のシグネチャ: マネージャ、キー、コールバックを取りハンドルを返す。
pub type ManagerRegisterFn = fn(*mut u8, usize, usize) -> usize;

/// 4 整数引数の生成関数のシグネチャ。
pub type CreateFromFourIntsFn = fn(i32, i32, i32, i32) -> usize;

/// 登録結果を受け取る共有スロット。
#[derive(Debug, Clone, Copy, Default)]
pub struct RegistrationGlobals {
    /// マネージャオブジェクトへのポインタ (登録形が読み取る)。
    pub manager: *mut u8,
    /// 登録・生成の結果ハンドル。
    pub registered_handle: usize,
}

/// キー 0xe80a00 とコールバック 0x9ef7e0 をマネージャへ登録し、ハンドルを結果スロット (0x11697e4) へ格納する。
pub fn register_callback_for_key_0xe80a00(globals: &mut RegistrationGlobals, register: ManagerRegisterFn) {
    globals.registered_handle = register(globals.manager, 0xe80a00, 0x9ef7e0);
}

/// キー 0xe80eb0 とコールバック 0x9f4210 をマネージャへ登録し、ハンドルを結果スロット (0x1169818) へ格納する。
pub fn register_callback_for_key_0xe80eb0(globals: &mut RegistrationGlobals, register: ManagerRegisterFn) {
    globals.registered_handle = register(globals.manager, 0xe80eb0, 0x9f4210);
}

/// キー 0xe80f74 とコールバック 0x9f5010 をマネージャへ登録し、ハンドルを結果スロット (0x116981c) へ格納する。
pub fn register_callback_for_key_0xe80f74(globals: &mut RegistrationGlobals, register: ManagerRegisterFn) {
    globals.registered_handle = register(globals.manager, 0xe80f74, 0x9f5010);
}

/// キー 0xe80ff8 とコールバック 0x9f5160 をマネージャへ登録し、ハンドルを結果スロット (0x1169820) へ格納する。
pub fn register_callback_for_key_0xe80ff8(globals: &mut RegistrationGlobals, register: ManagerRegisterFn) {
    globals.registered_handle = register(globals.manager, 0xe80ff8, 0x9f5160);
}

/// キー 0xe812d0 とコールバック 0x9f6c90 をマネージャへ登録し、ハンドルを結果スロット (0x116983c) へ格納する。
pub fn register_callback_for_key_0xe812d0(globals: &mut RegistrationGlobals, register: ManagerRegisterFn) {
    globals.registered_handle = register(globals.manager, 0xe812d0, 0x9f6c90);
}

/// キー 0xe86d74 とコールバック 0xa63780 をマネージャへ登録し、ハンドルを結果スロット (0x116c494) へ格納する。
pub fn register_callback_for_key_0xe86d74(globals: &mut RegistrationGlobals, register: ManagerRegisterFn) {
    globals.registered_handle = register(globals.manager, 0xe86d74, 0xa63780);
}

/// キー 0xe7bb64 とコールバック 0xa64790 をマネージャへ登録し、ハンドルを結果スロット (0x116c49c) へ格納する。
pub fn register_callback_for_key_0xe7bb64(globals: &mut RegistrationGlobals, register: ManagerRegisterFn) {
    globals.registered_handle = register(globals.manager, 0xe7bb64, 0xa64790);
}

/// 生成関数を (240, 240, 240, 255) で呼び、ハンドルを結果スロット (0x1169800) へ格納する。
pub fn create_handle_for_values_240_240_240_255(globals: &mut RegistrationGlobals, create: CreateFromFourIntsFn) {
    globals.registered_handle = create(240, 240, 240, 255);
}

/// 生成関数を (120, 120, 120, 255) で呼び、ハンドルを結果スロット (0x1169804) へ格納する。
pub fn create_handle_for_values_120_120_120_255(globals: &mut RegistrationGlobals, create: CreateFromFourIntsFn) {
    globals.registered_handle = create(120, 120, 120, 255);
}

/// 生成関数を (240, 200, 0, 200) で呼び、ハンドルを結果スロット (0x1169810) へ格納する。
pub fn create_handle_for_values_240_200_0_200(globals: &mut RegistrationGlobals, create: CreateFromFourIntsFn) {
    globals.registered_handle = create(240, 200, 0, 200);
}

/// 生成関数を (140, 240, 140, 140) で呼び、ハンドルを結果スロット (0x116982c) へ格納する。
pub fn create_handle_for_values_140_240_140_140(globals: &mut RegistrationGlobals, create: CreateFromFourIntsFn) {
    globals.registered_handle = create(140, 240, 140, 140);
}

/// 生成関数を (70, 200, 70, 140) で呼び、ハンドルを結果スロット (0x1169830) へ格納する。
pub fn create_handle_for_values_70_200_70_140(globals: &mut RegistrationGlobals, create: CreateFromFourIntsFn) {
    globals.registered_handle = create(70, 200, 70, 140);
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SEEN_KEY: AtomicUsize = AtomicUsize::new(0);
    static SEEN_CB: AtomicUsize = AtomicUsize::new(0);
    static SEEN_SUM: AtomicUsize = AtomicUsize::new(0);
    fn fake_register(_m: *mut u8, key: usize, cb: usize) -> usize { SEEN_KEY.store(key, Ordering::SeqCst); SEEN_CB.store(cb, Ordering::SeqCst); 4242 }
    fn fake_create(a: i32, b: i32, c: i32, d: i32) -> usize { SEEN_SUM.store((a + b * 3 + c * 5 + d * 7) as usize, Ordering::SeqCst); 777 }
    #[test]
    fn register_callback_for_key_0xe80a00_behavior() {
        let mut g = RegistrationGlobals::default();
        register_callback_for_key_0xe80a00(&mut g, fake_register);
        assert_eq!(g.registered_handle, 4242);
        assert_eq!(SEEN_KEY.load(Ordering::SeqCst), 0xe80a00);
        assert_eq!(SEEN_CB.load(Ordering::SeqCst), 0x9ef7e0);
    }
    #[test]
    fn register_callback_for_key_0xe80eb0_behavior() {
        let mut g = RegistrationGlobals::default();
        register_callback_for_key_0xe80eb0(&mut g, fake_register);
        assert_eq!(g.registered_handle, 4242);
        assert_eq!(SEEN_KEY.load(Ordering::SeqCst), 0xe80eb0);
        assert_eq!(SEEN_CB.load(Ordering::SeqCst), 0x9f4210);
    }
    #[test]
    fn register_callback_for_key_0xe80f74_behavior() {
        let mut g = RegistrationGlobals::default();
        register_callback_for_key_0xe80f74(&mut g, fake_register);
        assert_eq!(g.registered_handle, 4242);
        assert_eq!(SEEN_KEY.load(Ordering::SeqCst), 0xe80f74);
        assert_eq!(SEEN_CB.load(Ordering::SeqCst), 0x9f5010);
    }
    #[test]
    fn register_callback_for_key_0xe80ff8_behavior() {
        let mut g = RegistrationGlobals::default();
        register_callback_for_key_0xe80ff8(&mut g, fake_register);
        assert_eq!(g.registered_handle, 4242);
        assert_eq!(SEEN_KEY.load(Ordering::SeqCst), 0xe80ff8);
        assert_eq!(SEEN_CB.load(Ordering::SeqCst), 0x9f5160);
    }
    #[test]
    fn register_callback_for_key_0xe812d0_behavior() {
        let mut g = RegistrationGlobals::default();
        register_callback_for_key_0xe812d0(&mut g, fake_register);
        assert_eq!(g.registered_handle, 4242);
        assert_eq!(SEEN_KEY.load(Ordering::SeqCst), 0xe812d0);
        assert_eq!(SEEN_CB.load(Ordering::SeqCst), 0x9f6c90);
    }
    #[test]
    fn register_callback_for_key_0xe86d74_behavior() {
        let mut g = RegistrationGlobals::default();
        register_callback_for_key_0xe86d74(&mut g, fake_register);
        assert_eq!(g.registered_handle, 4242);
        assert_eq!(SEEN_KEY.load(Ordering::SeqCst), 0xe86d74);
        assert_eq!(SEEN_CB.load(Ordering::SeqCst), 0xa63780);
    }
    #[test]
    fn register_callback_for_key_0xe7bb64_behavior() {
        let mut g = RegistrationGlobals::default();
        register_callback_for_key_0xe7bb64(&mut g, fake_register);
        assert_eq!(g.registered_handle, 4242);
        assert_eq!(SEEN_KEY.load(Ordering::SeqCst), 0xe7bb64);
        assert_eq!(SEEN_CB.load(Ordering::SeqCst), 0xa64790);
    }
    #[test]
    fn create_handle_for_values_240_240_240_255_behavior() {
        let mut g = RegistrationGlobals::default();
        create_handle_for_values_240_240_240_255(&mut g, fake_create);
        assert_eq!(g.registered_handle, 777);
        assert_eq!(SEEN_SUM.load(Ordering::SeqCst), 3945);
    }
    #[test]
    fn create_handle_for_values_120_120_120_255_behavior() {
        let mut g = RegistrationGlobals::default();
        create_handle_for_values_120_120_120_255(&mut g, fake_create);
        assert_eq!(g.registered_handle, 777);
        assert_eq!(SEEN_SUM.load(Ordering::SeqCst), 2865);
    }
    #[test]
    fn create_handle_for_values_240_200_0_200_behavior() {
        let mut g = RegistrationGlobals::default();
        create_handle_for_values_240_200_0_200(&mut g, fake_create);
        assert_eq!(g.registered_handle, 777);
        assert_eq!(SEEN_SUM.load(Ordering::SeqCst), 2240);
    }
    #[test]
    fn create_handle_for_values_140_240_140_140_behavior() {
        let mut g = RegistrationGlobals::default();
        create_handle_for_values_140_240_140_140(&mut g, fake_create);
        assert_eq!(g.registered_handle, 777);
        assert_eq!(SEEN_SUM.load(Ordering::SeqCst), 2540);
    }
    #[test]
    fn create_handle_for_values_70_200_70_140_behavior() {
        let mut g = RegistrationGlobals::default();
        create_handle_for_values_70_200_70_140(&mut g, fake_create);
        assert_eq!(g.registered_handle, 777);
        assert_eq!(SEEN_SUM.load(Ordering::SeqCst), 2000);
    }
}
