//! MOPP 木形状の転送処理（B013 残り分）。

/// 内部転送先のシーム。
pub trait MoppForwardTarget {
    /// 対象ポインタと 4 引数で転送する。
    fn forward(&mut self, target: i32, a: i32, b: i32, c: f32, d: i32);
}

/// 保持ポインタを使って内部対象へ転送する。
pub fn forward_to_target(
    stored_target: i32,
    a: i32,
    b: i32,
    c: f32,
    d: i32,
    target: &mut dyn MoppForwardTarget,
) {
    target.forward(stored_target, a, b, c, d);
}

/// インターフェースの転送スロットへ委譲するシーム。
pub trait MoppInterface {
    /// 転送スロットを呼ぶ。
    fn forward_slot(&mut self, a: i32, b: f32, c: i32);
}

/// インターフェースへそのまま転送する。
pub fn forward_via_interface(interface: &mut dyn MoppInterface, a: i32, b: f32, c: i32) {
    interface.forward_slot(a, b, c);
}

/// MOPP 処理の仮想機械シーム。
pub trait MoppVm {
    /// 本体レコードを受けて処理する。
    fn run(&mut self, container: i32, stored: i32, input: i32, body: &MoppBody, collector: i32);
}

/// MOPP 処理用に組み立てる本体レコード。
#[derive(Debug, Clone, PartialEq)]
pub struct MoppBody {
    /// 内包形状。
    pub contained_shape: i32,
    /// ゼロ値。
    pub zero_field: i32,
    /// 元本体の第 3 値。
    pub source_third: i32,
    /// 元本体ポインタ。
    pub source_pointer: i32,
}

/// MOPP 形状の処理（部分着地）。
///
/// 順序: 計時開始シーム、本体レコードの組み立て（内包形状、ゼロ、
/// 元本体の値の複写）、仮想機械の実行、計時終了シーム。
/// 内包形状が 0 でなければそのコンテナ値を、そうでなければ 0 を渡す。
pub fn process_mopp_shape(
    contained_shape: i32,
    container_of_contained: i32,
    stored: i32,
    input: i32,
    source_third: i32,
    source_pointer: i32,
    collector: i32,
    vm: &mut dyn MoppVm,
    timer: &mut dyn FnMut(bool),
) {
    timer(true);
    let body = MoppBody { contained_shape, zero_field: 0, source_third, source_pointer };
    let container = if contained_shape != 0 { container_of_contained } else { 0 };
    vm.run(container, stored, input, &body, collector);
    timer(false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Vm {
        got: RefCell<Option<(i32, MoppBody)>>,
    }
    impl MoppVm for Vm {
        fn run(&mut self, container: i32, _s: i32, _i: i32, body: &MoppBody, _c: i32) {
            *self.got.borrow_mut() = Some((container, body.clone()));
        }
    }

    #[test]
    fn body_assembly_and_container_choice() {
        let vm = Vm { got: RefCell::new(None) };
        let mut vm = vm;
        let order = RefCell::new(vec![]);
        process_mopp_shape(5, 55, 1, 2, 33, 44, 6, &mut vm, &mut |start| order.borrow_mut().push(start));
        let (container, body) = vm.got.borrow().clone().unwrap();
        assert_eq!(container, 55);
        assert_eq!(body, MoppBody { contained_shape: 5, zero_field: 0, source_third: 33, source_pointer: 44 });
        assert_eq!(*order.borrow(), vec![true, false]);
    }
}
