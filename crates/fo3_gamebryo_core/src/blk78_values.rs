//! B130 下書き: 0x780000 ステージングブロックの小さな値・アクセサ本体群。同定できない全局・呼び先はシーム（引数・クロージャ）として分離する。
//! Seams: unidentified globals/callees are passed in as parameters/closures.

/// 0079e6f0: 原典トレース準拠の本体
pub fn is_zero_79e6f0(v: i32) -> bool { v == 0 }

/// 00798330: 原典トレース準拠の本体
pub fn f4_nonzero_798330(f4: f32) -> i32 { (f4 != 0.0) as i32 }

/// 0079df90: 原典トレース準拠の本体
pub fn f_zero_79df90(f: f32) -> i32 { if f == 0.0 { 1 } else { 0 } }

/// 0079e420: 原典トレース準拠の本体
pub fn pred_79e420(a: bool, b: bool) -> bool { !b && a }

/// 007983f0: 原典トレース準拠の本体
pub fn copy_v4_7983f0(p: &[f32; 4]) -> [f32; 4] { *p }

/// 00799590 (HELD, trivial setter drafted): *p = c
pub fn set_byte_799590(p: &mut i8, c: i8) { *p = c; }
/// 007995a0 (HELD, trivial getter drafted): RET *p
pub fn get_byte_7995a0(p: i8) -> i8 { p }
/// 007995b0 (HELD, trivial getter drafted): RET p->v
pub fn get_int_7995b0(v: i32) -> i32 { v }
/// 00798580 (HELD, trivial getter drafted): RET p->v
pub fn get_byte_798580(v: i8) -> i8 { v }
/// 00799400 (HELD, trivial drafted): flags[index] = 0
pub fn clear_flag_799400(flags: &mut [u8], index: usize) { flags[index] = 0; }
/// 007961c0 (HELD, trivial drafted): RET true
pub fn always_true_7961c0(_a: u32, _b: u32) -> bool { true }

/// 007988d0: 原典トレース準拠の本体
pub fn set_pv_7988d0(v: &mut i32, x: i32) { *v = x; }
/// 00799610: 原典トレース準拠の本体
pub fn set_pv_799610(v: &mut i8, c: i8) { *v = c; }
/// 00797920: 原典トレース準拠の本体
pub fn zero_nested_797920(b: &mut i32) { *b = 0; }

/// 原典トレース準拠（詳細は台帳トレース参照）
#[derive(Clone, Copy, Default)]
pub struct Rec20 { pub f0: i32, pub f4: i32, pub f8: i32, pub fc: i32, pub f10: i32 }
/// 0079fc60: 原典トレース準拠の本体
pub fn rec_get_79fc60(items: &[Rec20], i: usize) -> i32 { items[i].f4 }
/// 0079fc80: 原典トレース準拠の本体
pub fn rec_set_79fc80(items: &mut [Rec20], i: usize, v: i32) { items[i].f4 = v; }
/// 0079fca0: 原典トレース準拠の本体
pub fn rec_zero_all_79fca0(items: &mut [Rec20], count: i32) {
    let mut n = count;
    if n <= 0 { return; }
    let mut idx = 0usize;
    loop {
        items[idx].f4 = 0;
        idx += 1;
        n -= 1;
        if n == 0 { break; }
    }
}

/// 0078b910: 原典トレース準拠の本体
pub fn table_lookup_78b910(table: &[i32], x: u32) -> i32 {
    if x <= 0x2f { table[x as usize] } else { -1 }
}

/// 原典トレース準拠（詳細は台帳トレース参照）
pub fn elapsed_lt_798410(now: f32, t: f32, thr: f32) -> i32 { ((now - t) < thr) as i32 }
pub fn elapsed_ge_798440(now: f32, t: f32, thr: f32) -> i32 { ((now - t) >= thr) as i32 }
/// 00798350: 原典トレース準拠の本体
pub fn clamped_elapsed_798350(now: f32, m0: f32) -> f32 {
    let t = now - m0;
    if t > 1000.0 { 1000.0 } else { t }
}
/// 0079df70: 原典トレース準拠の本体
pub fn remaining_79df70(now: f32, f10: f32, f18: f32) -> f32 { f18 - (now - f10) }
/// 00799540: 原典トレース準拠の本体
pub fn elapsed_not_lt_799540(now: f32, sub: f32, thr: f32) -> bool { !((now - sub) < thr) }

/// 0079e440 time slot: unk44==0 -> true; unk40!=id -> true; age=now-unk44; age>t -> true; else false
pub fn timeslot_expired_79e440(now: f32, unk40: i32, unk44: f32, id: i32, t: f32) -> bool {
    if unk44 == 0.0 { return true; }
    if unk40 != id { return true; }
    let age = now - unk44;
    if age > t { return true; }
    false
}

/// 0078bd20 global clock state, passed as &mut seam.
pub fn set_clock_78bd20(clock: &mut f32, time: f32) {
    *clock = time;
    if *clock > 100000.0 { *clock = 0.0; }
    if clock.is_nan() || !clock.is_finite() { *clock = 0.0; }
}

/// 0078b9a0: 原典トレース準拠の本体
pub fn clamp_ranges_78b9a0(cur: &mut [f32; 4], lower: &[f32; 4], upper: &[f32; 4]) {
    for i in 0..4 {
        if cur[i] < lower[i] || cur[i] >= upper[i] { cur[i] = lower[i]; }
    }
}

/// 00784160: 原典トレース準拠の本体
pub fn flag_update_784160(flag: u8, first: u8, second: u8, mut apply: impl FnMut(u8)) {
    let v = if first != 0 { flag | second } else { flag & !second };
    apply(v);
}

/// 0078bfc0: 原典トレース準拠の本体
pub fn cmp_dist_78bfc0(d1: f32, d2: f32) -> i32 {
    if d1 < d2 { -1 } else if d1 > d2 { 1 } else { 0 }
}

/// 0079be90: 原典トレース準拠の本体
/// 原典トレース準拠（詳細は台帳トレース参照）
pub fn scaled_ceil_79be90(scale: f32, k: f32, value: f32) -> u8 {
    let mut x = scale * k;
    if x < value { return 1; }
    x /= value;
    let whole = (x as i32) as f32;
    let r = if !(whole - x >= 0.0) { whole + 1.0 } else { whole };
    r as i32 as u8
}

/// 0079e510: 原典トレース準拠の本体
pub fn time_outputs_79e510(now: f32, inp: [f32; 3], thr_b: f32) -> [f32; 3] {
    let d0 = now - inp[0];
    let o0 = (70.0 - d0) + thr_b;
    let d1 = now - inp[1];
    let o1 = 30.0 - d1;
    let d2 = now - inp[2];
    let o2 = 70.0 - d2;
    [o0, o1, o2]
}

/// Controller value seams shared by the 00795/00796 family.
pub trait ValueSeams {
    fn val_795920(&self, idx: u32) -> f32;
    fn val_796060(&self, idx: u32) -> f32;
}
/// 00796060 body itself: v = data.values[index]; v==0 -> seam_inf; else data.total - v
pub fn remaining_796060(values: &[f32], total: f32, index: usize, seam_inf: f32) -> f32 {
    let v = values[index];
    if v == 0.0 { seam_inf } else { total - v }
}
/// 007970a0: 原典トレース準拠の本体
pub fn combo_7970a0(s: &impl ValueSeams, v: u32) -> f32 { s.val_795920(v) + s.val_796060(3) }
/// 00796bc0: 原典トレース準拠の本体
pub fn combo_796bc0(s: &impl ValueSeams, v: u32) -> f32 { s.val_795920(v) + s.val_796060(5) }
/// 00796a60: 原典トレース準拠の本体
pub fn combo_796a60(s: &impl ValueSeams, v: u32) -> f32 { s.val_795920(v) + s.val_796060(2) }
/// 007966f0: 原典トレース準拠の本体
pub fn combo_7966f0(s: &impl ValueSeams, v: u32) -> f32 { (s.val_796060(1) as f64 + s.val_795920(v) as f64) as f32 }
/// 00796970: 原典トレース準拠の本体
pub fn combo_796970(s: &impl ValueSeams, v: u32) -> f32 { (s.val_796060(0) as f64 + s.val_795920(v) as f64) as f32 }
/// 00797170: 原典トレース準拠の本体
pub fn combo_797170(s: &impl ValueSeams, vals: &[f32], i: usize) -> f32 {
    let b = s.val_795920(i as u32);
    vals[i] + b
}
/// 00796eb0: 原典トレース準拠の本体
pub fn combo_796eb0(s: &impl ValueSeams, v: u32, seam_dbl: f64, seam_flt: f32) -> f32 {
    let x = s.val_796060(3) as f32;
    if (x as f64) >= seam_dbl { return seam_flt; }
    s.val_795920(v) + x
}
/// 00797440: 原典トレース準拠の本体
pub fn cond_797440(s: &impl ValueSeams, b: u32, seam_e: f32) -> f32 {
    if (s.val_796060(3) as f64) >= 3.4028234663852886e38 { seam_e } else { s.val_795920(b) }
}
/// 00797340 (double): if 796060(owner,0) >= same -> seam_e; else 795920(owner,value)
pub fn cond_797340(s: &impl ValueSeams, v: u32, seam_e: f64) -> f64 {
    if (s.val_796060(0) as f64) >= 3.4028234663852886e38 { seam_e } else { s.val_795920(v) as f64 }
}
/// 00797300: 原典トレース準拠の本体
pub fn cond_797300(s: &impl ValueSeams, v: u32, seam_dbl: f64, seam_flt: f32) -> f64 {
    if (s.val_796060(1) as f64) >= seam_dbl { seam_flt as f64 } else { s.val_795920(v) as f64 }
}

/// 原典トレース準拠（詳細は台帳トレース参照）
pub struct StateSlot { pub state: i32 }
pub fn any_state_7989c0(first: Option<&StateSlot>, second: Option<&StateSlot>) -> bool {
    if let Some(f) = first { if f.state == 1 { return true; } }
    if let Some(s) = second { if s.state == 1 { return true; } }
    false
}
pub fn any_state_7989f0(first: Option<&StateSlot>, second: Option<&StateSlot>) -> bool {
    if let Some(f) = first { if f.state == 2 { return true; } }
    if let Some(s) = second { if s.state == 2 { return true; } }
    if first.is_none() && second.is_none() { return true; }
    false
}
/// 00799390: 原典トレース準拠の本体
pub fn cmp_fields_799390(a0: i32, unk84: i32, unk88: i32) -> i32 {
    if a0 == unk84 { return 1; }
    (a0 != unk88) as i32
}
/// 007992d0: 原典トレース準拠の本体
pub fn inner_nonempty_7992d0(inner: Option<i32>) -> bool {
    match inner { Some(c) => c > 0, None => false }
}
/// 00799ef0: 原典トレース準拠の本体
pub fn has_entry_799ef0(mut lookup: impl FnMut(i32) -> bool) -> i8 { lookup(5) as i8 }
/// 0079aa90: 原典トレース準拠の本体
pub fn entry_or_fallback_79aa90(lookup_val: Option<i32>, mut fallback: impl FnMut() -> i32) -> i32 {
    match lookup_val { Some(v) => v, None => fallback() }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct S;
    impl ValueSeams for S {
        fn val_795920(&self, idx: u32) -> f32 { idx as f32 * 10.0 }
        fn val_796060(&self, idx: u32) -> f32 { idx as f32 + 0.5 }
    }
    #[test]
    fn basics() {
        assert!(is_zero_79e6f0(0) && !is_zero_79e6f0(3));
        assert_eq!(f4_nonzero_798330(0.0), 0); assert_eq!(f4_nonzero_798330(-1.5), 1);
        assert_eq!(f_zero_79df90(0.0), 1); assert_eq!(f_zero_79df90(0.5), 0);
        assert!(pred_79e420(true, false)); assert!(!pred_79e420(true, true)); assert!(!pred_79e420(false, false));
        assert_eq!(table_lookup_78b910(&[7; 64], 0x2f), 7); assert_eq!(table_lookup_78b910(&[7; 64], 0x30), -1);
        assert_eq!(remaining_796060(&[0.0, 4.0], 10.0, 0, 999.0), 999.0);
        assert_eq!(remaining_796060(&[0.0, 4.0], 10.0, 1, 999.0), 6.0);
        assert_eq!(clamped_elapsed_798350(2000.0, 500.0), 1000.0);
        assert_eq!(clamped_elapsed_798350(750.0, 500.0), 250.0);
        assert_eq!(clamped_elapsed_798350(1500.0, 500.0), 1000.0);
        assert_eq!(remaining_79df70(100.0, 10.0, 50.0), -40.0);
        assert!(!elapsed_not_lt_799540(10.0, 0.0, 20.0)); assert!(elapsed_not_lt_799540(10.0, 0.0, 10.0));
        assert!(timeslot_expired_79e440(0.0, 1, 0.0, 2, 0.0));
        assert!(timeslot_expired_79e440(0.0, 1, 5.0, 2, 0.0));
        assert!(!timeslot_expired_79e440(10.0, 1, 5.0, 1, 5.0));
        assert!(timeslot_expired_79e440(11.0, 1, 5.0, 1, 5.0));
    }
    #[test]
    fn clock_and_ranges() {
        let mut c = 0.0; set_clock_78bd20(&mut c, 5.0); assert_eq!(c, 5.0);
        set_clock_78bd20(&mut c, 200000.0); assert_eq!(c, 0.0);
        set_clock_78bd20(&mut c, f32::NAN); assert_eq!(c, 0.0);
        set_clock_78bd20(&mut c, f32::INFINITY); assert_eq!(c, 0.0);
        let mut cur = [0.0, 5.0, 10.0, 3.0];
        clamp_ranges_78b9a0(&mut cur, &[1.0; 4], &[10.0; 4]);
        assert_eq!(cur, [1.0, 5.0, 1.0, 3.0]);
    }
    #[test]
    fn misc_values() {
        let mut got = 0u8; flag_update_784160(0b1010, 1, 0b0101, |v| got = v); assert_eq!(got, 0b1111);
        flag_update_784160(0b1010, 0, 0b0101, |v| got = v); assert_eq!(got, 0b1010);
        assert_eq!(cmp_dist_78bfc0(1.0, 2.0), -1); assert_eq!(cmp_dist_78bfc0(2.0, 1.0), 1); assert_eq!(cmp_dist_78bfc0(1.0, 1.0), 0);
        assert_eq!(scaled_ceil_79be90(1.0, 2.0, 5.0), 1);
        assert_eq!(scaled_ceil_79be90(3.0, 2.0, 4.0), 2);
        assert_eq!(scaled_ceil_79be90(4.0, 2.0, 4.0), 2);
        let o = time_outputs_79e510(100.0, [90.0, 80.0, 70.0], 7.0);
        assert_eq!(o, [67.0, 10.0, 40.0]);
        assert_eq!(combo_7970a0(&S, 2), 23.5);
        assert_eq!(combo_796bc0(&S, 2), 25.5);
        assert_eq!(combo_796a60(&S, 2), 22.5);
        assert_eq!(combo_797170(&S, &[100.0], 0), 100.0);
        assert!(any_state_7989c0(Some(&StateSlot { state: 1 }), None));
        assert!(!any_state_7989c0(Some(&StateSlot { state: 0 }), None));
        assert!(any_state_7989f0(None, None));
        assert!(!any_state_7989f0(Some(&StateSlot { state: 1 }), None));
        assert_eq!(cmp_fields_799390(5, 5, 9), 1); assert_eq!(cmp_fields_799390(9, 5, 9), 0); assert_eq!(cmp_fields_799390(7, 5, 9), 1);
        assert!(inner_nonempty_7992d0(Some(2))); assert!(!inner_nonempty_7992d0(None)); assert!(!inner_nonempty_7992d0(Some(0)));
        assert_eq!(entry_or_fallback_79aa90(Some(42), || 9), 42);
        assert_eq!(entry_or_fallback_79aa90(None, || 9), 9);
        let mut items = vec![Rec20 { f4: 3, ..Default::default() }; 3];
        rec_zero_all_79fca0(&mut items, 3); assert!(items.iter().all(|r| r.f4 == 0));
        rec_zero_all_79fca0(&mut items, 0);
    }
}
