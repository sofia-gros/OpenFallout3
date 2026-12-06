//! Bundle B096, part 7: registration sequences, rectangle
//! initialisation, the float bit-trick body and the
//! polynomial atan2 of the 0x00CA staging block, plus the
//! sub-object constructor of line 271.

use std::ptr;

// ---------------------------------------------------------------------------
// Line 271: constructor with sub-object cleanup (VA 00917370).
// ---------------------------------------------------------------------------

/// Sub-object: owned pointer at 0x04, words at 0x08/0x0c.
#[repr(C)]
pub struct SubObject {
    pub _word_0x00: u32,
    pub owned_0x04: *mut u8,
    pub word_0x08: u32,
    pub word_0x0c: u32,
}

/// Owner: the sub-object comes first, then the six words.
#[repr(C)]
pub struct SubOwner {
    pub sub: SubObject,
    pub _pad_0x10: [u8; 0x08],
    pub w_0x18: u32,
    pub w_0x1c: u32,
    pub w_0x20: u32,
    pub w_0x24: u32,
    pub w_0x28: u32,
    pub w_0x2c: u32,
}

/// Zeroes the six owner words in order, then — when the
/// sub-object's owned pointer is non-null — frees it and
/// zeroes the sub words 0x04, 0x0c, 0x08 in that order; the
/// last two owner words are zeroed again at the end.
pub unsafe fn sub_owner_ctor(this: *mut SubOwner, free: fn(*mut u8)) {
    unsafe {
        (*this).w_0x18 = 0;
        (*this).w_0x1c = 0;
        (*this).w_0x20 = 0;
        (*this).w_0x24 = 0;
        (*this).w_0x28 = 0;
        (*this).w_0x2c = 0;
        let sub = ptr::addr_of_mut!((*this).sub);
        if !(*sub).owned_0x04.is_null() {
            free((*sub).owned_0x04);
            (*sub).owned_0x04 = ptr::null_mut();
            (*sub).word_0x0c = 0;
            (*sub).word_0x08 = 0;
        }
        (*this).w_0x28 = 0;
        (*this).w_0x2c = 0;
    }
}

// ---------------------------------------------------------------------------
// Line 340: registry registration sequence (VA 009434b0).
// ---------------------------------------------------------------------------

/// Sets the registry flag false, runs the five registration
/// seams in order, then sets the flag true.
pub fn register_all(
    registry: *mut u8,
    set_flag: fn(*mut u8, bool),
    register: [fn(*mut u8); 5],
) {
    set_flag(registry, false);
    for f in register {
        f(registry);
    }
    set_flag(registry, true);
}

// ---------------------------------------------------------------------------
// Line 341: handler registration sequence (VA 00943530).
// ---------------------------------------------------------------------------

/// Runs the fifteen registration calls in the trace's exact
/// order, each with the same object pointer.
pub fn register_handlers(object: *mut u8, calls: [fn(*mut u8); 15]) {
    for f in calls {
        f(object);
    }
}

// ---------------------------------------------------------------------------
// Line 342: rectangle initialisation (VA 00944950).
// ---------------------------------------------------------------------------

/// Rectangle: flag byte at 0x0c and the four float bounds.
#[repr(C)]
pub struct InitRect {
    pub min_u: f32,
    pub min_v: f32,
    pub max_u: f32,
    pub max_v: f32,
    pub has_buffer_0x0c: bool,
}

/// When the buffer flag is set, resizes the buffer to 0
/// through the seam; clears the flag; then stores left into
/// both minima, left+size into the maximum U and
/// left+size-0x20 into the maximum V.
pub unsafe fn init_rect(
    rect: *mut InitRect,
    left: i32,
    size: i32,
    resize_buffer: fn(*mut InitRect, i32),
) {
    unsafe {
        if (*rect).has_buffer_0x0c {
            resize_buffer(rect, 0);
        }
        (*rect).has_buffer_0x0c = false;
        (*rect).min_u = left as f32;
        (*rect).min_v = left as f32;
        (*rect).max_u = (left + size) as f32;
        (*rect).max_v = (left + size - 0x20) as f32;
    }
}

// ---------------------------------------------------------------------------
// Line 344: float bit-trick (VA 00954ba0).
// ---------------------------------------------------------------------------

/// Reproduces the trace's integer bit manipulation exactly:
/// exponent extraction, the mask construction and the final
/// recombination, all with wrapping 32-bit arithmetic as in
/// the original's int operations.
pub fn float_bit_trick(value: f32) -> f32 {
    let mut x: i32 = value.to_bits() as i32;
    let e: i32 = (((x as u32) >> 23) & 0xff) as i32 - 127;
    let t: i32 = 23 - e;
    let ns: i32 = !(t >> 31);
    x &= !(((x & 0x7fff_ffff).wrapping_sub(1)) >> 31);
    let mask: i32 = (0xff80_0000u32 as i32).wrapping_shr(((ns & 23) - (ns & t)) as u32) | !ns;
    let sign: i32 = x >> 31;
    let frac: i32 = !((!mask & x).wrapping_sub(1)) & (0x800000i32).wrapping_shr(e as u32) & sign;
    let neg: i32 = e >> 31;
    let out: i32 = ((frac.wrapping_add(x)) & !neg & mask) | (neg & sign & 0xbf80_0000u32 as i32);
    f32::from_bits(out as u32)
}

// ---------------------------------------------------------------------------
// Line 345: polynomial atan2 (VA 00954db0).
// ---------------------------------------------------------------------------

/// Constants of the atan2 body, supplied as seams because
/// their values live in the original's data section.
#[derive(Clone, Copy)]
pub struct Atan2Constants {
    /// Added to the denominator magnitude.
    pub epsilon: f32,
    /// Quadratic coefficient.
    pub coeff_quad: f32,
    /// Cubic coefficient.
    pub coeff_cubic: f32,
    /// Half-pi constant used in the swapped branch.
    pub half_pi: f64,
    /// Pi constant used when y is negative.
    pub pi: f64,
}

/// Computes the trace's polynomial atan2: the ratio of the
/// smaller magnitude over the larger (plus the epsilon
/// seam), the shared polynomial in both branches, the
/// half-pi adjustment in the swapped branch, the pi
/// adjustment for negative y and the negation for negative
/// x. Note the trace's parameter order: the first argument
/// plays the role named x here.
pub fn atan2_poly(x: f32, y: f32, k: &Atan2Constants) -> f32 {
    let ax = x.abs();
    let ay = y.abs();
    let mut result: f32;
    if ax <= ay {
        let t = ax / (ay + k.epsilon);
        let t_copy = t;
        let partial = t_copy - (t * k.coeff_quad) * t;
        result = partial - t * (t * (t * k.coeff_cubic));
    } else {
        let t = ay / (ax + k.epsilon);
        let t_copy = t;
        let partial = t_copy - (t * k.coeff_quad) * t;
        result = partial - t * (t * (t * k.coeff_cubic));
        result = (k.half_pi - result as f64) as f32;
    }
    if y < 0.0 {
        result = (k.pi - result as f64) as f32;
    }
    if x < 0.0 {
        result = -result;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_trick_zero_and_one() {
        // Trace-derived: for 0.0 the exponent field is 0, e =
        // -127, t = 150, ns = 0, x stays 0, frac = 0, neg = -1,
        // out = (0 & 0 & mask) | (-1 & 0 & ..) = 0.
        assert_eq!(float_bit_trick(0.0), 0.0);
        // For 1.0: bits 0x3f800000, e = 0, t = 23, ns = -1,
        // x &= !0 -> 0x3f800000; mask = (0xff800000>>0)|0 =
        // 0xff800000; sign = 0; frac = .. & 0 = 0; neg = 0;
        // out = (0 + x) & -1 & mask = 0x3f800000 & 0xff800000
        // = 0x3f800000 -> 1.0.
        assert_eq!(float_bit_trick(1.0), 1.0);
        // For -1.0: bits 0xbf800000, sign = -1, frac =
        // !((~mask & x)-1) & 0x800000 & -1: ~mask&x =
        // 0x007fffff & 0xbf800000 = 0; !(0-1)=0; frac=0;
        // out = x & mask = 0xbf800000 -> -1.0.
        assert_eq!(float_bit_trick(-1.0), -1.0);
        // For 2.0: bits 0x40000000, e=1, t=22, ns=-1,
        // mask = 0xff800000 >> (23 - -22 & .. ) -> (ns&23)=23,
        // (ns&t)=22, shift 1 -> 0xffc00000; frac: sign=0 -> 0;
        // out = x & mask = 0x40000000 -> 2.0.
        assert_eq!(float_bit_trick(2.0), 2.0);
    }

    #[test]
    fn atan2_poly_zero_and_signs() {
        let k = Atan2Constants {
            epsilon: 0.0,
            coeff_quad: 0.0,
            coeff_cubic: 0.0,
            half_pi: std::f64::consts::FRAC_PI_2,
            pi: std::f64::consts::PI,
        };
        // With zero coefficients the polynomial is t itself.
        assert_eq!(atan2_poly(0.0, 1.0, &k), 0.0);
        assert_eq!(atan2_poly(1.0, 1.0, &k), 1.0);
        // Swapped branch: t = 0 -> half_pi.
        assert!((atan2_poly(1.0, 0.0, &k) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        // Negative x negates.
        assert_eq!(atan2_poly(-1.0, 1.0, &k), -1.0);
    }

    #[test]
    fn init_rect_stores_bounds() {
        let mut rect = InitRect {
            min_u: 0.0,
            min_v: 0.0,
            max_u: 0.0,
            max_v: 0.0,
            has_buffer_0x0c: false,
        };
        unsafe { init_rect(&mut rect, 10, 100, |_, _| {}) };
        assert_eq!(rect.min_u, 10.0);
        assert_eq!(rect.min_v, 10.0);
        assert_eq!(rect.max_u, 110.0);
        assert_eq!(rect.max_v, 78.0);
        assert!(!rect.has_buffer_0x0c);
    }

    #[test]
    fn register_all_flag_order() {
        static SEQ: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
        fn reg(_: *mut u8) {
            SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        register_all(
            ptr::null_mut(),
            |_, on| {
                SEQ.store(
                    if on { 100 } else { 0 },
                    std::sync::atomic::Ordering::SeqCst,
                );
            },
            [reg, reg, reg, reg, reg],
        );
        assert_eq!(SEQ.load(std::sync::atomic::Ordering::SeqCst), 100);
    }

    #[test]
    fn sub_owner_ctor_zeroes_and_frees() {
        static FREED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
        let mut owner = SubOwner {
            sub: SubObject {
                _word_0x00: 9,
                owned_0x04: 0x50 as *mut u8,
                word_0x08: 7,
                word_0x0c: 8,
            },
            _pad_0x10: [0; 8],
            w_0x18: 1,
            w_0x1c: 1,
            w_0x20: 1,
            w_0x24: 1,
            w_0x28: 1,
            w_0x2c: 1,
        };
        unsafe {
            sub_owner_ctor(&mut owner, |p| {
                assert_eq!(p, 0x50 as *mut u8);
                FREED.store(1, std::sync::atomic::Ordering::SeqCst);
            })
        };
        assert_eq!(FREED.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(owner.sub.owned_0x04.is_null());
        assert_eq!(owner.sub.word_0x08, 0);
        assert_eq!(owner.sub.word_0x0c, 0);
        assert_eq!(owner.w_0x18, 0);
        assert_eq!(owner.w_0x2c, 0);
    }
}
