// B113: 遅延生成・追加・ストリーム読込の下書き。
// 未モデル化の生成・読込・スワップ処理はクロージャのシームとして分離し、発明しない。
// テストの期待値は、正典トレースだけから実装前に決めた。

/// 遅延生成の共通形: キャッシュが空なら生成シームで作り、接続元がある場合は
/// 接続シームを呼び、生成フラグを true にする。既にある場合はフラグを false
/// にして既存値を返す。整列確保などの確保基盤はシーム側に閉じる。
/// (G027:102, G027:109, G027:122, G027:135, G027:154)
pub fn lazy_get<T: Clone>(
    cached: &mut Option<T>,
    created: &mut bool,
    has_source: bool,
    mut create: impl FnMut() -> T,
    mut attach: impl FnMut(&T),
) -> T {
    if cached.is_none() {
        let value = create();
        *cached = Some(value.clone());
        if has_source { attach(&value); }
        *created = true;
        value
    } else {
        *created = false;
        cached.as_ref().unwrap().clone()
    }
}

/// 制約オブジェクトの遅延生成 (G027:133): 空なら生成し、サイズ 80 を返す。
/// サイズは正典構造体の実測レイアウト (先頭 8 バイト + 4 バイト語 18 個)。
pub fn lazy_constraint_size_a(cached: &mut Option<()>, mut create: impl FnMut()) -> u32 {
    if cached.is_none() { create(); *cached = Some(()); }
    80
}

/// 遅延生成 (G027:139): 空なら生成し、リテラル 192 を返す。
pub fn lazy_object_size_192(cached: &mut Option<()>, mut create: impl FnMut()) -> u32 {
    if cached.is_none() { create(); *cached = Some(()); }
    192
}

/// 遅延生成 (G027:144): 空なら生成し、リテラル 0x140 を返す。
pub fn lazy_block_size_320(cached: &mut Option<()>, mut create: impl FnMut()) -> u32 {
    if cached.is_none() { create(); *cached = Some(()); }
    0x140
}

/// プリズム制約の遅延生成 (G027:151): 空なら生成し、サイズ 208 を返す
/// (先頭 8 バイト + 4 バイト語 50 個)。
pub fn lazy_constraint_size_b(cached: &mut Option<()>, mut create: impl FnMut()) -> u32 {
    if cached.is_none() { create(); *cached = Some(()); }
    208
}

/// 配列への既定値追加 (G027:89): 配列初期化シーム → 大域名値シーム →
/// size >= capacity なら size + grow へ拡張 → size 位置へ挿入 →
/// 既定値パラメータで適用シームを呼ぶ、の順序。
pub fn append_global_and_apply_defaults(
    mut init_array: impl FnMut(),
    mut global_value: impl FnMut() -> i32,
    size: u16,
    capacity: u16,
    grow: u16,
    mut grow_to: impl FnMut(u16),
    mut insert_at: impl FnMut(u16, i32),
    mut apply_defaults: impl FnMut(),
) {
    init_array();
    let value = global_value();
    let index = size;
    if index >= capacity { grow_to(index + grow); }
    insert_at(index, value);
    apply_defaults();
}

/// 車輪情報の読込 (G027:125): 基底読込の後、64,64,48,48,16,16 バイトを
/// この順で読み、続いて 4 バイトスカラーを 4 個読む。エンディアン印が
/// 1 でなければ、第一変換・第二変換・回転A・回転B・ベクトルA・ベクトルB
/// の順にスワップする。
pub fn wheel_info_load(
    mut base_load: impl FnMut(),
    mut read_block: impl FnMut(u32),
    mut read_scalar: impl FnMut(),
    endian_flag: u8,
    mut swap_named: impl FnMut(&'static str),
) {
    base_load();
    for bytes in [64u32, 64, 48, 48, 16, 16] { read_block(bytes); }
    for _ in 0..4 { read_scalar(); }
    if endian_flag != 1 {
        for name in ["first", "second", "rot_a", "rot_b", "vec_a", "vec_b"] {
            swap_named(name);
        }
    }
}

/// 破壊可能オブジェクトの読込 (G027:117): レコードが渡されなければ
/// 読込シームで 0x24 バイト分を読み (位置は読み戻り値で進む)、初期化
/// シームを呼び、対象へフラグをコピーし、閾値の二乗の平方根を閾値に
/// 設定する。返り値は (フラグ, 閾値)。
pub fn breakable_load(
    supplied: Option<(bool, f32)>,
    mut read_record: impl FnMut() -> (bool, f32),
    mut initialize: impl FnMut(),
) -> (bool, f32) {
    let record = match supplied {
        Some(r) => r,
        None => read_record(),
    };
    initialize();
    (record.0, record.1.sqrt())
}

/// 固定オフセットブロックの読込 (G027:132): 基底読込の後、オフセット
/// 0x20 へ 16 バイト (サイズ指定なし)、0x30 へ 16 バイト (サイズ指定
/// なし)、0x44 へ 4 バイト (サイズ指定あり) を読み、エンディアン印が
/// 1 でなければ 0x20 側 4 語と 0x30 側 4 語を語順にスワップする。
/// 読込シームは (オフセット, バイト数, サイズ指定あり) を受け取る。
pub fn stream_block_load(
    mut base_load: impl FnMut(),
    mut read_at: impl FnMut(u32, u32, bool),
    endian_flag: u8,
    mut swap_at: impl FnMut(u32, u32),
) {
    base_load();
    read_at(0x20, 0x10, false);
    read_at(0x30, 0x10, false);
    read_at(0x44, 4, true);
    if endian_flag != 1 {
        for i in 0..4 { swap_at(0x20, i); }
        for i in 0..4 { swap_at(0x30, i); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn lazy_get_creates_once() {
        let mut cached: Option<i32> = None;
        let mut created = false;
        let v = lazy_get(&mut cached, &mut created, true, || 42, |_| {});
        assert_eq!(v, 42);
        assert!(created);
        let v2 = lazy_get(&mut cached, &mut created, true, || 99, |_| {});
        assert_eq!(v2, 42);
        assert!(!created);
    }
    #[test]
    fn lazy_sizes() {
        let mut c: Option<()> = None;
        assert_eq!(lazy_constraint_size_a(&mut c, || {}), 80);
        let mut c2: Option<()> = None;
        assert_eq!(lazy_object_size_192(&mut c2, || {}), 192);
        let mut c3: Option<()> = None;
        assert_eq!(lazy_block_size_320(&mut c3, || {}), 0x140);
        let mut c4: Option<()> = None;
        assert_eq!(lazy_constraint_size_b(&mut c4, || {}), 208);
    }
    #[test]
    fn wheel_order() {
        let log = RefCell::new(Vec::new());
        wheel_info_load(
            || log.borrow_mut().push("base".to_string()),
            |n| log.borrow_mut().push(format!("block{n}")),
            || log.borrow_mut().push("scalar".to_string()),
            0,
            |name| log.borrow_mut().push(format!("swap:{name}")),
        );
        let l = log.borrow();
        assert_eq!(l[0], "base");
        assert_eq!(l[1..7], ["block64", "block64", "block48", "block48", "block16", "block16"]);
        assert_eq!(l[7..11], ["scalar", "scalar", "scalar", "scalar"]);
        assert_eq!(l[11], "swap:first");
        assert_eq!(l[16], "swap:vec_b");
        assert_eq!(l.len(), 17);
    }
    #[test]
    fn wheel_no_swap_when_endian_one() {
        let swaps = RefCell::new(0);
        wheel_info_load(|| {}, |_| {}, || {}, 1, |_| *swaps.borrow_mut() += 1);
        assert_eq!(*swaps.borrow(), 0);
    }
    #[test]
    fn breakable_threshold_sqrt() {
        let (flag, thr) = breakable_load(Some((true, 9.0)), || panic!("must not read"), || {});
        assert!(flag);
        assert_eq!(thr, 3.0);
        let (flag2, thr2) = breakable_load(None, || (false, 2.0), || {});
        assert!(!flag2);
        assert!((thr2 - std::f32::consts::SQRT_2).abs() < 1e-6);
    }
    #[test]
    fn stream_block_order() {
        let log = RefCell::new(Vec::new());
        stream_block_load(
            || log.borrow_mut().push((0, 0, false)),
            |off, n, sized| log.borrow_mut().push((off, n, sized)),
            1,
            |_, _| panic!("no swap when endian==1"),
        );
        assert_eq!(*log.borrow(), vec![(0, 0, false), (0x20, 0x10, false), (0x30, 0x10, false), (0x44, 4, true)]);
    }
    #[test]
    fn append_grows_only_when_full() {
        let grew = RefCell::new(Vec::new());
        append_global_and_apply_defaults(|| {}, || 7, 4, 4, 2, |to| grew.borrow_mut().push(to), |_, _| {}, || {});
        assert_eq!(*grew.borrow(), vec![6]);
        let grew2 = RefCell::new(Vec::new());
        append_global_and_apply_defaults(|| {}, || 7, 3, 4, 2, |to| grew2.borrow_mut().push(to), |_, _| {}, || {});
        assert!(grew2.borrow().is_empty());
    }
}
