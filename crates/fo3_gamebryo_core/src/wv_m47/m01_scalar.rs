//! Small pure scalar and vector computations.

/// Holder whose single divisor field is applied to the argument.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModuloHolder {
    pub divisor: u32,
}

impl ModuloHolder {
    pub fn remainder_of(&self, value: u32) -> u32 {
        value % self.divisor
    }
}

/// Returns true when the value is a power of two.
pub fn is_power_of_two(value: i32) -> bool {
    if value == 0 {
        return false;
    }
    (value & (value - 1)) == 0
}

/// A single floating point field used by the descending comparison.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatField {
    pub value: f32,
}

/// Compares two holders by their float field, larger first.
pub fn compare_float_descending(a: &FloatField, b: &FloatField) -> i32 {
    let av = a.value;
    let bv = b.value;
    if av > bv {
        return -1;
    }
    if av < bv {
        return 1;
    }
    0
}

/// Compares the first elements of two unsigned-short arrays.
pub fn compare_first_ushort(left: &[u16], right: &[u16]) -> i32 {
    if left[0] < right[0] {
        return -1;
    }
    (left[0] > right[0]) as i32
}

/// Byte-wise C string comparison over NUL-free contents: the end of a
/// slice plays the role of the terminating zero byte.
fn c_strcmp(a: &[u8], b: &[u8]) -> i32 {
    let mut i = 0usize;
    loop {
        let ca = a.get(i).copied().unwrap_or(0);
        let cb = b.get(i).copied().unwrap_or(0);
        if ca != cb {
            return ca as i32 - cb as i32;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}

/// Compares two optional C strings: a missing left string sorts after,
/// a missing right string sorts before.
pub fn compare_string_pointers(a: Option<&[u8]>, b: Option<&[u8]>) -> i32 {
    let a = match a {
        None => return 1,
        Some(v) => v,
    };
    let b = match b {
        None => return -1,
        Some(v) => v,
    };
    c_strcmp(a, b)
}

/// Linear interpolation between two values.
pub fn lerp(t: f32, from: f32, to: f32) -> f32 {
    from * (1.0f32 - t) + to * t
}

/// Cubic term evaluation from five parameters.
pub fn cubic_term(p1: f32, p2: f32, p3: f32, p4: f32, p5: f32) -> f32 {
    let term1 = (p5 + p3) - (p4 - p2) * 2.0f32;
    let term2 = (p4 - p2) * 3.0f32 - (p3 * 2.0f32 + p5);
    p2 + ((p1 * term1 + term2) * p1 + p3) * p1
}

/// Spline slope computation writing both output slopes in place.
#[allow(clippy::too_many_arguments)]
pub fn spline_slopes(
    a0: f32,
    a1: f32,
    p2: &mut f32,
    a3: f32,
    a4: f32,
    p5: &mut f32,
    a6: f32,
    a7: f32,
    p8: &mut f32,
    p9: &mut f32,
) {
    let _ = a7;
    let f = a3 - a0;
    let e = a4 - a1;
    let d = a6 - a1;
    let u = a4 - a6;
    let r = d / e;
    let h = *p2 - f * 2.0f32 + *p5;
    let term_m = f * 3.0f32 - *p2 * 2.0f32 - *p5;
    let s = ((h * 3.0f32 * r + 2.0f32 * term_m) * r + *p2) / e;
    *p8 = s;
    *p9 = s * u;
    *p8 *= d;
    *p2 *= d / e;
    *p5 *= u / e;
}

/// Smaller of two double values.
pub fn min_double(a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else {
        b
    }
}

/// Returns 1 when the absolute difference is within the tolerance.
pub fn within_tolerance(a: f32, b: f32, c: f32) -> i32 {
    ((a - b).abs() <= c) as i32
}

/// Compares two shorts: -1 when the first is smaller, 1 otherwise.
pub fn compare_shorts(a: u16, b: u16) -> i32 {
    if a < b {
        -1
    } else {
        1
    }
}

/// Static lookup table indexed from one.
pub fn table_value(index: i32) -> i32 {
    let table: [i32; 11] = [1, 0, 2, 3, 6, 7, 8, 9, 4, 5, 10];
    table[(index - 1) as usize]
}

/// Rounds a value up to the next bucket boundary in the fixed ladder.
pub fn round_up_bucket(value: u32) -> u32 {
    if value < 32 {
        return 32;
    }
    if value < 64 {
        return 64;
    }
    if value < 128 {
        return 128;
    }
    if value < 255 {
        return 255;
    }
    if value < 512 {
        return 512;
    }
    if value < 1024 {
        return 1024;
    }
    value + 1
}

/// Address arithmetic switch: the address is truncated to a signed
/// 32-bit integer before the selected operation.
pub fn address_switch(address: usize, selector: i32) -> i32 {
    let base = address as i32;
    match selector {
        1 => base.wrapping_add(2),
        2 => base.wrapping_mul(2).wrapping_add(1),
        _ => base.wrapping_mul(4),
    }
}

/// Integer arithmetic switch on a base value.
pub fn base_switch(base: i32, code: i32) -> i32 {
    match code {
        1 => base.wrapping_add(2),
        2 => base.wrapping_mul(2).wrapping_add(1),
        _ => base.wrapping_mul(3),
    }
}

/// Packs three bit fields into one integer.
pub fn pack_bit_fields(a: i32, middle: i32, high: i32) -> i32 {
    (((high << 4) | middle) << 1) << 1 | a
}

/// Packs the low bytes of two integers side by side.
pub fn pack_two_bytes(a: i32, b: i32) -> i32 {
    (((b as u8) as i32) << 1) | ((a as u8) as i32)
}

/// Scales a value into the byte range between a minimum and a scaled
/// maximum, truncating toward zero.
pub fn scale_to_byte(minimum: f32, scaled_maximum: f32, value: f32) -> u8 {
    (((value - minimum) / (scaled_maximum - minimum)) * 255.0f32) as u8
}

/// Scales a value into the unsigned-short range, truncating.
pub fn normalize_to_ushort(minimum: f32, scaled_maximum: f32, value: f32) -> u16 {
    ((value - minimum) / (scaled_maximum - minimum) * 65535.0f32) as u16
}

/// Per-type scale factor: two known types, everything else zero.
pub fn type_scale_factor(kind: i32) -> f32 {
    match kind {
        0 => 0.0078125f32,
        1 => 3.0517578125e-05f32,
        _ => 0.0f32,
    }
}

/// Maps a small opcode to a class number.
pub fn opcode_class(opcode: i32) -> i32 {
    match opcode {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 3,
        _ => 0,
    }
}

/// Applies a small operator to a value.
pub fn apply_operator(operator: i32, value: i32) -> i32 {
    match operator {
        1 => value,
        2 => value / 2,
        3 => value / 3,
        4 => value - 2,
        _ => 0,
    }
}

/// Increments a value unless it is the all-ones sentinel, then forces
/// the low bit on in the returned value.
pub fn increment_unless_sentinel(mut value: u32) -> u32 {
    if value != 0xffff {
        value = value.wrapping_add(1);
    }
    value | 1
}

/// Constant-returning accessors.
pub fn constant_thirteen() -> i32 {
    13
}
pub fn constant_zero() -> i32 {
    0
}
pub fn constant_one() -> i32 {
    1
}

/// Builds a float whose exponent bits are driven by the argument:
/// starts from 1.0 and ORs the masked, shifted argument into the bits.
pub fn float_from_shifted_bits(argument: u16) -> f32 {
    let mut bits: u32 = 1.0f32.to_bits();
    bits |= ((argument as u32 & 0xffff_fff8u32) << 28) as u32;
    f32::from_bits(bits)
}

/// Second instance of the same bit-building computation.
pub fn float_from_shifted_bits_second(argument: u16) -> f32 {
    let mut bits: u32 = 1.0f32.to_bits();
    bits |= ((argument as u32 & 0xffff_fff8u32) << 28) as u32;
    f32::from_bits(bits)
}

/// Finds the interval containing a key in an ascending byte table,
/// following the original search order exactly.
pub fn find_key_interval(low_index: i32, high_index: i32, key: u8, table: &[u8]) -> i32 {
    if key >= table[(low_index + 1) as usize] {
        return low_index;
    }
    if key <= table[0] {
        return high_index;
    }
    let mut hi = high_index;
    let mut lo = low_index + 1;
    let mut mid = (lo + hi) / 2;
    loop {
        if table[mid as usize] <= key && key < table[(mid + 1) as usize] {
            return mid;
        }
        if key < table[mid as usize] {
            lo = mid;
        } else {
            hi = mid;
        }
        mid = (lo + hi) / 2;
    }
}

/// Compares two float arrays element by element.
pub fn compare_float_arrays(a: &[f32], b: &[f32], count: u32) -> i32 {
    for i in 0..count as usize {
        if a[i] < b[i] {
            return -1;
        }
        if a[i] > b[i] {
            return 1;
        }
    }
    0
}

/// Packs eight single-bit values into one integer, first argument in
/// the lowest bit.
pub fn pack_bits(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32) -> i32 {
    let mut packed = h * 2 | g;
    packed = packed * 2 | f;
    packed = packed * 2 | e;
    packed = packed * 2 | d;
    packed = packed * 2 | c;
    packed = packed * 2 | b;
    packed * 2 | ((a as u8) as i32)
}

/// Returns 1 for the two special codes, 0 for everything else.
pub fn is_special_code(value: i32) -> i32 {
    if value != 252 && value != 258 {
        return 0;
    }
    1
}

/// Pointer identity comparison.
pub fn pointers_equal(p: usize, q: usize) -> bool {
    q == p
}

/// Shifts a value right by eight bits.
pub fn shift_right_eight(value: u32) -> u32 {
    value >> 8
}

/// Stores a byte into the low byte of a word: the low byte is cleared
/// first, then the value is ORed into the word.
pub fn store_byte_into_word(word: &mut u32, value: u8) {
    *word &= !0xffu32;
    *word |= value as u32;
}

/// A cell whose low byte combines with a shifted value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShiftCombineCell {
    pub cell: i32,
}

impl ShiftCombineCell {
    pub fn combine_shifted(&mut self, value: i32) -> i32 {
        let shifted = value << 8;
        self.cell = (self.cell & 0xff) | shifted;
        shifted
    }
}

/// Sets the link bits between two indices in both directions.
pub fn set_link_pair(links: &mut [u32], index_a: i32, index_b: i32) {
    links[index_a as usize] |= 1u32 << (index_b as u32);
    links[index_b as usize] |= 1u32 << (index_a as u32);
}

/// Checks whether any two of three values are equal, storing the
/// boolean result as a byte.
pub fn check_duplicate_values(values: &[i32; 3], result: &mut u8) {
    let flag = if values[0] == values[1] || values[0] == values[2] || values[1] == values[2] {
        1u8
    } else {
        0u8
    };
    *result = flag;
}

/// Clamps the length of the first three components of a four-vector
/// into the range described by two radii, returning the squared-length
/// ratio computed before any scaling.
pub fn clamp_vector_length(vector: &mut [f32; 4], radius_a: f32, radius_b: f32) -> f32 {
    let v = *vector;
    let length_squared = v[1] * v[1] + v[0] * v[0] + v[2] * v[2];
    let min_squared = radius_a * radius_a;
    let ratio = length_squared / min_squared;
    if length_squared > min_squared {
        let max_squared = radius_b * radius_b;
        if max_squared > length_squared {
            let scale = (min_squared / length_squared).sqrt();
            for component in vector.iter_mut() {
                *component = scale * *component;
            }
        } else {
            let scale = (radius_a * radius_b) / length_squared;
            for component in vector.iter_mut() {
                *component = scale * *component;
            }
        }
    }
    ratio
}

/// Componentwise maximum over a list of four-vectors.
pub fn spline_maximum(data: &[[f32; 4]], count: i32) -> [f32; 4] {
    let mut result = data[0];
    for i in 1..count as usize {
        for lane in 0..4 {
            result[lane] = result[lane].max(data[i][lane]);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_cases() {
        assert_eq!(ModuloHolder { divisor: 7 }.remainder_of(29), 1);
        assert!(is_power_of_two(8));
        assert!(!is_power_of_two(0));
        assert!(!is_power_of_two(6));
        assert_eq!(
            compare_float_descending(&FloatField { value: 2.0 }, &FloatField { value: 1.0 }),
            -1
        );
        assert_eq!(compare_first_ushort(&[3], &[5]), -1);
        assert_eq!(compare_first_ushort(&[5], &[5]), 0);
        assert_eq!(compare_string_pointers(None, Some(b"x")), 1);
        assert_eq!(compare_string_pointers(Some(b"abc"), None), -1);
        assert_eq!(compare_string_pointers(Some(b"abc"), Some(b"abd")), -1);
        assert_eq!(lerp(0.25, 10.0, 20.0), 12.5);
        assert_eq!(min_double(3.0, 7.0), 3.0);
        assert_eq!(within_tolerance(1.0, 1.4, 0.5), 1);
        assert_eq!(compare_shorts(2, 2), 1);
        assert_eq!(table_value(3), 2);
        assert_eq!(round_up_bucket(31), 32);
        assert_eq!(round_up_bucket(255), 512);
        assert_eq!(round_up_bucket(2000), 2001);
        assert_eq!(base_switch(10, 2), 21);
        assert_eq!(base_switch(10, 9), 30);
        assert_eq!(pack_bit_fields(1, 2, 3), ((3 << 4 | 2) << 2) | 1);
        assert_eq!(pack_two_bytes(0x1ff, 2), (2 << 1) | 0xff);
        assert_eq!(scale_to_byte(0.0, 1.0, 0.5), 127);
        assert_eq!(normalize_to_ushort(0.0, 1.0, 0.5), 32767);
        assert_eq!(type_scale_factor(0), 0.0078125);
        assert_eq!(opcode_class(4), 3);
        assert_eq!(apply_operator(3, 9), 3);
        assert_eq!(increment_unless_sentinel(0xffff), 0xffff);
        assert_eq!(increment_unless_sentinel(4), 5);
        assert_eq!(constant_thirteen(), 13);
        assert_eq!(float_from_shifted_bits(0), 1.0);
        assert_eq!(find_key_interval(0, 3, 5, &[0, 3, 6, 9]), 0);
        assert_eq!(find_key_interval(0, 3, 0, &[0, 3, 6, 9]), 3);
        assert_eq!(compare_float_arrays(&[1.0, 2.0], &[1.0, 3.0], 2), -1);
        assert_eq!(pack_bits(1, 0, 1, 0, 0, 0, 0, 1), 0b1000_0101);
        assert_eq!(is_special_code(252), 1);
        assert_eq!(is_special_code(253), 0);
        assert!(pointers_equal(7, 7));
        assert_eq!(shift_right_eight(0x1234), 0x12);
        let mut word = 0xabcd_1200u32;
        store_byte_into_word(&mut word, 0x34);
        assert_eq!(word, 0xabcd_1234);
        let mut cell = ShiftCombineCell { cell: 0x77 };
        assert_eq!(cell.combine_shifted(0x12), 0x1200);
        assert_eq!(cell.cell, 0x1277);
        let mut links = [0u32; 4];
        set_link_pair(&mut links, 1, 3);
        assert_eq!(links[1], 8);
        assert_eq!(links[3], 2);
        let mut out = 0u8;
        check_duplicate_values(&[1, 2, 1], &mut out);
        assert_eq!(out, 1);
        let mut v = [3.0f32, 4.0, 0.0, 7.0];
        let ratio = clamp_vector_length(&mut v, 1.0, 10.0);
        assert_eq!(ratio, 25.0);
        assert_eq!(spline_maximum(&[[1.0, 5.0, 2.0, 0.0], [3.0, 4.0, 9.0, 1.0]], 2), [3.0, 5.0, 9.0, 1.0]);
    }
}
