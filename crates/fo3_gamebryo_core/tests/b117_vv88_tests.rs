// VV-88: type-trace fixes for 007fb080 / 007fb0d0.
//
// Canon evaluates the final multiply/divide in double precision
// (unsuffixed `0.5` / `2.0` literals) and narrows to float on return;
// the draft originally evaluated them in f32. Because the factor is a
// power of two, the two forms are value-identical on every input
// (proved by the sweep tests below), so no value test can discriminate
// old vs new. These tests therefore:
//   * pin the fixed functions against an independently written f64
//     reference (catches transcription / operand-order mistakes), and
//   * document, as a checked fact, that the old f32 form is
//     value-indistinguishable -- the fix rests on trace (operation
//     type) fidelity, not on values.
use fo3_gamebryo_core::b117::m3_mid::centering_offset_7fb0d0;
use fo3_gamebryo_core::b117::m4_mid::centred_7fb080;
use std::cell::Cell;

fn same_f32(x: f32, y: f32) -> bool {
    x == y || (x.is_nan() && y.is_nan())
}

/// Deterministic xorshift32 for reproducible bit-pattern sweeps.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

const EDGE: &[f32] = &[
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    3.4028235e38,          // f32::MAX-ish
    -3.4028235e38,
    1.17549435e-38,        // smallest normal
    1.4e-45,               // smallest subnormal
    7.0e-46,               // rounds to 0 / subnormal boundary area
    6.0e-39,               // subnormal
    f32::INFINITY,
    f32::NEG_INFINITY,
    f32::NAN,
    123456.789,
    -987.654,
];

#[test]
fn vv88_007fb080_flag_returns_zero_and_skips_seam() {
    let calls = Cell::new(0);
    let mut seam = || {
        calls.set(calls.get() + 1);
        42.0f32
    };
    assert_eq!(centred_7fb080(2.0, 3, true, &mut seam), 0.0);
    assert_eq!(calls.get(), 0);
}

#[test]
fn vv88_007fb080_matches_f64_reference() {
    for &v in EDGE {
        for &a in EDGE {
            for b in [0u32, 1, 2, 3, 7, 1000, u32::MAX] {
                let mut seam = || v;
                let got = centred_7fb080(a, b, false, &mut seam);
                let reference = ((v - b as f32 * a) as f64 * 0.5) as f32;
                assert!(
                    same_f32(got, reference),
                    "v={v:e} a={a:e} b={b}: got {got:e}, reference {reference:e}"
                );
            }
        }
    }
}

#[test]
fn vv88_007fb080_old_f32_form_value_indistinguishable() {
    // Checked fact: the pre-fix f32 form and the fixed f64 form agree on
    // every sampled input, including subnormal/inf/NaN bit patterns.
    let mut rng = Rng(0x9e37_79b9);
    for i in 0..200_000u32 {
        let v = f32::from_bits(rng.next());
        let a = f32::from_bits(rng.next());
        let b = (rng.next() % 1024) as u32;
        let mut seam = || v;
        let new_form = centred_7fb080(a, b, false, &mut seam);
        let old_form = (v - b as f32 * a) * 0.5f32;
        assert!(
            same_f32(new_form, old_form),
            "iter {i}: v={v:e} a={a:e} b={b}: new {new_form:e}, old {old_form:e}"
        );
    }
}

#[test]
fn vv88_007fb0d0_disabled_returns_zero_and_skips_seam() {
    let calls = Cell::new(0);
    let mut seam = || {
        calls.set(calls.get() + 1);
        42.0f32
    };
    assert_eq!(centering_offset_7fb0d0(2.0, 3, false, &mut seam), 0.0);
    assert_eq!(calls.get(), 0);
}

#[test]
fn vv88_007fb0d0_matches_f64_reference() {
    for &c in EDGE {
        for &value in EDGE {
            for count in [0u32, 1, 2, 3, 7, 1000, u32::MAX] {
                let mut seam = || c;
                let got = centering_offset_7fb0d0(value, count, true, &mut seam);
                let reference = ((c - count as f32 * value) as f64 / 2.0) as f32;
                assert!(
                    same_f32(got, reference),
                    "centre={c:e} value={value:e} count={count}: got {got:e}, reference {reference:e}"
                );
            }
        }
    }
}

#[test]
fn vv88_007fb0d0_old_f32_form_value_indistinguishable() {
    let mut rng = Rng(0x85eb_ca6b);
    for i in 0..200_000u32 {
        let c = f32::from_bits(rng.next());
        let value = f32::from_bits(rng.next());
        let count = (rng.next() % 1024) as u32;
        let mut seam = || c;
        let new_form = centering_offset_7fb0d0(value, count, true, &mut seam);
        let old_form = (c - count as f32 * value) / 2.0f32;
        assert!(
            same_f32(new_form, old_form),
            "iter {i}: centre={c:e} value={value:e} count={count}: new {new_form:e}, old {old_form:e}"
        );
    }
}
