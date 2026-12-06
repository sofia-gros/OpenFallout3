//! 小物群その2（等値比較、生成ファクトリ、選択マッピング、値分類）の下書き。
//!
//! 割り当てや内部オブジェクト生成は名前つきシームで表し、比較と分岐の
//! 順序はトレースどおりに再現する。

/// チェーン走査つき等値比較。事前チェックが失敗するか開始ノードが無ければ偽。
/// ノード列を終端番兵までたどり（途中で切れたら偽）、2つのスカラを比べ、
/// 最後に子参照同士を仮想呼び出し結果で比べる。
#[allow(clippy::too_many_arguments)]
pub fn equals_node(
    precheck_ok: bool,
    start: Option<u64>,
    next: impl Fn(u64) -> Option<u64>,
    sentinel: u64,
    self_f28: u32,
    other_f28: u32,
    self_f24: u32,
    other_f24: u32,
    self_child: Option<u64>,
    other_child: Option<u64>,
    child_key: impl Fn(u64) -> u64,
) -> bool {
    if !precheck_ok || start.is_none() {
        return false;
    }
    let mut r = start;
    loop {
        match r {
            None => return false,
            Some(x) if x == sentinel => break,
            Some(x) => r = next(x),
        }
    }
    if other_f28 != self_f28 {
        return false;
    }
    if other_f24 != self_f24 {
        return false;
    }
    let a = self_child;
    let b = other_child;
    if let Some(av) = a {
        if let Some(bv) = b {
            if child_key(av) == child_key(bv) {
                return true;
            }
            return false;
        }
    }
    if a != b {
        return false;
    }
    true
}

/// 割り当てオブジェクト（仮想関数表タグと末尾フィールドを持つ）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AllocatedObject {
    /// 仮想関数表タグが設定済みか。
    pub vtable_set: bool,
    /// 末尾フィールド（0 初期化）。
    pub tail_field: u32,
    /// 初期化シームが呼ばれたか。
    pub initialized: bool,
}

/// 0x4c バイト割り当て→初期化→表タグ設定→末尾 0 化の生成。
pub fn create_allocated(
    alloc: impl FnOnce(u32) -> Option<AllocatedObject>,
    init: impl FnOnce(&mut AllocatedObject),
) -> Option<AllocatedObject> {
    let mut p = alloc(0x4c)?;
    init(&mut p);
    p.vtable_set = true;
    p.tail_field = 0;
    Some(p)
}

/// 引数列で内部オブジェクトを作り登録シームへ渡すコンストラクタの結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstructedObject {
    /// 渡された引数列。
    pub args: Vec<u32>,
    /// 仮想関数表タグが設定済みか。
    pub vtable_set: bool,
}

/// 11引数コンストラクタ。内部生成→登録→表タグ設定の順。
pub fn construct_with_11(
    args: [u32; 11],
    register: impl FnOnce(&[u32]),
) -> ConstructedObject {
    register(&args);
    ConstructedObject {
        args: args.to_vec(),
        vtable_set: true,
    }
}

/// 9引数コンストラクタ。内部生成→登録→表タグ設定の順。
pub fn construct_with_9(args: [u32; 9], register: impl FnOnce(&[u32])) -> ConstructedObject {
    register(&args);
    ConstructedObject {
        args: args.to_vec(),
        vtable_set: true,
    }
}

/// 4フィールドオブジェクト（生成時に d, c, b, a の順で 0 化される）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FourFields {
    /// フィールド a。
    pub a: i32,
    /// フィールド b。
    pub b: i32,
    /// フィールド c。
    pub c: i32,
    /// フィールド d。
    pub d: i32,
}

/// 引数つき初期化のあと、呼び出し元の4フィールドを a, b, c, d の順で写す生成。
pub fn create_four_fields(
    arg: i32,
    init: impl FnOnce(&mut FourFields, i32),
    source: FourFields,
) -> FourFields {
    let mut p = FourFields::default();
    init(&mut p, arg);
    p.a = source.a;
    p.b = source.b;
    p.c = source.c;
    p.d = source.d;
    p
}

/// 小さい割り当てオブジェクト。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SmallObject {
    /// 仮想関数表タグが設定済みか。
    pub vtable_set: bool,
    /// フィールド 0x10（0 初期化）。
    pub f10: u32,
    /// フィールド 0x0c（0 初期化）。
    pub fc: u32,
}

/// 0x14 バイト割り当て→基底初期化→表タグと2フィールドの 0 化→
/// 引数つき初期化（割り当て失敗時も初期化シームは呼ばれる）の生成。
pub fn create_small(
    arg: i32,
    alloc: impl FnOnce(u32) -> Option<SmallObject>,
    base_init: impl FnOnce(&mut SmallObject),
    init_with_arg: impl FnOnce(Option<&mut SmallObject>, i32),
) -> Option<SmallObject> {
    let mut p = alloc(0x14).map(|mut obj| {
        base_init(&mut obj);
        obj.vtable_set = true;
        obj.f10 = 0;
        obj.fc = 0;
        obj
    });
    init_with_arg(p.as_mut(), arg);
    p
}

/// 大域ベクトルのコピーを保持するオブジェクト。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalVecCopy {
    /// 大域からコピーした4成分。
    pub v: [f32; 4],
}

/// 大域ベクトルをコピーして返す生成。
pub fn create_global_vec_copy(global: [f32; 4]) -> GlobalVecCopy {
    GlobalVecCopy { v: global }
}

/// 選択値→（出力値, フラグ加算）のマッピング。
/// まずフラグの該当ビット範囲を落とし、選択ごとに代入とビット立てを行い、
/// 該当なしなら偽を返す（出力は変更されない）。
pub fn map_selection(sel: i32, out: &mut i32, flags: &mut u32) -> bool {
    *flags &= 0xffffff0f;
    match sel {
        0 => {
            *out = 1;
            *flags |= 0x50;
        }
        1 => {
            *out = 1;
            *flags |= 0x40;
        }
        2 => {
            *out = 1;
            *flags |= 0x80;
        }
        3 => {
            *out = 1;
            *flags |= 0x20;
        }
        5 => {
            *out = 2;
            *flags |= 0x40;
        }
        6 => {
            *out = 2;
            *flags |= 0x80;
        }
        4 => {
            *out = 2;
            *flags |= 0x20;
        }
        _ => return false,
    }
    true
}

/// 値の分類。符号ビットが立っていれば 1、0 と 1 は 0、
/// 2〜16 はそのまま、それ以外は 0。
pub fn classify_value(v: i32) -> i32 {
    if (v as u32) & 0x80000000 != 0 {
        return 1;
    }
    match v {
        0 | 1 => 0,
        2..=16 => v,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equals_walks_to_sentinel() {
        let next = |x: u64| Some(x + 1);
        // 子キーが一致しなければ偽（7→7、8→9）。
        assert!(!equals_node(
            true,
            Some(1),
            next,
            4,
            10,
            10,
            20,
            20,
            Some(7),
            Some(8),
            |k| k * 2 - 7,
        ));
        assert!(equals_node(
            true,
            Some(1),
            next,
            4,
            10,
            10,
            20,
            20,
            Some(7),
            Some(7),
            |k| k,
        ));
        // チェーンが番兵へ届かなければ偽。
        assert!(!equals_node(
            true,
            Some(1),
            |_| None,
            4,
            0,
            0,
            0,
            0,
            None,
            None,
            |k| k,
        ));
    }

    #[test]
    fn selection_mapping() {
        let (mut out, mut flags) = (0, 0xffu32);
        assert!(map_selection(5, &mut out, &mut flags));
        assert_eq!(out, 2);
        // 0xff & 0xffffff0f = 0x0f、そこへ選択5の 0x40 を立てる。
        assert_eq!(flags, 0x4f);
        let (mut out2, mut flags2) = (9, 0xabu32);
        assert!(!map_selection(7, &mut out2, &mut flags2));
        assert_eq!(out2, 9);
        assert_eq!(flags2, 0x0b);
    }

    #[test]
    fn classify_values() {
        assert_eq!(classify_value(-3), 1);
        assert_eq!(classify_value(0), 0);
        assert_eq!(classify_value(1), 0);
        assert_eq!(classify_value(16), 16);
        assert_eq!(classify_value(17), 0);
    }

    #[test]
    fn small_create_calls_init_even_on_failure() {
        use std::cell::Cell;
        let called = Cell::new(false);
        let p = create_small(
            3,
            |_| None,
            |_| {},
            |obj, arg| {
                called.set(obj.is_none() && arg == 3);
            },
        );
        assert!(p.is_none());
        assert!(called.get());
    }
}
