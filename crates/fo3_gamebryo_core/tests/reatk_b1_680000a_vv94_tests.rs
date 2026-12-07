//! VV-94 判別テスト: 0069b330 の閾値比較の倍精度化。
use fo3_gamebryo_core::reatk_b1_680000a::m07::*;

#[test]
fn vv94_timed_fraction_threshold_compare_uses_double() {
    // threshold = 1 - 2^-24: 倍精度の境界は 2 - 2^-24、f32 では 2.0 に丸まる。
    // value = 2.0 は倍精度でのみ「超えた」になり不活化する
    let mut s = Timed { start: 0.0, duration: 1.0, fraction: 0.0, active: true, next: 0.0 };
    timed_fraction(&mut s, 2.0, 0.99999994, 7);
    assert_eq!(s.fraction, 2.0);
    assert!(!s.active);
}
