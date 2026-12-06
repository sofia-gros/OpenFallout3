//! Small self-contained bodies: error raisers, flag predicates, value
//! shapers and range copy loops.

/// Raises the length error for an over-long bit-vector.
pub fn raise_vector_bool_too_long() -> ! {
    panic!("vector<bool> too long");
}

/// Raises the length error for an over-long generic vector.
pub fn raise_vector_too_long() -> ! {
    panic!("vector<T> too long");
}

/// Raises the illegal-combination error of the random library.
pub fn raise_illegal_combination() -> ! {
    panic!("Newran: illegal combination");
}

/// Flag test: true when bit 2 (value 4) of the flags word is clear.
pub fn flag_bit2_clear(flags: u32) -> bool {
    (flags & 4) == 0
}

/// Flag test: true when bit 1 (value 2) of the flags word is clear.
pub fn flag_bit1_clear(flags: u32) -> bool {
    (flags & 2) == 0
}

/// Collapses an out-of-range unit value to 0.0 and an in-range one to 1.0.
pub fn collapse_unit_range(value: f32) -> f32 {
    let mut value = value;
    if value < 0.0 || value > 1.0 {
        value = 0.0;
    } else {
        value = 1.0;
    }
    value
}

/// Gaussian falloff: zero beyond magnitude 8, otherwise
/// exp(-x*x/2) * 0.3989422917366028.
pub fn gaussian_falloff(value: f32) -> f32 {
    let mut value = value;
    let absolute = value.abs();
    if absolute > 8.0 {
        value = 0.0;
    } else {
        value = -value * value * 0.5;
        value = (value as f64).exp() as f32;
        value = (value as f64 * 0.3989422917366028) as f32;
    }
    value
}

/// Bit-field read: bit 1 of the word at offset 0x08.
pub struct ShiftedFlag {
    pub word_at_08: u32,
}

impl ShiftedFlag {
    pub fn bit1_of_word08(&self) -> u32 {
        (self.word_at_08 >> 1) & 1
    }
}

/// Bit-field read: bit 19 of the flags word (fifth word of the state).
pub struct FlagsAt16 {
    pub words: [u32; 5],
}

impl FlagsAt16 {
    pub fn flag_bit19(&self) -> u32 {
        (self.words[4] >> 19) & 1
    }

    /// Sets bit 11 of the flags word and always returns true.
    pub fn set_flag_bit11(&mut self) -> bool {
        self.words[4] |= 0x800;
        true
    }
}

/// Bit-field read: bit 6 / bit 5 of the word at offset 0x10.
pub struct WordAt16 {
    pub word_at_10: u32,
}

impl WordAt16 {
    pub fn bit6_of_word10(&self) -> u32 {
        (self.word_at_10 >> 6) & 1
    }
    pub fn bit5_of_word10(&self) -> u32 {
        (self.word_at_10 >> 5) & 1
    }
}

/// Copies a range of three-int elements into the destination range and
/// returns how many elements were written (the end offset).
pub fn copy_triples(source: &[[i32; 3]], dest: &mut [[i32; 3]]) -> usize {
    let mut count = 0;
    for (i, item) in source.iter().enumerate() {
        dest[i] = *item;
        count += 1;
    }
    count
}

/// Placement-copies a range of int pairs; returns the end offset.
pub fn copy_pairs(source: &[(i32, i32)], dest: &mut [(i32, i32)]) -> usize {
    let mut count = 0;
    for (i, item) in source.iter().enumerate() {
        dest[i] = *item;
        count += 1;
    }
    count
}

/// Copies float pairs through an address-based writer seam: the address
/// starts at `dest_address`, each element is written only when the
/// current address is non-zero, and the address advances by 8 bytes per
/// element. Returns the final address.
pub fn copy_float_pairs_by_address(
    source: &[(f32, f32)],
    dest_address: u32,
    write: &mut dyn FnMut(u32, (f32, f32)),
) -> u32 {
    let mut address = dest_address;
    for item in source {
        if address != 0 {
            write(address, *item);
        }
        address += 8;
    }
    address
}

/// Conditional destroy: when the object token is present, destroy it
/// with flag 1.
pub fn destroy_if_present(object: Option<usize>, destroy: &mut dyn FnMut(usize, u32)) {
    if let Some(object) = object {
        destroy(object, 1);
    }
}

/// Seek wrapper: no stream yields -1; otherwise the seek seam's result.
pub fn seek_stream(
    stream: Option<&mut dyn FnMut(i64, i32) -> i32>,
    offset: i64,
    origin: i32,
) -> i32 {
    match stream {
        None => -1,
        Some(seek) => seek(offset, origin),
    }
}

/// Dispatch gate: only when enabled and the input slot holds a value
/// does the dispatch seam run, with that value.
pub fn dispatch_if_enabled<T>(
    enabled: u8,
    input: Option<T>,
    dispatch: &mut dyn FnMut(T) -> bool,
) -> bool {
    if enabled != 0 {
        if let Some(value) = input {
            return dispatch(value);
        }
    }
    false
}

/// Runs the callback stored in the state (when set), then sets flag bit 0.
pub struct CallbackState {
    pub flags: u32,
    pub callback: Option<fn()>,
}

impl CallbackState {
    pub fn invoke_then_set_flag(&mut self) {
        if let Some(callback) = self.callback {
            callback();
        }
        self.flags |= 1;
    }
}

/// Updates every non-empty slot of the object list in order; the count
/// comes from the shared count seam value.
pub fn update_all_slots(slots: &mut [Option<&mut dyn FnMut()>], count: i32) {
    for i in 0..count {
        if let Some(update) = slots[i as usize].as_deref_mut() {
            update();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "vector<bool> too long")]
    fn bool_vector_error() {
        raise_vector_bool_too_long();
    }

    #[test]
    #[should_panic(expected = "Newran: illegal combination")]
    fn illegal_combination_error() {
        raise_illegal_combination();
    }

    #[test]
    fn flag_predicates() {
        assert!(flag_bit2_clear(0));
        assert!(!flag_bit2_clear(4));
        assert!(flag_bit1_clear(4));
        assert!(!flag_bit1_clear(2));
    }

    #[test]
    fn collapse() {
        assert_eq!(collapse_unit_range(0.5), 1.0);
        assert_eq!(collapse_unit_range(-0.1), 0.0);
        assert_eq!(collapse_unit_range(1.1), 0.0);
        assert_eq!(collapse_unit_range(1.0), 1.0);
    }

    #[test]
    fn gaussian() {
        assert_eq!(gaussian_falloff(9.0), 0.0);
        assert!((gaussian_falloff(0.0) - 0.3989423).abs() < 1e-6);
        assert!((gaussian_falloff(1.0) - 0.2419707).abs() < 1e-6);
    }

    #[test]
    fn bit_reads() {
        assert_eq!(ShiftedFlag { word_at_08: 2 }.bit1_of_word08(), 1);
        assert_eq!(ShiftedFlag { word_at_08: 1 }.bit1_of_word08(), 0);
        let mut f = FlagsAt16 { words: [0; 5] };
        assert_eq!(f.flag_bit19(), 0);
        f.words[4] = 1 << 19;
        assert_eq!(f.flag_bit19(), 1);
        assert!(f.set_flag_bit11());
        assert_eq!(f.words[4] & 0x800, 0x800);
        assert_eq!(WordAt16 { word_at_10: 64 }.bit6_of_word10(), 1);
        assert_eq!(WordAt16 { word_at_10: 64 }.bit5_of_word10(), 0);
    }

    #[test]
    fn copies() {
        let src = [[1, 2, 3], [4, 5, 6]];
        let mut dst = [[0; 3]; 2];
        assert_eq!(copy_triples(&src, &mut dst), 2);
        assert_eq!(dst, src);
        let src = [(1, 2), (3, 4), (5, 6)];
        let mut dst = [(0, 0); 3];
        assert_eq!(copy_pairs(&src, &mut dst), 3);
        assert_eq!(dst, src);
    }

    #[test]
    fn address_copy_skips_null_start() {
        let src = [(1.0, 2.0), (3.0, 4.0)];
        let mut written = Vec::new();
        let end = copy_float_pairs_by_address(&src, 0, &mut |addr, pair| {
            written.push((addr, pair));
        });
        assert_eq!(end, 16);
        assert_eq!(written, vec![(8, (3.0, 4.0))]);
    }

    #[test]
    fn conditional_paths() {
        let mut calls = Vec::new();
        destroy_if_present(None, &mut |o, f| calls.push((o, f)));
        assert!(calls.is_empty());
        destroy_if_present(Some(9), &mut |o, f| calls.push((o, f)));
        assert_eq!(calls, vec![(9, 1)]);
        assert_eq!(seek_stream(None, 0, 0), -1);
        let mut seek = |off: i64, origin: i32| (off + origin as i64) as i32;
        assert_eq!(seek_stream(Some(&mut seek), 10, 2), 12);
        assert!(!dispatch_if_enabled(0, Some(3), &mut |_| true));
        assert!(!dispatch_if_enabled(1, None::<i32>, &mut |_| true));
        assert!(dispatch_if_enabled(1, Some(3), &mut |v| v == 3));
    }
}
