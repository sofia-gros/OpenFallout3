// B113 ステージングブロック (Havok 側ヘルパ): ディスパッチ・転送・選択・
// 件数読込の下書き。未モデル化の呼び出し先はクロージャのシームとし、発明しない。
// テストの期待値は本体を書く前に正典トレースだけから決めた。

/// 子がある場合は子のスロット3の値、無い場合は 0 を返す。(G027:6)
pub fn child_value_or_zero(child: Option<&dyn Fn() -> i32>) -> i32 {
    if let Some(c) = child { c() } else { 0 }
}

/// 保持先がある場合だけ引数を転送する。(G027:7)
pub fn forward_value_if_present(target: Option<&mut dyn FnMut(i32)>, value: i32) {
    if let Some(t) = target { t(value); }
}

/// リテラル 0 を子オブジェクトの照会へ転送し、その結果を返す。(G027:30)
pub fn forward_zero_to_sub(mut query: impl FnMut(i32) -> i32) -> i32 {
    query(0)
}

/// 保持先を (a, b - 1) で呼ぶ。減算は原典の 32 ビット折り返し意味論。(G027:49)
pub fn forward_pair_minus_one(mut sink: impl FnMut(i32, i32), a: i32, b: i32) {
    sink(a, b.wrapping_sub(1));
}

/// フラグ語が 0xffff でない最初の島を選ぶ。最初が使えなければ次を、
/// 両方使えなければ最初を返す。第1引数なら 0、第2引数なら 1。(G027:60)
pub fn pick_available_island(first_flag: u16, second_flag: u16) -> usize {
    if first_flag != 0xffff { return 0; }
    if second_flag != 0xffff { return 1; }
    0
}

/// 要素数を読み (4 バイト読込はシームが行い、位置は読み戻り値で進む)、
/// 続いて 0..count の順に各要素を読む。件数を返す。(G027:66)
pub fn load_counted_elements(
    mut read_count: impl FnMut() -> u32,
    mut load_element: impl FnMut(u32),
) -> u32 {
    let count = read_count();
    let mut i = 0u32;
    while i < count {
        load_element(i);
        i += 1;
    }
    count
}

/// リストを複製先へ複製する: 基底複製シーム → 元の件数で予約 →
/// 各要素を順に、非 null なら複製 (null は null のまま) して追加。(G027:74)
pub fn clone_object_list(
    mut base_clone: impl FnMut(),
    mut reserve: impl FnMut(usize),
    items: &[Option<i32>],
    mut clone_item: impl FnMut(i32) -> i32,
    mut append: impl FnMut(Option<i32>),
) {
    base_clone();
    let size = items.len();
    reserve(size);
    for value in items.iter() {
        let cloned = match value {
            Some(v) => Some(clone_item(*v)),
            None => None,
        };
        append(cloned);
    }
}

/// 生成シームで要素を作り、続いて引数で初期化し、その順序で返す。(G027:75)
pub fn create_and_init<T>(
    mut create: impl FnMut() -> T,
    mut init: impl FnMut(&T, i32),
    arg: i32,
) -> T {
    let item = create();
    init(&item, arg);
    item
}

/// ロック付き生成の形: ロック → 生成 → 引数で初期化 → 解除 → 返す。
/// 生成・初期化シームだけが異なる 3 行が共有する。(G027:76, G027:137, G027:142)
pub fn locked_create_and_init<T>(
    mut lock: impl FnMut(),
    mut unlock: impl FnMut(),
    mut create: impl FnMut() -> T,
    mut init: impl FnMut(&T, i32),
    arg: i32,
) -> T {
    lock();
    let object = create();
    init(&object, arg);
    unlock();
    object
}

/// エンディアンスワップ付き読込: ストリーム印が 1 でなければ、基底読込の
/// 前にブロックをスワップし、後にもう一度スワップする。(G027:93)
pub fn swap_guarded_load(
    stream_flag: u8,
    mut swap: impl FnMut(),
    mut base_load: impl FnMut(),
    mut block_present: impl FnMut() -> bool,
) {
    if stream_flag != 1 {
        if block_present() { swap(); }
    }
    base_load();
    if stream_flag != 1 {
        if block_present() { swap(); }
    }
}

/// コンストラクタ既定値: 先頭 3 語と浮動小数 8 個は 0、最後の 2 個は
/// 入力として渡す名前付き定数 (値は原典データ側にありトレースに無い)。(G027:101)
#[derive(Debug, PartialEq)]
pub struct DefaultValues {
    pub leading: [i32; 3],
    pub values: [f32; 8],
    pub tail_a: f32,
    pub tail_b: f32,
}
pub fn default_values_new(tail_a: f32, tail_b: f32) -> DefaultValues {
    DefaultValues { leading: [0; 3], values: [0.0; 8], tail_a, tail_b }
}

/// 他の保持元からの複製: 存在すれば先に子へ複製を転送し、続いて対を
/// 複製する。第2語を先に局所変数へ読み、第1語、第2語の順に代入。(G027:115)
pub fn copy_pair_from_other(
    other: Option<(Option<&mut dyn FnMut()>, u32, u32)>,
    own_child: Option<&mut dyn FnMut()>,
    pair: &mut (u32, u32),
) {
    if let Some((other_child, first, second)) = other {
        let _ = other_child;
        if let Some(child) = own_child { child(); }
        let high = second;
        pair.0 = first;
        pair.1 = high;
    }
}

/// 基底オブジェクトのコンストラクタのフィールド代入形: 代入順は
/// a4 = 0, ac = 0, a10 = 0, a8 = 1。兄弟クラス 3 行が同じ本体を持つ。
/// (G027:120, G027:128, G027:153)
#[derive(Debug, PartialEq)]
pub struct BaseObjectFields { pub a4: i32, pub a8: i32, pub ac: i32, pub a10: i32 }
pub fn base_object_fields_new() -> BaseObjectFields {
    let mut f = BaseObjectFields { a4: 0, a8: 0, ac: 0, a10: 0 };
    f.a4 = 0;
    f.ac = 0;
    f.a10 = 0;
    f.a8 = 1;
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn child_value() {
        assert_eq!(child_value_or_zero(None), 0);
        assert_eq!(child_value_or_zero(Some(&|| 7)), 7);
    }
    #[test]
    fn forward_pair() {
        let log = RefCell::new(Vec::new());
        forward_pair_minus_one(|a, b| log.borrow_mut().push((a, b)), 3, 5);
        assert_eq!(*log.borrow(), vec![(3, 4)]);
    }
    #[test]
    fn pick_island() {
        assert_eq!(pick_available_island(0, 0xffff), 0);
        assert_eq!(pick_available_island(0xffff, 2), 1);
        assert_eq!(pick_available_island(0xffff, 0xffff), 0);
    }
    #[test]
    fn counted_load_order() {
        let log = RefCell::new(Vec::new());
        let n = load_counted_elements(|| 3, |i| log.borrow_mut().push(i));
        assert_eq!(n, 3);
        assert_eq!(*log.borrow(), vec![0, 1, 2]);
    }
    #[test]
    fn clone_list_order() {
        let order = RefCell::new(Vec::new());
        let appended = RefCell::new(Vec::new());
        clone_object_list(
            || order.borrow_mut().push("base"),
            |n| assert_eq!(n, 3),
            &[Some(1), None, Some(3)],
            |v| v * 10,
            |v| appended.borrow_mut().push(v),
        );
        assert_eq!(*order.borrow(), vec!["base"]);
        assert_eq!(*appended.borrow(), vec![Some(10), None, Some(30)]);
    }
    #[test]
    fn swap_guard() {
        let log = RefCell::new(Vec::new());
        swap_guarded_load(1, || log.borrow_mut().push("swap"), || log.borrow_mut().push("load"), || true);
        assert_eq!(*log.borrow(), vec!["load"]);
        log.borrow_mut().clear();
        swap_guarded_load(0, || log.borrow_mut().push("swap"), || log.borrow_mut().push("load"), || true);
        assert_eq!(*log.borrow(), vec!["swap", "load", "swap"]);
    }
    #[test]
    fn defaults() {
        let d = default_values_new(1.5, -2.5);
        assert_eq!(d.values, [0.0; 8]);
        assert_eq!(d.tail_a, 1.5);
        assert_eq!(d.tail_b, -2.5);
        let f = base_object_fields_new();
        assert_eq!((f.a4, f.a8, f.ac, f.a10), (0, 1, 0, 0));
    }
}
