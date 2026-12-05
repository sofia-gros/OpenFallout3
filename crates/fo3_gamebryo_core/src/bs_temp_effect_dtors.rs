//! Temporary effect destructor cores.
//!
//! Three temporary effect classes share a common base teardown,
//! which every body here runs as its final tail step. Each body
//! first restores its own vtable word, then works through its
//! own members: a raw registry entry removed through the shared
//! registry entry, a scene object detached from its parent
//! through the parent's detach entry, and reference-counted
//! members released through the checked release (the count word
//! at byte offset 4 of the released object is decremented, and
//! the object's deleting entry runs only when the decrement
//! reaches zero).
//!
//! The debris body additionally branches on a global mode word:
//! when it equals one it runs two scene calls on its scene
//! object, otherwise a single manager call; and it runs a member
//! teardown when its flag byte is set. The geometry decal body
//! frees one heap buffer through the memory manager and releases
//! four counted members. The particle body runs its member
//! teardown first, before any member work. Several bodies end
//! their member work with a repeated release of an already
//! cleared slot; that step is dead in the original as well (the
//! slot is always null when it is reached) and is modelled
//! faithfully.

use std::ptr;

/// Signature of the interlocked decrement entry. It receives
/// the counter word and returns its value after the decrement.
pub type InterlockedDecrementFn = fn(&mut u32) -> u32;

/// Signature of the deleting entry run on a reference-counted
/// object whose count has reached zero (the second word of the
/// object's table). The entry receives the object pointer.
pub type RefObjectDeletingCallFn = fn(*mut u8);

/// Signature of the memory manager's block release entry. The
/// buffer is handed to the manager, which owns the underlying
/// allocation.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Signature of the registry remove entry. It receives the
/// registry manager, the raw member value, and the two fixed
/// trailing arguments zero and one, in that order.
pub type RegistryRemoveFn = fn(*mut u8, *mut u8, u32, u32);

/// Signature of the parent detach entry (the entry at byte
/// offset 0xe8 of the parent's table). It receives the parent
/// and the scene object being detached from it.
pub type ParentDetachFn = fn(*mut u8, *mut u8);

/// Runs the checked reference release on one loaded slot value:
/// a null value is skipped entirely; otherwise the count word
/// at byte offset 4 of the object is decremented, and when the
/// decrement reaches zero the object's deleting entry runs.
/// The slot itself is the caller's concern — this helper never
/// writes it.
fn checked_ref_release(
    object: *mut u8,
    decrement: InterlockedDecrementFn,
    deleting_call: RefObjectDeletingCallFn,
) {
    if object.is_null() {
        return;
    }
    // The caller guarantees the object carries its count word
    // at byte offset 4, as every reference-counted object in
    // this family does.
    let count_word = unsafe { &mut *(object.add(4) as *mut u32) };
    if decrement(count_word) == 0 {
        deleting_call(object);
    }
}

/// Detaches the scene object from its parent when both the
/// object and the parent word at byte offset 0x18 of the object
/// are non-null. The detach entry receives the parent first and
/// the object second.
fn detach_scene_object(object: *mut u8, detach: ParentDetachFn) {
    if object.is_null() {
        return;
    }
    // The caller guarantees the object carries its parent word
    // at byte offset 0x18.
    let parent = unsafe { *(object.add(0x18) as *const *mut u8) };
    if !parent.is_null() {
        detach(parent, object);
    }
}

/// Own class table word of the debris effect class.
pub const BS_TEMP_EFFECT_DEBRIS_TABLE_WORD: usize = 0xdff7c4;
/// Extent of the debris effect class: the size its scalar
/// deleting wrapper releases under the deleting flag.
pub const BS_TEMP_EFFECT_DEBRIS_EXTENT: u32 = 0x24;
/// Own class table word of the geometry decal effect class.
pub const BS_TEMP_EFFECT_GEOMETRY_DECAL_TABLE_WORD: usize = 0xdffa3c;
/// Extent of the geometry decal effect class.
pub const BS_TEMP_EFFECT_GEOMETRY_DECAL_EXTENT: u32 = 0x64;
/// Own class table word of the particle effect class.
pub const BS_TEMP_EFFECT_PARTICLE_TABLE_WORD: usize = 0xdffb2c;
/// Extent of the particle effect class.
pub const BS_TEMP_EFFECT_PARTICLE_EXTENT: u32 = 0x74;

/// The table words restored by the debris teardown.
pub struct BsTempEffectDebrisTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// Signature of the first mode-one scene call. It receives the
/// scene object and the fixed arguments one, one and zero.
pub type ModeActiveFirstCallFn = fn(*mut u8, u32, u32, u32);
/// Signature of the second mode-one scene call. It receives
/// the scene object and the fixed arguments one and zero.
pub type ModeActiveSecondCallFn = fn(*mut u8, u32, u32);
/// Signature of the mode-inactive scene call. It receives the
/// scene manager and the scene object.
pub type ModeInactiveCallFn = fn(*mut u8, *mut u8);
/// Signature of the debris member teardown. It receives the
/// owner object.
pub type DebrisMemberTeardownFn = fn(*mut BsTempEffectDebrisState);
/// Signature of the shared base teardown, tail-run as the
/// debris body's last step. It receives the owner object.
pub type DebrisBaseDestroyFn = fn(*mut BsTempEffectDebrisState);

/// The caller-supplied hooks and globals for the debris
/// teardown.
pub struct BsTempEffectDebrisTeardownHooks {
    /// The registry manager value handed to the registry
    /// remove entry.
    pub registry_manager: *mut u8,
    /// The registry remove entry.
    pub registry_remove: RegistryRemoveFn,
    /// The parent detach entry.
    pub detach: ParentDetachFn,
    /// The global mode word's current value; the mode-one
    /// branch runs exactly when it equals one.
    pub global_mode: u32,
    /// The scene manager value handed to the mode-inactive
    /// call.
    pub scene_manager: *mut u8,
    /// The first mode-one scene call.
    pub mode_active_first: ModeActiveFirstCallFn,
    /// The second mode-one scene call.
    pub mode_active_second: ModeActiveSecondCallFn,
    /// The mode-inactive scene call.
    pub mode_inactive: ModeInactiveCallFn,
    /// The member teardown, run when the flag byte at offset
    /// 0x20 is set.
    pub member_teardown: DebrisMemberTeardownFn,
    /// The interlocked decrement entry used by the checked
    /// reference releases.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The shared base teardown, tail-run as the body's last
    /// step.
    pub base_destroy: DebrisBaseDestroyFn,
}

/// State of the debris effect object. The object's extent is
/// 0x24 bytes. The destructor reads the members at offsets
/// 0x18, 0x1c and 0x20 and writes only the vtable word and the
/// scene object slot at offset 0x18.
#[repr(C)]
pub struct BsTempEffectDebrisState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the scene object member (offsets
    /// 0x04..0x18); the destructor never touches them.
    pub reserved_0x04: [u8; 0x14],
    /// Scene object pointer (offset 0x18). Detached, passed to
    /// the mode branch calls, then released through the checked
    /// release; the slot is cleared inside the non-null path of
    /// that release step.
    pub scene_object_0x18: *mut u8,
    /// Raw registry member (offset 0x1c), removed through the
    /// registry entry when non-null. The slot is never written.
    pub raw_member_0x1c: *mut u8,
    /// Flag byte (offset 0x20); when set, the member teardown
    /// runs.
    pub flag_0x20: u8,
    /// Bytes after the flag byte (offsets 0x21..0x24); the
    /// destructor never touches them.
    pub reserved_0x21: [u8; 3],
}

impl BsTempEffectDebrisState {
    /// An empty object: no table word, null members and a
    /// clear flag byte.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x14],
            scene_object_0x18: ptr::null_mut(),
            raw_member_0x1c: ptr::null_mut(),
            flag_0x20: 0,
            reserved_0x21: [0; 3],
        }
    }
}

/// Teardown for the debris effect object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. When the raw member at offset 0x1c is non-null, the
///    registry remove entry runs on it with the registry
///    manager and the fixed arguments zero and one.
/// 3. When the scene object at offset 0x18 is non-null and
///    its parent word is non-null, the parent's detach entry
///    runs on the object.
/// 4. The scene object is reloaded from offset 0x18. When the
///    global mode word equals one, the first mode call runs
///    on it, the object is reloaded again, and the second
///    mode call runs on it; otherwise the mode-inactive call
///    runs with the scene manager and the reloaded object.
///    These calls are ungated: they run even when the object
///    is null.
/// 5. When the flag byte at offset 0x20 is set, the member
///    teardown runs on the owner.
/// 6. The scene object is reloaded and released through the
///    checked release; inside the non-null path the slot at
///    offset 0x18 is then cleared.
/// 7. The slot is reloaded and the checked release runs on it
///    again; the slot is always null here, so this step never
///    has an effect.
/// 8. The base teardown hook runs.
pub fn destroy_bs_temp_effect_debris(
    state: &mut BsTempEffectDebrisState,
    tables: &BsTempEffectDebrisTableWords,
    hooks: &BsTempEffectDebrisTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    if !state.raw_member_0x1c.is_null() {
        (hooks.registry_remove)(hooks.registry_manager, state.raw_member_0x1c, 0, 1);
    }
    detach_scene_object(state.scene_object_0x18, hooks.detach);
    let object = state.scene_object_0x18;
    if hooks.global_mode == 1 {
        (hooks.mode_active_first)(object, 1, 1, 0);
        let object = state.scene_object_0x18;
        (hooks.mode_active_second)(object, 1, 0);
    } else {
        (hooks.mode_inactive)(hooks.scene_manager, object);
    }
    if state.flag_0x20 != 0 {
        (hooks.member_teardown)(state);
    }
    let object = state.scene_object_0x18;
    if !object.is_null() {
        checked_ref_release(object, hooks.decrement, hooks.deleting_call);
        state.scene_object_0x18 = ptr::null_mut();
    }
    checked_ref_release(state.scene_object_0x18, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state);
}

/// The table words restored by the geometry decal teardown.
pub struct BsTempEffectGeometryDecalTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// Signature of the shared base teardown, tail-run as the
/// geometry decal body's last step. It receives the owner
/// object.
pub type GeometryDecalBaseDestroyFn = fn(*mut BsTempEffectGeometryDecalState);

/// The caller-supplied hooks for the geometry decal teardown.
pub struct BsTempEffectGeometryDecalTeardownHooks {
    /// The parent detach entry.
    pub detach: ParentDetachFn,
    /// The memory manager block release entry, used for the
    /// buffer member at offset 0x24.
    pub memory_free: MemoryManagerFreeFn,
    /// The interlocked decrement entry used by the checked
    /// reference releases.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The shared base teardown, tail-run as the body's last
    /// step.
    pub base_destroy: GeometryDecalBaseDestroyFn,
}

/// State of the geometry decal effect object. The object's
/// extent is 0x64 bytes. The destructor reads the members at
/// offsets 0x1c, 0x24, 0x2c, 0x30 and 0x34 and writes only the
/// vtable word and the member slots at offsets 0x1c, 0x2c and
/// 0x30.
#[repr(C)]
pub struct BsTempEffectGeometryDecalState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the scene object member (offsets
    /// 0x04..0x1c); the destructor never touches them.
    pub reserved_0x04: [u8; 0x18],
    /// Scene object pointer (offset 0x1c). Detached, then
    /// released through the checked release; the slot is
    /// cleared inside the non-null path of that release step.
    pub scene_object_0x1c: *mut u8,
    /// Bytes between the scene object and the buffer member
    /// (offsets 0x20..0x24); the destructor never touches
    /// them.
    pub reserved_0x20: [u8; 4],
    /// Heap buffer pointer (offset 0x24), freed through the
    /// memory manager when non-null. The slot is never
    /// written.
    pub buffer_0x24: *mut u8,
    /// Bytes between the buffer and the first counted member
    /// (offsets 0x28..0x2c); the destructor never touches
    /// them.
    pub reserved_0x28: [u8; 4],
    /// Reference-counted member (offset 0x2c), released
    /// through the checked release; the slot is cleared
    /// inside the non-null path.
    pub ref_member_0x2c: *mut u8,
    /// Reference-counted member (offset 0x30), released
    /// through the checked release; the slot is cleared
    /// inside the non-null path.
    pub ref_member_0x30: *mut u8,
    /// Reference-counted member (offset 0x34), released
    /// through the checked release. The slot is never
    /// written.
    pub ref_member_0x34: *mut u8,
    /// Bytes after the last counted member (offsets
    /// 0x38..0x64); the destructor never touches them.
    pub reserved_0x38: [u8; 0x2c],
}

impl BsTempEffectGeometryDecalState {
    /// An empty object: no table word and null members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x18],
            scene_object_0x1c: ptr::null_mut(),
            reserved_0x20: [0; 4],
            buffer_0x24: ptr::null_mut(),
            reserved_0x28: [0; 4],
            ref_member_0x2c: ptr::null_mut(),
            ref_member_0x30: ptr::null_mut(),
            ref_member_0x34: ptr::null_mut(),
            reserved_0x38: [0; 0x2c],
        }
    }
}

/// Teardown for the geometry decal effect object. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. When the scene object at offset 0x1c is non-null: when
///    its parent word is non-null the parent's detach entry
///    runs on it; the member is then reloaded and released
///    through the checked release, and the slot is cleared.
/// 3. When the buffer at offset 0x24 is non-null it is freed
///    through the memory manager. The slot is never written.
/// 4. The member at offset 0x2c is released through the
///    checked release; inside the non-null path the slot is
///    cleared.
/// 5. The member at offset 0x30 is released the same way,
///    with its slot cleared inside the non-null path.
/// 6. The member at offset 0x34 is released through the
///    checked release, with no slot write.
/// 7. Three repeated releases run in the order offset 0x30,
///    offset 0x2c, offset 0x1c; every slot is null here, so
///    none of them has an effect.
/// 8. The base teardown hook runs.
pub fn destroy_bs_temp_effect_geometry_decal(
    state: &mut BsTempEffectGeometryDecalState,
    tables: &BsTempEffectGeometryDecalTableWords,
    hooks: &BsTempEffectGeometryDecalTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    if !state.scene_object_0x1c.is_null() {
        detach_scene_object(state.scene_object_0x1c, hooks.detach);
        let object = state.scene_object_0x1c;
        if !object.is_null() {
            checked_ref_release(object, hooks.decrement, hooks.deleting_call);
            state.scene_object_0x1c = ptr::null_mut();
        }
    }
    if !state.buffer_0x24.is_null() {
        (hooks.memory_free)(state.buffer_0x24);
    }
    let member = state.ref_member_0x2c;
    if !member.is_null() {
        checked_ref_release(member, hooks.decrement, hooks.deleting_call);
        state.ref_member_0x2c = ptr::null_mut();
    }
    let member = state.ref_member_0x30;
    if !member.is_null() {
        checked_ref_release(member, hooks.decrement, hooks.deleting_call);
        state.ref_member_0x30 = ptr::null_mut();
    }
    checked_ref_release(state.ref_member_0x34, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.ref_member_0x30, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.ref_member_0x2c, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.scene_object_0x1c, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state);
}

/// The table words restored by the particle teardown.
pub struct BsTempEffectParticleTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// Signature of the particle member teardown, run as the
/// body's first step after the table word is restored. It
/// receives the owner object.
pub type ParticleMemberTeardownFn = fn(*mut BsTempEffectParticleState);
/// Signature of the shared base teardown, tail-run as the
/// particle body's last step. It receives the owner object.
pub type ParticleBaseDestroyFn = fn(*mut BsTempEffectParticleState);

/// The caller-supplied hooks and globals for the particle
/// teardown.
pub struct BsTempEffectParticleTeardownHooks {
    /// The member teardown, run unconditionally before any
    /// member work.
    pub member_teardown: ParticleMemberTeardownFn,
    /// The registry manager value handed to the registry
    /// remove entry.
    pub registry_manager: *mut u8,
    /// The registry remove entry.
    pub registry_remove: RegistryRemoveFn,
    /// The parent detach entry.
    pub detach: ParentDetachFn,
    /// The interlocked decrement entry used by the checked
    /// reference releases.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The shared base teardown, tail-run as the body's last
    /// step.
    pub base_destroy: ParticleBaseDestroyFn,
}

/// State of the particle effect object. The object's extent
/// is 0x74 bytes. The destructor reads the members at offsets
/// 0x18, 0x1c and 0x20 and writes only the vtable word and the
/// scene object slot at offset 0x18.
#[repr(C)]
pub struct BsTempEffectParticleState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the scene object member (offsets
    /// 0x04..0x18); the destructor never touches them.
    pub reserved_0x04: [u8; 0x14],
    /// Scene object pointer (offset 0x18). Detached, then
    /// released through the checked release; the slot is
    /// cleared inside the non-null path of that release step.
    pub scene_object_0x18: *mut u8,
    /// Raw registry member (offset 0x1c), removed through the
    /// registry entry when non-null. The slot is never written.
    pub raw_member_0x1c: *mut u8,
    /// Reference-counted member (offset 0x20), released
    /// through the checked release. The slot is never written.
    pub ref_member_0x20: *mut u8,
    /// Bytes after the counted member (offsets 0x24..0x74);
    /// the destructor never touches them.
    pub reserved_0x24: [u8; 0x50],
}

impl BsTempEffectParticleState {
    /// An empty object: no table word and null members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x14],
            scene_object_0x18: ptr::null_mut(),
            raw_member_0x1c: ptr::null_mut(),
            ref_member_0x20: ptr::null_mut(),
            reserved_0x24: [0; 0x50],
        }
    }
}

/// Teardown for the particle effect object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The member teardown runs on the owner, unconditionally,
///    before any member work.
/// 3. When the raw member at offset 0x1c is non-null, the
///    registry remove entry runs on it with the registry
///    manager and the fixed arguments zero and one.
/// 4. When the scene object at offset 0x18 is non-null and
///    its parent word is non-null, the parent's detach entry
///    runs on the object.
/// 5. The scene object is reloaded and released through the
///    checked release; inside the non-null path the slot at
///    offset 0x18 is then cleared.
/// 6. The member at offset 0x20 is released through the
///    checked release, with no slot write.
/// 7. The scene object slot is reloaded and the checked
///    release runs on it again; the slot is always null here,
///    so this step never has an effect.
/// 8. The base teardown hook runs.
pub fn destroy_bs_temp_effect_particle(
    state: &mut BsTempEffectParticleState,
    tables: &BsTempEffectParticleTableWords,
    hooks: &BsTempEffectParticleTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    (hooks.member_teardown)(state);
    if !state.raw_member_0x1c.is_null() {
        (hooks.registry_remove)(hooks.registry_manager, state.raw_member_0x1c, 0, 1);
    }
    detach_scene_object(state.scene_object_0x18, hooks.detach);
    let object = state.scene_object_0x18;
    if !object.is_null() {
        checked_ref_release(object, hooks.decrement, hooks.deleting_call);
        state.scene_object_0x18 = ptr::null_mut();
    }
    checked_ref_release(state.ref_member_0x20, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.scene_object_0x18, hooks.decrement, hooks.deleting_call);
    (hooks.base_destroy)(state);
}

#[cfg(test)]
mod bs_temp_effect_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Address of the debris state under destroy, for the
    /// mutating mode call below.
    static DEBRIS_OWNER: Mutex<usize> = Mutex::new(0);
    /// Replacement scene object installed by the mutating mode
    /// call.
    static DEBRIS_REPLACEMENT: Mutex<usize> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        *DEBRIS_OWNER.lock().unwrap() = 0;
        *DEBRIS_REPLACEMENT.lock().unwrap() = 0;
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn record(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    /// Builds a fake object as a zeroed byte block of `size`
    /// bytes, leaked for the duration of the test.
    fn fake_block(size: usize) -> *mut u8 {
        let block = vec![0u8; size].into_boxed_slice();
        Box::leak(block).as_mut_ptr()
    }

    /// Builds a fake reference-counted object: a zeroed block
    /// whose count word at byte offset 4 starts at `count`.
    fn fake_counted(count: u32) -> *mut u8 {
        let object = fake_block(16);
        // Tests only hand this helper blocks it just built.
        unsafe {
            *(object.add(4) as *mut u32) = count;
        }
        object
    }

    /// Builds a fake scene object whose parent word at byte
    /// offset 0x18 is `parent`; the object itself is also a
    /// counted object starting at `count`.
    fn fake_scene(parent: *mut u8, count: u32) -> *mut u8 {
        let object = fake_block(0x20);
        // Tests only hand this helper blocks it just built.
        unsafe {
            *(object.add(4) as *mut u32) = count;
            *(object.add(0x18) as *mut *mut u8) = parent;
        }
        object
    }

    fn recording_decrement(count_word: &mut u32) -> u32 {
        let object = (count_word as *mut u32 as usize - 4) as *mut u8;
        record(format!("dec:{}", object as usize));
        *count_word -= 1;
        *count_word
    }

    fn recording_deleting_call(object: *mut u8) {
        record(format!("delete:{}", object as usize));
    }

    fn recording_registry_remove(manager: *mut u8, raw: *mut u8, arg0: u32, arg1: u32) {
        record(format!(
            "registry:{}:{}:{}:{}",
            manager as usize, raw as usize, arg0, arg1
        ));
    }

    fn recording_detach(parent: *mut u8, object: *mut u8) {
        record(format!("detach:{}:{}", parent as usize, object as usize));
    }

    fn recording_memory_free(block: *mut u8) {
        record(format!("mem_free:{}", block as usize));
    }

    fn recording_mode_first(object: *mut u8, a: u32, b: u32, c: u32) {
        record(format!("mode_first:{}:{}:{}:{}", object as usize, a, b, c));
    }

    /// The first mode call, additionally replacing the owner's
    /// scene object slot with the registered replacement,
    /// proving the destroy reloads the slot after this call.
    fn mutating_mode_first(object: *mut u8, a: u32, b: u32, c: u32) {
        recording_mode_first(object, a, b, c);
        let owner = *DEBRIS_OWNER.lock().unwrap() as *mut BsTempEffectDebrisState;
        let replacement = *DEBRIS_REPLACEMENT.lock().unwrap() as *mut u8;
        // Only used with the live state the test registered.
        unsafe {
            (*owner).scene_object_0x18 = replacement;
        }
    }

    fn recording_mode_second(object: *mut u8, a: u32, b: u32) {
        record(format!("mode_second:{}:{}:{}", object as usize, a, b));
    }

    fn recording_mode_inactive(manager: *mut u8, object: *mut u8) {
        record(format!("mode_inactive:{}:{}", manager as usize, object as usize));
    }

    fn recording_debris_member(owner: *mut BsTempEffectDebrisState) {
        record(format!("debris_member:{}", owner as usize));
    }

    fn recording_debris_base(owner: *mut BsTempEffectDebrisState) {
        record(format!("base:{}", owner as usize));
    }

    fn recording_decal_base(owner: *mut BsTempEffectGeometryDecalState) {
        record(format!("base:{}", owner as usize));
    }

    fn recording_particle_member(owner: *mut BsTempEffectParticleState) {
        record(format!("particle_member:{}", owner as usize));
    }

    fn recording_particle_base(owner: *mut BsTempEffectParticleState) {
        record(format!("base:{}", owner as usize));
    }

    fn debris_hooks(mode: u32) -> BsTempEffectDebrisTeardownHooks {
        BsTempEffectDebrisTeardownHooks {
            registry_manager: 0x1111_usize as *mut u8,
            registry_remove: recording_registry_remove,
            detach: recording_detach,
            global_mode: mode,
            scene_manager: 0x2222_usize as *mut u8,
            mode_active_first: recording_mode_first,
            mode_active_second: recording_mode_second,
            mode_inactive: recording_mode_inactive,
            member_teardown: recording_debris_member,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_debris_base,
        }
    }

    fn decal_hooks() -> BsTempEffectGeometryDecalTeardownHooks {
        BsTempEffectGeometryDecalTeardownHooks {
            detach: recording_detach,
            memory_free: recording_memory_free,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_decal_base,
        }
    }

    fn particle_hooks() -> BsTempEffectParticleTeardownHooks {
        BsTempEffectParticleTeardownHooks {
            member_teardown: recording_particle_member,
            registry_manager: 0x1111_usize as *mut u8,
            registry_remove: recording_registry_remove,
            detach: recording_detach,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: recording_particle_base,
        }
    }

    #[test]
    fn debris_empty_object_runs_only_mode_inactive_and_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BsTempEffectDebrisState::new();
        state.vtable = 0xdead;
        let owner = &state as *const BsTempEffectDebrisState as usize;
        destroy_bs_temp_effect_debris(
            &mut state,
            &BsTempEffectDebrisTableWords {
                own_vtable: BS_TEMP_EFFECT_DEBRIS_TABLE_WORD,
            },
            &debris_hooks(0),
        );
        assert_eq!(state.vtable, BS_TEMP_EFFECT_DEBRIS_TABLE_WORD);
        assert_eq!(
            events(),
            vec![
                format!("mode_inactive:{}:{}", 0x2222_usize, 0_usize),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn debris_full_object_mode_one_with_slot_replacement() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let parent = fake_block(16);
        let scene = fake_scene(parent, 1);
        let replacement = fake_counted(1);
        let raw = fake_block(8);
        let mut state = BsTempEffectDebrisState::new();
        state.scene_object_0x18 = scene;
        state.raw_member_0x1c = raw;
        state.flag_0x20 = 1;
        let owner = &mut state as *mut BsTempEffectDebrisState as usize;
        *DEBRIS_OWNER.lock().unwrap() = owner;
        *DEBRIS_REPLACEMENT.lock().unwrap() = replacement as usize;
        let mut hooks = debris_hooks(1);
        hooks.mode_active_first = mutating_mode_first;
        destroy_bs_temp_effect_debris(
            &mut state,
            &BsTempEffectDebrisTableWords {
                own_vtable: BS_TEMP_EFFECT_DEBRIS_TABLE_WORD,
            },
            &hooks,
        );
        // The first mode call replaced the slot, so the second
        // mode call and the checked release act on the
        // replacement; the original scene object is detached
        // but never decremented. The repeated release at the
        // end is dead: the replacement was decremented once.
        assert_eq!(
            events(),
            vec![
                format!(
                    "registry:{}:{}:0:1",
                    0x1111_usize, raw as usize
                ),
                format!("detach:{}:{}", parent as usize, scene as usize),
                format!("mode_first:{}:1:1:0", scene as usize),
                format!("mode_second:{}:1:0", replacement as usize),
                format!("debris_member:{}", owner),
                format!("dec:{}", replacement as usize),
                format!("delete:{}", replacement as usize),
                format!("base:{}", owner),
            ]
        );
        assert!(state.scene_object_0x18.is_null());
        assert_eq!(state.raw_member_0x1c, raw);
    }

    #[test]
    fn debris_mode_other_than_one_uses_inactive_call() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let scene = fake_scene(ptr::null_mut(), 2);
        let mut state = BsTempEffectDebrisState::new();
        state.scene_object_0x18 = scene;
        let owner = &state as *const BsTempEffectDebrisState as usize;
        destroy_bs_temp_effect_debris(
            &mut state,
            &BsTempEffectDebrisTableWords {
                own_vtable: BS_TEMP_EFFECT_DEBRIS_TABLE_WORD,
            },
            &debris_hooks(2),
        );
        assert_eq!(
            events(),
            vec![
                format!("mode_inactive:{}:{}", 0x2222_usize, scene as usize),
                format!("dec:{}", scene as usize),
                format!("base:{}", owner),
            ]
        );
        assert!(state.scene_object_0x18.is_null());
    }

    #[test]
    fn debris_parent_null_skips_detach_and_nonzero_count_skips_delete() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let scene = fake_scene(ptr::null_mut(), 3);
        let mut state = BsTempEffectDebrisState::new();
        state.scene_object_0x18 = scene;
        destroy_bs_temp_effect_debris(
            &mut state,
            &BsTempEffectDebrisTableWords {
                own_vtable: BS_TEMP_EFFECT_DEBRIS_TABLE_WORD,
            },
            &debris_hooks(1),
        );
        // No detach (parent null), no delete (count 3 -> 2),
        // but the slot is still cleared inside the non-null
        // path, and the flag byte is clear so no member
        // teardown runs.
        assert_eq!(
            events(),
            vec![
                format!("mode_first:{}:1:1:0", scene as usize),
                format!("mode_second:{}:1:0", scene as usize),
                format!("dec:{}", scene as usize),
                format!(
                    "base:{}",
                    &state as *const BsTempEffectDebrisState as usize
                ),
            ]
        );
        assert!(state.scene_object_0x18.is_null());
    }

    #[test]
    fn debris_flag_set_without_raw_or_scene_runs_member_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BsTempEffectDebrisState::new();
        state.flag_0x20 = 0x7f;
        let owner = &state as *const BsTempEffectDebrisState as usize;
        destroy_bs_temp_effect_debris(
            &mut state,
            &BsTempEffectDebrisTableWords {
                own_vtable: BS_TEMP_EFFECT_DEBRIS_TABLE_WORD,
            },
            &debris_hooks(1),
        );
        // Mode calls are ungated and receive the null object;
        // the member teardown runs between them and the base.
        assert_eq!(
            events(),
            vec![
                format!("mode_first:{}:1:1:0", 0_usize),
                format!("mode_second:{}:1:0", 0_usize),
                format!("debris_member:{}", owner),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn debris_raw_only_runs_registry_remove() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let raw = fake_block(8);
        let mut state = BsTempEffectDebrisState::new();
        state.raw_member_0x1c = raw;
        let owner = &state as *const BsTempEffectDebrisState as usize;
        destroy_bs_temp_effect_debris(
            &mut state,
            &BsTempEffectDebrisTableWords {
                own_vtable: BS_TEMP_EFFECT_DEBRIS_TABLE_WORD,
            },
            &debris_hooks(0),
        );
        assert_eq!(
            events(),
            vec![
                format!("registry:{}:{}:0:1", 0x1111_usize, raw as usize),
                format!("mode_inactive:{}:{}", 0x2222_usize, 0_usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.raw_member_0x1c, raw);
    }

    #[test]
    fn decal_empty_object_runs_only_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BsTempEffectGeometryDecalState::new();
        state.vtable = 0xdead;
        let owner = &state as *const BsTempEffectGeometryDecalState as usize;
        destroy_bs_temp_effect_geometry_decal(
            &mut state,
            &BsTempEffectGeometryDecalTableWords {
                own_vtable: BS_TEMP_EFFECT_GEOMETRY_DECAL_TABLE_WORD,
            },
            &decal_hooks(),
        );
        assert_eq!(state.vtable, BS_TEMP_EFFECT_GEOMETRY_DECAL_TABLE_WORD);
        assert_eq!(events(), vec![format!("base:{}", owner)]);
    }

    #[test]
    fn decal_full_object_releases_every_member_in_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let parent = fake_block(16);
        let scene = fake_scene(parent, 1);
        let buffer = fake_block(8);
        let member2c = fake_counted(1);
        let member30 = fake_counted(2);
        let member34 = fake_counted(1);
        let mut state = BsTempEffectGeometryDecalState::new();
        state.scene_object_0x1c = scene;
        state.buffer_0x24 = buffer;
        state.ref_member_0x2c = member2c;
        state.ref_member_0x30 = member30;
        state.ref_member_0x34 = member34;
        let owner = &state as *const BsTempEffectGeometryDecalState as usize;
        destroy_bs_temp_effect_geometry_decal(
            &mut state,
            &BsTempEffectGeometryDecalTableWords {
                own_vtable: BS_TEMP_EFFECT_GEOMETRY_DECAL_TABLE_WORD,
            },
            &decal_hooks(),
        );
        // Each counted member is decremented exactly once: the
        // three repeated releases at the end are dead. The
        // 0x34 slot keeps its value (no clear store), while
        // 0x1c / 0x2c / 0x30 are cleared; the buffer slot also
        // keeps its value.
        assert_eq!(
            events(),
            vec![
                format!("detach:{}:{}", parent as usize, scene as usize),
                format!("dec:{}", scene as usize),
                format!("delete:{}", scene as usize),
                format!("mem_free:{}", buffer as usize),
                format!("dec:{}", member2c as usize),
                format!("delete:{}", member2c as usize),
                format!("dec:{}", member30 as usize),
                format!("dec:{}", member34 as usize),
                format!("delete:{}", member34 as usize),
                format!("base:{}", owner),
            ]
        );
        assert!(state.scene_object_0x1c.is_null());
        assert!(state.ref_member_0x2c.is_null());
        assert!(state.ref_member_0x30.is_null());
        assert_eq!(state.ref_member_0x34, member34);
        assert_eq!(state.buffer_0x24, buffer);
    }

    #[test]
    fn decal_parent_null_skips_detach_but_releases_scene() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let scene = fake_scene(ptr::null_mut(), 1);
        let mut state = BsTempEffectGeometryDecalState::new();
        state.scene_object_0x1c = scene;
        destroy_bs_temp_effect_geometry_decal(
            &mut state,
            &BsTempEffectGeometryDecalTableWords {
                own_vtable: BS_TEMP_EFFECT_GEOMETRY_DECAL_TABLE_WORD,
            },
            &decal_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", scene as usize),
                format!("delete:{}", scene as usize),
                format!(
                    "base:{}",
                    &state as *const BsTempEffectGeometryDecalState as usize
                ),
            ]
        );
        assert!(state.scene_object_0x1c.is_null());
    }

    #[test]
    fn decal_buffer_only_is_freed_without_slot_write() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buffer = fake_block(8);
        let mut state = BsTempEffectGeometryDecalState::new();
        state.buffer_0x24 = buffer;
        destroy_bs_temp_effect_geometry_decal(
            &mut state,
            &BsTempEffectGeometryDecalTableWords {
                own_vtable: BS_TEMP_EFFECT_GEOMETRY_DECAL_TABLE_WORD,
            },
            &decal_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("mem_free:{}", buffer as usize),
                format!(
                    "base:{}",
                    &state as *const BsTempEffectGeometryDecalState as usize
                ),
            ]
        );
        assert_eq!(state.buffer_0x24, buffer);
    }

    #[test]
    fn decal_last_member_only_releases_without_clearing_slot() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member34 = fake_counted(2);
        let mut state = BsTempEffectGeometryDecalState::new();
        state.ref_member_0x34 = member34;
        destroy_bs_temp_effect_geometry_decal(
            &mut state,
            &BsTempEffectGeometryDecalTableWords {
                own_vtable: BS_TEMP_EFFECT_GEOMETRY_DECAL_TABLE_WORD,
            },
            &decal_hooks(),
        );
        // Count 2 -> 1: no delete, and the slot is never
        // written by this step.
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", member34 as usize),
                format!(
                    "base:{}",
                    &state as *const BsTempEffectGeometryDecalState as usize
                ),
            ]
        );
        assert_eq!(state.ref_member_0x34, member34);
    }

    #[test]
    fn decal_middle_members_clear_slots_on_nonzero_counts() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member2c = fake_counted(5);
        let member30 = fake_counted(5);
        let mut state = BsTempEffectGeometryDecalState::new();
        state.ref_member_0x2c = member2c;
        state.ref_member_0x30 = member30;
        destroy_bs_temp_effect_geometry_decal(
            &mut state,
            &BsTempEffectGeometryDecalTableWords {
                own_vtable: BS_TEMP_EFFECT_GEOMETRY_DECAL_TABLE_WORD,
            },
            &decal_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("dec:{}", member2c as usize),
                format!("dec:{}", member30 as usize),
                format!(
                    "base:{}",
                    &state as *const BsTempEffectGeometryDecalState as usize
                ),
            ]
        );
        assert!(state.ref_member_0x2c.is_null());
        assert!(state.ref_member_0x30.is_null());
    }

    #[test]
    fn particle_empty_object_runs_member_teardown_then_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = BsTempEffectParticleState::new();
        state.vtable = 0xdead;
        let owner = &state as *const BsTempEffectParticleState as usize;
        destroy_bs_temp_effect_particle(
            &mut state,
            &BsTempEffectParticleTableWords {
                own_vtable: BS_TEMP_EFFECT_PARTICLE_TABLE_WORD,
            },
            &particle_hooks(),
        );
        assert_eq!(state.vtable, BS_TEMP_EFFECT_PARTICLE_TABLE_WORD);
        assert_eq!(
            events(),
            vec![
                format!("particle_member:{}", owner),
                format!("base:{}", owner),
            ]
        );
    }

    #[test]
    fn particle_full_object_releases_in_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let parent = fake_block(16);
        let scene = fake_scene(parent, 1);
        let raw = fake_block(8);
        let member20 = fake_counted(1);
        let mut state = BsTempEffectParticleState::new();
        state.scene_object_0x18 = scene;
        state.raw_member_0x1c = raw;
        state.ref_member_0x20 = member20;
        let owner = &state as *const BsTempEffectParticleState as usize;
        destroy_bs_temp_effect_particle(
            &mut state,
            &BsTempEffectParticleTableWords {
                own_vtable: BS_TEMP_EFFECT_PARTICLE_TABLE_WORD,
            },
            &particle_hooks(),
        );
        // The scene object is decremented exactly once (the
        // repeated release is dead); the 0x20 slot keeps its
        // value while the scene slot is cleared.
        assert_eq!(
            events(),
            vec![
                format!("particle_member:{}", owner),
                format!("registry:{}:{}:0:1", 0x1111_usize, raw as usize),
                format!("detach:{}:{}", parent as usize, scene as usize),
                format!("dec:{}", scene as usize),
                format!("delete:{}", scene as usize),
                format!("dec:{}", member20 as usize),
                format!("delete:{}", member20 as usize),
                format!("base:{}", owner),
            ]
        );
        assert!(state.scene_object_0x18.is_null());
        assert_eq!(state.ref_member_0x20, member20);
        assert_eq!(state.raw_member_0x1c, raw);
    }

    #[test]
    fn particle_parent_null_skips_detach() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let scene = fake_scene(ptr::null_mut(), 2);
        let mut state = BsTempEffectParticleState::new();
        state.scene_object_0x18 = scene;
        destroy_bs_temp_effect_particle(
            &mut state,
            &BsTempEffectParticleTableWords {
                own_vtable: BS_TEMP_EFFECT_PARTICLE_TABLE_WORD,
            },
            &particle_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!(
                    "particle_member:{}",
                    &state as *const BsTempEffectParticleState as usize
                ),
                format!("dec:{}", scene as usize),
                format!(
                    "base:{}",
                    &state as *const BsTempEffectParticleState as usize
                ),
            ]
        );
        assert!(state.scene_object_0x18.is_null());
    }

    #[test]
    fn particle_counted_member_only_releases_after_member_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member20 = fake_counted(3);
        let mut state = BsTempEffectParticleState::new();
        state.ref_member_0x20 = member20;
        destroy_bs_temp_effect_particle(
            &mut state,
            &BsTempEffectParticleTableWords {
                own_vtable: BS_TEMP_EFFECT_PARTICLE_TABLE_WORD,
            },
            &particle_hooks(),
        );
        // No registry call (raw null), no detach or scene
        // release (scene null); count 3 -> 2 so no delete.
        assert_eq!(
            events(),
            vec![
                format!(
                    "particle_member:{}",
                    &state as *const BsTempEffectParticleState as usize
                ),
                format!("dec:{}", member20 as usize),
                format!(
                    "base:{}",
                    &state as *const BsTempEffectParticleState as usize
                ),
            ]
        );
        assert_eq!(state.ref_member_0x20, member20);
    }

    #[test]
    fn particle_raw_only_runs_registry_after_member_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let raw = fake_block(8);
        let mut state = BsTempEffectParticleState::new();
        state.raw_member_0x1c = raw;
        let owner = &state as *const BsTempEffectParticleState as usize;
        destroy_bs_temp_effect_particle(
            &mut state,
            &BsTempEffectParticleTableWords {
                own_vtable: BS_TEMP_EFFECT_PARTICLE_TABLE_WORD,
            },
            &particle_hooks(),
        );
        assert_eq!(
            events(),
            vec![
                format!("particle_member:{}", owner),
                format!("registry:{}:{}:0:1", 0x1111_usize, raw as usize),
                format!("base:{}", owner),
            ]
        );
        assert_eq!(state.raw_member_0x1c, raw);
    }
}
