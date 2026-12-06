//! Weapon, vehicle and map-base bodies from the residual
//! pool: timers, projectile bookkeeping, guarded flag stores
//! and listener notifications. Callees that are separate work
//! rows are reached through seam closures; guards, argument
//! order and store order follow the original bodies element
//! for element.

// ----------------------------------------------------------------
// Save-contact-points local context.

/// Placeholder identity for the local-context table global the
/// runner installs in its local record.
static LOCAL_CONTEXT_TABLE: u32 = 0;

/// Local context record built by the runner: a table word,
/// installed from the table global.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalContext {
    /// Table word.
    pub table: usize,
}

/// Run-with-local-context: builds a local context, installs
/// the table global's address in it, and calls the worker with
/// the three arguments and the local's address, in that order.
pub fn save_contact_run_with_local_context(
    first: i32,
    second: i32,
    third: i32,
    worker: &mut dyn FnMut(i32, i32, i32, usize),
) {
    let local = LocalContext {
        table: &LOCAL_CONTEXT_TABLE as *const u32 as usize,
    };
    worker(first, second, third, &local as *const LocalContext as usize);
}

// ----------------------------------------------------------------
// First-person gun.

/// First-person gun object built by the constructor body: the
/// finish flag is handed to the base and the name member; the
/// body then, only when the flag is set, stores 0 into the
/// type word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FirstPersonGun {
    /// Whether the finish flag was set.
    pub finishing: bool,
    /// Type word: stored 0 by the body when finishing.
    pub type_word: i32,
}

/// Constructs a first-person gun from its finish flag.
pub fn new_first_person_gun(finishing: bool) -> FirstPersonGun {
    let mut gun = FirstPersonGun { finishing, type_word: 0 };
    if finishing {
        gun.type_word = 0;
    }
    gun
}

/// First-person gun destructor body: calls each child's
/// remove-reference step in index order.
pub fn first_person_gun_release_children(children: &mut [&mut dyn FnMut()]) {
    for remove_reference in children {
        remove_reference();
    }
}

/// Gravity gun state proven by the gated body: the word at
/// offset 0x24.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GravityGunState {
    _pad_0x00: [u8; 0x24],
    /// Word at offset 0x24.
    pub word_0x24: i32,
}

impl GravityGunState {
    /// When the word at 0x24 is nonzero, calls the worker with
    /// the constant 0. The three integer arguments are never
    /// read.
    pub fn gated_reset(&self, _a: i32, _b: i32, _c: i32, worker: &mut dyn FnMut(i32)) {
        if self.word_0x24 != 0 {
            worker(0);
        }
    }
}

// ----------------------------------------------------------------
// Projectile gun family.

/// Projectile gun destructor body: calls the cleanup step
/// once.
pub fn projectile_gun_run_destructor(cleanup: &mut dyn FnMut()) {
    cleanup();
}

/// Projectile body built by the constructor body: the flags
/// start at 0, the damage at 0.0, and the collision-body and
/// gun members store the two arguments (member initializers);
/// the body then calls the collision body's add-reference
/// step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ProjectileBody {
    /// Flags word: 0.
    pub flags: i32,
    /// Damage: 0.0.
    pub damage: f32,
    /// Collision body pointer argument.
    pub collision_body: usize,
    /// Gun pointer argument.
    pub gun: usize,
}

/// Constructs a projectile body: applies the member
/// initializers, then calls the collision body's
/// add-reference step through the seam.
pub fn new_projectile_body(
    gun: usize,
    collision_body: usize,
    add_reference: &mut dyn FnMut(usize),
) -> ProjectileBody {
    let body = ProjectileBody {
        flags: 0,
        damage: 0.0,
        collision_body,
        gun,
    };
    add_reference(collision_body);
    body
}

/// Projectile gun flag state: the byte at offset 0x0c.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectileGunFlags {
    _pad_0x00: [u8; 0x0c],
    /// Byte at offset 0x0c.
    pub byte_0x0c: u8,
}

impl ProjectileGunFlags {
    /// ORs 2 into the byte at 0x0c. The integer argument is
    /// never read.
    pub fn set_flag_bit1(&mut self, _unused: i32) {
        self.byte_0x0c |= 2;
    }

    /// Init-once: when bit 0 of the byte at 0x0c is clear,
    /// calls the init step, then ORs 1 into the byte.
    pub fn init_once(&mut self, init: &mut dyn FnMut()) {
        if self.byte_0x0c & 1 == 0 {
            init();
            self.byte_0x0c |= 1;
        }
    }
}

/// Projectile update-all: calls apply-to-all with the float,
/// then clear-projectile-flags, then the final step, in that
/// order. The five integer arguments are never read.
pub fn projectile_update_all(
    a: f32,
    _b: i32,
    _c: i32,
    _d: i32,
    _e: i32,
    _f: i32,
    apply_to_all: &mut dyn FnMut(f32),
    clear_flags: &mut dyn FnMut(),
    finish: &mut dyn FnMut(),
) {
    apply_to_all(a);
    clear_flags();
    finish();
}

/// Projectile object state proven by the accumulate body: the
/// word at offset 0x0c and the float at offset 0x14.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectileAccumulator {
    _pad_0x00: [u8; 0x0c],
    /// Word at offset 0x0c; bit 0 gates the body.
    pub word_0x0c: i32,
    _pad_0x10: [u8; 4],
    /// Float at offset 0x14.
    pub field_0x14: f32,
}

impl ProjectileAccumulator {
    /// When bit 0 of the word at 0x0c is clear, adds the value
    /// to the float at 0x14 and calls the slot-0x14 step with
    /// the value, in that order.
    pub fn accumulate(&mut self, value: f32, slot14: &mut dyn FnMut(f32)) {
        if self.word_0x0c & 1 == 0 {
            self.field_0x14 += value;
            slot14(value);
        }
    }
}

/// Projectile outer call: computes the base object 8 bytes
/// before this one and calls its step 4 with the argument.
pub fn projectile_call_outer(object_address: usize, x: i32, step4: &mut dyn FnMut(usize, i32)) {
    step4(object_address - 8, x);
}

/// Projectile value state proven by the update body: its
/// stored float value.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectileValue {
    /// The stored float value.
    pub value: f32,
}

impl ProjectileValue {
    /// When the value is greater than 0.0, subtracts the delta
    /// from it; then always calls the slot-0x10 step with the
    /// delta and the five integer arguments, in order.
    pub fn update_value(
        &mut self,
        delta: f32,
        b: i32,
        c: i32,
        d: i32,
        e: i32,
        f: i32,
        slot10: &mut dyn FnMut(f32, i32, i32, i32, i32, i32),
    ) {
        if self.value > 0.0 {
            self.value -= delta;
        }
        slot10(delta, b, c, d, e, f);
    }
}

/// Projectile timer state: the remaining time and the period.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectileTimer {
    /// Remaining time.
    pub remaining: f32,
    /// Period the timer resets to.
    pub period: f32,
}

impl ProjectileTimer {
    /// When the remaining time is not greater than 0.0,
    /// resets it to the period and calls the trigger with the
    /// two arguments, in that order.
    pub fn trigger_if_elapsed(&mut self, a: i32, b: i32, trigger: &mut dyn FnMut(i32, i32)) {
        if !(self.remaining > 0.0) {
            self.remaining = self.period;
            trigger(a, b);
        }
    }
}

/// Projectile island state proven by the add body: the actor
/// entry list and the owner-object offset word.
#[derive(Debug, Clone, Default)]
pub struct ProjectileIsland {
    /// Actor entries, appended at the back.
    pub actor_entries: Vec<usize>,
    /// Owner-object offset handed to the entity's attach step.
    pub owner_object_offset: i32,
}

impl ProjectileIsland {
    /// Adds an entity: calls the entity's add-reference step,
    /// appends the entity to the actor entries, then calls the
    /// entity's attach step with the owner-object offset, in
    /// that order.
    pub fn add_entity(
        &mut self,
        entity: usize,
        add_reference: &mut dyn FnMut(usize),
        attach: &mut dyn FnMut(usize, i32),
    ) {
        add_reference(entity);
        self.actor_entries.push(entity);
        attach(entity, self.owner_object_offset);
    }
}

/// Projectile add state proven by the add body: the flags word
/// and the entity pointer.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectileAddState {
    /// Flags word; bit 2 (value 4) gates the slot add.
    pub flags: i32,
    /// Entity pointer.
    pub entity: usize,
}

impl ProjectileAddState {
    /// When bit 2 of the flags is set, calls the entity body's
    /// add-slot step with this object's address; then always
    /// calls the scene's add step with the entity and the
    /// constant 1.
    pub fn add_to_scene(
        &self,
        object_address: usize,
        scene: usize,
        add_slot: &mut dyn FnMut(usize, usize),
        scene_add: &mut dyn FnMut(usize, usize, i32),
    ) {
        if self.flags & 4 != 0 {
            add_slot(self.entity, object_address);
        }
        scene_add(scene, self.entity, 1);
    }
}

/// Projectile remove state: the entity pointer and flags word
/// of the object being removed.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectileRemoveState {
    /// Entity pointer; zero means absent.
    pub entity: usize,
    /// Flags word; bit 2 (value 4) gates the entry removal.
    pub flags: i32,
}

impl ProjectileRemoveState {
    /// When the entity is present, calls the owning world's
    /// process-target step with the entity; then, when bit 2
    /// of the flags is set, calls the entity's remove-entry
    /// step with this object's address.
    pub fn remove_from_world(
        &self,
        object_address: usize,
        world: usize,
        process_target: &mut dyn FnMut(usize, usize),
        remove_entry: &mut dyn FnMut(usize, usize),
    ) {
        if self.entity != 0 {
            process_target(world, self.entity);
            if self.flags & 4 != 0 {
                remove_entry(self.entity, object_address);
            }
        }
    }
}

/// Helper object allocated by the derived gun constructor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GunHelper {
    /// World the helper was initialized with.
    pub world: usize,
}

/// Derived gun object built by the constructor body: the
/// finish flag is handed to the base; the body then, only when
/// the flag is set, stores 1 into the word at offset 8,
/// allocates a helper, and initializes the helper with the
/// owning world.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DerivedGun {
    /// Whether the finish flag was set.
    pub finishing: bool,
    /// Word at offset 8: stored 1 when finishing.
    pub word_0x08: i32,
    /// The allocated helper, when finishing.
    pub helper: Option<Box<GunHelper>>,
}

/// Constructs a derived gun from its finish flag and owning
/// world.
pub fn new_derived_gun(finishing: bool, owning_world: usize) -> DerivedGun {
    let mut gun = DerivedGun {
        finishing,
        word_0x08: 0,
        helper: None,
    };
    if finishing {
        gun.word_0x08 = 1;
        gun.helper = Some(Box::new(GunHelper { world: owning_world }));
    }
    gun
}

// ----------------------------------------------------------------
// Vehicle family.

/// Vehicle clone: heap-allocates a copy of the object, copies
/// the whole object into it, and returns it.
pub fn clone_vehicle_object<T: Clone>(this: &T) -> Box<T> {
    Box::new(this.clone())
}

/// Vehicle target invoke: calls the stored target's invoke
/// method with the argument.
pub fn vehicle_invoke_target(target: &mut dyn FnMut(i32), arg: i32) {
    target(arg);
}

/// Vehicle listener notification: calls the listener's notify
/// step with the float, this object's address, the pointer
/// argument and the word pointed to by the last argument, in
/// that order.
pub fn vehicle_notify_listener(
    object_address: usize,
    f: f32,
    a: usize,
    pb_value: usize,
    notify: &mut dyn FnMut(f32, usize, usize, usize),
) {
    notify(f, object_address, a, pb_value);
}

/// Vehicle aerodynamics state proven by the step body: the
/// aerodynamics object pointer.
#[derive(Debug, Clone, Copy, Default)]
pub struct VehicleAeroState {
    /// Aerodynamics object pointer.
    pub aerodynamics: usize,
}

impl VehicleAeroState {
    /// Calls the aerodynamics object's calculate step with
    /// the delta time, this object's address and the output
    /// pointer, in that order.
    pub fn step_aerodynamics(
        &self,
        object_address: usize,
        delta_time: f32,
        output: usize,
        calculate: &mut dyn FnMut(usize, f32, usize, usize),
    ) {
        calculate(self.aerodynamics, delta_time, object_address, output);
    }
}

/// Vehicle instance state proven by the world-register body:
/// the shape-key array base the body indexes.
#[derive(Debug, Clone, Copy, Default)]
pub struct VehicleInstanceKeys {
    /// Shape-key array base address.
    pub shape_keys: usize,
}

impl VehicleInstanceKeys {
    /// Calls the register worker with the world and the second
    /// argument; then, when the world pointer's integer value
    /// is not 5, reads the object pointer 0x18 bytes into the
    /// shape-key array and the value pointer 0x10 bytes in
    /// (through the read seam) and calls the object's virtual
    /// step with the value pointer.
    pub fn register_with_world(
        &self,
        world: usize,
        param2: usize,
        read_pointer: &dyn Fn(usize) -> usize,
        register: &mut dyn FnMut(usize, usize),
        call_virtual: &mut dyn FnMut(usize, usize),
    ) {
        register(world, param2);
        if world as i32 != 5 {
            let object = read_pointer(self.shape_keys + 0x18);
            let value = read_pointer(self.shape_keys + 0x10);
            call_virtual(object, value);
        }
    }
}

// ----------------------------------------------------------------
// Map base stream bodies (core grouping).

/// Map-base stream load: calls the base load worker with the
/// stream, then calls the stream's register step with the
/// name pointer stored at offset 0x88 of the object (read
/// through the seam).
pub fn map_base_load_stream(
    object_address: usize,
    stream: usize,
    read_pointer: &dyn Fn(usize) -> usize,
    load: &mut dyn FnMut(usize),
    register_name: &mut dyn FnMut(usize, usize),
) {
    load(stream);
    register_name(stream, read_pointer(object_address + 0x88));
}

/// Texture-map state proven by the load body: its path pointer
/// and texture pointer.
#[derive(Debug, Clone, Copy, Default)]
pub struct TextureMapState {
    /// Path pointer; zero means absent.
    pub path: usize,
    /// Texture pointer handed to the texture fetch.
    pub texture: usize,
}

impl TextureMapState {
    /// Calls the base load worker with the stream; then, when
    /// the path pointer is present, fetches the texture with
    /// the path, the constant true, the texture pointer, the
    /// constant true and the constant false, in that order.
    pub fn load_stream(
        &self,
        stream: usize,
        load: &mut dyn FnMut(usize),
        get_texture: &mut dyn FnMut(usize, bool, usize, bool, bool),
    ) {
        load(stream);
        if self.path != 0 {
            get_texture(self.path, true, self.texture, true, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_resets_and_triggers() {
        use std::cell::Cell;
        let mut t = ProjectileTimer { remaining: 0.0, period: 2.5 };
        let fired = Cell::new(0);
        let mut trig = |_: i32, _: i32| fired.set(fired.get() + 1);
        t.trigger_if_elapsed(1, 2, &mut trig);
        assert_eq!(t.remaining, 2.5);
        assert_eq!(fired.get(), 1);
        t.trigger_if_elapsed(1, 2, &mut trig);
        assert_eq!(fired.get(), 1);
    }

    #[test]
    fn accumulator_gate() {
        use std::cell::Cell;
        let mut a = ProjectileAccumulator { word_0x0c: 1, field_0x14: 10.0, ..Default::default() };
        let calls = Cell::new(0);
        let mut s = |_: f32| calls.set(calls.get() + 1);
        a.accumulate(5.0, &mut s);
        assert_eq!(a.field_0x14, 10.0);
        assert_eq!(calls.get(), 0);
        a.word_0x0c = 0;
        a.accumulate(5.0, &mut s);
        assert_eq!(a.field_0x14, 15.0);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn init_once_only_first_time() {
        use std::cell::Cell;
        let mut f = ProjectileGunFlags::default();
        let inits = Cell::new(0);
        let mut init = || inits.set(inits.get() + 1);
        f.init_once(&mut init);
        f.init_once(&mut init);
        assert_eq!(inits.get(), 1);
        assert_eq!(f.byte_0x0c & 1, 1);
    }

    #[test]
    fn island_add_order() {
        use std::cell::RefCell;
        let mut island = ProjectileIsland { owner_object_offset: 0x40, ..Default::default() };
        let order = RefCell::new(Vec::new());
        let mut addref = |e: usize| order.borrow_mut().push(('r', e, 0));
        let mut attach = |e: usize, off: i32| order.borrow_mut().push(('a', e, off));
        island.add_entity(77, &mut addref, &mut attach);
        assert_eq!(island.actor_entries, [77]);
        assert_eq!(*order.borrow(), [('r', 77, 0), ('a', 77, 0x40)]);
    }

    #[test]
    fn derived_gun_finishing() {
        let g = new_derived_gun(true, 0x999);
        assert_eq!(g.word_0x08, 1);
        assert_eq!(g.helper.unwrap().world, 0x999);
        let g2 = new_derived_gun(false, 0x999);
        assert!(g2.helper.is_none());
    }

    #[test]
    fn vehicle_world_gate() {
        use std::cell::RefCell;
        let keys = VehicleInstanceKeys { shape_keys: 0x1000 };
        let read = |addr: usize| addr + 7;
        let reg = RefCell::new(0);
        let mut register = |_: usize, _: usize| *reg.borrow_mut() += 1;
        let calls = RefCell::new(Vec::new());
        let mut cv = |o: usize, v: usize| calls.borrow_mut().push((o, v));
        keys.register_with_world(5, 0, &read, &mut register, &mut cv);
        assert_eq!(*reg.borrow(), 1);
        assert!(calls.borrow().is_empty());
        keys.register_with_world(6, 0, &read, &mut register, &mut cv);
        assert_eq!(*calls.borrow(), [(0x1018 + 7, 0x1010 + 7)]);
    }
}

impl Default for GravityGunState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
