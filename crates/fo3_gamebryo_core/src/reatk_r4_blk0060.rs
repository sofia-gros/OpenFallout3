//! 原典ファイル f3blk_00600000_o2.cpp の19行。
//! 0x00e27ed4 は仕様どおり分離定義する: 割当フラグ定数 (=4) と要求名文字列は別シンボル。

use std::cell::Cell;

/// 割当フラグ定数 (=4)。 // origin 0x00e27ed4
pub const SCRAP_ALLOCATION_FLAGS: u32 = 4;
/// 要求名文字列 (フラグと同居する別シンボル)。 // origin 0x00e27ed4 (+4)
pub const SCRAP_REQUEST_NAME: &str = "ScrapHeapManager::RequestBuffer()";
/// サイズ付き破棄の副表識別子。 // origin 0x00dc4dc0
pub const SIZED_DESTROY_SUBTABLE: u32 = 0x00dc_4dc0;
/// 経路要求の表識別子。 // origin 0x00e026a4
pub const PATHING_TABLE: u32 = 0x00e0_26a4;
/// TLS 索引のゼロ初期化状態。 // origin 0x010f3170
#[derive(Clone, Copy, Debug, Default)]
pub struct TlsIndex(pub u32);

// ---- scrap 系 (0060ab80 / b0b0 / b0d0 / b370 / b8d0 / b8f0) ----
/// 0060ab80: ワード列確保。
pub fn allocate_words(count: u32, alloc: impl FnOnce(u32, u32) -> u64) -> u64 {
    alloc(count * 4, SCRAP_ALLOCATION_FLAGS)
}
/// 0060b0b0: 16バイト要素の局所バッファ確保 (戻り値は原典でも保持されない)。
pub fn allocate_local_buffer(count: u32, alloc: impl FnOnce(u32, u32) -> u64) {
    let flags = SCRAP_ALLOCATION_FLAGS;
    let bytes = count << 4;
    let _ = alloc(bytes, flags);
}
/// バッファ付け替えの共通形 (要素サイズは呼び側の定数)。
pub fn regrow_buffer(
    old: u64,
    new_count: u32,
    count: u32,
    elem: u32,
    alloc: impl FnOnce(u32, u32) -> u64,
    copy: impl FnOnce(u64, u64, u32),
    free: impl FnOnce(u64),
) -> u64 {
    let result = alloc(new_count * elem, SCRAP_ALLOCATION_FLAGS);
    copy(result, old, count * elem);
    free(old);
    result
}
/// パケットの原典サイズ (11語 + 部材5語 = 64バイト)。
pub const PACKET_SIZE: u32 = 64;
/// 0060b370: 確保してから構築する。
pub fn build_packet(alloc: impl FnOnce(u32, u32) -> u64, construct: impl FnOnce(u64)) -> u64 {
    let memory = alloc(PACKET_SIZE, SCRAP_ALLOCATION_FLAGS);
    construct(memory);
    memory
}
/// 0060b8d0: 40バイト要素の予約。
pub fn reserve_pool(count: u32, alloc: impl FnOnce(u32, u32)) {
    alloc(count * 40, SCRAP_ALLOCATION_FLAGS);
}

// ---- 00603050 / 00603630 / 00608d50 ----
/// サイズ付き破棄オブジェクトの原典サイズ。
pub const SIZED_DESTROY_SIZE: u32 = 0xdc;
/// 00603050: 副表設定→基底処理→フラグ bit0 時のみ解放。
pub fn destroy_sized(flags: u32, base: impl FnOnce(), free: impl FnOnce(u32)) -> u32 {
    let _subtable = SIZED_DESTROY_SUBTABLE;
    base();
    if flags & 1 != 0 {
        free(SIZED_DESTROY_SIZE);
    }
    _subtable
}
/// 00603630: 基底コピー→表設定→追加フィールドコピー。
pub fn copy_pathing_request(extra: i32, base_copy: impl FnOnce()) -> (u32, i32) {
    base_copy();
    (PATHING_TABLE, extra)
}
/// 00608d50: TLS 文脈を取得 (ヒットしなければ生成 seam) し、変換して転送する。
pub fn dispatch_via_tls_context(
    slot_index: u32,
    a: i32,
    b: i32,
    c: i32,
    tls_get: impl FnOnce(u32) -> Option<()>,
    create: impl FnOnce(),
    convert: impl FnOnce(i32) -> i32,
    call: impl FnOnce(i32, i32, i32, i32),
) {
    if tls_get(slot_index).is_none() {
        create();
    }
    let vb = b;
    let vc = c;
    call(convert(a), a, vb, vc);
}

// ---- 006138e0: リスト走査 ----
/// 走査対象レコード。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScanRecord {
    /// 隠しフラグ。
    pub hidden: bool,
    /// 対象3件 (0 = 無し)。
    pub targets: [u64; 3],
}
/// 006138e0: 先頭ノード (// origin 0x01075804, ゼロ初期化) から辿り、
/// 管理者 (// origin 0x0116efb8) へ位置とフラグ付きで非空対象を順に渡す。
pub fn scan_records(nodes: &[Option<ScanRecord>], point: [f32; 3], flags: u32, mut call: impl FnMut(u64, [f32; 3], u32)) {
    for node in nodes {
        if let Some(record) = node {
            if !record.hidden {
                for target in record.targets {
                    if target != 0 {
                        call(target, point, flags);
                    }
                }
            }
        }
    }
}

// ---- 00619dd0 / 0061b850 ----
/// 状態オブジェクト (レイアウト詳細は named seam: S-r4-state344-layout)。
#[derive(Clone, Copy, Debug, Default)]
pub struct GateState {
    /// 有効フラグ。
    pub enabled: bool,
}
/// 00619dd0: 大域状態 (// origin 0x01075b24) があり有効な時だけ開始する。
pub fn run_if_gate_enabled(state: Option<GateState>, start: impl FnOnce()) {
    if let Some(p) = state {
        if p.enabled {
            start();
        }
    }
}
thread_local! {
    /// TLS スロット群 (0061b850 が添字 0xa6 を使用)。
    pub static TLS_SLOTS: Cell<[i32; 512]> = const { Cell::new([0; 512]) };
}
/// 0061b850: TLS 文脈を設定し、文字列とコンソールが揃う時だけ転送する。常に戻り値は false。
pub fn forward_to_console(
    args: (i32, i32, i32, i32, f32),
    text: Option<&str>,
    console: Option<impl FnOnce(i32, i32, i32, i32, f32)>,
) -> bool {
    // 文脈: スロット 0xa6 へ 13 を保存し、終了時に旧値へ戻す。
    let mut slots = TLS_SLOTS.with(|s| s.get());
    let saved = slots[0xa6];
    slots[0xa6] = 13;
    TLS_SLOTS.with(|s| s.set(slots));
    let result = false;
    if let (Some(t), Some(console)) = (text, console) {
        if !t.is_empty() {
            console(args.0, args.1, args.2, args.3, args.4);
        }
    }
    let mut slots = TLS_SLOTS.with(|s| s.get());
    slots[0xa6] = saved;
    TLS_SLOTS.with(|s| s.set(slots));
    result
}

// ---- カウンタ群 (0061de70..0061df70) ----
/// ゼロ初期化カウンタ群。各フィールドが1アドレスに対応する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counters {
    /// // origin 0x01175a68
    pub counter_a: i32,
    /// // origin 0x01175a74
    pub counter_b: i32,
    /// // origin 0x01175a78
    pub counter_c: i32,
    /// // origin 0x01175a7c
    pub counter_d: i32,
    /// // origin 0x01175a8c
    pub counter_e: i32,
    /// // origin 0x01175a90
    pub counter_f: i32,
    /// // origin 0x01175a6c
    pub counter_u: u32,
}
/// 0061de70。
pub fn decrement_a(c: &mut Counters, amount: i32, notify: impl FnOnce(i32, i32)) {
    c.counter_a = c.counter_a.wrapping_sub(amount);
    notify(3, 0);
}
/// 0061deb0。
pub fn decrement_b(c: &mut Counters, value: i32, notify: impl FnOnce(i32, i32, i32)) {
    c.counter_b = c.counter_b.wrapping_sub(value);
    notify(0, 0, 0);
}
/// 0061ded0。
pub fn decrement_c(c: &mut Counters, value: i32, notify: impl FnOnce(i32, i32)) {
    c.counter_c = c.counter_c.wrapping_sub(value);
    notify(0, 0);
}
/// 0061def0。
pub fn decrement_d(c: &mut Counters, amount: i32, notify: impl FnOnce(i32, i32, i32)) {
    c.counter_d = c.counter_d.wrapping_sub(amount);
    notify(0, 1, 0);
}
/// 0061df30。
pub fn decrement_e(c: &mut Counters, amount: i32, notify: impl FnOnce(u32, u32, u32, u32)) {
    c.counter_e = c.counter_e.wrapping_sub(amount);
    notify(0, 0, 255, 0);
}
/// 0061df50。
pub fn decrement_f(c: &mut Counters, count: i32, notify: impl FnOnce(i32, i32)) {
    c.counter_f = c.counter_f.wrapping_sub(count);
    notify(255, 0);
}
/// 0061df70 (符号なし)。
pub fn decrement_u(c: &mut Counters, amount: u32, notify: impl FnOnce(f32, i32)) {
    c.counter_u = c.counter_u.wrapping_sub(amount);
    notify(0.0, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    #[test]
    fn scrap_allocs() {
        assert_eq!(allocate_words(3, |b, f| { assert_eq!((b, f), (12, 4)); 9 }), 9);
        let got = RefCell::new((0, 0));
        reserve_pool(2, |b, f| *got.borrow_mut() = (b, f));
        assert_eq!(*got.borrow(), (80, 4));
    }
    #[test]
    fn regrow_order() {
        let log = RefCell::new(Vec::new());
        let r = regrow_buffer(1, 5, 3, 16, |_, _| { log.borrow_mut().push("alloc"); 2 }, |_, _, n| { assert_eq!(n, 48); log.borrow_mut().push("copy") }, |_| log.borrow_mut().push("free"));
        assert_eq!(r, 2);
        assert_eq!(*log.borrow(), vec!["alloc", "copy", "free"]);
    }
    #[test]
    fn scan_skips() {
        let nodes = vec![None, Some(ScanRecord { hidden: true, targets: [1, 2, 3] }), Some(ScanRecord { hidden: false, targets: [0, 7, 0] })];
        let hits = RefCell::new(Vec::new());
        scan_records(&nodes, [1.0, 2.0, 3.0], 9, |t, p, f| hits.borrow_mut().push((t, p, f)));
        assert_eq!(*hits.borrow(), vec![(7, [1.0, 2.0, 3.0], 9)]);
    }
    #[test]
    fn console_forward() {
        assert!(!forward_to_console((1, 2, 3, 4, 5.0), Some("x"), Some(|a: i32, _: i32, _: i32, _: i32, _: f32| assert_eq!(a, 1))));
        assert!(!forward_to_console((0, 0, 0, 0, 0.0), Some(""), Some(|_: i32, _: i32, _: i32, _: i32, _: f32| panic!("empty"))));
        assert_eq!(TLS_SLOTS.with(|s| s.get()[0xa6]), 0);
    }
    #[test]
    fn counters() {
        let mut c = Counters::default();
        decrement_a(&mut c, 5, |a, b| assert_eq!((a, b), (3, 0)));
        decrement_u(&mut c, 2, |a, b| assert_eq!((a, b), (0.0, 0)));
        assert_eq!(c.counter_a, -5);
        assert_eq!(c.counter_u, u32::MAX - 1);
    }
    #[test]
    fn tls_context_miss_creates() {
        let created = RefCell::new(false);
        dispatch_via_tls_context(4, 10, 2, 3, |_| None, || *created.borrow_mut() = true, |v| v + 1, |v, a, b, c| assert_eq!((v, a, b, c), (11, 10, 2, 3)));
        assert!(*created.borrow());
    }
}
