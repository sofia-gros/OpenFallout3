//! Batch G drafts.
use super::Log;

// 0x007d78b0 / 0x007d7970 (same trace, different field offsets and RNG entry
// names): a = lo; b = hi; g = rng global getter; r = g.next(-1) as unsigned;
// return a + (b - a) * r * 2.3283064365386963e-10, with the product formed
// as ((b - a) * r) in float, then times the double constant, narrowed.
// Canon evaluates: a + (b-a) * (float)r * 2.3283064365386963e-10 — the
// multiply by the double constant promotes; result narrowed to float.
pub fn random_range(lo: f32, hi: f32, random_word: u32) -> f32 {
    let a = lo;
    let b = hi;
    let product = (b - a) * random_word as f32;
    (a as f64 + product as f64 * 2.3283064365386963e-10) as f32
}

// 0x007d7910: same shape, but the fraction uses (1.0 / 4294967296.0) as a
// double divisor product: lo + (hi - lo) * frac * (1.0/4294967296.0).
pub fn random_range_pow2(lo: f32, hi: f32, random_word: u32) -> f32 {
    let product = (hi - lo) * random_word as f32;
    (lo as f64 + product as f64 * (1.0 / 4294967296.0)) as f32
}

// 0x007d79d0: cover check with canon short-circuit and the direction check
// called up to twice: first = (byte at owner+0x62 != 0 && !check());
// if first return true; second = check(); if second return true; return
// byte at this+0x74 != 0.
pub fn cover_check(owner_byte62: u8, this_byte74: u8, check: impl Fn() -> bool) -> bool {
    if owner_byte62 != 0 && !check() {
        return true;
    }
    if check() {
        return true;
    }
    this_byte74 != 0
}

// 0x007d7a10: constructor(owner): fields 04/08/0c/10 = 0, owner field =
// the argument; the four points default to (0,0,0).
pub struct OwnedPoints {
    pub owner: i32,
    pub points: [[f32; 3]; 4],
}
pub fn owned_points_new(owner: i32) -> OwnedPoints {
    OwnedPoints { owner, points: [[0.0; 3]; 4] }
}

// 0x007d7b30: load options: base load; read field10 (4); read a bool byte;
// field14 = value ? parent.options.field_e0 : parent.options.field_dc;
// read three triples at 0x18/0x24/0x30 (12 each); load the six members at
// 0x3c..0x64 in order.
pub fn load_options(bool_value: bool, option_e0: usize, option_dc: usize, log: &mut Log) -> usize {
    log.rec("base_load(stream)");
    log.rec("read(field10,4)");
    log.rec("read(bool_byte,1)");
    log.rec("read(triple18,12)");
    log.rec("read(triple24,12)");
    log.rec("read(triple30,12)");
    for t in ["member3c", "member44", "member4c", "member54", "member5c", "member64"] {
        log.rec(match t {
            "member3c" => "member3c_load(stream)",
            "member44" => "member44_load(stream)",
            "member4c" => "member4c_load(stream)",
            "member54" => "member54_load(stream)",
            "member5c" => "member5c_load(stream)",
            _ => "member64_load(stream)",
        });
    }
    if bool_value { option_e0 } else { option_dc }
}

// 0x007d8880: sibling call; o = owner query; o.step_b(); sibling call 2.
pub fn owner_step_sequence(log: &mut Log) {
    log.rec("sibling_a()");
    log.rec("owner_query()");
    log.rec("owner_step_b()");
    log.rec("sibling_b()");
}

// 0x007d9eb0: constructor: field14 = the argument; nothing else.
pub fn single_field_new(x: i32) -> i32 {
    x
}

// 0x007d9ed0: obj = owner query (cast); obj.step_b(); sibling call.
pub fn owner_step_then_sibling(log: &mut Log) {
    log.rec("owner_query()");
    log.rec("owner_step_b()");
    log.rec("sibling_a()");
}

// 0x007d9ef0: save: base save; write field10 (4,0); write field14 (4,0).
pub fn save_two_words(log: &mut Log) {
    log.rec("base_save(buffer)");
    log.rec("write(field10,4,0)");
    log.rec("write(field14,4,0)");
}

// 0x007d9f30: load: base load; read field10 (4); read field14 (4).
pub fn load_two_words(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(field10,4)");
    log.rec("read(field14,4)");
}

// 0x007da220: message constructor: scalar = float bits of a2; first = byte
// of a3; field14 = scalar; fields 04/08/0c/10 = 0; field00 = the shared
// table pointer (modelled as a tag); volatile floats 18/1c = 0.0;
// field38 = a1; byte3c = first; byte3d = byte of a4.
#[derive(Debug, PartialEq)]
pub struct MessageState {
    pub table_tag: &'static str,
    pub field14: f32,
    pub has_arg1: bool,
    pub byte3c: u8,
    pub byte3d: u8,
    pub field18: f32,
    pub field1c: f32,
}
pub fn message_state_new(scalar_bits: f32, first: u8, last: u8, has_arg1: bool) -> MessageState {
    MessageState {
        table_tag: "shared_table",
        field14: scalar_bits,
        has_arg1,
        byte3c: first,
        byte3d: last,
        field18: 0.0,
        field1c: 0.0,
    }
}

// 0x007da7c0: mode messages: switch on mode: 2 -> "HIDING" then the
// formatted timer line with elapsed = clock - f18 and limit f1c;
// 1 -> "MOVING_TO_COVER"; 0 -> "INITIALIZING"; other modes: nothing.
pub fn mode_messages(mode: i32, f18: f32, f1c: f32, clock: f32, log: &mut Log) -> Option<(f32, f32)> {
    match mode {
        2 => {
            log.rec("msg(HIDING)");
            let elapsed = clock - f18;
            log.rec("msg(Hiding Timer: elapsed/limit)");
            Some((elapsed, f1c))
        }
        1 => {
            log.rec("msg(MOVING_TO_COVER)");
            None
        }
        0 => {
            log.rec("msg(INITIALIZING)");
            None
        }
        _ => None,
    }
}

// 0x007da8b0: state factor: state 6 or 7 -> the shared constant; state 8 ->
// 0.5; anything else -> 1.0.
pub fn state_factor(state: i32, shared_constant: f32) -> f32 {
    match state {
        6 | 7 => shared_constant,
        8 => 0.5,
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_ranges() {
        assert_eq!(random_range(0.0, 1.0, 0), 0.0);
        assert!((random_range(0.0, 1.0, u32::MAX) - 1.0).abs() < 0.001);
        assert_eq!(random_range_pow2(2.0, 4.0, 0), 2.0);
        assert!((random_range_pow2(0.0, 1.0, u32::MAX) - 1.0).abs() < 0.001);
    }

    #[test]
    fn cover_short_circuit() {
        use std::cell::Cell;
        let calls = Cell::new(0);
        let check = || {
            calls.set(calls.get() + 1);
            false
        };
        assert!(cover_check(1, 0, &check));
        assert_eq!(calls.get(), 1);
        let calls2 = Cell::new(0);
        let check2 = || {
            calls2.set(calls2.get() + 1);
            true
        };
        assert!(cover_check(0, 0, &check2));
        assert_eq!(calls2.get(), 1);
        assert!(cover_check(0, 1, || false));
        assert!(!cover_check(0, 0, || false));
    }

    #[test]
    fn messages_and_factor() {
        let mut log = Log::default();
        let r = mode_messages(2, 1.0, 5.0, 3.5, &mut log);
        assert_eq!(r, Some((2.5, 5.0)));
        assert_eq!(log.0.len(), 2);
        mode_messages(9, 0.0, 0.0, 0.0, &mut log);
        assert_eq!(log.0.len(), 2);
        assert_eq!(state_factor(6, 0.25), 0.25);
        assert_eq!(state_factor(8, 0.25), 0.5);
        assert_eq!(state_factor(0, 0.25), 1.0);
    }

    #[test]
    fn sequences() {
        let mut log = Log::default();
        owner_step_sequence(&mut log);
        assert_eq!(log.0.len(), 4);
        save_two_words(&mut log);
        load_two_words(&mut log);
        assert_eq!(log.0.len(), 10);
        let mut log = Log::default();
        assert_eq!(load_options(true, 111, 222, &mut log), 111);
        assert_eq!(load_options(false, 111, 222, &mut Log::default()), 222);
        assert_eq!(log.0.len(), 12);
    }
}
