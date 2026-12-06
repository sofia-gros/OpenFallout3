//! Small self-contained bodies: constructors, record predicates,
//! reference release walks, copy operations, and formatted descriptions.

/// Canon: the fleeing pathing request constructor sets its threshold
/// field to 128.0.
#[derive(Default)]
pub struct FleeingPathingRequest {
    pub threshold: f32,
}

pub fn new_fleeing_pathing_request() -> FleeingPathingRequest {
    FleeingPathingRequest { threshold: 128.0 }
}

/// Canon: initialise the record in this exact assignment order: two
/// zeroed words, three words copied from the shared constants, then
/// three more zeroed words (the third zeroed word is written after the
/// fourth field position), then flag byte 1 and flag byte 0.
#[derive(Default, PartialEq, Debug)]
pub struct TimedRecord {
    pub word08: i32,
    pub word0c: i32,
    pub word10: i32,
    pub word14: i32,
    pub word18: i32,
    pub word1c: i32,
    pub word20: i32,
    pub word24: i32,
    pub flag28: u8,
    pub flag29: u8,
}

pub fn initialise_timed_record(shared_a: i32, shared_b: i32, shared_c: i32) -> TimedRecord {
    let mut r = TimedRecord::default();
    r.word08 = 0;
    r.word0c = 0;
    r.word10 = shared_a;
    r.word14 = shared_b;
    r.word18 = shared_c;
    r.word20 = 0;
    r.word1c = 0;
    r.word24 = 0;
    r.flag28 = 1;
    r.flag29 = 0;
    r
}

/// Canon: pick between two optional values that carry an unsigned key:
/// both present and equal keys -> the first key; only first -> its key;
/// only second -> its key; neither -> 0.
pub fn pick_shared_key(first: Option<u32>, second: Option<u32>) -> u32 {
    if let (Some(a), Some(b)) = (first, second) {
        if a == b {
            return a;
        }
    }
    if let Some(a) = first {
        if second.is_none() {
            return a;
        }
    }
    if let Some(b) = second {
        if first.is_none() {
            return b;
        }
    }
    0
}

/// Canon: a settings record passes when its key is non-zero, it is
/// enabled, and its value is below 1.0.
pub fn settings_record_is_live(key: u32, enabled: bool, value: f32) -> bool {
    key != 0 && enabled && value < 1.0
}

/// Canon: a table entry passes when it is present and enabled, checked
/// in that order.
pub fn table_entry_is_live(present: bool, enabled: bool) -> bool {
    present && enabled
}

/// Canon: the range descriptor stores the truncated value, whether it
/// reaches the low bound, whether it exceeds the high bound, the three
/// extra bytes in order, and a cleared zero flag, in that order.
#[derive(Default, PartialEq, Debug)]
pub struct RangeDescriptor {
    pub value: u8,
    pub at_least: bool,
    pub greater: bool,
    pub extra_a: u8,
    pub extra_b: u8,
    pub extra_c: u8,
    pub zero: bool,
}

pub fn build_range_descriptor(
    v: u16,
    low: u16,
    high: u16,
    x: u8,
    y: u8,
    z: u8,
) -> RangeDescriptor {
    RangeDescriptor {
        value: v as u8,
        at_least: v >= low,
        greater: v > high,
        extra_a: x,
        extra_b: y,
        extra_c: z,
        zero: false,
    }
}

/// Canon: when the low flag byte is clear and the probe operation
/// (argument 0) succeeds, set flag bit 0. The flag byte tested is the
/// low byte of the flags word.
pub fn set_flag_when_probe_passes<F: FnMut(i32) -> bool>(flags: &mut u32, mut probe: F) {
    if (flags.to_le_bytes()[0] & 1) == 0 && probe(0) {
        *flags |= 1;
    }
}

/// Canon: initialise the embedded state from the value (seam), set the
/// flags word to 2, then set flag bit 0 when the state check (argument
/// false) succeeds.
pub fn initialise_embedded_state<I: FnMut(usize), C: FnMut(bool) -> bool>(
    flags: &mut u32,
    value: usize,
    mut init: I,
    mut check: C,
) {
    init(value);
    *flags = 2;
    if check(false) {
        *flags |= 1;
    }
}

/// Canon: forward the constant 0xfa3 to the inner object's operation.
pub fn forward_constant_to_inner<F: FnMut(i32)>(mut seam: F) {
    seam(0xfa3);
}

/// Canon: stamp the object with the shared tick, clear its elapsed
/// counter, then store the value, in that order.
#[derive(Default)]
pub struct StampedValue {
    pub start: u32,
    pub elapsed: u32,
    pub value: i32,
}

pub fn stamp_value(obj: &mut StampedValue, shared_tick: u32, value: i32) {
    obj.start = shared_tick;
    obj.elapsed = 0;
    obj.value = value;
}

/// Canon: store value - 5 into the field; when that goes negative,
/// replace it with the aspect provider's result truncated to int.
pub fn set_value_or_aspect<F: FnMut() -> f32>(field: &mut i32, value: i32, mut aspect: F) {
    *field = value - 5;
    if *field < 0 {
        *field = aspect() as i32;
    }
}

/// Canon: string comparison helper. When the other text exists: if our
/// text exists, return the raw comparison result; when the other text
/// is absent and ours is too, return 0; otherwise return
/// (other-is-absent as int) * 2 - 1.
pub fn compare_optional_text<F: FnMut(&str, &str) -> i32>(
    text: Option<&str>,
    other: Option<&str>,
    mut raw_compare: F,
) -> i32 {
    if let Some(o) = other {
        if let Some(t) = text {
            return raw_compare(t, o);
        }
    } else if text.is_none() {
        return 0;
    }
    (other.is_none() as i32) * 2 - 1
}

/// Canon: the text predicate is true exactly when the comparison above
/// returns non-zero.
pub fn text_differs<F: FnMut(&str, &str) -> i32>(
    text: Option<&str>,
    other: Option<&str>,
    raw_compare: F,
) -> bool {
    compare_optional_text(text, other, raw_compare) != 0
}

/// A reference-counted record used by the release walk.
#[derive(Default)]
pub struct CountedRef {
    pub references: i64,
    pub destroyed: bool,
}

impl CountedRef {
    /// Canon: decrement the count; when it reaches zero, run the
    /// destroy operation (modelled by the destroyed flag).
    pub fn release(&mut self) {
        self.references -= 1;
        if self.references == 0 {
            self.destroyed = true;
        }
    }
}

/// Canon: walk count records in order, releasing each present object;
/// the cursor advances by one record per step regardless.
pub fn release_record_objects(records: &mut [Option<CountedRef>]) {
    for slot in records.iter_mut() {
        if let Some(obj) = slot {
            obj.release();
        }
    }
}

/// Canon: when the owned data exists, release its embedded reference;
/// the destroy step runs inside the release when the count hits zero.
pub fn release_owned_data(data: Option<&mut CountedRef>) {
    if let Some(r) = data {
        r.release();
    }
}

/// Canon: copy the base part through the base-copy operation (seam),
/// then copy the four trailing floats in order.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct TrailingFloats {
    pub b0: f32,
    pub b4: f32,
    pub b8: f32,
    pub bc: f32,
}

pub fn copy_state_with_trailing<F: FnMut()>(
    source: &TrailingFloats,
    dest: &mut TrailingFloats,
    mut copy_base: F,
) {
    copy_base();
    dest.b0 = source.b0;
    dest.b4 = source.b4;
    dest.b8 = source.b8;
    dest.bc = source.bc;
}

/// Canon: copy the two blend inputs into the stored pair, run the blend
/// operation writing into the output (seam), and return the output.
pub fn blend_into_output<T: Clone, F: FnMut(&T, &T) -> T>(
    stored: &mut (T, T),
    first: &T,
    second: &T,
    mut blend: F,
) -> T {
    stored.0 = first.clone();
    stored.1 = second.clone();
    blend(first, second)
}

/// Canon: format the description through the formatting operation
/// (seam receives buffer capacity and the three stored words in order)
/// and return true.
pub fn describe_with_three_words<F: FnMut(&mut [u8], u32, i32, i32, i32)>(
    buffer: &mut [u8],
    capacity: u32,
    word_a: i32,
    word_b: i32,
    word_c: i32,
    mut format: F,
) -> bool {
    format(buffer, capacity, word_a, word_b, word_c);
    true
}

/// Canon: toggle handling over the shared item list: when the global
/// flag differs from the requested state, walk the list in order and
/// for each present item call its enable operation with true when
/// enabling, else its disable operation with true; finally store the
/// requested state into the global flag.
pub struct ToggleItem {
    pub enable_calls: Vec<bool>,
    pub disable_calls: Vec<bool>,
}

impl ToggleItem {
    pub fn new() -> Self {
        ToggleItem { enable_calls: Vec::new(), disable_calls: Vec::new() }
    }
}

pub fn apply_toggle_to_list(
    global_flag: &mut bool,
    enabled: bool,
    items: &mut [Option<ToggleItem>],
) {
    if *global_flag != enabled {
        for slot in items.iter_mut() {
            if let Some(item) = slot {
                if enabled {
                    item.enable_calls.push(true);
                } else {
                    item.disable_calls.push(true);
                }
            }
        }
        *global_flag = enabled;
    }
}

/// Canon: construct the owned state by initialising its embedded state
/// (seam) and clearing both link fields; returns the constructed value.
#[derive(Default)]
pub struct OwnedState {
    pub first_link: Option<usize>,
    pub last_link: Option<usize>,
    pub initialised: bool,
}

pub fn construct_owned_state() -> OwnedState {
    let mut s = OwnedState::default();
    s.initialised = true;
    s.first_link = None;
    s.last_link = None;
    s
}

/// Canon: copy the four-component vector into the stored value.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct IntVector4 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub w: i32,
}

pub fn store_vector(stored: &mut IntVector4, source: &IntVector4) {
    *stored = *source;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn flee_and_timed() {
        assert_eq!(new_fleeing_pathing_request().threshold, 128.0);
        let r = initialise_timed_record(10, 20, 30);
        assert_eq!((r.word10, r.word14, r.word18), (10, 20, 30));
        assert_eq!((r.word08, r.word0c, r.word1c, r.word20, r.word24), (0, 0, 0, 0, 0));
        assert_eq!((r.flag28, r.flag29), (1, 0));
    }

    #[test]
    fn pick_key_cases() {
        assert_eq!(pick_shared_key(Some(5), Some(5)), 5);
        assert_eq!(pick_shared_key(Some(5), None), 5);
        assert_eq!(pick_shared_key(None, Some(7)), 7);
        assert_eq!(pick_shared_key(None, None), 0);
        assert_eq!(pick_shared_key(Some(5), Some(6)), 0);
    }

    #[test]
    fn predicates_and_descriptor() {
        assert!(settings_record_is_live(1, true, 0.5));
        assert!(!settings_record_is_live(0, true, 0.5));
        assert!(!settings_record_is_live(1, true, 1.0));
        assert!(table_entry_is_live(true, true));
        assert!(!table_entry_is_live(true, false));
        let d = build_range_descriptor(300, 10, 200, 1, 2, 3);
        assert_eq!(d.value, 44);
        assert!(d.at_least && d.greater && !d.zero);
        assert_eq!((d.extra_a, d.extra_b, d.extra_c), (1, 2, 3));
    }

    #[test]
    fn flag_probe_and_embedded() {
        let mut flags = 0u32;
        set_flag_when_probe_passes(&mut flags, |a| { assert_eq!(a, 0); true });
        assert_eq!(flags, 1);
        set_flag_when_probe_passes(&mut flags, |_| panic!("probe must be short-circuited"));
        let mut f2 = 0u32;
        initialise_embedded_state(&mut f2, 9, |v| assert_eq!(v, 9), |b| { assert!(!b); true });
        assert_eq!(f2, 3);
    }

    #[test]
    fn stamp_and_aspect_field() {
        let mut o = StampedValue::default();
        stamp_value(&mut o, 123, -4);
        assert_eq!((o.start, o.elapsed, o.value), (123, 0, -4));
        let mut field = 0;
        set_value_or_aspect(&mut field, 10, || 99.0);
        assert_eq!(field, 5);
        set_value_or_aspect(&mut field, 3, || 42.9);
        assert_eq!(field, 42);
        forward_constant_to_inner(|v| assert_eq!(v, 0xfa3));
    }

    #[test]
    fn text_compare_cases() {
        assert_eq!(compare_optional_text(Some("a"), Some("b"), |a, b| a.cmp(b) as i32 * 0 + if a == b { 0 } else { -1 }), -1);
        assert_eq!(compare_optional_text(None, None, |_, _| 99), 0);
        assert_eq!(compare_optional_text(Some("a"), None, |_, _| 99), 1);
        assert_eq!(compare_optional_text(None, Some("b"), |_, _| 99), -1);
        assert!(text_differs(Some("a"), None, |_, _| 0));
    }

    #[test]
    fn release_walk() {
        let mut recs = vec![
            Some(CountedRef { references: 1, destroyed: false }),
            None,
            Some(CountedRef { references: 2, destroyed: false }),
        ];
        release_record_objects(&mut recs);
        assert!(recs[0].as_ref().unwrap().destroyed);
        assert!(!recs[2].as_ref().unwrap().destroyed);
        assert_eq!(recs[2].as_ref().unwrap().references, 1);
        let mut single = CountedRef { references: 1, destroyed: false };
        release_owned_data(Some(&mut single));
        assert!(single.destroyed);
        release_owned_data(None);
    }

    #[test]
    fn copy_blend_describe_toggle() {
        let src = TrailingFloats { b0: 1.0, b4: 2.0, b8: 3.0, bc: 4.0 };
        let mut dst = TrailingFloats::default();
        let base = Cell::new(0);
        copy_state_with_trailing(&src, &mut dst, || base.set(1));
        assert_eq!(dst, src);
        assert_eq!(base.get(), 1);
        let mut stored = (0i32, 0i32);
        let out = blend_into_output(&mut stored, &3, &4, |a, b| a + b);
        assert_eq!(out, 7);
        assert_eq!(stored, (3, 4));
        let mut buf = [0u8; 8];
        assert!(describe_with_three_words(&mut buf, 8, 1, 2, 3, |_, cap, a, b, c| {
            assert_eq!((cap, a, b, c), (8, 1, 2, 3));
        }));
        let mut flag = false;
        let mut items = vec![Some(ToggleItem::new()), None, Some(ToggleItem::new())];
        apply_toggle_to_list(&mut flag, true, &mut items);
        assert!(flag);
        assert_eq!(items[0].as_ref().unwrap().enable_calls, vec![true]);
        apply_toggle_to_list(&mut flag, true, &mut items);
        assert_eq!(items[0].as_ref().unwrap().enable_calls.len(), 1);
        let s = construct_owned_state();
        assert!(s.initialised && s.first_link.is_none() && s.last_link.is_none());
        let mut v = IntVector4::default();
        store_vector(&mut v, &IntVector4 { x: 1, y: 2, z: 3, w: 4 });
        assert_eq!(v.w, 4);
    }
}

/// Canon: format the description with the three words stored at the
/// first field group (offsets 0x38, 0x3c, 0x40) and return true.
pub fn describe_first_group<F: FnMut(&mut [u8], u32, i32, i32, i32)>(
    buffer: &mut [u8],
    capacity: u32,
    words: [i32; 3],
    format: F,
) -> bool {
    describe_with_three_words(buffer, capacity, words[0], words[1], words[2], format)
}

/// Canon: format the description with the three words stored at the
/// second field group (offsets 0x34, 0x38, 0x3c) and return true.
pub fn describe_second_group<F: FnMut(&mut [u8], u32, i32, i32, i32)>(
    buffer: &mut [u8],
    capacity: u32,
    words: [i32; 3],
    format: F,
) -> bool {
    describe_with_three_words(buffer, capacity, words[0], words[1], words[2], format)
}

/// Canon: format the description with the block coordinates and level
/// stored in the task and return true.
pub fn describe_block_task<F: FnMut(&mut [u8], u32, i32, i32, i32)>(
    buffer: &mut [u8],
    capacity: u32,
    block_x: i32,
    block_y: i32,
    level: i32,
    format: F,
) -> bool {
    describe_with_three_words(buffer, capacity, block_x, block_y, level, format)
}
