//! Entity, motion, world and simulation bodies from the
//! residual pool: member-forwarding calls, an island-state
//! read, a reverse cleanup sweep and small constructor shapes.
//! Callees that are separate work rows are reached through
//! seam closures; guards, argument order and store order
//! follow the original bodies element for element.

// ----------------------------------------------------------------
// Entity island state.

/// Simulation island proven by the state body: its flag byte
/// at offset 0x26.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EntityIsland {
    _pad_0x00: [u8; 0x26],
    /// Flag byte at offset 0x26.
    pub flags: u8,
}

/// Returns the entity's activation state: 0 when the owner has
/// no island; otherwise bits 2..3 of the island's flag byte,
/// `(flags >> 2) & 3`.
pub fn entity_activation_state(island: Option<&EntityIsland>) -> i32 {
    match island {
        None => 0,
        Some(island) => ((island.flags >> 2) & 3) as i32,
    }
}

// ----------------------------------------------------------------
// Rigid body record construction and forwards.

/// Rigid-body record built by the constructor body: the base
/// record is constructed from the two pointer arguments and
/// the constant 0, then the byte at offset 0xc08 is set to 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RigidBodyRecord {
    /// First base-record argument.
    pub base_first: usize,
    /// Second base-record argument.
    pub base_second: usize,
    /// Third base-record argument: always 0.
    pub base_third: i32,
    /// Field at offset 0xc08, set to 2 by the constructor.
    pub field_0xc08: i32,
}

/// Constructs a rigid-body record: base record from (first,
/// second, 0), then the field at 0xc08 set to 2.
pub fn new_rigid_body_record(first: usize, second: usize) -> RigidBodyRecord {
    RigidBodyRecord {
        base_first: first,
        base_second: second,
        base_third: 0,
        field_0xc08: 2,
    }
}

/// Reinterprets the boolean argument as an integer (false
/// becomes 0, true becomes 1) and passes it to the view's
/// apply step.
pub fn rigid_body_apply_bool(f: bool, apply: &mut dyn FnMut(i32)) {
    apply(f as i32);
}

/// Indirect call through the member at offset 0xd0: reads the
/// pointer stored in the object at 0xd0, reads the function
/// word 12 bytes into that target, and calls it with the
/// member's own address (object + 0xd0) and the float value.
/// Pointer reads go through the read seam; the call itself
/// goes through the call seam.
pub fn rigid_body_call_through_member(
    object_address: usize,
    value: f32,
    read_word: &dyn Fn(usize) -> usize,
    call: &mut dyn FnMut(usize, usize, f32),
) {
    let member = object_address + 0xd0;
    let target = read_word(member);
    let function = read_word(target + 12);
    call(function, member, value);
}

// ----------------------------------------------------------------
// Entity callback util cleanup sweep.

/// Sweeps the array from its last element down to its first
/// and removes every element equal to 0. Removal uses the
/// array's remove-at-and-copy semantics: the last element is
/// copied into the vacated slot and the count drops by one.
pub fn cleanup_array_remove_zeros(data: &mut Vec<usize>) {
    let mut i = data.len() as i32 - 1;
    while i >= 0 {
        if data[i as usize] == 0 {
            let last = data.pop().unwrap();
            if (i as usize) < data.len() {
                data[i as usize] = last;
            }
        }
        i -= 1;
    }
}

// ----------------------------------------------------------------
// Motion forwards. Each of these reaches the motion state at
// offset 0x10 of the object.

/// Motion forward, first form: calls its worker with the
/// argument and the address of the motion state at offset
/// 0x10.
pub fn motion_forward_a(
    object_address: usize,
    a: usize,
    worker: &mut dyn FnMut(usize, usize),
) {
    worker(a, object_address + 0x10);
}

/// Motion forward, second form: calls its worker with the
/// argument and the address of the motion state at offset
/// 0x10.
pub fn motion_forward_b(
    object_address: usize,
    a: usize,
    worker: &mut dyn FnMut(usize, usize),
) {
    worker(a, object_address + 0x10);
}

/// Motion-state setter forward: calls the setter with the
/// argument and the address of the motion state at offset
/// 0x10.
pub fn motion_set_state_forward(
    object_address: usize,
    a: usize,
    setter: &mut dyn FnMut(usize, usize),
) {
    setter(a, object_address + 0x10);
}

/// Motion pair forward: calls its worker with both pointer
/// arguments and the address of the motion state at offset
/// 0x10, in that order.
pub fn motion_pair_forward(
    object_address: usize,
    first: usize,
    second: usize,
    worker: &mut dyn FnMut(usize, usize, usize),
) {
    worker(first, second, object_address + 0x10);
}

/// Sweep-transform evaluation: calls the swept transform
/// member's evaluate step with the value and the result
/// pointer.
pub fn motion_sweep_transform_evaluate(
    value: f32,
    result: usize,
    evaluate: &mut dyn FnMut(f32, usize),
) {
    evaluate(value, result);
}

/// Delta application: calls the apply-delta worker with the
/// stack argument first and the first register argument plus
/// 16 second, and returns its result as a signed word. The
/// second register argument is never read.
pub fn motion_apply_delta(
    register_arg0: u32,
    _register_arg1: u32,
    arg0: u32,
    apply_delta: &mut dyn FnMut(i32, i32) -> u32,
) -> i32 {
    apply_delta(arg0 as i32, register_arg0.wrapping_add(16) as i32) as i32
}

/// Box motion reciprocal: calls the member step with
/// `1.0 / value`.
pub fn box_motion_set_reciprocal(value: f32, step: &mut dyn FnMut(f32)) {
    step(1.0 / value);
}

// ----------------------------------------------------------------
// Simulation island forwards.

/// Island link record: the word at offset 8 is the one the
/// forward reads.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct IslandLink {
    _pad_0x00: [u8; 8],
    /// Word at offset 8.
    pub word_0x08: i32,
}

/// Simulation-island object proven by the forward body: the
/// link pointer at offset 0x14.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct SimulationIslandObject<'a> {
    _pad_0x00: [u8; 0x14],
    /// Link record at offset 0x14.
    pub link: Option<&'a IslandLink>,
}

/// Island forward: calls its worker with the link record's
/// word at offset 8 and the object's own address, in that
/// order.
pub fn simulation_island_forward(
    object: &SimulationIslandObject,
    object_address: usize,
    worker: &mut dyn FnMut(i32, usize),
) {
    let link = object.link.unwrap();
    worker(link.word_0x08, object_address);
}

/// Island owner record: the holder pointer chain the forward
/// walks — holder at the owner's start, flag target inside the
/// holder.
#[derive(Debug, Clone, Copy, Default)]
pub struct IslandOwner<'a> {
    /// The holder record.
    pub holder: Option<&'a IslandHolder>,
}

/// Holder record: the flag-target word the forward reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct IslandHolder {
    /// The flag-target word.
    pub flag_target: usize,
}

/// Island owner forward: calls its worker with the holder's
/// flag target and the owner's own address, in that order.
pub fn simulation_island_owner_forward(
    owner: &IslandOwner,
    owner_address: usize,
    worker: &mut dyn FnMut(usize, usize),
) {
    let holder = owner.holder.unwrap();
    worker(holder.flag_target, owner_address);
}

// ----------------------------------------------------------------
// Default world maintenance manager.

/// Destination record for the maintenance copy: the words at
/// offsets 0x14 and 0x18 receive the source word.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MaintenanceDst {
    _pad_0x00: [u8; 0x14],
    /// Word at offset 0x14.
    pub word_0x14: i32,
    /// Word at offset 0x18.
    pub word_0x18: i32,
}

/// Argument record for the maintenance copy: the destination
/// pointer at offset 8.
#[repr(C)]
#[derive(Debug, Default)]
pub struct MaintenanceArg<'a> {
    _pad_0x00: [u8; 8],
    /// Destination record pointer at offset 8.
    pub dst: Option<&'a mut MaintenanceDst>,
}

/// Maintenance manager state proven by the copy body: the word
/// at offset 8.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct MaintenanceManager {
    _pad_0x00: [u8; 8],
    /// Word at offset 8.
    pub word_0x08: i32,
}

impl MaintenanceManager {
    /// Copies the manager's word at offset 8 into the
    /// destination's words at offsets 0x14 and 0x18, in that
    /// order.
    pub fn set_dst_fields(&self, arg: &mut MaintenanceArg) {
        let dst = arg.dst.as_mut().unwrap();
        dst.word_0x14 = self.word_0x08;
        dst.word_0x18 = self.word_0x08;
    }
}

// ----------------------------------------------------------------
// Simulation forwards.

/// Simulation global forward: calls the global worker with the
/// first two arguments; the third argument is never read.
pub fn simulation_forward_to_global(
    a1: i32,
    a2: i32,
    _unused: i32,
    worker: &mut dyn FnMut(i32, i32),
) {
    worker(a1, a2);
}

/// Placeholder identity for the collect-linear-cast callback
/// the simulation forwarder passes to its worker. The callback
/// body is a separate work row; only its identity is handed
/// over here, exactly as the original passes the function's
/// address.
pub fn simulation_collect_linear_cast(_a: usize, _b: usize, _c: usize) -> usize {
    0
}

/// Simulation dispatch forward: calls its worker with the
/// three integer arguments, the collect-linear-cast callback
/// identity, and the fourth argument, in that order.
pub fn simulation_dispatch_forward(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    worker: &mut dyn FnMut(i32, i32, i32, usize, i32),
) {
    worker(a1, a2, a3, simulation_collect_linear_cast as usize, a4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_state_bits() {
        assert_eq!(entity_activation_state(None), 0);
        let island = EntityIsland { flags: 0b1101, ..Default::default() };
        assert_eq!(entity_activation_state(Some(&island)), 3);
    }

    #[test]
    fn record_ctor_shape() {
        let r = new_rigid_body_record(10, 20);
        assert_eq!(r, RigidBodyRecord { base_first: 10, base_second: 20, base_third: 0, field_0xc08: 2 });
    }

    #[test]
    fn cleanup_sweep_removes_zeros() {
        let mut v = vec![1, 0, 2, 0, 3];
        cleanup_array_remove_zeros(&mut v);
        assert_eq!(v.len(), 3);
        assert!(v.iter().all(|&x| x != 0));
        assert!(v.contains(&1) && v.contains(&2) && v.contains(&3));
    }

    #[test]
    fn motion_forwards_use_offset_0x10() {
        let mut seen = (0usize, 0usize);
        let mut w = |a: usize, b: usize| seen = (a, b);
        motion_forward_a(0x100, 7, &mut w);
        assert_eq!(seen, (7, 0x110));
    }

    #[test]
    fn apply_delta_argument_shape() {
        let mut seen = (0i32, 0i32);
        let mut w = |a: i32, b: i32| {
            seen = (a, b);
            5u32
        };
        assert_eq!(motion_apply_delta(100, 999, 3, &mut w), 5);
        assert_eq!(seen, (3, 116));
    }

    #[test]
    fn maintenance_copy() {
        let mgr = MaintenanceManager { word_0x08: 42, ..Default::default() };
        let mut dst = MaintenanceDst::default();
        let mut arg = MaintenanceArg { dst: Some(&mut dst), ..Default::default() };
        mgr.set_dst_fields(&mut arg);
        assert_eq!(dst.word_0x14, 42);
        assert_eq!(dst.word_0x18, 42);
    }
}

impl Default for EntityIsland {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
