//! High-process constructor (canon evidence: 0x0073a860).
//!
//! The canon body is a fixed sequence of field initialisations on a
//! freshly constructed object. Only the assignments present in the
//! canon body are modelled here, in the canon order (including the
//! duplicated zeroing of field 0x368 and the read/increment/remainder
//! dance on the global counter). Unidentified constants, the list
//! allocator, and the random-range callee are named seams (see
//! MAPPING.md section 2).

/// State fields the canon constructor assigns. Pointer-like fields are
/// modelled as opaque tokens: 0 means null, any other value is an
/// allocation token handed out by the allocator seam.
#[derive(Default, Debug, PartialEq)]
pub struct HighProcessInit {
    pub f_0b4: i32,
    pub f_028: u32,
    pub f_268: bool,
    pub list_254: u32,
    pub list_258: u32,
    pub list_25c: u32,
    pub list_260: u32,
    pub list_264: u32,
    pub f_28c: f32,
    pub f_290: f32,
    pub f_294: bool,
    pub f_295: bool,
    pub f_298: f32,
    pub f_29c: u32,
    pub f_2a0: f32,
    pub f_2a4: u32,
    pub f_2a8: f32,
    pub f_2ac: f32,
    pub f_2b0: f32,
    pub f_2b4: f32,
    pub f_2b8: u16,
    pub f_2ba: i16,
    pub f_2bc: u16,
    pub f_2be: bool,
    pub f_2bf: bool,
    pub f_2c0: f32,
    pub f_2c4: u32,
    pub f_2c8: f32,
    pub f_2cc: f32,
    pub f_2d0: f32,
    pub f_2d4: bool,
    pub f_2d8: f32,
    pub f_2dc: u32,
    pub f_2e0: i32,
    pub f_2e4: i16,
    pub f_2e8: u32,
    pub f_2ec: bool,
    pub f_2f0: f32,
    pub f_2f4: i16,
    pub position_2f8: [f32; 3],
    pub f_304: u32,
    pub f_308: f32,
    pub f_324: bool,
    pub f_328: f32,
    pub f_32c: f32,
    pub f_330: f32,
    pub f_334: f32,
    pub f_338: bool,
    pub f_33c: f32,
    pub f_340: bool,
    pub f_341: bool,
    pub f_344: f32,
    pub f_348: u32,
    pub ptrs_34c: [u32; 2],
    pub ptrs_354: [u32; 2],
    pub f_35c: bool,
    pub f_360: u32,
    pub f_368: u32,
    pub f_36c: bool,
    pub f_36d: bool,
    pub f_370: f32,
    pub f_374: f32,
    pub ptr_378: u32,
    pub f_37c: f32,
    pub f_380: f32,
    pub f_394: u32,
    pub f_398: bool,
    pub f_39c: f32,
    pub f_3a0: bool,
    pub f_3a4: i32,
    pub f_3a8: i32,
    pub f_3ac: u32,
    pub f_3b0: bool,
    pub f_3b1: bool,
    pub f_3b4: f32,
    pub f_3b8: f32,
    pub f_3bc: f32,
    pub f_3c0: f32,
    pub f_3c4: u32,
    pub f_3c8: bool,
    pub f_3c9: bool,
    pub f_3cc: u32,
    pub f_3d0: u32,
    pub f_3d4: u32,
    pub f_3d8: bool,
    pub f_3dc: u32,
    pub f_3e0: f32,
    pub f_3e4: u32,
    pub refs_3e8: [u32; 6],
    pub flags_400: [bool; 6],
    pub f_408: f32,
    pub f_40c: u32,
    pub f_410: bool,
    pub f_414: u32,
    pub f_418: u32,
    pub f_41c: f32,
    pub f_420: u32,
    pub ptr_424: u32,
    pub f_42c: f32,
    pub f_430: f32,
    pub f_434: bool,
    pub f_435: bool,
    pub f_438: f32,
    pub f_43c: u32,
    pub f_440: f32,
    pub f_444: u32,
    pub f_448: bool,
    pub f_449: bool,
}

/// Seam surface for the constructor.
pub struct CtorSeams<'a> {
    /// Initial position constant copied into position_2f8.
    pub initial_position: [f32; 3],
    /// List allocator: one call per canon `new`, in canon order.
    pub alloc_list: &'a mut dyn FnMut() -> u32,
    /// Random-range callee: called twice with the seam constants
    /// below, in canon argument order.
    pub random_range: &'a mut dyn FnMut(f32, f32) -> f32,
    /// First call's (first, second) constant arguments.
    pub range_args_first: (f32, f32),
    /// Second call's (first, second) constant arguments. Canon passes
    /// the numerically-later-named constant first here.
    pub range_args_second: (f32, f32),
    /// Value of the global counter before construction.
    pub counter_start: u32,
    /// Float constant stored into field 0x298 at the very end.
    pub const_f_298: f32,
}

/// Result of construction: the initialised state plus the global
/// counter value after the canon increment.
pub struct CtorOutcome {
    pub state: HighProcessInit,
    pub counter_after: u32,
}

pub fn high_process_construct(seams: &mut CtorSeams) -> CtorOutcome {
    let mut s = HighProcessInit::default();
    s.f_2c8 = 0.0;
    s.f_2cc = 0.0;
    s.f_2ac = 0.0;
    s.f_0b4 = -1;
    s.f_2f0 = 0.0;
    s.f_2c4 = 0;
    s.f_28c = 0.0;
    s.f_2f4 = -1;
    s.f_29c = 0;
    s.f_2dc = 0;
    s.f_2e0 = -2;
    s.f_2e4 = -1;
    s.f_2e8 = 0;
    s.f_2ec = false;
    s.f_304 = 0;
    s.f_2be = false;
    s.f_434 = false;
    s.position_2f8 = seams.initial_position;
    s.f_308 = 0.0;
    s.f_328 = 0.0;
    s.f_32c = 1.0;
    s.f_324 = false;
    s.f_338 = true;
    s.f_344 = 0.0;
    s.f_341 = false;
    s.f_330 = 0.0;
    s.f_360 = 0;
    s.f_2d8 = 0.0;
    s.f_35c = false;
    s.f_2b4 = 0.0;
    s.f_36c = false;
    s.f_2b0 = 0.0;
    s.f_2b8 = 0;
    s.f_2ba = -1;
    s.f_2bc = 0;
    // Allocation order is the canon order, not offset order.
    s.list_254 = (seams.alloc_list)();
    s.list_25c = (seams.alloc_list)();
    s.list_260 = (seams.alloc_list)();
    s.list_258 = (seams.alloc_list)();
    s.list_264 = (seams.alloc_list)();
    s.f_334 = 20.0;
    s.f_2d4 = false;
    s.f_3dc = 1;
    s.f_2a0 = 0.0;
    s.f_3e4 = 0;
    s.f_2d0 = 0.0;
    s.f_36d = false;
    s.f_33c = 0.0;
    s.f_3e0 = 0.0;
    s.f_2a8 = 1.0;
    s.f_370 = 0.0;
    let (a1, a2) = seams.range_args_first;
    s.f_290 = (seams.random_range)(a1, a2);
    let (b1, b2) = seams.range_args_second;
    s.f_2c0 = (seams.random_range)(b1, b2);
    s.f_374 = 0.0;
    s.f_37c = 1.0;
    s.f_380 = 0.0;
    s.ptr_378 = 0;
    s.f_39c = 0.0;
    s.f_394 = 0;
    s.f_398 = false;
    s.f_3a0 = false;
    s.f_3a4 = -1;
    s.f_3a8 = -1;
    s.f_3ac = 0;
    s.f_3b0 = false;
    s.f_3b1 = false;
    for i in 0..6 {
        s.refs_3e8[i] = 0;
        s.flags_400[i] = false;
    }
    s.f_3b4 = 0.0;
    s.f_3b8 = 0.0;
    s.f_40c = 0;
    s.f_42c = 0.0;
    s.f_410 = false;
    s.f_41c = 0.0;
    s.f_294 = false;
    s.f_430 = 0.0;
    s.f_3c4 = 0;
    s.f_3c8 = false;
    s.f_368 = 0;
    s.f_2bf = false;
    s.f_3c9 = false;
    s.f_3cc = 0;
    s.f_414 = 0;
    s.f_418 = 0;
    s.f_348 = 0;
    s.f_420 = 2;
    s.ptrs_34c[0] = 0;
    s.ptrs_34c[1] = 0;
    s.ptrs_354[0] = 0;
    s.ptrs_354[1] = 0;
    s.f_3d0 = seams.counter_start;
    s.f_408 = -1.0;
    let counter_after = s.f_3d0.wrapping_add(1);
    s.f_3bc = 0.0;
    s.f_3c0 = 0.0;
    s.f_438 = -1.0;
    s.f_3d0 %= 12;
    s.f_368 = 0;
    s.f_268 = false;
    s.f_295 = false;
    s.f_340 = false;
    s.f_435 = false;
    s.f_3d4 = 0;
    s.f_448 = false;
    s.f_43c = 0;
    s.f_440 = 0.0;
    s.f_3d8 = false;
    s.f_028 = 0;
    s.f_449 = false;
    s.f_444 = 0;
    s.f_2a4 = 0;
    s.ptr_424 = 0;
    s.f_298 = seams.const_f_298;
    CtorOutcome { state: s, counter_after }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// Deterministic seams: allocator hands out tokens 1,2,3,...;
    /// random_range records its arguments and returns 100 + call_no.
    fn construct(counter_start: u32) -> (CtorOutcome, Vec<(f32, f32)>) {
        let next_token = Cell::new(0u32);
        let mut alloc = || {
            next_token.set(next_token.get() + 1);
            next_token.get()
        };
        let rng_calls = Cell::new(0u32);
        let mut log: Vec<(f32, f32)> = Vec::new();
        let mut rng = |lo: f32, hi: f32| {
            rng_calls.set(rng_calls.get() + 1);
            log.push((lo, hi));
            100.0 + rng_calls.get() as f32
        };
        let mut seams = CtorSeams {
            initial_position: [3.0, 4.0, 5.0],
            alloc_list: &mut alloc,
            random_range: &mut rng,
            range_args_first: (10.0, 20.0),
            range_args_second: (30.0, 40.0),
            counter_start,
            const_f_298: 6.25,
        };
        let out = high_process_construct(&mut seams);
        (out, log)
    }

    #[test]
    fn scalar_final_values_match_derivation_table() {
        let (out, _) = construct(0);
        let s = &out.state;
        assert_eq!(s.f_334, 20.0);
        assert_eq!(s.f_420, 2);
        assert_eq!(s.f_3dc, 1);
        assert_eq!(s.f_32c, 1.0);
        assert_eq!(s.f_2a8, 1.0);
        assert_eq!(s.f_37c, 1.0);
        assert_eq!(s.f_0b4, -1);
        assert_eq!(s.f_2e0, -2);
        assert_eq!(s.f_3a4, -1);
        assert_eq!(s.f_3a8, -1);
        assert_eq!(s.f_2f4, -1);
        assert_eq!(s.f_2e4, -1);
        assert_eq!(s.f_2ba, -1);
        assert_eq!(s.f_408, -1.0);
        assert_eq!(s.f_438, -1.0);
        assert_eq!(s.f_298, 6.25);
        assert_eq!(s.position_2f8, [3.0, 4.0, 5.0]);
        assert!(s.f_338);
        // Every other modelled bool must be false.
        assert!(!s.f_2ec && !s.f_2be && !s.f_434 && !s.f_324 && !s.f_341 && !s.f_35c);
        assert!(!s.f_36c && !s.f_36d && !s.f_2d4 && !s.f_398 && !s.f_3a0 && !s.f_3b0 && !s.f_3b1);
        assert!(!s.f_294 && !s.f_410 && !s.f_3c8 && !s.f_2bf && !s.f_3c9 && !s.f_268 && !s.f_295);
        assert!(!s.f_340 && !s.f_435 && !s.f_448 && !s.f_3d8 && !s.f_449);
        // Zero floats and ints spot-checked across the whole range.
        assert_eq!(s.f_2c8, 0.0);
        assert_eq!(s.f_290, 101.0); // first random call result
        assert_eq!(s.f_2c0, 102.0); // second random call result
        assert_eq!(s.f_394, 0);
        assert_eq!(s.f_368, 0);
        assert_eq!(s.f_028, 0);
        assert_eq!(s.ptr_378, 0);
        assert_eq!(s.ptr_424, 0);
        assert_eq!(s.ptrs_34c, [0, 0]);
        assert_eq!(s.ptrs_354, [0, 0]);
    }

    #[test]
    fn allocation_order_is_canon_order_not_offset_order() {
        let (out, _) = construct(0);
        let s = &out.state;
        assert_eq!(s.list_254, 1);
        assert_eq!(s.list_25c, 2);
        assert_eq!(s.list_260, 3);
        assert_eq!(s.list_258, 4);
        assert_eq!(s.list_264, 5);
    }

    #[test]
    fn random_range_argument_order_is_canon_order() {
        let (_, log) = construct(0);
        assert_eq!(log, vec![(10.0, 20.0), (30.0, 40.0)]);
    }

    #[test]
    fn reference_loop_clears_all_six_in_pairs() {
        let (out, _) = construct(0);
        assert_eq!(out.state.refs_3e8, [0; 6]);
        assert_eq!(out.state.flags_400, [false; 6]);
    }

    #[test]
    fn counter_boundaries() {
        for (start, want_field, want_after) in [
            (0u32, 0u32, 1u32),
            (11, 11, 12),
            (12, 0, 13),
            (13, 1, 14),
            (u32::MAX, 3, 0), // 4294967295 % 12 == 3, increment wraps
        ] {
            let (out, _) = construct(start);
            assert_eq!(out.state.f_3d0, want_field, "start {start}");
            assert_eq!(out.counter_after, want_after, "start {start}");
        }
    }
}
