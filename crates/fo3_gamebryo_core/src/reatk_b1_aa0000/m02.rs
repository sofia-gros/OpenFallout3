//! 第一群その2: 照会ゲート・付着確認・配列生成など。
//! 未同定の呼び先・大域値は seam として受け取る。

/// 整数値つき名前オブジェクト（0x00aa6010）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntNamed {
    pub value: i32,
}

/// 0x00aa6010: 値を保持して構築し、大域名値で名前設定 seam を呼ぶ。
pub fn construct_int_named(value: i32, global_name: u32, set_name: &mut dyn FnMut(u32)) -> IntNamed {
    let obj = IntNamed { value };
    set_name(global_name);
    obj
}

/// 照会の受け手の状態（0x00aaa4e0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReceiverState {
    pub state: i32,
}

/// 0x00aaa4e0: 種別が3でも1でもなく入力がある場合だけ照会を組み立て、
/// 照会 seam が真なら受け手の状態を2にして false を返す。それ以外は true。
pub fn query_gate(
    kind: i32,
    has_input: bool,
    receiver: &mut ReceiverState,
    build_query: &mut dyn FnMut(),
    query: &mut dyn FnMut() -> bool,
) -> bool {
    if kind != 3 && kind != 1 && has_input {
        build_query();
        if query() {
            receiver.state = 2;
            return false;
        }
    }
    true
}

/// 0x00ab7c10: 構築時に大域名値で名前設定 seam を呼ぶ（0x00aa5fa0 と別型）。
pub fn construct_named_b(global_name: u32, set_name: &mut dyn FnMut(u32)) -> u32 {
    set_name(global_name);
    global_name
}

/// 0x00aaa030: 静的インスタンス（token 0）へ引数をそのまま転送する。
pub fn static_forward(argument: u32, forward: &mut dyn FnMut(u32, u32)) {
    forward(0, argument);
}

/// 0x00aaef70: 親が先頭要素と違う場合だけ、先頭要素へデータとフラグ1で付着し、
/// 既定設定をデータへ適用する。先頭取得 seam は条件判定と付着対象取得で2回呼ばれる。
pub fn attach_check(
    parent: u32,
    data: u32,
    first: &mut dyn FnMut() -> u32,
    attach: &mut dyn FnMut(u32, u32, i32),
    apply_config: &mut dyn FnMut(),
) {
    if parent != first() {
        let target = first();
        attach(target, data, 1);
        apply_config();
    }
}

/// 0x00aa9810: 入力の値を先に渡し、次に入力と相手を基底処理へ渡す。
pub fn value_then_base(
    value: f32,
    input: u32,
    other: u32,
    set_value: &mut dyn FnMut(f32),
    base: &mut dyn FnMut(u32, u32),
) {
    set_value(value);
    base(input, other);
}

/// 配列要素（0x00ab0440）。構築時の既定は field0c=0、field0e=0xff。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrayElem {
    pub words: [u32; 3],
    pub field0c: u16,
    pub field0e: u8,
}

/// 0x00ab0440: 既定要素を n 個生成する。
pub fn make_array(n: usize) -> Vec<ArrayElem> {
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        v.push(ArrayElem { words: [0; 3], field0c: 0, field0e: 0xff });
    }
    v
}

/// 子要素のフラグ（0x00ab6f00）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChildFlag {
    pub dirty: bool,
}

/// 0x00ab6f00: 個数を最初に確定し、先頭からその個数だけ走査して
/// 存在する子要素の dirty を立てる。
pub fn mark_children_dirty(children: &mut [Option<ChildFlag>], count: usize) {
    let n = count;
    for i in 0..n {
        if let Some(child) = &mut children[i] {
            child.dirty = true;
        }
    }
}

/// 0x00ab8af0: 第1引数を捨て、第2・第3引数を seam へ転送する。
pub fn forward_last_two(_a: i32, b: i32, c: i32, forward: &mut dyn FnMut(i32, i32)) {
    forward(b, c);
}
