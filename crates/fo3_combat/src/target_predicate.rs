//! Target-validity predicate (canon evidence: 0x0072b280).
//!
//! A boolean predicate on a process-like object (`self` side) taking
//! another object (`other`). All callees and globals whose identity is
//! not established are named seams; the evaluation order, the number of
//! calls, and every constant/comparison follow the canon trace exactly
//! (see MAPPING.md section 1).

/// Seam surface for the predicate. Call seams are invoked exactly as
/// many times, and in exactly the order, the canon body invokes them.
pub struct ProbeWorld<'a> {
    /// Global byte flag: nonzero blocks the predicate immediately.
    pub global_blocked: bool,
    /// Called once, on `other`, with the player object as argument.
    pub other_accepts_player: &'a mut dyn FnMut() -> bool,
    /// Called on the player object; returns the type byte of its
    /// current record (record offset +0x20, element size 1), or None
    /// when the record pointer is null. Canon calls this twice.
    pub player_record_type: &'a mut dyn FnMut() -> Option<u8>,
    /// Called on the player object; returns its mode word.
    /// Canon calls this twice.
    pub player_mode: &'a mut dyn FnMut() -> i32,
    /// Player field at +0x34 (f32).
    pub player_float_field: f32,
    /// Player field at +0x3c (i32).
    pub player_index_field: i32,
    /// Called once on the player object with
    /// (player_float_field, player_index_field).
    pub player_scaled: &'a mut dyn FnMut(f32, i32) -> f32,
    /// Threshold constant (f64) the scaled result is compared against.
    pub threshold: f64,
    /// `self` field read as a signed 16-bit value at byte offset 0x2e4
    /// (element size 2).
    pub self_mode_word: i16,
    /// `self` field read as an unsigned byte at byte offset 0x13d
    /// (element size 1).
    pub self_sub_byte: u8,
    /// Whether `other` is the player object (pointer equality).
    pub other_is_player: bool,
}

/// Outcome of the predicate.
pub struct ProbeOutcome {
    pub result: bool,
    /// True when the canon body writes 1 into its global flag byte.
    pub flag_byte_set: bool,
}

pub fn target_predicate(world: &mut ProbeWorld) -> ProbeOutcome {
    let mut outcome = ProbeOutcome { result: false, flag_byte_set: false };
    if world.global_blocked {
        return outcome;
    }
    if !(world.other_accepts_player)() {
        return outcome;
    }
    // The record getter is called once for the null check and again
    // inside the branch; if the second call returned null the canon
    // body would dereference it (undefined behaviour, out of scope),
    // so the type test only runs on a present record.
    if (world.player_record_type)().is_some() {
        if let Some(record_type) = (world.player_record_type)() {
            if record_type == 6 {
                return outcome;
            }
        }
    }
    // The mode getter is likewise called twice by the canon body.
    if (world.player_mode)() != 0 {
        if (world.player_mode)() != 4 {
            return outcome;
        }
    }
    // The index field is read before the scaled call is evaluated.
    let arg_index = world.player_index_field;
    let result = (world.player_scaled)(world.player_float_field, arg_index);
    // The f32 result is promoted to f64 for the comparison, exactly as
    // in the canon body; NaN makes `>=` false and enters the block.
    if !((result as f64) >= world.threshold) {
        match world.self_mode_word {
            -1 | 7 => {
                let v = world.self_sub_byte;
                outcome.result = v == 0 || v == 4 || v == 9;
                return outcome;
            }
            2 | 4 | 5 => {
                if world.other_is_player {
                    outcome.flag_byte_set = true;
                }
                return outcome;
            }
            _ => return outcome,
        }
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Rig {
        accepts_calls: Cell<u32>,
        record_calls: Cell<u32>,
        mode_calls: Cell<u32>,
        scaled_calls: Cell<u32>,
        scaled_args: Cell<(u32, i32)>, // (value bits, index)
    }

    impl Rig {
        fn new() -> Self {
            Rig {
                accepts_calls: Cell::new(0),
                record_calls: Cell::new(0),
                mode_calls: Cell::new(0),
                scaled_calls: Cell::new(0),
                scaled_args: Cell::new((0, 0)),
            }
        }
    }

    /// Builds a world whose seams return the given fixed values and
    /// counts every call. Default path: unblocked, accepted, no
    /// record, mode 0, scaled result 0.0, threshold 1.0 (so the switch
    /// block is entered), mode word 0, sub byte 0, other != player.
    fn run(
        rig: &Rig,
        global_blocked: bool,
        accepts: bool,
        record: Option<u8>,
        mode: i32,
        scaled: f32,
        threshold: f64,
        mode_word: i16,
        sub_byte: u8,
        other_is_player: bool,
    ) -> ProbeOutcome {
        let mut accepts_seam = || {
            rig.accepts_calls.set(rig.accepts_calls.get() + 1);
            accepts
        };
        let mut record_seam = || {
            rig.record_calls.set(rig.record_calls.get() + 1);
            record
        };
        let mut mode_seam = || {
            rig.mode_calls.set(rig.mode_calls.get() + 1);
            mode
        };
        let mut scaled_seam = |value: f32, index: i32| {
            rig.scaled_calls.set(rig.scaled_calls.get() + 1);
            rig.scaled_args.set((value.to_bits(), index));
            scaled
        };
        let mut world = ProbeWorld {
            global_blocked,
            other_accepts_player: &mut accepts_seam,
            player_record_type: &mut record_seam,
            player_mode: &mut mode_seam,
            player_float_field: 2.5,
            player_index_field: 7,
            player_scaled: &mut scaled_seam,
            threshold,
            self_mode_word: mode_word,
            self_sub_byte: sub_byte,
            other_is_player,
        };
        target_predicate(&mut world)
    }

    fn base(rig: &Rig) -> ProbeOutcome {
        run(rig, false, true, None, 0, 0.0, 1.0, 0, 0, false)
    }

    #[test]
    fn global_block_short_circuits() {
        let rig = Rig::new();
        let out = run(&rig, true, true, None, 0, 0.0, 1.0, -1, 0, false);
        assert!(!out.result && !out.flag_byte_set);
        assert_eq!(rig.accepts_calls.get(), 0);
        assert_eq!(rig.record_calls.get(), 0);
    }

    #[test]
    fn rejects_when_other_does_not_accept_player() {
        let rig = Rig::new();
        let out = run(&rig, false, false, None, 0, 0.0, 1.0, -1, 0, false);
        assert!(!out.result);
        assert_eq!(rig.accepts_calls.get(), 1);
        assert_eq!(rig.record_calls.get(), 0);
    }

    #[test]
    fn record_type_six_blocks_and_record_is_fetched_twice() {
        for ty in [5u8, 6, 7] {
            let rig = Rig::new();
            let out = run(&rig, false, true, Some(ty), 0, 0.0, 1.0, 0, 0, false);
            assert_eq!(rig.record_calls.get(), 2, "type {ty}");
            assert!(!out.result, "type {ty}");
            // Types 5 and 7 continue to the scaled call; type 6 stops.
            assert_eq!(rig.scaled_calls.get(), if ty == 6 { 0 } else { 1 }, "type {ty}");
        }
        let rig = Rig::new();
        let _ = base(&rig);
        assert_eq!(rig.record_calls.get(), 1); // null record: one call only
    }

    #[test]
    fn mode_gate_boundaries() {
        for (mode, reaches_scaled) in [(0, true), (4, true), (1, false), (3, false), (5, false), (-1, false)] {
            let rig = Rig::new();
            let out = run(&rig, false, true, None, mode, 0.0, 1.0, 0, 0, false);
            assert!(!out.result, "mode {mode}");
            assert_eq!(rig.scaled_calls.get(), if reaches_scaled { 1 } else { 0 }, "mode {mode}");
            assert_eq!(rig.mode_calls.get(), if mode == 0 { 1 } else { 2 }, "mode {mode}");
        }
    }

    #[test]
    fn scaled_receives_float_field_and_index_in_order() {
        let rig = Rig::new();
        let _ = base(&rig);
        let (bits, index) = rig.scaled_args.get();
        assert_eq!(f32::from_bits(bits), 2.5);
        assert_eq!(index, 7);
    }

    #[test]
    fn threshold_boundaries_and_nan() {
        // result == threshold: block not entered.
        let rig = Rig::new();
        let out = run(&rig, false, true, None, 0, 1.0, 1.0, -1, 0, false);
        assert!(!out.result);
        // result one f32 ulp below threshold: block entered, word -1 + byte 0 -> true.
        let rig = Rig::new();
        let below = f32::from_bits(1.0f32.to_bits() - 1);
        let out = run(&rig, false, true, None, 0, below, 1.0, -1, 0, false);
        assert!(out.result);
        // result one ulp above: block not entered even with a true-yielding word.
        let rig = Rig::new();
        let above = f32::from_bits(1.0f32.to_bits() + 1);
        let out = run(&rig, false, true, None, 0, above, 1.0, -1, 0, false);
        assert!(!out.result);
        // NaN: !(NaN >= t) is true, block entered.
        let rig = Rig::new();
        let out = run(&rig, false, true, None, 0, f32::NAN, 1.0, -1, 0, false);
        assert!(out.result);
    }

    #[test]
    fn switch_word_branches() {
        // Branch a (-1, 7): sub byte decides.
        for word in [-1i16, 7] {
            for (byte, want) in [(0u8, true), (4, true), (9, true), (1, false), (3, false), (5, false), (8, false), (10, false), (255, false)] {
                let rig = Rig::new();
                let out = run(&rig, false, true, None, 0, 0.0, 1.0, word, byte, false);
                assert_eq!(out.result, want, "word {word} byte {byte}");
                assert!(!out.flag_byte_set);
            }
        }
        // Default words: always false.
        for word in [-2i16, 0, 1, 3, 6, 8, i16::MIN, i16::MAX] {
            let rig = Rig::new();
            let out = run(&rig, false, true, None, 0, 0.0, 1.0, word, 0, true);
            assert!(!out.result && !out.flag_byte_set, "word {word}");
        }
    }

    #[test]
    fn branch_b_sets_flag_only_when_other_is_player() {
        for word in [2i16, 4, 5] {
            let rig = Rig::new();
            let out = run(&rig, false, true, None, 0, 0.0, 1.0, word, 0, true);
            assert!(!out.result && out.flag_byte_set, "word {word} equal");
            let rig = Rig::new();
            let out = run(&rig, false, true, None, 0, 0.0, 1.0, word, 0, false);
            assert!(!out.result && !out.flag_byte_set, "word {word} not equal");
        }
    }
}
