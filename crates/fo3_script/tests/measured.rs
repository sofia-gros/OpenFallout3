use fo3_script::measured_a::*;
use fo3_script::measured_b::*;

struct R { actor: bool, ok: bool }
impl RefSeam for R {
    fn is_actor(&self) -> bool { self.actor }
    fn valid(&self) -> bool { self.ok }
}

#[test]
fn t00513100() {
    let o = R { actor: true, ok: true };
    let mut r = 9.0;
    assert!(eval_00513100(Some(&o), 0b0101, &mut r)); assert_eq!(r, 1.0);
    assert!(eval_00513100(Some(&o), 0b1000, &mut r)); assert_eq!(r, 4.0);
    assert!(eval_00513100(Some(&o), 0b0010, &mut r)); assert_eq!(r, 2.0);
    let bad = R { actor: true, ok: false };
    assert!(eval_00513100(Some(&bad), 1, &mut r)); assert_eq!(r, 0.0);
    assert!(eval_00513100(Some(&o), 0b10000, &mut r)); assert_eq!(r, 0.0);
    assert!(eval_00513100(None, 1, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t005112a0_and_00512500() {
    let o = R { actor: true, ok: true };
    let mut r = 0.0; let mut log = Vec::new();
    assert!(eval_005112a0(Some(&o), true, false, &mut log, &mut r)); assert_eq!(r, 1.0);
    assert!(eval_005112a0(Some(&o), false, false, &mut log, &mut r)); assert_eq!(r, 0.0);
    assert!(eval_00512500(Some(&o), true, true, &mut log, &mut r)); assert_eq!(r, 1.0);
    assert_eq!(log.len(), 1);
    assert!(eval_00512500(None, true, false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t00513f50() {
    let mut r = 0.0; let mut log = Vec::new();
    let m = |s: f32| (s * 3.0) as f64;
    assert!(eval_00513f50(true, true, &m, 2.5, false, &mut log, &mut r)); assert_eq!(r, 7.5);
    assert!(eval_00513f50(false, true, &m, 2.5, false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t00514180() {
    let mut r = 0.0; let mut log = Vec::new();
    let f = |a: i32, c: f32| a as f64 + c as f64;
    assert!(eval_00514180(true, true, 2, &f, false, &mut log, &mut r));
    assert!((r - (2.0 + 3.1415927_f32 as f64)).abs() < 1e-12);
    assert!(eval_00514180(false, true, 2, &f, false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t00511a60() {
    let mut r = 0.0; let mut log = Vec::new();
    assert!(eval_00511a60(true, true, true, true, false, &mut log, &mut r)); assert_eq!(r, 1.0);
    assert!(eval_00511a60(true, true, false, true, false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t00511060() {
    let mut r = 0.0; let mut log = Vec::new();
    let run = |lvl: i32, r: &mut f64, log: &mut Vec<String>| eval_00511060(true, true, true, Some(lvl), false, log, r);
    assert!(run(18, &mut r, &mut log)); assert_eq!(r, 5.0);
    assert!(run(27, &mut r, &mut log)); assert_eq!(r, 24.0);
    assert!(run(13, &mut r, &mut log)); assert_eq!(r, 37.0);
    assert!(run(99, &mut r, &mut log)); assert_eq!(r, -1.0);
    assert!(eval_00511060(true, false, true, Some(1), false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t00510bf0() {
    let mut r = 0.0; let mut log = Vec::new();
    assert!(eval_00510bf0(true, true, 3, false, &mut log, &mut r)); assert_eq!(r, 3.0);
    assert!(eval_00510bf0(true, false, 3, false, &mut log, &mut r)); assert_eq!(r, 0.0);
    assert!(eval_00510bf0(false, true, 3, false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t005138d0() {
    let mut r = 0.0; let mut log = Vec::new();
    let a = |_: u32| 9.0; let b = |_: u32| 2.0;
    assert!(eval_005138d0(true, true, true, &a, &b, 7, false, &mut log, &mut r)); assert_eq!(r, 4.5);
    assert!(eval_005138d0(true, true, false, &a, &b, 7, false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t00511e00() {
    let mut r = 0.0; let mut log = Vec::new();
    let v = || 42.0;
    assert!(eval_00511e00(true, true, true, &v, false, &mut log, &mut r)); assert_eq!(r, 42.0);
    assert!(eval_00511e00(true, true, false, &v, false, &mut log, &mut r)); assert_eq!(r, 0.0);
    assert!(eval_00511e00(false, true, true, &v, false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t00510520() {
    let mut cache = FactionCache::default();
    let mut r = 0.0; let mut log = Vec::new();
    let inf = |_: usize| true;
    assert!(eval_00510520(&mut cache, 11, true, true, Some(8), 22, &inf, false, &mut log, &mut r));
    assert_eq!(r, 1.0);
    // cached path: seam that would return false must not change the result
    let notinf = |_: usize| false;
    assert!(eval_00510520(&mut cache, 11, true, true, Some(8), 22, &notinf, false, &mut log, &mut r));
    assert_eq!(r, 1.0);
    // v40 false: result 0, cache unchanged
    assert!(eval_00510520(&mut cache, 33, true, false, Some(8), 44, &inf, false, &mut log, &mut r));
    assert_eq!(r, 0.0);
    assert_eq!(cache.last_ref, 11);
}
#[test]
fn t00514030() {
    let mut r = 0.0; let mut log = Vec::new();
    let m = |_: f32| 2.5;
    assert!(eval_00514030(true, true, &m, false, &mut log, &mut r)); assert_eq!(r, 2.5);
    assert!(eval_00514030(true, false, &m, false, &mut log, &mut r)); assert_eq!(r, 0.0);
}
#[test]
fn t00514400() {
    let mut r = 0.0; let mut log = Vec::new();
    assert!(eval_00514400(6.25, false, &mut log, &mut r)); assert_eq!(r, 6.25);
}
