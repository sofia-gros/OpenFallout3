//! 単体オブジェクトの基本計算の下書き。
//!
//! 対象: オブジェクト差し替え時の後始末、フィールド対の初期化と値書き込み、
//! セレクタによる算術、初期化リストだけの構築、ヘルパーからの初期化、
//! 配列への原子追加、バイトスケール計算、四元値の取得。

/// 差し替え対象を保持するビュー（保持スロット 1 つ）。
pub struct ObjectView<T> {
    /// 現在保持しているオブジェクト（オフセット 0x04 相当）。
    pub held: Option<T>,
}

/// 保持オブジェクトを手放す: 保持中なら対象側の後始末→大域側の通知の順に
/// 呼び、その後にスロットを空にする。原典末尾の到達不能な分岐は
/// 計算に影響しないため落としている。
pub fn set_object<T>(
    view: &mut ObjectView<T>,
    release: &dyn Fn(&mut T),
    notify_global: &dyn Fn(&mut T),
) {
    if let Some(obj) = view.held.as_mut() {
        release(obj);
        notify_global(obj);
    }
    view.held = None;
}

/// 揮発性フィールド（生成元タグと int スロット 1 つ）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GuardField {
    /// 生成元の引数識別子。
    pub source: usize,
    /// 生成に使ったタグ識別子。
    pub tag: usize,
    /// int スロット。
    pub slot: i32,
}

/// フィールド対の初期化と呼び出しの結果（部分着地）。
///
/// 中核計算: 第 1 引数でフィールド a、第 2 引数でフィールド b を作り、
/// 組み合わせシームを呼ぶ。続いて第 2 引数でタグ違いのフィールド c, d を
/// 作り、それぞれのスロット（添字 0）へ -1 を書き、d のスロットへの
/// 参照を返す。第 1 引数は a の生成以外では使われない。
/// 残部はシーム: フィールド生成そのものと組み合わせ処理は外部実装。
pub fn init_and_call_fields<'a>(
    a1: usize,
    a2: usize,
    tag_main: usize,
    tag_c: usize,
    tag_d: usize,
    fields: &'a mut [GuardField; 4],
    combine: &dyn Fn(&GuardField, &GuardField),
) -> &'a mut i32 {
    fields[0] = GuardField { source: a1, tag: tag_main, slot: 0 };
    fields[1] = GuardField { source: a2, tag: tag_main, slot: 0 };
    combine(&fields[0], &fields[1]);
    fields[2] = GuardField { source: a2, tag: tag_c, slot: 0 };
    fields[3] = GuardField { source: a2, tag: tag_d, slot: 0 };
    fields[2].slot = -1;
    fields[3].slot = -1;
    &mut fields[3].slot
}

/// セレクタ算術 A: 1→ +2、2→ 2倍+1、その他→ 4倍。
/// 入力はアドレス由来の整数値として扱う（ラップ演算）。
pub fn selector_scale_a(value: i32, selector: i32) -> i32 {
    match selector {
        1 => value.wrapping_add(2),
        2 => value.wrapping_mul(2).wrapping_add(1),
        _ => value.wrapping_mul(4),
    }
}

/// セレクタ算術 B: 1→ +2、2→ 2倍+1、その他→ 3倍。
pub fn selector_scale_b(base: i32, code: i32) -> i32 {
    match code {
        1 => base.wrapping_add(2),
        2 => base.wrapping_mul(2).wrapping_add(1),
        _ => base.wrapping_mul(3),
    }
}

/// 仮想テーブル識別子（原典のテーブル差し替えを名前で表す）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VtableId {
    /// 元のテーブル。
    Original,
    /// 差し替え後のテーブル。
    Replacement,
    /// 差し替え後の予備テーブル。
    ReplacementAlt,
}

/// 値 1 の引数を渡してメソッドを呼び、テーブルを差し替える（部分着地）。
///
/// null の場合は何もしない。メソッド呼び出しはシーム、テーブル差し替えは
/// 中核計算として着地。
pub fn reset_object_table<T: HasVtable>(
    object: Option<&mut T>,
    invoke_with_one: &dyn Fn(&mut T),
) {
    if let Some(obj) = object {
        invoke_with_one(obj);
        obj.set_vtable(VtableId::Replacement);
    }
}

/// 仮想テーブル差し替え可能なオブジェクト。
pub trait HasVtable {
    /// テーブル識別子を設定する。
    fn set_vtable(&mut self, id: VtableId);
    /// 現在のテーブル識別子。
    fn vtable(&self) -> VtableId;
}

/// 初期化専用オブジェクト（部分着地）。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct ReinitObject {
    /// 主テーブル。
    pub vtable: Option<VtableId>,
    /// 予備テーブル。
    pub vtable_alt: Option<VtableId>,
    /// オフセット 0xc0 の値。
    pub field_c0: i32,
    /// オフセット 0xc4 の値。
    pub field_c4: i32,
    /// オフセット 0xc8 の値（符号ビットのみ）。
    pub field_c8: i32,
    /// オフセット 0xcc の値。
    pub field_cc: i32,
    /// オフセット 0xd0 の値。
    pub field_d0: i32,
    /// オフセット 0xd4 の値（符号ビットのみ）。
    pub field_d4: i32,
}

/// 基底初期化シームを呼んだ後、2 つのテーブルと 6 つのフィールドを
/// 決まった順序で書き込み、自身を返す。
/// 書き込み順: 主テーブル、予備テーブル、c0=0, c4=0, c8=符号ビット,
/// cc=0, d0=0, d4=符号ビット。
pub fn reinitialize_object(
    object: &mut ReinitObject,
    base_init: &dyn Fn(&mut ReinitObject, f32, i32),
    value: f32,
    index: i32,
) {
    base_init(object, value, index);
    object.vtable = Some(VtableId::Replacement);
    object.vtable_alt = Some(VtableId::ReplacementAlt);
    object.field_c0 = 0;
    object.field_c4 = 0;
    object.field_c8 = i32::MIN;
    object.field_cc = 0;
    object.field_d0 = 0;
    object.field_d4 = i32::MIN;
}

/// ヘルパーへ問い合わせるシーム。
pub trait HelperQuery {
    /// 問い合わせ結果を返す。
    fn query(&self) -> u32;
    /// ヘルパー自身の識別子。
    fn identity(&self) -> usize;
}

/// ヘルパーで初期化されるオブジェクト。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct HelperBound {
    /// 問い合わせ結果（オフセット 0x04）。
    pub queried: u32,
    /// ヘルパー識別子（オフセット 0x00）。
    pub helper_id: usize,
    /// オフセット 0x08。
    pub field_08: u32,
    /// オフセット 0x0c。
    pub field_0c: u32,
    /// オフセット 0x10..0x1c のバイト群。
    pub tail: [u8; 12],
}

/// ヘルパーから初期化する。
///
/// 順序: 問い合わせ結果→保持、ヘルパー識別子→保持、0x08=0、0x0c=0、
/// 末尾バイト群はオフセット順 0x10,0x11,0x12,0x13,0x14,0x15,0x18,0x19,
/// 0x16,0x17 の順に全て 0（= tail 添字 0,1,2,3,4,5,8,9,6,7）。
pub fn init_from_helper(bound: &mut HelperBound, helper: &dyn HelperQuery) {
    bound.queried = helper.query();
    bound.helper_id = helper.identity();
    bound.field_08 = 0;
    bound.field_0c = 0;
    for idx in [0usize, 1, 2, 3, 4, 5, 8, 9, 6, 7] {
        bound.tail[idx] = 0;
    }
}

/// 容量管理つき配列（要素数と容量状態）。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct AtomArray {
    /// 要素数。
    pub count: i32,
    /// 容量状態（下位 30 ビットが実容量）。
    pub capacity_state: i32,
    /// 要素データ。
    pub data: Vec<i32>,
}

/// ブリッジ原子の追加（部分着地）。
///
/// 配列が満杯（要素数 == 容量状態 & 0x3fffffff）のときだけ:
/// 拡張シーム（引数 4）を呼び、値 7 を追加し、情報シームへ
/// (0x30, 1, 1) を 3 回追加する。満杯でなければ何もしない。
/// 拡張と情報追加はシーム、判定と値追加は中核計算。
pub fn add_bridge_atom(
    atoms: &mut AtomArray,
    grow: &dyn Fn(&mut AtomArray, i32),
    info_add: &dyn Fn(i32, i32, i32),
) {
    if atoms.count == (atoms.capacity_state & 0x3fff_ffff) {
        grow(atoms, 4);
        if atoms.data.len() <= atoms.count as usize {
            atoms.data.resize(atoms.count as usize + 1, 0);
        }
        atoms.data[atoms.count as usize] = 7;
        atoms.count += 1;
        info_add(0x30, 1, 1);
        info_add(0x30, 1, 1);
        info_add(0x30, 1, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn set_object_order_and_clear() {
        let log = RefCell::new(Vec::new());
        let mut view = ObjectView { held: Some(5i32) };
        set_object(
            &mut view,
            &|v| log.borrow_mut().push(("release", *v)),
            &|v| log.borrow_mut().push(("notify", *v)),
        );
        assert_eq!(*log.borrow(), vec![("release", 5), ("notify", 5)]);
        assert!(view.held.is_none());
        let mut empty: ObjectView<i32> = ObjectView { held: None };
        set_object(&mut empty, &|_| panic!(), &|_| panic!());
        assert!(empty.held.is_none());
    }

    #[test]
    fn init_and_call_fields_slots() {
        let mut fields = [GuardField { source: 0, tag: 0, slot: 9 }; 4];
        let seen = RefCell::new((0usize, 0usize));
        let result = init_and_call_fields(11, 22, 1, 2, 3, &mut fields, &|a, b| {
            *seen.borrow_mut() = (a.source, b.source);
        });
        assert_eq!(*result, -1);
        assert_eq!(*seen.borrow(), (11, 22));
        assert_eq!(fields[2].slot, -1);
        assert_eq!(fields[3].slot, -1);
        assert_eq!(fields[2].tag, 2);
        assert_eq!(fields[3].tag, 3);
        assert_eq!(fields[0].source, 11);
        assert_eq!(fields[1].source, 22);
    }

    #[test]
    fn selector_scales() {
        assert_eq!(selector_scale_a(10, 1), 12);
        assert_eq!(selector_scale_a(10, 2), 21);
        assert_eq!(selector_scale_a(10, 0), 40);
        assert_eq!(selector_scale_a(10, 99), 40);
        assert_eq!(selector_scale_b(10, 1), 12);
        assert_eq!(selector_scale_b(10, 2), 21);
        assert_eq!(selector_scale_b(10, 0), 30);
    }

    #[test]
    fn init_from_helper_zeroes() {
        struct Helper;
        impl HelperQuery for Helper {
            fn query(&self) -> u32 {
                42
            }
            fn identity(&self) -> usize {
                77
            }
        }
        let mut b = HelperBound {
            queried: 0,
            helper_id: 0,
            field_08: 9,
            field_0c: 9,
            tail: [9u8; 12],
        };
        init_from_helper(&mut b, &Helper);
        assert_eq!(b.queried, 42);
        assert_eq!(b.helper_id, 77);
        assert_eq!(b.field_08, 0);
        assert_eq!(b.field_0c, 0);
        // tail 添字 10, 11 は原典で触られないため 9 のまま。
        assert_eq!(b.tail, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 9]);
    }

    #[test]
    fn add_bridge_atom_only_when_full() {
        let adds = RefCell::new(Vec::new());
        let grow = |a: &mut AtomArray, _n: i32| {
            a.capacity_state += 4;
        };
        let mut atoms = AtomArray { count: 2, capacity_state: 2, data: vec![1, 2] };
        add_bridge_atom(&mut atoms, &grow, &|x, y, z| adds.borrow_mut().push((x, y, z)));
        assert_eq!(atoms.count, 3);
        assert_eq!(atoms.data[2], 7);
        assert_eq!(*adds.borrow(), vec![(0x30, 1, 1); 3]);
        let mut not_full = AtomArray { count: 1, capacity_state: 8, data: vec![1] };
        add_bridge_atom(&mut not_full, &grow, &|_, _, _| panic!());
        assert_eq!(not_full.count, 1);
    }

    #[test]
    fn reinit_object_fields() {
        let mut o = ReinitObject::default();
        reinitialize_object(&mut o, &|_, _, _| {}, 1.5, 3);
        assert_eq!(o.vtable, Some(VtableId::Replacement));
        assert_eq!(o.vtable_alt, Some(VtableId::ReplacementAlt));
        assert_eq!(o.field_c8, i32::MIN);
        assert_eq!(o.field_d4, i32::MIN);
        assert_eq!((o.field_c0, o.field_c4, o.field_cc, o.field_d0), (0, 0, 0, 0));
    }
}
