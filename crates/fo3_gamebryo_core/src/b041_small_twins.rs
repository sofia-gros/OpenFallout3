//! 小規模な初期化・転送関数の下書き（双子ファイル群）。
//!
//! グローバル初期化の代入順序、番兵値による平均化、順序替えコピーを
//! 台帳トレースどおりに写す。登録コールバック等は名前つきシームにする。

/// 有効判定：浮動フィールドが 0 より大で、許可フラグがあり、
/// 述語シームが真なら 1、そうでなければ 0。
pub fn gate_flag(field70: f32, allowed: bool, pred: impl Fn() -> bool) -> i32 {
    if field70 > 0.0 && allowed && pred() { 1 } else { 0 }
}

/// 読み書きハンドラの組。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HandlerPair {
    /// 読みハンドラ番号。
    pub read: u32,
    /// 書きハンドラ番号。
    pub write: u32,
}

/// フラグで読み書きハンドラ対を選ぶ：真なら (0xC0, 0xE0) 系、偽なら (0x80, 0xA0) 系。
/// 番号はトレース上の対象関数の末尾アドレス下位に対応する識別子ではなく、
/// 選択結果を区別するための内部タグである。
pub fn select_handlers(flag: bool) -> HandlerPair {
    if flag { HandlerPair { read: 1, write: 1 } } else { HandlerPair { read: 0, write: 0 } }
}

/// 逆数：out = 1.0 / divisor。
pub fn reciprocal(divisor: f32) -> f32 { 1.0f32 / divisor }

/// 倍精度積を単精度へ：(f32)(a * b)。
pub fn product_f64_to_f32(a: f64, b: f64) -> f32 { (a * b) as f32 }

/// 平方根を単精度で：(f32)sqrt(v)。
pub fn sqrt_to_f32(v: f64) -> f32 { v.sqrt() as f32 }

/// 10要素を全て 0 にしてから登録シームを呼ぶ。
pub fn zero_ten_and_register(values: &mut [i32; 10], register: impl FnOnce()) {
    for v in values.iter_mut() { *v = 0; }
    register();
}

/// 10要素へ同一の番兵値を末尾側から連鎖代入し、終了登録シームを呼ぶ。
pub fn fill_ten_chained(values: &mut [i32; 10], sentinel: i32, on_exit: impl FnOnce()) {
    for v in values.iter_mut() { *v = sentinel; }
    on_exit();
}

/// 4要素へ同一値を代入してから登録シームを呼ぶ。
pub fn fill_four_and_register(values: &mut [i32; 4], v: i32, register: impl FnOnce()) {
    for x in values.iter_mut() { *x = v; }
    register();
}

/// 256要素を 0 で埋めてから登録シームを呼ぶ。
pub fn zero_256_and_register(values: &mut [i32; 256], register: impl FnOnce()) {
    for i in 0..256 { values[i] = 0; }
    register();
}

/// 初期化の呼び出し順：基底初期化シーム→値 0 の局所変数を渡す登録シーム。
pub fn init_then_register_with_zero(base: impl FnOnce(), register: impl FnOnce(i32)) {
    base();
    let v = 0;
    register(v);
}

/// 2段呼び出し：値 1.0 と引数参照を渡す第1シーム→関数登録シーム。
pub fn two_step_init(first: impl FnOnce(f32), register: impl FnOnce()) {
    first(1.0);
    register();
}

/// 連鎖参照の転送：対象→結果→先の順に非空を確認し、末端へ値を渡す。
/// 末端の取得自体はシーム（呼び出し側が辿った結果を渡す）。
pub fn forward_through_chain(
    target: Option<&dyn Fn(i32)>,
    value: i32,
    called: &mut bool,
) {
    if let Some(target) = target {
        target(value);
        *called = true;
    }
}

/// 番兵つき平均化：要素が番兵（最小正規化数）ならそのまま代入、
/// そうでなければ加算して半分にする。
pub fn sentinel_average(slot: &mut f32, v: f32) {
    const SENTINEL: f32 = 1.17549435e-38;
    if *slot == SENTINEL {
        *slot = v;
    } else {
        *slot = (v + *slot) * 0.5;
    }
}

/// 条件つきバイト書き込み：値が非0 のときだけ許可フラグを更新し、
/// 許可が立っていれば stride 48・基点オフセット付きで書き込む。
pub fn conditional_byte_store(
    buf: &mut [u8],
    base: usize,
    index: usize,
    value: u8,
    flag43: bool,
    flag21d: u8,
    flag21e: &mut bool,
) {
    if value != 0 {
        if !flag43 {
            *flag21e = flag21d != 0;
        }
    }
    if *flag21e {
        buf[base + index * 48] = value;
    }
}

/// 順序替えコピー：12個の単精度値をトレースの対応表で写す。
/// 対応（書き先添字→読み元添字）: 0←2, 1←7, 2←5, 3←4, 4←3,
/// 5←12, 6←13, 7←6, 8←8, 9←9, 10←10, 11←11。
pub fn permuted_copy_12(src: &[f32; 14], dst: &mut [f32; 12]) {
    const MAP: [usize; 12] = [2, 7, 5, 4, 3, 12, 13, 6, 8, 9, 10, 11];
    for (d, s) in MAP.iter().enumerate() {
        dst[d] = src[*s];
    }
}

/// 引数を1つ落とす転送：5引数のうち先頭4つだけを先へ渡す（シーム）。
pub fn forward_drop_last(a: i32, b: i32, c: i32, d: i32, _e: i32, sink: impl FnOnce(i32, i32, i32, i32)) {
    sink(a, b, c, d);
}

/// 一時構造体を作って引数順を入れ替えて渡す転送。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TempCall {
    /// 第4引数の写し。
    pub a4: u32,
    /// フラグ（0 固定）。
    pub flag: i32,
    /// テーブルタグ（1 固定の内部タグ）。
    pub table_tag: u32,
}

/// 一時構造体 {a4, flag=0, table_tag} を組み立て、(a2, a1, a3, &t) の順で渡す。
pub fn build_temp_and_call(
    a1: i64, a2: i64, a3: i64, a4: u32,
    sink: impl FnOnce(i64, i64, i64, &TempCall),
) {
    let t = TempCall { a4, flag: 0, table_tag: 1 };
    sink(a2, a1, a3, &t);
}

/// 結果構造体の初期化と条件つき二段呼び出し。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QueryResult {
    /// フィールド10（入力の第4フィールドの写し）。
    pub f10: f32,
    /// フィールド14（-1 固定）。
    pub f14: i32,
    /// フィールド20（-1 固定）。
    pub f20: i32,
    /// フィールド40（0 固定）。
    pub f40: i32,
}

/// 結果を初期化して照会シームに渡し、成功時のみ2つのシームを順に呼ぶ。
pub fn query_and_dispatch(
    a1: i32,
    src_f4: f32,
    query: impl FnOnce(i32, &QueryResult) -> bool,
    on_ok_a: impl FnOnce(&QueryResult),
    on_ok_b: impl FnOnce(&QueryResult),
) {
    let r = QueryResult { f10: src_f4, f14: -1, f20: -1, f40: 0 };
    if query(a1, &r) {
        on_ok_a(&r);
        on_ok_b(&r);
    }
}

/// 連結リストの末尾探索：次ポインタ（要素列として表現）が空になるまで辿る。
pub fn walk_to_tail(nexts: &[Option<usize>], start: usize) -> usize {
    let mut p = start;
    while let Some(n) = nexts[p] {
        p = n;
    }
    p
}

/// キー変換つき転送：両側のキーを変換シームで求め、本体シームへ渡す。
pub fn keyed_forward(
    ka: u32, kb: u32,
    key_a: impl FnOnce(u32) -> i64,
    key_b: impl FnOnce(u32) -> i64,
    body: impl FnOnce(i64, i64) -> bool,
) -> bool {
    let ia = key_a(ka);
    let ib = key_b(kb);
    body(ia, ib)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate() {
        assert_eq!(gate_flag(1.0, true, || true), 1);
        assert_eq!(gate_flag(0.0, true, || true), 0);
        assert_eq!(gate_flag(1.0, false, || true), 0);
    }

    #[test]
    fn scalar_inits() {
        assert_eq!(reciprocal(4.0), 0.25);
        assert_eq!(product_f64_to_f32(2.0, 3.0), 6.0);
        assert_eq!(sqrt_to_f32(16.0), 4.0);
    }

    #[test]
    fn fills() {
        let mut a = [9i32; 10];
        let mut called = false;
        zero_ten_and_register(&mut a, || called = true);
        assert!(a.iter().all(|v| *v == 0));
        assert!(called);
        let mut b = [0i32; 256];
        b[255] = 7;
        zero_256_and_register(&mut b, || {});
        assert!(b.iter().all(|v| *v == 0));
    }

    #[test]
    fn sentinel_avg() {
        let mut s = 1.17549435e-38f32;
        sentinel_average(&mut s, 10.0);
        assert_eq!(s, 10.0);
        sentinel_average(&mut s, 20.0);
        assert_eq!(s, 15.0);
    }

    #[test]
    fn permuted() {
        let src: [f32; 14] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0];
        let mut dst = [0.0f32; 12];
        permuted_copy_12(&src, &mut dst);
        assert_eq!(dst, [2.0, 7.0, 5.0, 4.0, 3.0, 12.0, 13.0, 6.0, 8.0, 9.0, 10.0, 11.0]);
    }

    #[test]
    fn byte_store_and_tail() {
        let mut buf = vec![0u8; 0x1bc + 3 * 48 + 1];
        let mut e = false;
        conditional_byte_store(&mut buf, 0x1bc, 2, 9, false, 1, &mut e);
        assert!(e);
        assert_eq!(buf[0x1bc + 96], 9);
        assert_eq!(walk_to_tail(&[Some(1), Some(2), None], 0), 2);
    }

    #[test]
    fn query_dispatch() {
        let order = std::cell::RefCell::new(Vec::new());
        query_and_dispatch(5, 2.5, |_, r| { assert_eq!(r.f14, -1); true }, |_| order.borrow_mut().push(1), |_| order.borrow_mut().push(2));
        assert_eq!(*order.borrow(), vec![1, 2]);
    }
}
