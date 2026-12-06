//! 小さな委譲・生成・述語の下書き群 (台帳 G025 行 8〜51 の一部)。
//!
//! 根拠は各行の計算トレースと正典本体。未モデル化の呼び出し先は
//! 名前つきシーム (クロージャ引数) として分離し、引数の順序・条件・
//! 呼び出し順序は正典どおりに写す。生成系は「生成器シームが返した
//! 値をそのまま返す」形で、確保そのものはモデル化しない。

/// VA 00900d70: コンストラクタ。2 つのグローバル float を読み、
/// a・flag・b の順に格納する。グローバル値はシーム引数で受ける
/// (値は正典のデータであり、本下書きでは発明しない)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Small543 {
    pub a: f32,
    pub flag: u8,
    pub b: f32,
}

/// VA 00900d70 本体: a = global_a; flag = 0; b = global_b の順。
pub fn va_00900d70_ctor(global_a: f32, global_b: f32) -> Small543 {
    let mut s = Small543 { a: 0.0, flag: 1, b: 0.0 };
    s.a = global_a;
    s.flag = 0;
    s.b = global_b;
    s
}

/// VA 00900fd0: ヘッダ部のコンストラクタ。unk00 = 0、unk04 = 0、
/// index = -1、enabled = true、active = true の順に格納し、
/// ベクトル 8 本は全成分 0、配列は data 0 / size 0 / capacity 0x8000_0000。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Header900fd0 {
    pub unk00: i32,
    pub unk04: i32,
    pub enabled: bool,
    pub index: i16,
    pub array_capacity: u32,
    pub array_size: i32,
    pub active: bool,
    pub vectors: [[f32; 4]; 8],
}

/// VA 00900fd0 本体。
pub fn va_00900fd0_ctor() -> Header900fd0 {
    Header900fd0 {
        unk00: 0,
        unk04: 0,
        enabled: true,
        index: -1,
        array_capacity: 0x8000_0000,
        array_size: 0,
        active: true,
        vectors: [[0.0; 4]; 8],
    }
}

/// VA 009017a0: ロック取得 → ノード生成シーム → 初期化シーム →
/// ロック解放 → ノードを返す、の順序を写す。
/// lock/unlock は (取得, 解放) の呼び出し記録シーム、create は生成、
/// init は (ノード, 引数) の初期化呼び出し。
pub fn va_009017a0_create<T>(
    argument: u64,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    init: impl Fn(&mut T, u64),
) -> T {
    lock();
    let mut node = create();
    init(&mut node, argument);
    unlock();
    node
}

/// VA 00901e20: 検索シームの結果で分岐する。
/// 結果がある場合: 仮想 08 (object, data) → object の仮想 18。
/// 無い場合: object の仮想 04 (0, 4, owner) → 仮想 08 (object, 0) →
/// object の仮想 18。呼び出し順序をイベント列で表す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ev901e20 {
    Vf08Data,
    Vf08Null,
    Vf04,
    Vf18,
}

/// VA 00901e20 本体。lookup は (owner_id, object_id) から data の有無を返すシーム。
pub fn va_00901e20_attach(lookup_found: bool, events: &mut Vec<Ev901e20>) {
    if lookup_found {
        events.push(Ev901e20::Vf08Data);
        events.push(Ev901e20::Vf18);
    } else {
        events.push(Ev901e20::Vf04);
        events.push(Ev901e20::Vf08Null);
        events.push(Ev901e20::Vf18);
    }
}

/// VA 00901e70: a2 != 0 のときだけ callee (this, a2, a1, 0) を呼ぶ。
/// 引数の並べ替え (a2 が先、a1 が後、末尾 0) が計算要素。
pub fn va_00901e70_maybe_call(a1: i32, a2: i32, callee: impl Fn(i32, i32, i32)) {
    if a2 != 0 {
        callee(a2, a1, 0);
    }
}

/// VA 009022f0: inner の Set(v) へそのまま委譲する。
pub fn va_009022f0_set(v: f32, set: impl Fn(f32)) {
    set(v);
}

/// VA 009023b0: inner の Target() へそのまま委譲する。
pub fn va_009023b0_target(call: impl Fn()) {
    call();
}

/// VA 00902450: target の Set(a, b, c) を呼び、続けて target の
/// Get(&payload.first, &payload.second) で 2 本のベクトルへ書き戻す。
/// Set は仮想スロット 19、Get は仮想スロット 20 (シーム)。
pub fn va_00902450_set_get(
    a: u64,
    b: u64,
    c: u64,
    set: impl Fn(u64, u64, u64),
    get: impl Fn(&mut [f32; 4], &mut [f32; 4]),
    payload_first: &mut [f32; 4],
    payload_second: &mut [f32; 4],
) {
    set(a, b, c);
    get(payload_first, payload_second);
}

/// VA 00902500 (HELD・ACC-LOADRET): +0x18c 過ぎの int フィールドを
/// そのまま返す自明な読み取り。正典本体が 1 命令の読み取りで完全に
/// 決まるため、先行レーンの先例に従い下書きに含める (STATUS 参照)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Obj902500 {
    pub value: i32,
}

impl Obj902500 {
    /// VA 00902500 本体: value を返す。
    pub fn va_00902500_get(&self) -> i32 {
        self.value
    }
}

/// VA 00902510: ローカルにレイキャスタを組み立てる。
/// unk40 = 0、unk44 = 0、vt = 0x00e320fc の順に格納してから
/// ctor(unk54, a, unk70, 0, b) を呼ぶ。組み立ての計算要素だけを写し、
/// ctor はシーム (引数列を記録する)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayCasterSeed {
    pub unk40: i32,
    pub unk44: i32,
    pub vt: u32,
}

/// VA 00902510 本体。ctor_args へ (unk54, a, unk70, 0, b) を渡す。
pub fn va_00902510_build(
    unk54: u64,
    unk70: u64,
    a: u64,
    b: u64,
    ctor: impl Fn(u64, u64, u64, i32, u64),
) -> RayCasterSeed {
    let mut rc = RayCasterSeed { unk40: -1, unk44: -1, vt: 0 };
    rc.unk40 = 0;
    rc.unk44 = 0;
    rc.vt = 0x00e3_20fc;
    ctor(unk54, a, unk70, 0, b);
    rc
}

/// VA 00902550: unk80 = 0 を格納してから inner の処理シームを呼ぶ。
pub fn va_00902550_reset(unk80: &mut i32, inner_call: impl Fn()) {
    *unk80 = 0;
    inner_call();
}

/// VA 009025c0: data.state が全ビット 1 でなければ 1、そうでなければ 0。
pub fn va_009025c0_state_nonempty(state: u64) -> i32 {
    if state != !0u64 {
        1
    } else {
        0
    }
}

/// VA 00903250: ローカル Query (unk30 = 0、unk34 = 0 で初期化) の
/// 処理シームを (unk54, a, unk70, 0, b) の引数列で呼ぶ。
pub fn va_00903250_query(
    unk54: i32,
    unk70: i32,
    a: i32,
    b: i32,
    call: impl Fn(i32, i32, i32, i32, i32),
) -> (i32, i32) {
    let q_unk30: i32 = 0;
    let q_unk34: i32 = 0;
    call(unk54, a, unk70, 0, b);
    (q_unk30, q_unk34)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn ctor_00900d70_order_values() {
        let s = va_00900d70_ctor(1.5, -2.5);
        assert_eq!(s, Small543 { a: 1.5, flag: 0, b: -2.5 });
    }

    #[test]
    fn ctor_00900fd0_defaults() {
        let h = va_00900fd0_ctor();
        assert_eq!(h.index, -1);
        assert!(h.enabled && h.active);
        assert_eq!(h.array_capacity, 0x8000_0000);
        assert_eq!(h.vectors, [[0.0; 4]; 8]);
    }

    #[test]
    fn create_009017a0_order() {
        let log = RefCell::new(Vec::new());
        let node = va_009017a0_create(
            42,
            || log.borrow_mut().push("lock"),
            || log.borrow_mut().push("unlock"),
            || {
                log.borrow_mut().push("create");
                7i32
            },
            |n, arg| {
                log.borrow_mut().push("init");
                *n += arg as i32;
            },
        );
        assert_eq!(node, 49);
        assert_eq!(*log.borrow(), vec!["lock", "create", "init", "unlock"]);
    }

    #[test]
    fn attach_00901e20_branches() {
        let mut ev = Vec::new();
        va_00901e20_attach(true, &mut ev);
        assert_eq!(ev, vec![Ev901e20::Vf08Data, Ev901e20::Vf18]);
        let mut ev = Vec::new();
        va_00901e20_attach(false, &mut ev);
        assert_eq!(ev, vec![Ev901e20::Vf04, Ev901e20::Vf08Null, Ev901e20::Vf18]);
    }

    #[test]
    fn call_00901e70_arg_order() {
        let got = RefCell::new(Vec::new());
        va_00901e70_maybe_call(10, 20, |x, y, z| got.borrow_mut().push((x, y, z)));
        assert_eq!(*got.borrow(), vec![(20, 10, 0)]);
        va_00901e70_maybe_call(10, 0, |x, y, z| got.borrow_mut().push((x, y, z)));
        assert_eq!(got.borrow().len(), 1);
    }

    #[test]
    fn build_00902510_seed_and_args() {
        let got = RefCell::new(Vec::new());
        let seed = va_00902510_build(11, 22, 33, 44, |a, b, c, d, e| {
            got.borrow_mut().push((a, b, c, d, e))
        });
        assert_eq!(seed, RayCasterSeed { unk40: 0, unk44: 0, vt: 0x00e3_20fc });
        assert_eq!(*got.borrow(), vec![(11, 33, 22, 0, 44)]);
    }

    #[test]
    fn state_009025c0() {
        assert_eq!(va_009025c0_state_nonempty(0), 1);
        assert_eq!(va_009025c0_state_nonempty(u64::MAX), 0);
        assert_eq!(va_009025c0_state_nonempty(0xFFFF_FFFF_FFFF_FFFE), 1);
    }

    #[test]
    fn query_00903250_args() {
        let got = RefCell::new(Vec::new());
        let (u30, u34) = va_00903250_query(1, 2, 3, 4, |a, b, c, d, e| {
            got.borrow_mut().push((a, b, c, d, e))
        });
        assert_eq!((u30, u34), (0, 0));
        assert_eq!(*got.borrow(), vec![(1, 3, 2, 0, 4)]);
    }

    #[test]
    fn reset_00902550_order() {
        let mut v = 99;
        let seen = RefCell::new(0);
        va_00902550_reset(&mut v, || *seen.borrow_mut() = 1);
        assert_eq!(v, 0);
        assert_eq!(*seen.borrow(), 1);
    }
}
