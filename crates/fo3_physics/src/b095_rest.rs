//! 残りの行: Apply 変種、保留フラッシュの窓処理、切り捨てられた台帳トレースの部分着地。
//! 切り捨て行はトレースに残る部分のみを実装し、残りは行別表で partial と明記する。
use crate::b095_common::*;

/// VA 008c9080: 対象を float 補間オブジェクトへ変換し、provider の index 値を push seam へ。
pub fn f_008c9080(cast_ok: bool, provider_value: f32, push: &mut dyn FnMut(f32)) {
    if cast_ok {
        push(provider_value);
    }
}

/// VA 008d11c0: 現在値 (GetValue seam) を float 補間オブジェクトへ push する。
pub fn f_008d11c0(cast_ok: bool, current_value: f32, push: &mut dyn FnMut(f32)) {
    if cast_ok {
        push(current_value);
    }
}

/// VA 008c9c20: 対象を変換し、ストリームの 16 バイトレコードを push seam へ。
pub fn f_008c9c20(cast_ok: bool, record: [u8; 16], push: &mut dyn FnMut([u8; 16])) {
    if cast_ok {
        push(record);
    }
}

/// VA 008d18b0: 対象を位置オブジェクトへ変換し、現在点 (GetPoint seam) を書く。
pub fn f_008d18b0(cast_ok: bool, point: V4, write: &mut dyn FnMut(V4)) {
    if cast_ok {
        write(point);
    }
}

/// VA 008d1350: RTTI フィルタを通った対象へ、vtable スロット経由の現在値を push する。
pub fn f_008d1350(wanted: bool, current_value: f32, push: &mut dyn FnMut(f32)) {
    if wanted {
        push(current_value);
    }
}

/// 保留フラッシュの窓計算（VA 008d4540 / 008d8af0 / 008d91e0 共通形）:
/// count を 3000 で上限し、window との小さい方を件数、count - 件数を開始位置とする。
pub fn flush_window(count: usize, window: usize) -> (usize, usize) {
    let capped = if count >= 3000 { 3000 } else { count };
    let n = if capped < window { capped } else { window };
    (capped - n, n)
}

/// VA 008d4540 の前段判定: 処理済みフラグがあり force でなければ即終了。
pub fn f_008d4540_skip(done_flag: bool, force: bool) -> bool {
    done_flag && !force
}

/// VA 008d4180 / 008d8370 の保留リスト上限: 3000 以上は 3000。
pub fn pending_cap(count: usize) -> usize {
    if count >= 3000 { 3000 } else { count }
}

/// VA 008dc360 のクランプ部: 距離が limit_coef * limit より大きければクランプする。
/// limit は enabled で切り替わる seam 値、limit_coef は原典定数 seam。
pub fn f_008dc360_clamp(distance: f32, enabled: bool, limit_on: f32, limit_off: f32, coef: f64) -> (f32, bool) {
    let limit = if enabled { limit_on } else { limit_off };
    let cap = (limit as f64 * coef) as f32;
    if distance > cap {
        return (cap, true);
    }
    (distance, false)
}

/// VA 008d5820 のフラグ部: 訪問数 0 なら property フラグ 0x100 を立て、そうでなければ落とす。
/// 状態フラグ bit0 から node フラグ 4 を、立てば追加で 8 も立てる。
pub fn f_008d5820_flags(property_flags: u32, visit_count: u32, state_flag0: bool, node_flags: u32, state_flag18: bool, ids_differ: bool) -> (u32, u32) {
    let mut prop = property_flags;
    if visit_count == 0 {
        prop |= 0x100;
    } else {
        prop &= !0x100;
    }
    let mut node = node_flags;
    if state_flag0 {
        node |= 4;
    } else {
        node &= !4;
    }
    if state_flag0 {
        node |= 8;
    }
    if ids_differ {
        if state_flag18 {
            node |= 0x40;
        } else {
            node &= !0x40;
        }
    }
    (prop, node)
}

/// VA 008d5820 の末尾: 状態フラグ bit0 を落とし、訪問数を増やす。
pub fn f_008d5820_tail(state_flags: u32, visit_count: u32) -> (u32, u32) {
    (state_flags & !1, visit_count + 1)
}

/// VA 008df210 のフィルタ値: (group << 16) | 0x27。
pub fn f_008df210_filter(group: u32) -> u32 {
    (group << 16) | 0x27
}

/// VA 008df210 の直接ヒット分率: (from_z - p_z) / (from_z - to_z)。
pub fn f_008df210_fraction(from_z: f32, p_z: f32, to_z: f32) -> f32 {
    (from_z - p_z) / (from_z - to_z)
}

/// VA 008df210 のミス時キャッシュ値: 分率は -1.0。
pub const MISS_FRACTION: f32 = -1.0;

/// VA 008dd450 の誤差フィードバック部（トレース末尾）:
/// bias は downcast なら 1、そうでなければ seam 定数。error = bias*min + (1-bias)*max。
/// ease_out でなければ vert_error += error * gain_seam。最後に [low_seam, 5.0] へクランプ。
pub fn f_008dd450_error(vert_error: f32, err0: f32, err1: f32, downcast: bool, bias_const: f32, gain_const: f32, low_const: f32, ease_out: bool) -> f32 {
    let bias = if downcast { 1.0 } else { bias_const };
    let min_error = if err0 < err1 { err0 } else { err1 };
    let max_error = if err0 > err1 { err0 } else { err1 };
    let mut v = vert_error;
    if !ease_out {
        let error = bias * min_error + (1.0 - bias) * max_error;
        let gain = error * gain_const;
        v = v + gain;
    }
    let lo = if v < low_const { low_const } else { v };
    if lo > 5.0 { 5.0 } else { lo }
}

/// VA 008dfb90 の末尾クランプ部: 距離が上限 seam を超えたら target を上限距離へ引き戻す。
pub fn f_008dfb90_clamp(target: V4, position: V4, max_dist: f32) -> V4 {
    let mut diff = V4::new(target.x - position.x, target.y - position.y, target.z - position.z, target.w - position.w);
    let distance = diff.length_squared3().sqrt();
    let inv = if distance != 0.0 { 1.0 / distance } else { 0.0 };
    // トレースの lengthInverse3 は長さ 3 成分版として扱う（行別表に注記）
    diff.x *= inv;
    diff.y *= inv;
    diff.z *= inv;
    diff.w *= inv;
    if distance > max_dist {
        diff.x *= max_dist;
        diff.y *= max_dist;
        diff.z *= max_dist;
        diff.w *= max_dist;
        return V4::new(diff.x + position.x, diff.y + position.y, diff.z + position.z, diff.w + position.w);
    }
    target
}

/// VA 008d6d50 の分岐部: ヒットリスト経路では fraction リセットはなく、
/// collector 経路では fraction を 1.0 に戻す。戻り値: 経路ラベル。
pub fn f_008d6d50_route(has_hits: bool, has_collector: bool) -> &'static str {
    if has_hits {
        "hits"
    } else if has_collector {
        "collector"
    } else {
        "direct"
    }
}

/// VA 008d7020 のフラグ部: (flags & ~0x10) | 6。
pub fn f_008d7020_flags(flags: u32) -> u32 {
    (flags & !0x10) | 6
}

/// VA 008d5510 の後段: 現在 world があれば dispatcher フック seam、listener があれば接続 seam。
pub fn f_008d5510_hooks(has_current: bool, has_listener: bool, log: &mut Vec<&'static str>) {
    if has_current {
        log.push("dispatcher_hook");
    }
    if has_listener && has_current {
        log.push("listener_attach");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apply_variants() {
        let mut got = vec![];
        f_008c9080(true, 2.5, &mut |v| got.push(v));
        f_008c9080(false, 9.0, &mut |v| got.push(v));
        assert_eq!(got, vec![2.5]);
        let mut pts = vec![];
        f_008d18b0(true, V4::new(1.0, 2.0, 3.0, 0.0), &mut |p| pts.push(p));
        assert_eq!(pts.len(), 1);
    }
    #[test]
    fn window_math() {
        assert_eq!(flush_window(5000, 100), (2900, 100));
        assert_eq!(flush_window(50, 100), (0, 50));
        assert_eq!(pending_cap(5000), 3000);
        assert_eq!(pending_cap(12), 12);
        assert!(f_008d4540_skip(true, false));
        assert!(!f_008d4540_skip(true, true));
    }
    #[test]
    fn constraint_clamp() {
        let (d, c) = f_008dc360_clamp(10.0, true, 2.0, 1.0, 3.0);
        assert_eq!(d, 6.0);
        assert!(c);
        let (d2, c2) = f_008dc360_clamp(1.0, false, 2.0, 1.0, 3.0);
        assert_eq!(d2, 1.0);
        assert!(!c2);
    }
    #[test]
    fn node_flags() {
        let (p, n) = f_008d5820_flags(0, 0, true, 0, true, true);
        assert_eq!(p, 0x100);
        assert_eq!(n, 4 | 8 | 0x40);
        let (p2, n2) = f_008d5820_flags(0x100, 3, false, 0xff, false, false);
        assert_eq!(p2, 0);
        assert_eq!(n2, 0xff & !4);
        assert_eq!(f_008d5820_tail(0b101, 4), (0b100, 5));
    }
    #[test]
    fn ik_bits() {
        assert_eq!(f_008df210_filter(3), 0x30027);
        assert_eq!(f_008df210_fraction(10.0, 4.0, 0.0), 0.6);
        let v = f_008dd450_error(1.0, 2.0, 4.0, true, 0.0, 0.5, 0.0, false);
        assert_eq!(v, 2.0);
        let v2 = f_008dd450_error(10.0, 0.0, 0.0, true, 0.0, 0.5, 0.0, false);
        assert_eq!(v2, 5.0);
    }
    #[test]
    fn lookat_clamp() {
        let t = f_008dfb90_clamp(V4::new(10.0, 0.0, 0.0, 0.0), ZERO4, 5.0);
        assert_eq!(t, V4::new(5.0, 0.0, 0.0, 0.0));
        let t2 = f_008dfb90_clamp(V4::new(1.0, 0.0, 0.0, 0.0), ZERO4, 5.0);
        assert_eq!(t2, V4::new(1.0, 0.0, 0.0, 0.0));
        assert_eq!(f_008d6d50_route(true, true), "hits");
        assert_eq!(f_008d6d50_route(false, true), "collector");
        assert_eq!(f_008d6d50_route(false, false), "direct");
        assert_eq!(f_008d7020_flags(0x10), 6);
    }
}

/// 保留アイテム（VA 008d4180 / 008d8370 のフラッシュ対象）。
pub struct PendingItem {
    pub has_body: bool,
    pub body_flags: u32,
    pub shape_valid: bool,
    pub lin: V4,
    pub ang: V4,
    pub released: bool,
    pub processed: bool,
}

/// VA 008d4180 / 008d8370 共通の保留フラッシュ中核:
/// 一括登録 seam の後、各要素について body があればフラグ 0x10 を落とし、なければ ProcessTarget seam。
/// 形状の伝播は全体で一度だけ。速度が零に近くなければ wake seam。最後に各要素を解放する。
pub fn pending_flush_core(items: &mut [PendingItem], log: &mut Vec<&'static str>) {
    log.push("batch_register");
    let mut shape_updated = false;
    for it in items.iter_mut() {
        if it.has_body {
            it.body_flags &= !0x10;
        } else {
            it.processed = true;
            log.push("process_target");
        }
        if !shape_updated && it.shape_valid {
            log.push("propagate_shape");
            shape_updated = true;
        }
        if !near_zero_0001(&it.lin) || !near_zero_0001(&it.ang) {
            if it.has_body {
                log.push("wake");
            }
        }
        it.released = true;
    }
}

/// VA 008d8a30: ワールドへのアイテム追加。
/// deferred (unk20 > 0) なら 200 上限フラッシュ後にキューへ入れ、item のカウンタを進める。
/// そうでなければゲート条件を満たすときだけ world 挿入 seam を呼ぶ。
pub struct ItemAddState {
    pub deferred: i32,
    pub queued_count: usize,
    pub flush_calls: u32,
    pub direct_inserts: u32,
}
pub fn f_008d8a30(st: &mut ItemAddState, has_world: bool, item: Option<&mut (bool, u16, bool, Option<bool>, Option<bool>)>) -> bool {
    if !has_world {
        return false;
    }
    if st.deferred > 0 {
        if st.queued_count >= 200 {
            st.flush_calls += 1;
        }
        if let Some(it) = item {
            if it.0 {
                it.1 += 1;
            }
        }
        st.queued_count += 1;
        return true;
    }
    if let Some(it) = item {
        let gate = !it.2 && it.3.unwrap_or(true) && it.4.unwrap_or(true);
        if gate {
            st.direct_inserts += 1;
            return true;
        }
    }
    false
}

/// VA 008d91e0 の分岐部: a == 0 で保留があれば基本フラッシュ、という末尾分岐の判定。
pub fn f_008d91e0_fallback(count: usize, a: i8) -> bool {
    count > 0 && a == 0
}

/// VA 008d4180: 保留エンティティのフラッシュ（上限 3000、マネージャがある場合のみ）。
pub fn f_008d4180(count: &mut usize, has_mgr: bool, items: &mut [PendingItem], log: &mut Vec<&'static str>) {
    if *count == 0 {
        return;
    }
    let capped = pending_cap(*count);
    if !has_mgr {
        return;
    }
    let n = capped.min(items.len());
    pending_flush_core(&mut items[..n], log);
    *count = 0;
}

/// VA 008d8370（部分着地）: 台帳トレースは末尾のみ転写されている。
/// 保留フラッシュ部は 008d4180 と同形、続けて 3 キューのフラッシュ seam、
/// phantom フラグ 0x10 を立てて retain しキューへ入れる経路を実装する。
/// 即時経路は phantom ゲート (m_14 & 0x30) の下でマネージャ seam へ。
pub fn f_008d8370(deferred: bool, phantom_flags: u32, items: &mut [PendingItem], log: &mut Vec<&'static str>) -> &'static str {
    if deferred {
        pending_flush_core(items, log);
        log.push("flush_queues_3");
        log.push("phantom_mark_0x10");
        log.push("retain_and_queue");
        "deferred"
    } else {
        if phantom_flags & 0x30 != 0 {
            return "rejected";
        }
        log.push("mgr_forward");
        "immediate"
    }
}

/// VA 008d8af0（部分着地）: 台帳トレースは末尾のみ転写されている。
/// 窓フラッシュ (上限 3000 / window) 後の分岐: deferred ならキューへ (カウンタ前進)、
/// そうでなければ直接挿入 seam と参照取り込みを行う。
pub fn f_008d8af0(count: usize, window: usize, deferred: bool, log: &mut Vec<&'static str>) -> (usize, &'static str) {
    let (start, n) = flush_window(count, window);
    log.push("window_flush");
    log.push("flush_queues_3");
    if deferred {
        log.push("queue_input");
        (start + n, "queued")
    } else {
        log.push("direct_insert");
        log.push("ref_capture");
        (start, "direct")
    }
}

/// VA 008d95f0（部分着地）: 世界ステップ駆動。台帳トレースは末尾のみ転写されている。
/// ステップ数・係数の計算は timestep モジュールの step_count_mode_a / step_factor_mode_b を使い、
/// ここでは反復回数だけを seam で実行する形に留める。
pub fn f_008d95f0(iterations: u32, step_once: &mut dyn FnMut()) -> bool {
    if iterations == 0 {
        return false;
    }
    let mut n = iterations;
    while n != 0 {
        n -= 1;
        step_once();
    }
    true
}
