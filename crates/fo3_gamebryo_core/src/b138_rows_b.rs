//! B138 行グループ B（台帳 S015）: 自分の3フィールドから複製を生成して
//! 後処理を呼ぶ行群と、サイズ計算・述語の行群。
//! 生成はシーム、後処理（attach / notify / 仮想スロット等）は順序つき
//! クロージャとして分離する。

/// 複製系の持ち主が共通して持つ3フィールド（オフセット 0x28 / 0x08 / 0x0c）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Triple {
    pub f28: usize,
    pub f08: usize,
    pub f0c: usize,
}

// ---- S015:303 — 3フィールドで複製を作り仮想スロット44へ渡して返す行。
pub fn s015_303_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, slot44: &mut dyn FnMut(&T)) -> T {
    let p = make(o.f28, o.f08, o.f0c);
    slot44(&p);
    p
}

// ---- S015:232 — 子オブジェクト版の同型行。
pub fn s015_232_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, slot44: &mut dyn FnMut(&T)) -> T {
    let p = make(o.f28, o.f08, o.f0c);
    slot44(&p);
    p
}

// ---- S015:285 — 2番目フィールドをポインタとして渡す版。
pub fn s015_285_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, slot44: &mut dyn FnMut(&T)) -> T {
    let p = make(o.f28, o.f08, o.f0c);
    slot44(&p);
    p
}

// ---- S015:36 — (術者, アイテム, 効果) で生成し仮想スロット17へ渡す行。
pub fn s015_36_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, slot17: &mut dyn FnMut(&T)) -> T {
    let e = make(o.f28, o.f08, o.f0c);
    slot17(&e);
    e
}

// ---- S015:131 — 同型でフィールド名が m_28 / m_08 / m_0c の行。
pub fn s015_131_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, slot17: &mut dyn FnMut(&T)) -> T {
    let dst = make(o.f28, o.f08, o.f0c);
    slot17(&dst);
    dst
}

// ---- S015:317 — 生成後に初期化関数へ渡す行。
pub fn s015_317_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, init: &mut dyn FnMut(&T)) -> T {
    let obj = make(o.f28, o.f08, o.f0c);
    init(&obj);
    obj
}

// ---- S015:106 — 生成後に初期化関数へ渡す行（別アドレスの同型）。
pub fn s015_106_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, init: &mut dyn FnMut(&T)) -> T {
    let r = make(o.f28, o.f08, o.f0c);
    init(&r);
    r
}

// ---- S015:319 — 生成後に通知を呼ぶ行。
pub fn s015_319_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, notify: &mut dyn FnMut(&T)) -> T {
    let item = make(o.f28, o.f08, o.f0c);
    notify(&item);
    item
}

// ---- S015:99 — 生成後にテーブルの通知 (this, p) を呼ぶ行。
pub fn s015_99_clone<T>(
    this_id: usize,
    o: &Triple,
    make: &mut dyn FnMut(usize, usize, usize) -> T,
    notify: &mut dyn FnMut(usize, &T),
) -> T {
    let p = make(o.f28, o.f08, o.f0c);
    notify(this_id, &p);
    p
}

// ---- S015:245 — 生成後にアイテム追加を呼ぶ行。
pub fn s015_245_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, add: &mut dyn FnMut(&T)) -> T {
    let item = make(o.f28, o.f08, o.f0c);
    add(&item);
    item
}

// ---- S015:252 — アイテム版の同型行。
pub fn s015_252_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, add: &mut dyn FnMut(&T)) -> T {
    let item = make(o.f28, o.f08, o.f0c);
    add(&item);
    item
}

// ---- S015:280 — ノード版の同型行。
pub fn s015_280_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, add: &mut dyn FnMut(&T)) -> T {
    let node = make(o.f28, o.f08, o.f0c);
    add(&node);
    node
}

// ---- S015:302 — ノード版の同型行（別アドレス）。
pub fn s015_302_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, add: &mut dyn FnMut(&T)) -> T {
    let node = make(o.f28, o.f08, o.f0c);
    add(&node);
    node
}

// ---- S015:148 — 生成後にテーブルの attach (this, item) を呼ぶ行。
pub fn s015_148_clone<T>(
    this_id: usize,
    o: &Triple,
    make: &mut dyn FnMut(usize, usize, usize) -> T,
    attach: &mut dyn FnMut(usize, &T),
) -> T {
    let item = make(o.f28, o.f08, o.f0c);
    attach(this_id, &item);
    item
}

// ---- S015:120 — 麻痺効果版の同型行。
pub fn s015_120_clone<T>(
    this_id: usize,
    o: &Triple,
    make: &mut dyn FnMut(usize, usize, usize) -> T,
    attach: &mut dyn FnMut(usize, &T),
) -> T {
    let r = make(o.f28, o.f08, o.f0c);
    attach(this_id, &r);
    r
}

// ---- S015:68 — ベース480版の同型行。
pub fn s015_68_clone<T>(
    this_id: usize,
    o: &Triple,
    make: &mut dyn FnMut(usize, usize, usize) -> T,
    attach: &mut dyn FnMut(usize, &T),
) -> T {
    let item = make(o.f28, o.f08, o.f0c);
    attach(this_id, &item);
    item
}

// ---- S015:167 — 引数3つ (arg1, arg2, arg3) で生成し attach する行。
pub fn s015_167_clone<T>(
    this_id: usize,
    args: &Triple,
    make: &mut dyn FnMut(usize, usize, usize) -> T,
    attach: &mut dyn FnMut(usize, &T),
) -> T {
    let r = make(args.f28, args.f08, args.f0c);
    attach(this_id, &r);
    r
}

// ---- S015:188 — 子オブジェクト版で引数名が first/second/third の行。
pub fn s015_188_clone<T>(
    this_id: usize,
    args: &Triple,
    make: &mut dyn FnMut(usize, usize, usize) -> T,
    attach: &mut dyn FnMut(usize, &T),
) -> T {
    let child = make(args.f28, args.f08, args.f0c);
    attach(this_id, &child);
    child
}

// ---- S015:335 — 生成後にテーブルの適用 (this, p) を呼ぶ行。
pub fn s015_335_clone<T>(
    this_id: usize,
    o: &Triple,
    make: &mut dyn FnMut(usize, usize, usize) -> T,
    apply: &mut dyn FnMut(usize, &T),
) -> T {
    let p = make(o.f28, o.f08, o.f0c);
    apply(this_id, &p);
    p
}

// ---- S015:332 — 生成後に適用を呼ぶ行。
pub fn s015_332_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, apply: &mut dyn FnMut(&T)) -> T {
    let r = make(o.f28, o.f08, o.f0c);
    apply(&r);
    r
}

// ---- S015:334 — ストレージ効果を生成し効果適用を呼ぶ行。
pub fn s015_334_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, apply: &mut dyn FnMut(&T)) -> T {
    let e = make(o.f28, o.f08, o.f0c);
    apply(&e);
    e
}

// ---- S015:443 — 複製効果を生成しコピー処理を呼ぶ行。
pub fn s015_443_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, copy_to: &mut dyn FnMut(&T)) -> T {
    let r = make(o.f28, o.f08, o.f0c);
    copy_to(&r);
    r
}

// ---- S015:169 — 吸血効果を生成しテーブルのコピー (this, result) を呼ぶ行。
pub fn s015_169_clone<T>(
    this_id: usize,
    o: &Triple,
    make: &mut dyn FnMut(usize, usize, usize) -> T,
    copy: &mut dyn FnMut(usize, &T),
) -> T {
    let r = make(o.f28, o.f08, o.f0c);
    copy(this_id, &r);
    r
}

// ---- S015:360 — 生成物へ自分の value を写し、テーブルの dispatch を呼ぶ行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x360 {
    pub fields: Triple,
    pub value: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Made360 {
    pub value: i32,
}
pub fn s015_360_clone(
    this_id: usize,
    o: &S015x360,
    make: &mut dyn FnMut(usize, usize, usize) -> Made360,
    dispatch: &mut dyn FnMut(usize, &Made360),
) -> Made360 {
    let mut r = make(o.fields.f28, o.fields.f08, o.fields.f0c);
    r.value = o.value;
    dispatch(this_id, &r);
    r
}

// ---- S015:122 — 生成物へ自分の flag を写し attach する行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Made122 {
    pub flag: bool,
}
pub fn s015_122_clone(
    this_id: usize,
    o: &Triple,
    flag: bool,
    make: &mut dyn FnMut(usize, usize, usize) -> Made122,
    attach: &mut dyn FnMut(usize, &Made122),
) -> Made122 {
    let mut r = make(o.f28, o.f08, o.f0c);
    r.flag = flag;
    attach(this_id, &r);
    r
}

// ---- S015:337 — 生成物へ自分の state を写し複製処理を呼ぶ行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Made337 {
    pub state: i32,
}
pub fn s015_337_clone(
    o: &Triple,
    state: i32,
    make: &mut dyn FnMut(usize, usize, usize) -> Made337,
    clone_call: &mut dyn FnMut(&Made337),
) -> Made337 {
    let mut p = make(o.f28, o.f08, o.f0c);
    p.state = state;
    clone_call(&p);
    p
}

// ---- S015:251 — 複製行: 生成→テーブル17番 (this, p)→value/a/b の順に写す。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x251 {
    pub value: i32,
    pub a: i32,
    pub b: i32,
}
pub fn s015_251_clone(
    this_id: usize,
    src: &S015x251,
    c: usize,
    a: usize,
    b: usize,
    make: &mut dyn FnMut(usize, usize, usize) -> S015x251,
    table17: &mut dyn FnMut(usize, &S015x251),
) -> S015x251 {
    let mut p = make(c, a, b);
    table17(this_id, &p);
    p.value = src.value;
    p.a = src.a;
    p.b = src.b;
    p
}

// ---- S015:320 — 分岐つき生成行: フィールド4c が -1 なら第5引数 -1、
// そうでなければ第4引数に 0、第5引数にフィールド4c を渡す。
pub fn s015_320_clone<T>(
    o: &Triple,
    f48: i32,
    f4c: i32,
    make: &mut dyn FnMut(usize, usize, usize, i32, i32) -> T,
    slot44: &mut dyn FnMut(&T),
) -> T {
    let r = if f4c == -1 {
        make(o.f28, o.f08, o.f0c, f48, -1)
    } else {
        make(o.f28, o.f08, o.f0c, 0, f4c)
    };
    slot44(&r);
    r
}

// ---- S015:244 — 透明化効果の生成行（3番目はポインタとして渡る）。
pub fn s015_244_clone<T>(o: &Triple, make: &mut dyn FnMut(usize, usize, usize) -> T, slot17: &mut dyn FnMut(&T)) -> T {
    let obj = make(o.f28, o.f08, o.f0c);
    slot17(&obj);
    obj
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone303_calls_slot44_after_make() {
        // トレース順: 生成 → スロット44 → 返す。
        use std::cell::RefCell;
        use std::rc::Rc;
        let log = Rc::new(RefCell::new(Vec::new()));
        let o = Triple { f28: 1, f08: 2, f0c: 3 };
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        let p = s015_303_clone(
            &o,
            &mut move |a, b, c| {
                l1.borrow_mut().push(format!("make{a},{b},{c}"));
                99
            },
            &mut move |p| l2.borrow_mut().push(format!("slot44:{p}")),
        );
        assert_eq!(p, 99);
        assert_eq!(log.borrow().as_slice(), ["make1,2,3", "slot44:99"]);
    }

    #[test]
    fn clone251_writes_fields_after_table_call() {
        // トレース順: 生成 → テーブル17 → value, a, b の順に代入。
        let src = S015x251 { value: 10, a: 20, b: 30 };
        let mut at_call = Vec::new();
        let p = s015_251_clone(7, &src, 3, 1, 2, &mut |_, _, _| S015x251::default(), &mut |_, p| {
            at_call.push(p.value);
        });
        assert_eq!(at_call, vec![0]);
        assert_eq!(p, src);
    }

    #[test]
    fn clone320_branch_args() {
        // トレース: f4c == -1 のとき (f48, -1)、それ以外は (0, f4c)。
        let o = Triple::default();
        let mut seen = Vec::new();
        s015_320_clone::<i32>(&o, 5, -1, &mut |_, _, _, x, y| {
            seen.push((x, y));
            0
        }, &mut |_| {});
        s015_320_clone::<i32>(&o, 5, 9, &mut |_, _, _, x, y| {
            seen.push((x, y));
            0
        }, &mut |_| {});
        assert_eq!(seen, vec![(5, -1), (0, 9)]);
    }
}
