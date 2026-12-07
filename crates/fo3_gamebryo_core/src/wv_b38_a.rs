//! Small field stores, getters, and value constructors drafted from
//! the 0x00de0000 canon block (ledger G351).

/// Record with a float field at offset 0x04.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatAt04 {
    pub word00: i32,
    pub value04: f32,
}

/// Original addresses 0x00def530 and 0x00a77a30 (same trace at both):
/// store the float argument into the field at offset 0x04.
pub fn store_value_at_04(target: &mut FloatAt04, value: f32) {
    target.value04 = value;
}

/// Original address 0x00a77a30: identical trace to 0x00def530.
pub fn store_value_at_04_twin(target: &mut FloatAt04, value: f32) {
    target.value04 = value;
}

/// Two float fields at offsets 0x00 and 0x04.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatPair {
    pub first: f32,
    pub second: f32,
}

/// Original addresses 0x00def540 and 0x00a77a40 (same trace at both):
/// store a into offset 0x00, then b into offset 0x04.
pub fn store_pair_at_00_04(target: &mut FloatPair, a: f32, b: f32) {
    target.first = a;
    target.second = b;
}

/// Original address 0x00a77a40: identical trace to 0x00def540.
pub fn store_pair_at_00_04_twin(target: &mut FloatPair, a: f32, b: f32) {
    target.first = a;
    target.second = b;
}

/// Four float words at offsets 0x00, 0x04, 0x08, 0x0c.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4Words {
    pub word00: f32,
    pub word04: f32,
    pub word08: f32,
    pub word0c: f32,
}

/// Original addresses 0x00def550 and 0x00a77a50 (same trace at both):
/// store x, y, z, w into the four words in order.
pub fn set_vec4_words(x: f32, y: f32, z: f32, w: f32, vec: &mut Vec4Words) {
    vec.word00 = x;
    vec.word04 = y;
    vec.word08 = z;
    vec.word0c = w;
}

/// Original address 0x00a77a50: identical trace to 0x00def550.
pub fn set_vec4_words_twin(x: f32, y: f32, z: f32, w: f32, vec: &mut Vec4Words) {
    vec.word00 = x;
    vec.word04 = y;
    vec.word08 = z;
    vec.word0c = w;
}

/// Original address 0x00df30a0: store the value through the pointer.
pub fn store_through_pointer(target: &mut i32, value: i32) {
    *target = value;
}

/// Object whose first field is an int at offset 0x00.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntAt00 {
    pub word00: i32,
}

/// Original address 0x00df30b0: store the value into offset 0x00.
pub fn store_word00(target: &mut IntAt00, value: i32) {
    target.word00 = value;
}

/// Original address 0x00df30c0: store the value into offset 0x00.
pub fn store_word00_self(target: &mut IntAt00, value: i32) {
    target.word00 = value;
}

/// Original address 0x00df30d0: copy the source element over the
/// destination element at the given index.
pub fn copy_pair_at_index<T: Copy>(dst: &mut [T], index: u32, src: &T) {
    dst[index as usize] = *src;
}

/// Original address 0x00df3140: copy the source element over the
/// destination element at the given index.
pub fn copy_pair_to_index<T: Copy>(dst: &mut [T], index: u32, src: &T) {
    dst[index as usize] = *src;
}

/// Original address 0x00df30f0: copy the source 4-lane vector over the
/// destination element at the given index.
pub fn copy_vec4_at_index(dest: &mut [[f32; 4]], index: i32, source: &[f32; 4]) {
    dest[index as usize] = *source;
}

/// Original address 0x00a6ab50: assemble a 4-vector from the fields at
/// offsets 0x60, 0x64, 0x68, 0x6c, in that order.
pub fn assemble_quad(fields60_6c: &[f32; 4]) -> [f32; 4] {
    *fields60_6c
}

/// Original address 0x00a6ab70: copy the four stat ints (offsets 0x00,
/// 0x04, 0x08, 0x0c of the stats block) into out[0..4], in order.
pub fn copy_stats_to(stats: &[i32; 4], out: &mut [i32]) {
    out[0] = stats[0];
    out[1] = stats[1];
    out[2] = stats[2];
    out[3] = stats[3];
}

/// Original address 0x00a6abd0: copy the four words into out[0..4];
/// the last two words are loaded as one 64-bit tail starting at the
/// third word, which preserves their order and values.
pub fn copy_vec4_words_to(words: &[u32; 4], out: &mut [u32]) {
    out[0] = words[0];
    out[1] = words[1];
    out[2] = words[2];
    out[3] = words[3];
}

/// Original address 0x00a6b9d0: return the stored 4-vector value.
pub fn stored_vec4(value: &[f32; 4]) -> [f32; 4] {
    *value
}

/// Original address 0x00a6b9f0: return the 4-vector stored at offset
/// 0x70.
pub fn vec4_at_70(value: &[f32; 4]) -> [f32; 4] {
    *value
}

/// Original address 0x00df8920: return the stored float field.
pub fn stored_float(value: f32) -> f32 {
    value
}

/// Two 4-vectors at offsets 0x60 and 0x70.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VecPair60_70 {
    pub vec60: [f32; 4],
    pub vec70: [f32; 4],
}

/// Original address 0x00de1210: construction zeroes the vector at
/// offset 0x60 first, then the vector at offset 0x70.
pub fn new_vec_pair60_70() -> VecPair60_70 {
    let mut obj = VecPair60_70::default();
    obj.vec60 = [0.0; 4];
    obj.vec70 = [0.0; 4];
    obj
}

/// Object with one 4-vector extra field.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExtraVec {
    pub extra: [f32; 4],
}

/// Original address 0x00de1fc0: construction zeroes the extra vector.
pub fn new_extra_vec() -> ExtraVec {
    let mut obj = ExtraVec::default();
    obj.extra = [0.0; 4];
    obj
}

/// Counter state with two scalar floats and two 4-vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CountVecState {
    pub value_a: f32,
    pub item_count: u32,
    pub value_b: f32,
    pub vec_a: [f32; 4],
    pub vec_b: [f32; 4],
}

/// Original address 0x00de5450: construction stores, in order,
/// value_a = 0.0, item_count = 0, value_b = 0.0, then zeroes vec_a
/// and vec_b.
pub fn new_count_vec_state() -> CountVecState {
    let mut obj = CountVecState::default();
    obj.value_a = 0.0;
    obj.item_count = 0;
    obj.value_b = 0.0;
    obj.vec_a = [0.0; 4];
    obj.vec_b = [0.0; 4];
    obj
}

/// Object with a single array-length field.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrayLengthState {
    pub array_length: i32,
}

/// Original address 0x00df3110: construction sets the array length
/// to 0.
pub fn new_array_length_state() -> ArrayLengthState {
    let mut obj = ArrayLengthState::default();
    obj.array_length = 0;
    obj
}

/// Record reset by the 0x00df64d0 trace.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResetRecord {
    pub word_00: i32,
    pub word_10: i32,
    pub half_20: u16,
    pub half_22: u16,
    pub word_24: i32,
    pub word_28: i32,
}

/// Original address 0x00df64d0: only when the record exists and the
/// flag is nonzero, store in this order: half at 0x20 = 0, half at
/// 0x22 = 0, word at 0x24 = 0, word at 0x28 = 0, word at 0x00 = 1,
/// word at 0x10 = 0.
pub fn reset_record(record: Option<&mut ResetRecord>, flag: i32) {
    if let Some(r) = record {
        if flag != 0 {
            r.half_20 = 0;
            r.half_22 = 0;
            r.word_24 = 0;
            r.word_28 = 0;
            r.word_00 = 1;
            r.word_10 = 0;
        }
    }
}

/// Original address 0x00df7210: write 1 into the out byte when the
/// field at offset 0x14 (reached through the field at offset 0x10)
/// is greater than 0, else 0.
pub fn write_positive_flag(field14: i32, out: &mut u8) {
    *out = (field14 > 0) as u8;
}

/// Spawned state built by the 0x00dfc850 trace: a base value plus
/// three volatile int fields at offsets 0x160, 0x164, 0x168.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpawnedState {
    pub base_value: i32,
    pub field_160: i32,
    pub field_164: i32,
    pub field_168: i32,
}

/// Original address 0x00dfc850: construction takes the base value,
/// then stores 0 at 0x160, 0 at 0x164, and 0x80000000 at 0x168.
pub fn new_spawned_state(base_value: i32) -> SpawnedState {
    let mut obj = SpawnedState::default();
    obj.base_value = base_value;
    obj.field_160 = 0;
    obj.field_164 = 0;
    obj.field_168 = 0x8000_0000u32 as i32;
    obj
}
