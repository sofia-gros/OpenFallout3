//! Sixth batch: bit-vector resize, worker wait, blend defaults,
//! guarded virtual calls, child-flag handling, and assorted
//! constructor bodies.

/// Bit-vector resize: the word count is (size + 31) / 32 with wrapping
/// arithmetic; surplus words are dropped, the size stored, and the
/// last word masked to the remaining bit count when there is one.
/// (The over-limit check can never fire for a 32-bit size, exactly as
/// in the original, where the noreturn error raiser is unreachable.)
pub struct BitVector {
    pub size: u32,
    pub words: Vec<u32>,
}

pub fn resize_bit_vector(state: &mut BitVector, size: u32) {
    let words = size.wrapping_add(31) / 32;
    if (words as usize) < state.words.len() {
        state.words.truncate(words as usize);
    }
    state.size = size;
    let mut size = size;
    size %= 32;
    if size > 0 {
        state.words[(words - 1) as usize] &= (1u32 << size) - 1;
    }
}

/// Exchange: the value is handed to the store seam, a fresh value is
/// fetched through the seam, and that is the result.
pub fn exchange_value<T>(value: T, store: &mut dyn FnMut(T), fetch: &mut dyn FnMut() -> T) -> T {
    store(value);
    fetch()
}

/// Worker wait: with a worker present, states 1 and 2 first move to
/// state 3; then states 2 and 3 wait in 10 ms sleeps until the
/// completed byte is set.
pub fn wait_for_worker(
    worker_present: bool,
    state: &mut i32,
    completed: &dyn Fn() -> bool,
    sleep: &mut dyn FnMut(u32),
) {
    if worker_present {
        if *state == 1 || *state == 2 {
            *state = 3;
        }
        if *state == 2 || *state == 3 {
            while !completed() {
                sleep(10);
            }
        }
    }
}

/// Blend-parameter defaults, in the original's assignment order. The
/// one global float is supplied by the caller; fields the body never
/// writes keep the model's zero initialisation.
#[derive(Default, PartialEq)]
pub struct BlendParams {
    pub byte_at_00: u8,
    pub float_at_04: f32,
    pub word_at_08: i32,
    pub word_at_0c: i32,
    pub word_at_10: i32,
    pub word_at_14: i32,
    pub word_at_18: i32,
    pub word_at_1c: i32,
    pub float_at_20: f32,
    pub float_at_24: f32,
    pub float_at_28: f32,
    pub word_at_2c: i32,
    pub word_at_30: i32,
    pub word_at_34: i32,
    pub word_at_38: i32,
    pub word_at_3c: i32,
    pub word_at_40: i32,
    pub word_at_44: i32,
    pub word_at_48: i32,
    pub word_at_4c: i32,
}

pub fn blend_params(global_float: f32) -> BlendParams {
    let mut p = BlendParams::default();
    p.float_at_04 = 1.0;
    p.byte_at_00 = 1;
    p.word_at_0c = 2;
    p.word_at_14 = 0;
    p.word_at_18 = 0;
    p.word_at_1c = 0;
    p.float_at_20 = 0.5;
    p.float_at_24 = global_float;
    p.word_at_2c = 1;
    p.word_at_38 = 3;
    p.float_at_28 = 0.8;
    p.word_at_3c = 4;
    p.word_at_40 = 0;
    p.word_at_44 = 0;
    p.word_at_48 = 0;
    p.word_at_4c = 0;
    p
}

/// Guarded pair dispatch: only when the member flag is set and both
/// pointed-to values are present does the virtual seam run, with the
/// first value and the second slot's value, in that order.
pub fn guarded_pair_dispatch(
    member_flag: bool,
    first: Option<usize>,
    second_slot: Option<usize>,
    flag: bool,
    dispatch: &mut dyn FnMut(usize, usize, bool) -> bool,
) -> bool {
    let flag_tmp = member_flag;
    if flag_tmp && first.is_some() && second_slot.is_some() {
        return dispatch(first.unwrap(), second_slot.unwrap(), flag);
    }
    false
}

/// Value store + notify: the short at offset 0x18 is stored, the float
/// at 0x24 is read back, and the method seam is called with it.
pub struct StoreNotify {
    pub value_at_18: u16,
    pub parameter_at_24: f32,
}

pub fn store_and_notify(state: &mut StoreNotify, value: u16, method: &mut dyn FnMut(f32)) {
    state.value_at_18 = value;
    let f = state.parameter_at_24;
    method(f);
}

/// Same shape on a state whose notify is the virtual seam: store the
/// input into the value field, then notify with the parameter field.
pub struct ValueNotify {
    pub value: u16,
    pub parameter: f32,
}

pub fn set_value_and_notify(state: &mut ValueNotify, input: u16, notify: &mut dyn FnMut(f32)) {
    state.value = input;
    notify(state.parameter);
}

/// Value source read: when enabled, the get seam fills the value and
/// its result is returned with the value written out either way; when
/// disabled, the output is zeroed and the result false.
pub fn read_value_source(
    enabled: bool,
    out: &mut u32,
    get_value: &mut dyn FnMut() -> (bool, u32),
) -> bool {
    let result;
    if enabled {
        let (r, value) = get_value();
        result = r;
        *out = value;
    } else {
        result = false;
        *out = 0;
    }
    result
}

/// Volatile-target dispatch: the current target token is read once;
/// when present, its dispatch seam runs with the value.
pub fn dispatch_to_current(
    target: Option<usize>,
    value: usize,
    dispatch: &mut dyn FnMut(usize, usize),
) {
    let current = target;
    if let Some(current) = current {
        dispatch(current, value);
    }
}

/// Sound restart: only with a valid id and a non-zero parameter does
/// anything run — the global callback (when installed) with the
/// parameter, then the manager obtain, then the object's post seam.
pub fn restart_sound(
    id: i32,
    param: i32,
    callback: Option<&mut dyn FnMut(i32)>,
    obtain: &mut dyn FnMut(i32, i32) -> usize,
    post: &mut dyn FnMut(usize),
) {
    if id != -1 && param != 0 {
        if let Some(callback) = callback {
            callback(param);
        }
        let result = obtain(id, param);
        post(result);
    }
}

/// Child-flag handling: a child whose flags8 has bit 0x8000 is
/// destroyed with flag 1 and the function returns; otherwise the
/// child's flags10 loses bit 0x200 and gains bit 0x10.
pub struct ChildState {
    pub flags8: u32,
    pub flags10: u32,
}

pub fn handle_child_flags(
    child: Option<&mut ChildState>,
    destroy: &mut dyn FnMut(i32),
) {
    if let Some(c) = child {
        if (c.flags8 & 0x8000) != 0 {
            destroy(1);
            return;
        }
        c.flags10 &= !0x200;
        c.flags10 |= 0x10;
    }
}

/// Range apply: every element of the range receives the value through
/// the apply seam, in order (do-while over a non-empty range).
pub fn apply_to_range<T>(range: &[T], value: i32, apply: &mut dyn FnMut(&T, i32)) {
    if !range.is_empty() {
        for item in range {
            apply(item, value);
        }
    }
}

/// Masked range check between the two float fields and a value:
/// gated by the mask word (a zero mask word or zero mask passes the
/// gate), values within 0.09375 are always inside, and outside that
/// band the value must not lie strictly beyond either endpoint in the
/// direction of travel.
pub struct RangeGate {
    pub low: f32,
    pub high: f32,
    pub mask_word: u32,
}

fn abs_float(d: f32) -> f32 {
    if d < 0.0 {
        (d as f64 * -1.0) as f32
    } else {
        d
    }
}

pub fn range_gate_check(gate: &RangeGate, mask: u32, val: f32) -> bool {
    if (mask & gate.mask_word) != 0 || gate.mask_word == 0 || mask == 0 {
        let diff = gate.high - gate.low;
        if !(abs_float(diff) >= 0.09375) {
            return true;
        }
        if (gate.low < gate.high && (gate.low > val || gate.high < val))
            || (gate.low > gate.high && gate.low > val && gate.high < val)
        {
            return false;
        }
        return true;
    }
    false
}

/// Cache-aware construction: a cache hit goes to the copy seam; a
/// miss runs build, then the 500-size seam, then creates and stores
/// the new entry through the cache seams.
pub fn construct_with_cache(
    name: usize,
    self_token: usize,
    lookup: &mut dyn FnMut(usize) -> Option<usize>,
    build: &mut dyn FnMut(usize),
    size_to_500: &mut dyn FnMut(),
    create: &mut dyn FnMut(usize) -> usize,
    store: &mut dyn FnMut(usize, usize),
    copy_from: &mut dyn FnMut(usize),
) {
    let cached = lookup(name);
    match cached {
        None => {
            build(name);
            size_to_500();
            let created = create(self_token);
            store(name, created);
        }
        Some(cached) => {
            copy_from(cached);
        }
    }
}

/// Game-sound construction: the path is copied (or the 260-byte path
/// zeroed when absent), the listed fields are zeroed in the original's
/// order, the shared triple is stored, the stream block is zeroed and
/// its fifth word allocated (0x12 bytes) through the heap seam, and
/// the frequency fields take their defaults 600/1400/2600/5000.
#[derive(Default, PartialEq)]
pub struct GameSound {
    pub path: String,
    pub field_198: i32,
    pub field_19c: i32,
    pub field_1a0: i32,
    pub field_1c8: i32,
    pub field_1d0: i32,
    pub field_1d4: i32,
    pub field_1d8: i32,
    pub field_1dc: i32,
    pub field_204: i32,
    pub field_208: i32,
    pub field_224: u8,
    pub field_228: i32,
    pub field_22c: i32,
    pub triple: [i32; 3],
    pub stream: [i32; 9],
    pub freq_20c: i16,
    pub freq_20e: i16,
    pub freq_210: i16,
    pub freq_212: i16,
    pub freq_214: i16,
}

pub fn construct_game_sound(
    source: Option<&str>,
    triple: [i32; 3],
    allocate: &mut dyn FnMut(u32) -> i32,
) -> GameSound {
    let mut s = GameSound::default();
    match source {
        Some(source) => {
            s.path = source.to_string();
        }
        None => {
            s.path = String::new();
        }
    }
    s.field_1dc = 0;
    s.field_19c = 0;
    s.field_1a0 = 0;
    s.field_1d4 = 0;
    s.field_1d8 = 0;
    s.field_1d0 = 0;
    s.field_198 = 0;
    s.field_204 = 0;
    s.field_208 = 0;
    s.field_224 = 0;
    s.triple = triple;
    s.stream = [0; 9];
    s.stream[4] = allocate(0x12);
    s.field_1c8 = 0;
    s.freq_20c = 0;
    s.freq_20e = 600;
    s.freq_210 = 1400;
    s.freq_212 = 2600;
    s.freq_214 = 5000;
    s.field_228 = 0;
    s.field_22c = 0;
    s
}

/// Base-sound construction: installs the table token, zeroes the
/// three words at 0x18c/0x190/0x194 (in the order 194, 18c, 190),
/// then runs the global init seam.
pub struct BaseSound {
    pub table: usize,
    pub word_at_18c: i32,
    pub word_at_190: i32,
    pub word_at_194: i32,
}

pub fn construct_base_sound(
    state: &mut BaseSound,
    table_token: usize,
    global_init: &mut dyn FnMut(),
) {
    state.table = table_token;
    state.word_at_194 = 0;
    state.word_at_18c = 0;
    state.word_at_190 = 0;
    global_init();
}

/// Pointer-state construction: the float value zeroes, the table
/// token installs, and the input pointer is stored.
pub struct PointerState {
    pub table: usize,
    pub value: f32,
    pub pointer: usize,
}

pub fn construct_pointer_state(
    state: &mut PointerState,
    table_token: usize,
    input: usize,
) {
    state.value = 0.0;
    state.table = table_token;
    state.pointer = input;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_vector_resize() {
        let mut bv = BitVector {
            size: 0,
            words: vec![0xffff_ffff; 4],
        };
        resize_bit_vector(&mut bv, 40);
        assert_eq!(bv.size, 40);
        assert_eq!(bv.words.len(), 2);
        assert_eq!(bv.words[1], 0xff);
        resize_bit_vector(&mut bv, 32);
        assert_eq!(bv.words.len(), 1);
    }

    #[test]
    fn wait_states() {
        let mut state = 1;
        let mut sleeps = 0;
        wait_for_worker(true, &mut state, &|| true, &mut |ms| {
            assert_eq!(ms, 10);
            sleeps += 1;
        });
        assert_eq!(state, 3);
        assert_eq!(sleeps, 0);
        let mut state2 = 0;
        wait_for_worker(true, &mut state2, &|| false, &mut |_| sleeps += 1);
        assert_eq!(sleeps, 0);
    }

    #[test]
    fn blend_defaults() {
        let p = blend_params(0.25);
        assert_eq!(p.float_at_04, 1.0);
        assert_eq!(p.byte_at_00, 1);
        assert_eq!(p.word_at_0c, 2);
        assert_eq!(p.float_at_20, 0.5);
        assert_eq!(p.float_at_24, 0.25);
        assert_eq!(p.float_at_28, 0.8);
        assert_eq!(p.word_at_38, 3);
        assert_eq!(p.word_at_3c, 4);
    }

    #[test]
    fn range_gate() {
        let gate = RangeGate { low: 0.0, high: 1.0, mask_word: 0 };
        assert!(range_gate_check(&gate, 5, 0.5));
        assert!(!range_gate_check(&gate, 5, 2.0));
        let gated = RangeGate { low: 0.0, high: 1.0, mask_word: 2 };
        assert!(!range_gate_check(&gated, 1, 0.5));
        let near = RangeGate { low: 0.0, high: 0.05, mask_word: 0 };
        assert!(range_gate_check(&near, 1, 100.0));
    }

    #[test]
    fn child_flags_and_game_sound() {
        let mut child = ChildState { flags8: 0, flags10: 0x200 };
        handle_child_flags(Some(&mut child), &mut |_| panic!("no destroy"));
        assert_eq!(child.flags10, 0x10);
        let mut child2 = ChildState { flags8: 0x8000, flags10: 0 };
        let mut destroyed = 0;
        handle_child_flags(Some(&mut child2), &mut |f| {
            assert_eq!(f, 1);
            destroyed += 1;
        });
        assert_eq!(destroyed, 1);

        let s = construct_game_sound(Some("a.wav"), [1, 2, 3], &mut |size| {
            assert_eq!(size, 0x12);
            77
        });
        assert_eq!(s.path, "a.wav");
        assert_eq!(s.stream[4], 77);
        assert_eq!(s.freq_20e, 600);
        assert_eq!(s.freq_214, 5000);
        assert_eq!(s.triple, [1, 2, 3]);
    }
}
