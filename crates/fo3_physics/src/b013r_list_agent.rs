//! リスト型エージェントの生成補助（B013 残り分）。

/// 形状種別を取り出せる衝突体のシーム。
pub trait ShapeTypedCollidable {
    /// 形状種別を返す。
    fn shape_type(&self) -> i32;
}

/// 生成入力レコード。
#[derive(Debug, Clone, PartialEq)]
pub struct ListAgentInput<C> {
    /// 先頭値。
    pub first_value: i32,
    /// 衝突体。
    pub collidable: C,
    /// 追加値その 1。
    pub extra_b: i32,
    /// 追加値その 2。
    pub extra_c: i32,
    /// 形状種別。
    pub shape_type: i32,
    /// 追加値その 3。
    pub extra_d: i32,
}

/// 未使用の第一引数を捨てて内部ビルダーへ転送する。
pub fn forward_to_builder(
    arg1: i32,
    value_a: f32,
    value_b: f32,
    arg4: i32,
    build: &mut dyn FnMut(i32, f32, f32, i32),
) {
    build(arg1, value_a, value_b, arg4);
}

/// エージェント生成の入口: 型名で初期化し、登録処理を呼び、終了スロットの値を返す。
///
/// 順序: 型名初期化スロット、登録処理、終了スロットの順。
pub fn create_list_agent(
    type_name: &str,
    init_with_type_name: &mut dyn FnMut(&str),
    register: &mut dyn FnMut(i32, i32),
    finish: &mut dyn FnMut() -> u32,
    a2: i32,
    a3: i32,
) -> u32 {
    init_with_type_name(type_name);
    register(a2, a3);
    finish()
}

/// 衝突体から形状種別を読み、入力レコードを組み立てて生成処理へ渡す。
pub fn build_list_agent_input<C: ShapeTypedCollidable>(
    context: i32,
    a: i32,
    collidable: C,
    b: i32,
    c: i32,
    d: i32,
    submit: &mut dyn FnMut(i32, &ListAgentInput<C>),
) {
    let shape_type = collidable.shape_type();
    let input = ListAgentInput { first_value: a, collidable, extra_b: b, extra_c: c, shape_type, extra_d: d };
    submit(context, &input);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn forward_drops_nothing_but_unused_first_param_position() {
        let log = RefCell::new(vec![]);
        forward_to_builder(11, 1.5, 2.5, 44, &mut |a, x, y, b| log.borrow_mut().push((a, x, y, b)));
        assert_eq!(*log.borrow(), vec![(11, 1.5, 2.5, 44)]);
    }

    #[test]
    fn create_order() {
        let log = RefCell::new(vec![]);
        let r = create_list_agent(
            "T",
            &mut |_| log.borrow_mut().push("init"),
            &mut |_, _| log.borrow_mut().push("reg"),
            &mut || {
                log.borrow_mut().push("fin");
                9
            },
            1,
            2,
        );
        assert_eq!(r, 9);
        assert_eq!(*log.borrow(), vec!["init", "reg", "fin"]);
    }

    struct Col;
    impl ShapeTypedCollidable for Col {
        fn shape_type(&self) -> i32 {
            6
        }
    }

    #[test]
    fn input_assembly() {
        let seen = RefCell::new(0);
        build_list_agent_input(3, 10, Col, 20, 30, 40, &mut |ctx, input| {
            assert_eq!(ctx, 3);
            assert_eq!(input.shape_type, 6);
            assert_eq!(input.first_value, 10);
            assert_eq!(input.extra_d, 40);
            *seen.borrow_mut() += 1;
        });
        assert_eq!(*seen.borrow(), 1);
    }
}
