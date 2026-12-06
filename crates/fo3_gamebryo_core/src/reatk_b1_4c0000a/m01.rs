//! Constructors and small value bodies (addresses in MAPPING.md).

/// Owner of the pair constructor: two pointer fields with a zeroed
/// word between them, followed by a member whose own constructor
/// zeroes its two words and its flag byte. The member's base-part
/// fields are set by the base constructor, which is a separate body
/// and not part of this target.
pub struct PairOwner {
    pub first: usize,
    pub gap04: i32,
    pub second: usize,
    pub member_a: u32,
    pub member_b: u32,
    pub member_flag: u8,
}

/// Pair constructor: the initializer list stores `first`, zeroes the
/// gap word and stores `second` (in that order); the member is
/// default-constructed (its three fields zeroed); the body then runs
/// the owner's init routine, modelled as the `init_body` seam.
pub fn pair_construct<F>(first: usize, second: usize, mut init_body: F) -> PairOwner
where F: FnMut(&mut PairOwner) {
    let mut owner = PairOwner {
        first,
        gap04: 0,
        second,
        member_a: 0,
        member_b: 0,
        member_flag: 0,
    };
    init_body(&mut owner);
    owner
}

/// Blend-interpolator state: the mid-level constructor receives
/// (c, pointer, b) in that order and stores them as (base_c,
/// base_ptr, base_d); the smart pointer increfs a non-null pointer.
/// The derived constructor then stores `a`, zeroes the next word,
/// the next float, the next pointer and the last float, and the body
/// clears the flag byte.
pub struct BlendState {
    pub flag08: u8,
    pub base_c: f32,
    pub base_ptr: usize,
    pub base_d: f32,
    pub field1c: i32,
    pub field20: i32,
    pub field24: f32,
    pub ptr28: usize,
    pub field2c: f32,
}

pub fn blend_construct<F>(a: i32, b: f32, c: f32, p: usize, mut incref: F) -> BlendState
where F: FnMut(usize) {
    if p != 0 { incref(p); }
    BlendState {
        flag08: 0,
        base_c: c,
        base_ptr: p,
        base_d: b,
        field1c: a,
        field20: 0,
        field24: 0.0,
        ptr28: 0,
        field2c: 0.0,
    }
}

/// Zeroes the whole 0x98-byte data block (a single fill call with
/// value 0 over the block).
pub fn clear_data_block(data: &mut [u8; 0x98]) {
    for byte in data.iter_mut() { *byte = 0; }
}

/// Scales the position by 0.1428767293691635 per component (the
/// product is evaluated in double precision and truncated to float
/// on store, as in the body) and passes it to the singleton seam.
/// A guard first saves the thread-local word and sets it to 0x10;
/// the saved word is restored after the call, in all paths.
pub fn scaled_dispatch<F>(pos: [f32; 3], tls_word: &mut i32, mut call: F)
where F: FnMut([f32; 3], i32) {
    const K: f64 = 0.1428767293691635;
    let saved = *tls_word;
    *tls_word = 0x10;
    let scaled = [
        (pos[0] as f64 * K) as f32,
        (pos[1] as f64 * K) as f32,
        (pos[2] as f64 * K) as f32,
    ];
    call(scaled, *tls_word);
    *tls_word = saved;
}
