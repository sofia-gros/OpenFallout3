//! staging ブロックの基盤系 (G346 前半)。
use crate::b065_common::{EventLog, Vec3};

/// パス設定の既定値: first=0, second=0, pass_count=7, type=0x16。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassSettings {
    /// 第1値
    pub first: i32,
    /// 第2値
    pub second: i32,
    /// パス回数
    pub pass_count: i32,
    /// 種別
    pub kind: i32,
}

impl Default for PassSettings {
    fn default() -> Self {
        Self { first: 0, second: 0, pass_count: 7, kind: 0x16 }
    }
}

/// 参照スロットの複製: 基底複製シームの後、2つの参照を参照カウント付きで移し、
/// 末尾フィールドをコピーする。同一参照は飛ばす。イベントで減算/加算を記録する。
pub fn copy_ref_slots(
    src_refs: [i32; 2],
    dst_refs: &mut [i32; 2],
    src_tail: i32,
    dst_tail: &mut i32,
    log: &mut EventLog,
) {
    log.push("base.copy_assign");
    for i in 0..2 {
        let old = dst_refs[i];
        if old == src_refs[i] {
            continue;
        }
        if old != 0 {
            log.push("old.dec_ref_release_if_zero");
        }
        dst_refs[i] = src_refs[i];
        if src_refs[i] != 0 {
            log.push("new.inc_ref");
        }
    }
    *dst_tail = src_tail;
}

/// 登録済みコールバック 74 件を順に呼ぶ。
pub fn call_all_callbacks(callbacks: &[i32; 74], log: &mut EventLog) -> usize {
    let mut n = 0;
    for c in callbacks {
        let _ = c;
        log.push("callback.call");
        n += 1;
    }
    n
}

/// 置換テーブル生成: shift = ((key * 0x5391313d) + 0x22fc2945) >> 0x18 とし、
/// 256 件を (i + shift) & 0xff で引いて2つのテーブルへ同じ値を書く。
pub fn build_permutation_tables(key: u32, source: &[u8; 256]) -> ([u8; 256], [u8; 256]) {
    let shift = (key.wrapping_mul(0x5391_313d).wrapping_add(0x22fc_2945) >> 0x18) as usize;
    let mut a = [0u8; 256];
    let mut b = [0u8; 256];
    for i in 0..256usize {
        let v = source[(i + shift) & 0xff];
        a[i] = v;
        b[i] = v;
    }
    (a, b)
}

/// テーブル初期化の入口: 既定キーで置換表を作り、初期化済みフラグを立てる。
pub fn init_permutation_once(initialized: &mut bool, key: u32, source: &[u8; 256]) -> ([u8; 256], [u8; 256]) {
    let tables = build_permutation_tables(key, source);
    *initialized = true;
    tables
}

/// シングルトン初期化: 2テーブルを共有表からコピーし、5つのベクトルを零にする。
pub fn init_singleton_tables(
    shared: &[u8; 256],
    table_a: &mut [u8; 256],
    table_b: &mut [u8; 256],
    vectors: &mut [Vec3; 5],
    log: &mut EventLog,
) {
    log.push("register_instance");
    for i in 0..256 {
        table_a[i] = shared[i];
        table_b[i] = shared[i];
    }
    for v in vectors.iter_mut() {
        *v = Vec3::default();
    }
}

/// テクスチャ所有者からの効果初期化: 基底設定 (2)→テクスチャ数 4→
/// 未初期化なら対象生成→パラメータ2件を (3,6) で初期化し無効化して登録、の順。
pub fn init_effect_from_texture_owner(
    form_initialized: bool,
    tex0: i32,
    tex1: i32,
    log: &mut EventLog,
) -> [bool; 2] {
    log.push("setup_base_2");
    log.push("textures.set_size_4");
    if !form_initialized {
        log.push("create_targets_default_key");
        log.push("initialized_true");
    }
    let mut active = [true; 2];
    for (slot, tex) in [(0usize, tex0), (1usize, tex1)] {
        log.push("param.new");
        log.push("param.init_3_6");
        active[slot] = false;
        let _ = tex;
        log.push("params.set_at");
        log.push("set_effect_at");
    }
    active
}

/// 初期化保証: 未初期化なら置換表を作ってフラグを立て、常に true を返す。
pub fn ensure_initialized(initialized: &mut bool, key: u32, source: &[u8; 256]) -> bool {
    if !*initialized {
        let _ = build_permutation_tables(key, source);
        *initialized = true;
    }
    true
}

/// 符号なし短整数の比較: a < b なら -1、それ以外 (等しい場合も) 1。
pub fn compare_shorts(a: u16, b: u16) -> i32 {
    if a < b {
        -1
    } else {
        1
    }
}

/// イベント通知: ハンドラがあれば通知シーム→未完了なら完了シーム→
/// コード 0xfe/0x10b は UI 送信 (7,8,0)、0x230 は (2,8,0) を送る。
pub fn dispatch_event_notification(
    has_handler: bool,
    finish_pending: bool,
    event_code: u32,
    log: &mut EventLog,
) {
    if has_handler {
        log.push("handler.notify");
        if finish_pending {
            log.push("handler.finish");
        }
        if event_code == 0xfe || event_code == 0x10b {
            log.push("ui.dispatch_7_8_0");
        } else if event_code == 0x230 {
            log.push("ui.dispatch_2_8_0");
        }
    }
    log.push("reset_locals");
}

/// 一覧走査: 範囲 [min, max] に入り、かつ許可集合に含まれる値があれば真。
pub fn has_listed_item_in_range(values: &[u32], min: u32, max: u32) -> bool {
    const LISTED: [u32; 31] = [
        0x28a, 0x28d, 0x28e, 0x291, 0x292, 0x295, 0x296, 0x299, 0x2ac, 0x2af, 0x2b4, 0x2b5,
        0x2b0, 0x2b3, 0x2b8, 0x2bb, 0x29b, 0x29c, 0x29f, 0x2a0, 0x2a3, 0x2a4, 0x2a7, 0x2a8,
        0x2be, 0x2c1, 0x2c6, 0x2c7, 0x2c2, 0x2c5, 0x2ca,
    ];
    // 末尾の 0x2cd と 0x2bd はトレース終端で確認できる追加分。
    const EXTRA: [u32; 2] = [0x2cd, 0x2bd];
    for v in values {
        if *v <= max && *v >= min && (LISTED.contains(v) || EXTRA.contains(v)) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_compare() {
        let d = PassSettings::default();
        assert_eq!((d.pass_count, d.kind), (7, 0x16));
        assert_eq!(compare_shorts(1, 2), -1);
        assert_eq!(compare_shorts(2, 2), 1);
        assert_eq!(compare_shorts(3, 2), 1);
    }
    #[test]
    fn permutation() {
        let mut src = [0u8; 256];
        for (i, v) in src.iter_mut().enumerate() {
            *v = i as u8;
        }
        let (a, b) = build_permutation_tables(0, &src);
        assert_eq!(a, b);
        // key=0: shift = 0x22fc2945 >> 0x18 = 0x22 = 34
        assert_eq!(a[0], 34);
        assert_eq!(a[222], 0);
    }
    #[test]
    fn listed_range() {
        assert!(has_listed_item_in_range(&[0x100, 0x28a], 0, 0x300));
        assert!(!has_listed_item_in_range(&[0x28a], 0x300, 0x400));
        assert!(!has_listed_item_in_range(&[0x100], 0, 0x300));
        assert!(has_listed_item_in_range(&[0x2cd], 0, 0x300));
    }
    #[test]
    fn callbacks_and_refs() {
        let mut log = Vec::new();
        assert_eq!(call_all_callbacks(&[0; 74], &mut log), 74);
        let mut dst = [5, 0];
        let mut tail = 0;
        let mut log2 = Vec::new();
        copy_ref_slots([5, 7], &mut dst, 42, &mut tail, &mut log2);
        assert_eq!(dst, [5, 7]);
        assert_eq!(tail, 42);
        assert_eq!(log2, vec!["base.copy_assign", "new.inc_ref"]);
    }
    #[test]
    fn event_dispatch() {
        let mut log = Vec::new();
        dispatch_event_notification(true, true, 0xfe, &mut log);
        assert_eq!(log, vec!["handler.notify", "handler.finish", "ui.dispatch_7_8_0", "reset_locals"]);
        let mut log2 = Vec::new();
        dispatch_event_notification(false, true, 0xfe, &mut log2);
        assert_eq!(log2, vec!["reset_locals"]);
    }
}
