//! Constraint-data small bodies: schema writers, size records,
//! bitfield updates and small constructors.

/// Strips the two collision arrays through the shared routine.
pub fn strip_collision_arrays(first: usize, second: usize, strip: &mut dyn FnMut(usize, usize)) {
    strip(first, second);
}

/// The report contact manager construction: flag 1, the class
/// table address, and the data pointer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ReportContactManager {
    pub flag: i32,
    pub table: usize,
    pub data: usize,
}

pub fn report_manager_table_address() -> usize {
    static TABLE: u8 = 0;
    &TABLE as *const u8 as usize
}

pub fn new_report_contact_manager(data: usize) -> ReportContactManager {
    ReportContactManager { flag: 1, table: report_manager_table_address(), data }
}

/// The constraint filter bit update: set or clear the value bits
/// in the field at 0x34, then call the function pointer stored at
/// the head object's +0x48 with (this, 2).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConstraintFilterBits {
    pub head: usize,
    pub pad_0x04: [u8; 0x30],
    pub bits: i32,
}

impl ConstraintFilterBits {
    pub fn update_bits(&mut self, value: i32, mode: bool, notify: &mut dyn FnMut(usize, usize, i32)) {
        if mode {
            self.bits |= value;
        } else {
            self.bits &= !value;
        }
        let this = self as *mut Self as usize;
        notify(self.head + 0x48, this, 2);
    }
}

/// The constraint atom's size byte: (byte9 + byte8 + 5) * 4,
/// truncated to a byte; returns this.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ConstraintAtomBytes {
    pub pad_0x00: [u8; 0x08],
    pub byte_0x08: u8,
    pub byte_0x09: u8,
    pub byte_0x0a: u8,
}

impl ConstraintAtomBytes {
    pub fn compute_size_byte(&mut self) -> usize {
        self.byte_0x0a = ((self.byte_0x09 as u32 + self.byte_0x08 as u32 + 5) * 4) as u8;
        self as *mut Self as usize
    }
}

/// Writes the byte field through the output pointer and returns
/// the pointer.
pub fn write_byte_through(output: &mut u8, value: u8) -> usize {
    *output = value;
    output as *mut u8 as usize
}

/// Calls the owner with the value and the address of the field at
/// offset 0x60.
pub fn point_to_path_owner_call(object: usize, owner: usize, value: u32, call: &mut dyn FnMut(usize, u32, usize)) {
    call(owner, value, object + 0x60);
}

/// A schema record write: second word first, then the type word.
pub fn schema_record(out: &mut [i32], second: i32, type_word: i32) {
    out[1] = second;
    out[0] = type_word;
}

/// The point-to-path data construction: path null, friction zero,
/// orientation type 1, both local transforms set to identity, and
/// the bridge atom initialized with this object.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PointToPathDataState {
    pub path: usize,
    pub friction: f32,
    pub orientation_type: u8,
}

impl Default for PointToPathDataState {
    fn default() -> Self {
        Self { path: 0, friction: 0.0, orientation_type: 1 }
    }
}

pub fn construct_point_to_path_data(
    set_identity: &mut dyn FnMut(i32),
    bridge_init: &mut dyn FnMut(usize),
    this_object: usize,
) -> PointToPathDataState {
    let state = PointToPathDataState::default();
    set_identity(0);
    set_identity(1);
    bridge_init(this_object);
    state
}

/// The schema write through the shared writer at offset 0x10 with
/// a per-class schema word.
pub fn schema_write_at_10(object: usize, schema_word: i32, arg: u32, writer: &mut dyn FnMut(usize, i32, u32)) {
    writer(object + 0x10, schema_word, arg);
}

/// The breakable constraint size: the second word is the short at
/// 0x1e; the first is the short at 0x1c plus 0x34.
pub fn breakable_constraint_size(short_1c: u16, short_1e: u16, out: &mut [i32]) {
    out[1] = short_1e as i32;
    out[0] = short_1c as i32 + 0x34;
}

/// The generic constraint size: both words derive from the int at
/// offset 0x20 — second is the value, first is value * 8.
pub fn generic_constraint_size(value: i32, out: &mut [i32]) {
    out[1] = value;
    out[0] = value * 8;
}

/// The powered chain data construction: base and member both take
/// the flag; when the flag says finishing, the member descriptor
/// is initialized with this object.
pub fn powered_chain_construct(
    finishing: bool,
    object: usize,
    member_init: &mut dyn FnMut(usize),
) {
    if finishing {
        member_init(object);
    }
}

/// The simple constraint contact manager construction: only the
/// owning world pointer is stored.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldPointerState {
    pub owning_world: usize,
}

pub fn new_world_pointer_state(world: usize) -> WorldPointerState {
    WorldPointerState { owning_world: world }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atom_byte() {
        let mut a = ConstraintAtomBytes { byte_0x08: 1, byte_0x09: 2, byte_0x0a: 0, ..Default::default() };
        a.compute_size_byte();
        assert_eq!(a.byte_0x0a, 32);
    }

    #[test]
    fn generic_size() {
        let mut out = [0; 2];
        generic_constraint_size(5, &mut out);
        assert_eq!(out, [40, 5]);
    }
}

impl Default for ConstraintFilterBits {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
