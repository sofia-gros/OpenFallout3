//! 制約チェーン動作の転送（B013 残り分）。

/// 呼び出し対象のシーム。
pub trait InvokeTarget {
    /// 引数で対象を呼ぶ。
    fn invoke(&mut self, arg: i32);
}

/// 保持する対象へそのまま転送する。
pub fn forward_invoke(target: &mut dyn InvokeTarget, arg: i32) {
    target.invoke(arg);
}

/// 常に 0 を返すスタンドアロン関数。
pub fn always_zero(_arg0: i32, _arg1: i32) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct T {
        got: Cell<i32>,
    }
    impl InvokeTarget for T {
        fn invoke(&mut self, arg: i32) {
            self.got.set(arg);
        }
    }

    #[test]
    fn forward_and_zero() {
        let mut t = T { got: Cell::new(0) };
        forward_invoke(&mut t, 42);
        assert_eq!(t.got.get(), 42);
        assert_eq!(always_zero(1, 2), 0);
    }
}
