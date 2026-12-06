//! Constraint-data schema writers, size records and small
//! entity bodies from the residual pool. The schema writers
//! all reach the same schema-population worker (a separate
//! work row) through a seam, each with its own data offset and
//! schema-size constant. Store order follows the original
//! bodies element for element.

// ----------------------------------------------------------------
// Schema-population forwards (one per constraint class).

/// Rotational constraint schema write: calls the worker on
/// the sub-object at offset 0x10 with the schema size 0x74 and
/// the argument.
pub fn rotational_schema_write(
    object_address: usize,
    arg: i32,
    worker: &mut dyn FnMut(usize, i32, i32),
) {
    worker(object_address + 0x10, 0x74, arg);
}

/// Hinge-limits schema write: calls the worker on the
/// sub-object at offset 0x10 with the schema size 0x84 and the
/// argument.
pub fn hinge_limits_schema_write(
    object_address: usize,
    arg: i32,
    worker: &mut dyn FnMut(usize, i32, i32),
) {
    worker(object_address + 0x10, 0x84, arg);
}

/// Ragdoll-limits schema write: calls the worker on the
/// sub-object at offset 0x10 with the schema size 0xac and the
/// unsigned argument (passed as its word).
pub fn ragdoll_limits_schema_write(
    object_address: usize,
    value: u32,
    worker: &mut dyn FnMut(usize, i32, i32),
) {
    worker(object_address + 0x10, 0xac, value as i32);
}

/// Pulley constraint schema write: calls the worker on the
/// sub-object at offset 0x10 with the schema size 0x70 and the
/// argument.
pub fn pulley_schema_write(
    object_address: usize,
    a: i32,
    worker: &mut dyn FnMut(usize, i32, i32),
) {
    worker(object_address + 0x10, 0x70, a);
}

/// Chain-instance-action target invoke: calls the stored
/// target's invoke method with the argument.
pub fn chain_instance_action_invoke(target: &mut dyn FnMut(i32), arg: i32) {
    target(arg);
}

// ----------------------------------------------------------------
// Size records (two-word records, second element stored
// first).

/// Prismatic constraint data record: stores 8 into the second
/// word first, then stores 0x48 into the first word. The first
/// argument is never read.
pub fn prismatic_data_record(_unused: i32, record: &mut [i32; 2]) {
    record[1] = 8;
    record[0] = 0x48;
}

/// Ragdoll constraint size record: stores 0xc into the second
/// word first, then stores 0x80 into the first word.
pub fn ragdoll_size_record(record: &mut [i32; 2]) {
    record[1] = 0xc;
    record[0] = 0x80;
}

/// Ragdoll-limits size record: stores 3 into the second word
/// first, then stores 0x1c into the first word. The first
/// argument is never read.
pub fn ragdoll_limits_size_record(_unused: i32, record: &mut [i32; 2]) {
    record[1] = 3;
    record[0] = 0x1c;
}

/// Simple-contact value record: stores 0 into the first word,
/// then 0 into the second word. The first argument is never
/// read.
pub fn simple_contact_zero_record(_unused: i32, values: &mut [i32; 2]) {
    values[0] = 0;
    values[1] = 0;
}

// ----------------------------------------------------------------
// Breakable constraint data sizes.

/// Breakable constraint data proven by the size body: the
/// halfwords at offsets 0x1c and 0x1e.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct BreakableConstraintSizes {
    _pad_0x00: [u8; 0x1c],
    /// Halfword at offset 0x1c.
    pub halfword_0x1c: u16,
    /// Halfword at offset 0x1e.
    pub halfword_0x1e: u16,
}

impl BreakableConstraintSizes {
    /// Writes the size record: first stores the halfword at
    /// 0x1e into element 1, then stores the halfword at 0x1c
    /// plus 0x34 into element 0. The integer argument is never
    /// read.
    pub fn write_sizes(&self, _unused: i32, out: &mut [i32; 2]) {
        out[1] = self.halfword_0x1e as i32;
        out[0] = self.halfword_0x1c as i32 + 0x34;
    }
}

// ----------------------------------------------------------------
// Ragdoll-limits flag byte.

/// Ragdoll-limits data proven by the flag body: the byte at
/// offset 0x9a.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RagdollLimitsFlag {
    _pad_0x00: [u8; 0x9a],
    /// Byte at offset 0x9a.
    pub byte_0x9a: u8,
}

impl RagdollLimitsFlag {
    /// Stores `(value ? 1 : 0) << 4` into the byte at 0x9a.
    pub fn set_flag(&mut self, value: bool) {
        self.byte_0x9a = ((value as u8) << 4) as u8;
    }
}

// ----------------------------------------------------------------
// Generic constraint data size computation and construction.

/// Generic constraint data proven by the size body: the word
/// at offset 0x20.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct GenericConstraintSize {
    _pad_0x00: [u8; 0x20],
    /// Word at offset 0x20.
    pub word_0x20: i32,
}

impl GenericConstraintSize {
    /// Reads the word at 0x20 once, stores it into element 1,
    /// then stores it multiplied by 8 into element 0. The
    /// integer argument is never read.
    pub fn write_sizes(&self, _unused: i32, out: &mut [i32; 2]) {
        let v = self.word_0x20;
        out[1] = v;
        out[0] = v.wrapping_mul(8);
    }
}

/// Generic constraint scheme state proven by the constructor
/// body: the schema byte-size word the constructor grows.
#[derive(Debug, Clone, Copy, Default)]
pub struct GenericConstraintScheme {
    /// Schema byte size, grown by 16 in the constructor.
    pub schema_byte_size: i32,
}

impl GenericConstraintScheme {
    /// Constructor shape: adds 16 to the schema byte size,
    /// then calls the atom's finish step with the owner's
    /// address.
    pub fn new(owner_address: usize, finish: &mut dyn FnMut(usize)) -> Self {
        let mut scheme = Self { schema_byte_size: 0 };
        scheme.schema_byte_size = scheme.schema_byte_size.wrapping_add(16);
        finish(owner_address);
        scheme
    }
}

// ----------------------------------------------------------------
// Simple contact atom forward.

/// Simple-contact state proven by the atom body: the atom
/// pointer at offset 0x28.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SimpleContactAtom {
    _pad_0x00: [u8; 0x28],
    /// Atom pointer at offset 0x28.
    pub atom: usize,
}

impl SimpleContactAtom {
    /// Calls the schema worker with the atom pointer, the
    /// halfword stored 2 bytes into the atom (read through the
    /// seam) as the size argument, and the unsigned argument.
    pub fn forward_to_atom(
        &self,
        arg: u32,
        read_halfword: &dyn Fn(usize) -> u16,
        worker: &mut dyn FnMut(usize, i32, i32),
    ) {
        worker(self.atom, read_halfword(self.atom + 2) as i32, arg as i32);
    }
}

// ----------------------------------------------------------------
// Constraint data buffer clear and instance register.

/// Constraint-data buffer clear: when the buffer pointer is
/// nonzero, calls the clear worker with the buffer, the
/// constant 0 and the length. The first argument is never
/// read.
pub fn constraint_data_clear_buffer(
    _unused: i32,
    buffer: i32,
    length: i32,
    clear: &mut dyn FnMut(i32, i32, i32),
) {
    if buffer != 0 {
        clear(buffer, 0, length);
    }
}

/// Constraint-instance state proven by the register body: its
/// second member pointer, whose presence gates the call.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConstraintInstanceGate {
    /// Second member pointer; zero means absent.
    pub member2: usize,
}

impl ConstraintInstanceGate {
    /// When the second member is present, calls the register
    /// worker with the pointer stored 8 bytes into the
    /// argument record (read through the seam), this object's
    /// address, and the constant 1.
    pub fn register(
        &self,
        object_address: usize,
        arg: usize,
        read_pointer: &dyn Fn(usize) -> usize,
        worker: &mut dyn FnMut(usize, usize, i32),
    ) {
        if self.member2 != 0 {
            worker(read_pointer(arg + 8), object_address, 1);
        }
    }
}

// ----------------------------------------------------------------
// Point-to-path constraint data construction.

/// Point-to-path constraint data built by the constructor
/// body: the path pointer starts at 0, the friction at 0.0 and
/// the orientation-constraint type at 1 (all member
/// initializers); the body then sets both local transforms to
/// identity, first transform first, and initializes the bridge
/// atom with the owner's address.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PointToPathConstraintData {
    /// Path pointer: 0.
    pub path: usize,
    /// Friction: 0.0.
    pub friction: f32,
    /// Orientation constraint type: 1.
    pub orientation_constraint_type: i32,
    /// Whether local transform 0 was set to identity.
    pub transform0_identity: bool,
    /// Whether local transform 1 was set to identity.
    pub transform1_identity: bool,
}

/// Constructs point-to-path constraint data: applies the
/// member initializers, calls the identity step for transform
/// 0 and then transform 1 (modeled as the two flags being set
/// in order through the seam), then calls the bridge-atom
/// finish step with the owner's address.
pub fn new_point_to_path_constraint_data(
    owner_address: usize,
    set_identity: &mut dyn FnMut(i32),
    finish_bridge_atom: &mut dyn FnMut(usize),
) -> PointToPathConstraintData {
    let mut data = PointToPathConstraintData {
        path: 0,
        friction: 0.0,
        orientation_constraint_type: 1,
        transform0_identity: false,
        transform1_identity: false,
    };
    set_identity(0);
    data.transform0_identity = true;
    set_identity(1);
    data.transform1_identity = true;
    finish_bridge_atom(owner_address);
    data
}

// ----------------------------------------------------------------
// Powered chain data construction.

/// Powered chain data built by the constructor body: the
/// finish flag is handed to both the base and the member
/// descriptor initializers; the body then, only when the flag
/// is set, calls the member descriptor's finish step with the
/// owner's address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PoweredChainData {
    /// Whether the finish flag was set.
    pub finishing: bool,
}

/// Constructs powered chain data from its finish flag.
pub fn new_powered_chain_data(
    finishing: bool,
    owner_address: usize,
    finish: &mut dyn FnMut(usize),
) -> PoweredChainData {
    let data = PoweredChainData { finishing };
    if finishing {
        finish(owner_address);
    }
    data
}

// ----------------------------------------------------------------
// Entity entry clear and listener registration.

/// Entity entries state proven by the clear body: the entry
/// array the body indexes.
#[derive(Debug, Clone, Default)]
pub struct EntityEntries {
    /// Entry words, indexed through the index-of seam.
    pub data: Vec<usize>,
}

impl EntityEntries {
    /// Stores 0 into the entry slot that the index-of lookup
    /// returns for the entry.
    pub fn clear_entry(&mut self, entry: usize, index_of: &dyn Fn(usize) -> i32) {
        let index = index_of(entry);
        self.data[index as usize] = 0;
    }
}

/// Entity listener state proven by the registration body: the
/// first member pointer (gate), the second member pointer
/// (gate) and, inside the first member, the word at offset
/// 0x6c.
#[derive(Debug, Clone, Copy, Default)]
pub struct EntityListenerGate {
    /// First member pointer; zero means absent.
    pub member_0x08: usize,
    /// Second member pointer; zero means absent.
    pub member_0x10: usize,
    /// Word at offset 0x6c inside the first member.
    pub first_member_word_0x6c: i32,
}

impl EntityListenerGate {
    /// When both members are present, calls the register
    /// worker with the first member's word at 0x6c, the
    /// address of a local holding this object's address, and
    /// the constant 1. The local exists only to be pointed
    /// at, exactly as in the original.
    pub fn register_with_listener(
        &self,
        object_address: usize,
        worker: &mut dyn FnMut(i32, usize, i32),
    ) {
        if self.member_0x08 != 0 && self.member_0x10 != 0 {
            let local_self = object_address;
            worker(
                self.first_member_word_0x6c,
                &local_self as *const usize as usize,
                1,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_writes_carry_constants() {
        let mut seen = (0usize, 0i32, 0i32);
        {
            let mut w = |a: usize, s: i32, v: i32| seen = (a, s, v);
            rotational_schema_write(0x100, 5, &mut w);
        }
        assert_eq!(seen, (0x110, 0x74, 5));
        {
            let mut w = |a: usize, s: i32, v: i32| seen = (a, s, v);
            pulley_schema_write(0x100, 6, &mut w);
        }
        assert_eq!(seen, (0x110, 0x70, 6));
    }

    #[test]
    fn size_records() {
        let mut r = [0; 2];
        prismatic_data_record(0, &mut r);
        assert_eq!(r, [0x48, 8]);
        let mut r2 = [0; 2];
        ragdoll_limits_size_record(0, &mut r2);
        assert_eq!(r2, [0x1c, 3]);
    }

    #[test]
    fn breakable_sizes() {
        let s = BreakableConstraintSizes { halfword_0x1c: 10, halfword_0x1e: 20, ..Default::default() };
        let mut out = [0; 2];
        s.write_sizes(0, &mut out);
        assert_eq!(out, [10 + 0x34, 20]);
    }

    #[test]
    fn ragdoll_flag() {
        let mut f = RagdollLimitsFlag::default();
        f.set_flag(true);
        assert_eq!(f.byte_0x9a, 0x10);
        f.set_flag(false);
        assert_eq!(f.byte_0x9a, 0);
    }

    #[test]
    fn generic_ctor_grows_scheme() {
        let mut calls = 0;
        let mut fin = |_: usize| calls += 1;
        let s = GenericConstraintScheme::new(0x123, &mut fin);
        assert_eq!(s.schema_byte_size, 16);
        assert_eq!(calls, 1);
    }

    #[test]
    fn point_to_path_ctor_order() {
        use std::cell::RefCell;
        let order = RefCell::new(Vec::new());
        let mut si = |i: i32| order.borrow_mut().push(i);
        let mut fin = |_: usize| order.borrow_mut().push(99);
        let d = new_point_to_path_constraint_data(0x1, &mut si, &mut fin);
        assert_eq!(*order.borrow(), [0, 1, 99]);
        assert_eq!(d.orientation_constraint_type, 1);
        assert_eq!(d.friction, 0.0);
    }
}

impl Default for SimpleContactAtom {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
impl Default for RagdollLimitsFlag {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
