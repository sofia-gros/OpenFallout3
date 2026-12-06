//! Constructors, destructors and small forwarding bodies.

pub struct StubState { pub field: i32 }

/// Zeroes the field, then notifies through the seam.
pub fn stub_construct<FE: FnMut(&str)>(state: &mut StubState, mut ev: FE) {
    state.field = 0;
    ev("notify");
}

pub struct DtorState { pub table_tag: i32 }

/// Scalar-deleting destructor shape: install the class tag, run the
/// base step, and only when flags & 1 free the object. Returns this.
pub fn deleting_dtor<FE: FnMut(&str)>(state: &mut DtorState, flags: u32, tag: i32, mut ev: FE) -> i32 {
    state.table_tag = tag;
    ev("base");
    if (flags & 1) != 0 { ev("free"); }
    tag
}

pub struct PairState { pub tag: i32, pub first: i32, pub second: i32 }

/// Pair constructor: base init with 0, store first, install the tag,
/// store second; returns this (modelled by the mutated state).
pub fn pair_construct<FE: FnMut(&str)>(state: &mut PairState, first: i32, second: i32, tag: i32, mut ev: FE) {
    ev("init:0");
    state.first = first;
    state.tag = tag;
    state.second = second;
}

pub struct TypedState { pub tag: i32, pub kind: u8, pub data: [u8; 0x98] }

/// Typed constructor: base step, install tag, set type byte 0x53,
/// zero the 0x98-byte payload.
pub fn typed_construct<FE: FnMut(&str)>(state: &mut TypedState, tag: i32, mut ev: FE) {
    ev("base");
    state.tag = tag;
    state.kind = 0x53;
    state.data = [0; 0x98];
}

pub struct InitValues { pub flags06: u16, pub tag: i32, pub values: [f32; 4], pub flags28: u32 }

/// Value constructor: flag word 1, tag installed, two zero ints and
/// the 0x80000000 flag, four zero floats.
pub fn init_values(tag: i32) -> InitValues {
    InitValues { flags06: 1, tag, values: [0.0; 4], flags28: 0x8000_0000 }
}

pub struct BlockState { pub tag_final: bool, pub kind: i32, pub count: i32 }

/// Block constructor: first tag, kind 0x25, count 0, allocate 148
/// bytes, zero 0x25 dwords through the seam, then the second tag.
pub fn block_construct<FE: FnMut(&str)>(mut ev: FE) -> BlockState {
    ev("alloc:148");
    ev("zero:37");
    BlockState { tag_final: true, kind: 0x25, count: 0 }
}

pub struct HashState { pub bucket_count: usize, pub extra: (i32, i32) }

/// Hash-table constructor: base allocates bucket_count (37) buckets
/// and zeroes them; the derived part zeroes its two fields.
pub fn hash_construct<FE: FnMut(&str)>(mut ev: FE) -> HashState {
    ev("alloc:148");
    ev("zero");
    HashState { bucket_count: 37, extra: (0, 0) }
}

pub struct BufferState { pub count: i32, pub enabled: u8 }

/// Buffer constructor: store count and enabled, allocate count * 4
/// bytes with the caller's allocation tag, zero the buffer.
pub fn buffer_construct<FE: FnMut(&str)>(count: i32, enabled: u8, alloc_tag: u32, mut ev: FE) -> BufferState {
    let bytes = count * 4;
    ev(&format!("alloc:{bytes}:{alloc_tag}"));
    ev(&format!("zero:{bytes}"));
    BufferState { count, enabled }
}

/// Global-object construction under an allocation-tag scope (0x2c):
/// set tag, create, restore tag, store the pointer (event).
pub fn global_construct<FE: FnMut(&str)>(mut ev: FE) {
    ev("tag:44");
    ev("create");
    ev("tag_restore");
    ev("store");
}

/// Array release: only when the sign bit of capacity_and_flags is
/// clear, free data with capacity (masked to 0x3fffffff) and tag 0x17
/// through the heap seam resolved from the global index.
pub fn array_free<FE: FnMut(&str)>(capacity_and_flags: i32, data: Option<i32>, mut ev: FE) {
    if capacity_and_flags & (1i32 << 31) == 0 {
        if data.is_some() {
            let capacity = capacity_and_flags & 0x3fff_ffff;
            ev(&format!("free:{capacity}:23"));
        }
    }
}

/// Copy-from: only for a same-type source (dynamic-cast seam result):
/// base copy first, then a 0x98-byte payload copy.
pub fn copy_from<FE: FnMut(&str)>(source: Option<[i32; 3]>, mut ev: FE) {
    if source.is_some() {
        ev("base_copy");
        ev("memcpy:152");
    }
}

/// Record init: pre-step seam, then store the two params and install
/// the tag (as the class-tag field).
pub struct RecordState { pub a: i32, pub b: i32, pub tag: i32 }
pub fn init_record<FE: FnMut(&str)>(a: i32, b: i32, tag: i32, mut ev: FE) -> RecordState {
    ev("pre");
    RecordState { a, b, tag }
}

/// Forward two fields plus the third argument to the callee seam;
/// always returns 1 (as unsigned char).
pub fn forward_fields<FE: FnMut(&str)>(a: i32, b: i32, c: i32, mut ev: FE) -> u8 {
    ev(&format!("call:{a}:{b}:{c}"));
    1
}

/// Register an argument with the target: bind (this, 0x0c, 0) then
/// notify (field, 0), in that order.
pub fn register_arg<FE: FnMut(&str)>(field: i32, mut ev: FE) {
    ev("bind");
    ev(&format!("notify:{field}:0"));
}

/// Zero a 0x98-byte block (memset seam modelled directly).
pub fn zero_block(block: &mut [u8; 0x98]) {
    *block = [0; 0x98];
}

/// Name selection: a present name wins (fetched twice in the body,
/// same result); otherwise the global default, replaced by the
/// special string when flags & 1.
pub fn pick_name<'a>(name: Option<&'a str>, flagged: bool, global: &'a str, special: &'a str) -> &'a str {
    if let Some(n) = name { return n; }
    let mut result = global;
    if flagged { result = special; }
    result
}

pub struct DataDtor { pub tag: i32, pub has_data: bool }

/// Destructor: install the tag, then free the data block when present.
pub fn data_dtor<FE: FnMut(&str)>(state: &mut DataDtor, tag: i32, mut ev: FE) {
    state.tag = tag;
    if state.has_data { ev("free"); }
}

/// Reference replacement at a fixed slot: no-op when the value is
/// unchanged; otherwise decrement the old (deleting it when the count
/// reaches zero, per the caller's seam), store, then increment the new.
pub fn ref_replace<FE: FnMut(&str), FZ: Fn(i32) -> bool>(slot: &mut Option<i32>, new: Option<i32>, zero: FZ, mut ev: FE) {
    let old = *slot;
    if old != new {
        if let Some(o) = old {
            ev(&format!("dec:{o}"));
            if zero(o) { ev(&format!("delete:{o}")); }
        }
        *slot = new;
        if let Some(n) = new {
            ev(&format!("inc:{n}"));
        }
    }
}

/// Effect-data constructor: type byte 0x54 and the init step always;
/// the register step only for the global singleton instance.
pub fn effect_ctor<FE: FnMut(&str)>(is_singleton: bool, mut ev: FE) {
    ev("init");
    if is_singleton { ev("register"); }
}
