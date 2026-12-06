//! B023 ドラフト: 小物ツインズ第 1 群 (二段破棄・64 バイト生成・
//! 浮動小数ブロック初期化・レジストリ登録) の関数群。
//!
//! 各関数は原典の計算トレース (条件評価と順序・代入順・呼び出し順・
//! 定数) をそのまま写す。未モデル化の被呼び出しは呼び出し順と引数を
//! 保ったまま継ぎ目 (クロージャ引数) として表す。

/// 生成オブジェクトのモデル (64 バイト塊の先頭ワードが表ポインタ)。
#[derive(Debug, Clone, PartialEq)]
pub struct TwinObject {
    /// 先頭ワード (表ポインタのタグ)。
    pub vtable_tag: u32,
    /// 初期化済みかどうか。
    pub initialized: bool,
}

/// 第 1 の表タグ。
pub const TWIN_TABLE_TAG_A: u32 = 1;
/// 第 2 の表タグ。
pub const TWIN_TABLE_TAG_B: u32 = 2;

/// 二段破棄 A: 第 1 の破棄処理を呼び、続けて第 2 の破棄処理を呼ぶ。
pub fn destroy_pair_a<First, Second>(target: u32, mut first: First, mut second: Second)
where
    First: FnMut(u32),
    Second: FnMut(u32),
{
    first(target);
    second(target);
}

/// 二段破棄 B: 第 1 の破棄処理を呼び、続けて第 2 の破棄処理を呼ぶ。
pub fn destroy_pair_b<First, Second>(target: u32, mut first: First, mut second: Second)
where
    First: FnMut(u32),
    Second: FnMut(u32),
{
    first(target);
    second(target);
}

/// 64 バイト生成の共通本体: 確保に成功したら初期化し、表タグを
/// 書き込んで返し、失敗したら無を返す。
fn create_twin<Alloc, Init>(mut alloc: Alloc, mut init: Init, table_tag: u32) -> Option<TwinObject>
where
    Alloc: FnMut(usize) -> Option<TwinObject>,
    Init: FnMut(&mut TwinObject),
{
    let mut object = alloc(0x40)?;
    init(&mut object);
    object.vtable_tag = table_tag;
    Some(object)
}

/// 64 バイト生成 A (表タグ A)。
pub fn create_twin_a<Alloc, Init>(alloc: Alloc, init: Init) -> Option<TwinObject>
where
    Alloc: FnMut(usize) -> Option<TwinObject>,
    Init: FnMut(&mut TwinObject),
{
    create_twin(alloc, init, TWIN_TABLE_TAG_A)
}

/// 64 バイト生成 B (表タグ B)。
pub fn create_twin_b<Alloc, Init>(alloc: Alloc, init: Init) -> Option<TwinObject>
where
    Alloc: FnMut(usize) -> Option<TwinObject>,
    Init: FnMut(&mut TwinObject),
{
    create_twin(alloc, init, TWIN_TABLE_TAG_B)
}

/// メンバを 5 で初期化する第 1 の型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberFiveA {
    /// 唯一のメンバ。
    pub value: i32,
}

impl MemberFiveA {
    /// 構築: メンバへ 5 を入れる。
    pub fn new() -> Self {
        Self { value: 5 }
    }
}

impl Default for MemberFiveA {
    fn default() -> Self {
        Self::new()
    }
}

/// メンバを 5 で初期化する第 2 の型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberFiveB {
    /// 唯一のメンバ。
    pub value: i32,
}

impl MemberFiveB {
    /// 構築: メンバへ 5 を入れる。
    pub fn new() -> Self {
        Self { value: 5 }
    }
}

impl Default for MemberFiveB {
    fn default() -> Self {
        Self::new()
    }
}

/// 浮動小数 12 個のブロック A を順に 0.0 へ初期化する。
pub fn zero_float_block_a(block: &mut [f32; 12]) {
    for slot in block.iter_mut() {
        *slot = 0.0;
    }
}

/// 浮動小数 12 個のブロック B を順に 0.0 へ初期化する。
pub fn zero_float_block_b(block: &mut [f32; 12]) {
    for slot in block.iter_mut() {
        *slot = 0.0;
    }
}

/// 浮動小数 8 個のブロック A を順に 0.0 へ初期化する (連鎖代入)。
pub fn zero_float_block_eight_a(block: &mut [f32; 8]) {
    for slot in block.iter_mut() {
        *slot = 0.0;
    }
}

/// 浮動小数 8 個のブロック B を順に 0.0 へ初期化する (連鎖代入)。
pub fn zero_float_block_eight_b(block: &mut [f32; 8]) {
    for slot in block.iter_mut() {
        *slot = 0.0;
    }
}

/// 第 1 のレジストリスロットタグ。
pub const REGISTRY_SLOT_A: u32 = 1;
/// 第 2 のレジストリスロットタグ。
pub const REGISTRY_SLOT_B: u32 = 2;

/// レジストリ登録 A: 対象スロットへ (登録キー, 0) で登録処理を呼ぶ。
pub fn register_global_a<Register>(mut register: Register)
where
    Register: FnMut(u32, i32),
{
    register(REGISTRY_SLOT_A, 0);
}

/// レジストリ登録 B: 対象スロットへ (登録キー, 0) で登録処理を呼ぶ。
pub fn register_global_b<Register>(mut register: Register)
where
    Register: FnMut(u32, i32),
{
    register(REGISTRY_SLOT_B, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destroy_pair_calls_in_order() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let log = Rc::new(RefCell::new(Vec::new()));
        let (l1, l2) = (log.clone(), log.clone());
        destroy_pair_a(
            7,
            move |t| l1.borrow_mut().push(("first", t)),
            move |t| l2.borrow_mut().push(("second", t)),
        );
        assert_eq!(*log.borrow(), vec![("first", 7), ("second", 7)]);
        let log = Rc::new(RefCell::new(Vec::new()));
        let (l1, l2) = (log.clone(), log.clone());
        destroy_pair_b(
            9,
            move |t| l1.borrow_mut().push(("first", t)),
            move |t| l2.borrow_mut().push(("second", t)),
        );
        assert_eq!(*log.borrow(), vec![("first", 9), ("second", 9)]);
    }

    #[test]
    fn create_twin_success_and_failure() {
        let mut sizes = Vec::new();
        let made = create_twin_a(
            |size| {
                sizes.push(size);
                Some(TwinObject {
                    vtable_tag: 0,
                    initialized: false,
                })
            },
            |o: &mut TwinObject| o.initialized = true,
        );
        assert_eq!(sizes, vec![0x40]);
        assert_eq!(
            made,
            Some(TwinObject {
                vtable_tag: TWIN_TABLE_TAG_A,
                initialized: true
            })
        );
        let none = create_twin_b(|_| None, |_: &mut TwinObject| panic!("must not init"));
        assert_eq!(none, None);
        let made_b = create_twin_b(
            |_| {
                Some(TwinObject {
                    vtable_tag: 0,
                    initialized: false,
                })
            },
            |o: &mut TwinObject| o.initialized = true,
        );
        assert_eq!(made_b.unwrap().vtable_tag, TWIN_TABLE_TAG_B);
    }

    #[test]
    fn member_five_defaults() {
        assert_eq!(MemberFiveA::new().value, 5);
        assert_eq!(MemberFiveB::new().value, 5);
    }

    #[test]
    fn zero_blocks() {
        let mut a = [1.5f32; 12];
        zero_float_block_a(&mut a);
        assert_eq!(a, [0.0; 12]);
        let mut b = [-2.5f32; 12];
        zero_float_block_b(&mut b);
        assert_eq!(b, [0.0; 12]);
        let mut c = [3.25f32; 8];
        zero_float_block_eight_a(&mut c);
        assert_eq!(c, [0.0; 8]);
        let mut d = [4.75f32; 8];
        zero_float_block_eight_b(&mut d);
        assert_eq!(d, [0.0; 8]);
    }

    #[test]
    fn register_globals() {
        let mut log = Vec::new();
        register_global_a(|slot, arg| log.push((slot, arg)));
        register_global_b(|slot, arg| log.push((slot, arg)));
        assert_eq!(log, vec![(REGISTRY_SLOT_A, 0), (REGISTRY_SLOT_B, 0)]);
    }
}
