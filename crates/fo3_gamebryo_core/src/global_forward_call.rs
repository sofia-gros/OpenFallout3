//! 固定グローバルオブジェクトへの転送呼び出し: ポインタ引数が
//! 指す値を読み、その値 1 個だけを引数に、固定アドレスの
//! グローバルオブジェクトのメソッドを呼ぶ。
//!
//! 本体は 5 命令で完結する: 引数ポインタの指す i32 を読み、
//! スタックへ積み、レジスタを固定グローバルオブジェクトの
//! アドレスに設定し、メソッド入口を呼んで戻る。分岐は無く、
//! 戻り値も無く、それ以外の副作用も無い。メソッド自体は
//! シーム (名前つきフック) として外に出す。

/// 呼び出し先グローバルオブジェクトの固定アドレス。
pub const FORWARD_TARGET_GLOBAL_ADDRESS: usize = 0x0109_0a78;
/// 呼び出されるメソッド入口のアドレス。
pub const FORWARD_TARGET_METHOD_ADDRESS: usize = 0x0086_ba60;

/// 転送呼び出しが使うシーム。
pub struct GlobalForwardCallHooks {
    /// 固定グローバルオブジェクトのメソッド: 値 1 個を受け取る。
    pub call_global_object_method: fn(i32),
}

/// ポインタの指す値を固定グローバルオブジェクトへ転送する。
pub unsafe fn forward_stored_value_to_global_object(
    source: *const i32,
    hooks: &GlobalForwardCallHooks,
) {
    let value = source.read_unaligned();
    (hooks.call_global_object_method)(value);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static RECEIVED: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
    }

    fn fake_method(value: i32) {
        RECEIVED.with(|r| r.borrow_mut().push(value));
    }

    #[test]
    fn forwards_the_pointed_value_exactly_once() {
        RECEIVED.with(|r| r.borrow_mut().clear());
        let stored: i32 = -12345678;
        let hooks = GlobalForwardCallHooks { call_global_object_method: fake_method };
        unsafe { forward_stored_value_to_global_object(&stored, &hooks) };
        RECEIVED.with(|r| assert_eq!(*r.borrow(), vec![-12345678]));
    }

    #[test]
    fn target_constants_match_the_fixed_addresses() {
        assert_eq!(FORWARD_TARGET_GLOBAL_ADDRESS, 0x0109_0a78);
        assert_eq!(FORWARD_TARGET_METHOD_ADDRESS, 0x0086_ba60);
    }
}
