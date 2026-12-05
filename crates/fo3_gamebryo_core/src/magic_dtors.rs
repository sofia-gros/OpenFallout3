//! Magic family destructor cores.
//!
//! Seven magic-family bodies: two effect bodies (a family base
//! and its absorb derivative), three projectile bodies (a family
//! base, its ball derivative and the missile body) and two
//! standalone bodies (a model hit effect and a non-actor caster).
//! Each body first restores its own vtable words, then works
//! through its members in the original order: reference-counted
//! members released through the checked release (the count word
//! at byte offset 4 of the released object is decremented, and
//! the object's deleting entry runs only when the decrement
//! reaches zero), heap members freed through the memory manager,
//! list heads destroyed through the shared list-head entry, and
//! embedded tile members queried and released through the tile
//! entries. The absorb body tail-runs the effect family base on
//! the same object, and the ball projectile body tail-runs the
//! projectile family base on the same object; the missile body
//! does not run the projectile base at all — its only tail step
//! is its own member teardown.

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

/// Signature of the parent detach entry (the entry at byte
/// offset 0xe8 of the parent's table). It receives the parent
/// and the object being detached from it.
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

/// Detaches the object from its parent when the parent word at
/// byte offset 0x18 of the object is non-null. The detach entry
/// receives the parent first and the object second. The caller
/// guarantees the object is non-null.
fn detach_from_parent(object: *mut u8, detach: ParentDetachFn) {
    // The caller guarantees the object carries its parent word
    // at byte offset 0x18.
    let parent = unsafe { *(object.add(0x18) as *const *mut u8) };
    if !parent.is_null() {
        detach(parent, object);
    }
}

/// Own class table word of the active effect class.
pub const ACTIVE_EFFECT_TABLE_WORD: usize = 0xe09cdc;
/// Own class table word of the absorb effect class.
pub const ABSORB_EFFECT_TABLE_WORD: usize = 0xe09bfc;
/// Own class table word of the magic projectile class.
pub const MAGIC_PROJECTILE_TABLE_WORD: usize = 0xe0b52c;
/// Second table word of the magic projectile class, restored
/// at offset 0x18.
pub const MAGIC_PROJECTILE_SECOND_TABLE_WORD: usize = 0xe0b524;
/// Own class table word of the magic ball projectile class.
pub const MAGIC_BALL_PROJECTILE_TABLE_WORD: usize = 0xe0a88c;
/// Second table word of the magic ball projectile class,
/// restored at offset 0x18.
pub const MAGIC_BALL_PROJECTILE_SECOND_TABLE_WORD: usize = 0xe0a880;
/// Own class table word of the magic model hit effect class.
pub const MAGIC_MODEL_HIT_EFFECT_TABLE_WORD: usize = 0xe0b41c;
/// Own class table word of the non-actor magic caster class.
pub const NON_ACTOR_MAGIC_CASTER_TABLE_WORD: usize = 0xe0bf30;
/// Table word of the caster's embedded member at offset 0x0c.
pub const NON_ACTOR_MAGIC_CASTER_MEMBER_TABLE_WORD: usize = 0xe0bedc;
/// Base class table word the caster body restores at offset 0
/// as its last step.
pub const NON_ACTOR_MAGIC_CASTER_BASE_TABLE_WORD: usize = 0xdb5760;
/// Own class table word of the missile projectile class.
pub const MISSILE_PROJECTILE_TABLE_WORD: usize = 0xe1c4bc;
/// Second table word of the missile projectile class, restored
/// at offset 0x18.
pub const MISSILE_PROJECTILE_SECOND_TABLE_WORD: usize = 0xe1c4b4;

/// Signature of the shared list-head destroy entry. It receives
/// the head node of the list being destroyed.
pub type ListHeadDestroyFn = fn(*mut u8);

/// Signature of the tile query entry. It receives the embedded
/// tile member and returns whether the member is present.
pub type TileQueryFn = fn(*mut u8) -> bool;

/// Signature of the tile release entry. It receives the
/// embedded tile member.
pub type TileReleaseFn = fn(*mut u8);

/// Signature of the tile detach entry. It receives the embedded
/// tile member.
pub type TileDetachFn = fn(*mut u8);

/// One node of the active effect's member list. The value word
/// points at the list item; the next word points at the
/// following node.
#[repr(C)]
pub struct ActiveEffectListNode {
    /// Item pointer (offset 0).
    pub value_0x00: *mut u8,
    /// Next node pointer (offset 4).
    pub next_0x04: *mut ActiveEffectListNode,
}

/// The table words restored by the active effect teardown.
pub struct ActiveEffectTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the active effect teardown.
pub struct ActiveEffectTeardownHooks {
    /// The shared list-head destroy entry.
    pub list_head_destroy: ListHeadDestroyFn,
    /// The memory manager block release entry, used for the
    /// list head itself after its second destroy.
    pub memory_free: MemoryManagerFreeFn,
    /// The tile query entry, run on the embedded tile member at
    /// offset 0x30.
    pub tile_query: TileQueryFn,
    /// The tile release entry, run on the embedded tile member
    /// when the query succeeds.
    pub tile_release: TileReleaseFn,
    /// The tile detach entry, tail-run on the embedded tile
    /// member when the query succeeds.
    pub tile_detach: TileDetachFn,
}

/// State of the active effect object. The destructor reads the
/// list head at offset 0x40 and the embedded tile member at
/// offset 0x30, and writes only the vtable word. The list head
/// slot is never cleared.
#[repr(C)]
pub struct ActiveEffectState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the embedded tile member (offsets
    /// 0x04..0x30); the destructor never touches them.
    pub reserved_0x04: [u8; 0x2c],
    /// Embedded tile member (offsets 0x30..0x40); only its
    /// address is handed to the tile entries.
    pub tile_member_0x30: [u8; 0x10],
    /// Head node of the member list (offset 0x40). The slot is
    /// never written.
    pub list_head_0x40: *mut ActiveEffectListNode,
    /// Trailing bytes (offsets 0x44..0x48).
    pub reserved_0x44: [u8; 4],
}

impl ActiveEffectState {
    /// An empty object: no table word and a null list head.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x2c],
            tile_member_0x30: [0; 0x10],
            list_head_0x40: ptr::null_mut(),
            reserved_0x44: [0; 4],
        }
    }
}

/// Teardown for the active effect object, the family base of
/// the absorb effect body. The steps run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The member list is walked from its head. The walk stops
///    at a null node, and stops before a node whose next word
///    and value word are both null. Every visited item is
///    marked active (the byte at offset 0x24 of the item is set
///    to one) and its owner word at offset 0x18 is cleared.
/// 3. When the list head is non-null, the list-head destroy
///    entry runs on it.
/// 4. The list head is reloaded; when non-null, the list-head
///    destroy entry runs on it again and the head block itself
///    is freed through the memory manager.
/// 5. The tile query entry runs on the embedded tile member;
///    when it succeeds, the tile release entry runs on the
///    member and the tile detach entry is tail-run on it. When
///    the query fails, neither runs.
pub fn destroy_active_effect(
    state: &mut ActiveEffectState,
    tables: &ActiveEffectTableWords,
    hooks: &ActiveEffectTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    let mut node = state.list_head_0x40;
    while !node.is_null() {
        // The caller guarantees the node carries its value and
        // next words at offsets 0 and 4, and that every visited
        // item carries its owner word at offset 0x18 and its
        // active byte at offset 0x24.
        let (value, next) = unsafe { ((*node).value_0x00, (*node).next_0x04) };
        if next.is_null() && value.is_null() {
            break;
        }
        unsafe {
            *(value.add(0x24)) = 1;
            *(value.add(0x18) as *mut usize) = 0;
        }
        node = next;
    }
    if !state.list_head_0x40.is_null() {
        (hooks.list_head_destroy)(state.list_head_0x40 as *mut u8);
    }
    let head = state.list_head_0x40;
    if !head.is_null() {
        (hooks.list_head_destroy)(head as *mut u8);
        (hooks.memory_free)(head as *mut u8);
    }
    let owner = state as *mut ActiveEffectState as *mut u8;
    // The embedded tile member begins at offset 0x30.
    let tile_member = unsafe { owner.add(0x30) };
    if (hooks.tile_query)(tile_member) {
        (hooks.tile_release)(tile_member);
        (hooks.tile_detach)(tile_member);
    }
}

/// Signature of the absorb effect's first member call. It
/// receives the member at offset 0x4c first and the member at
/// offset 0x58 second.
pub type AbsorbEffectPairCallFn = fn(*mut u8, *mut u8);

/// Signature of the effect family base teardown, tail-run as
/// the absorb body's last step. It receives the owner object.
pub type ActiveEffectBaseDestroyFn = fn(*mut u8);

/// The table words restored by the absorb effect teardown.
pub struct AbsorbEffectTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the absorb effect teardown.
pub struct AbsorbEffectTeardownHooks {
    /// The first member call, run on the members at offsets
    /// 0x4c and 0x58 before any release.
    pub pair_call: AbsorbEffectPairCallFn,
    /// The parent detach entry.
    pub detach: ParentDetachFn,
    /// The interlocked decrement entry used by the checked
    /// reference releases.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The effect family base teardown, tail-run as the body's
    /// last step on the same object.
    pub base_destroy: ActiveEffectBaseDestroyFn,
}

/// State of the absorb effect object. The object shares the
/// active effect layout up to offset 0x48 and adds four
/// reference-counted members at offsets 0x4c, 0x50, 0x54 and
/// 0x58. The destructor writes the vtable word and the slots at
/// offsets 0x58 and 0x4c (each cleared inside its non-null
/// path); the slots at offsets 0x50 and 0x54 are never written.
#[repr(C)]
pub struct AbsorbEffectState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the embedded tile member (offsets
    /// 0x04..0x30), inherited from the effect base; the
    /// destructor never touches them.
    pub reserved_0x04: [u8; 0x2c],
    /// Embedded tile member (offsets 0x30..0x40), inherited
    /// from the effect base.
    pub tile_member_0x30: [u8; 0x10],
    /// Head node of the inherited member list (offset 0x40).
    pub list_head_0x40: *mut ActiveEffectListNode,
    /// Bytes before the first counted member (offsets
    /// 0x44..0x4c); the destructor never touches them.
    pub reserved_0x44: [u8; 8],
    /// Reference-counted member (offset 0x4c). Detached from
    /// its parent, then released through the checked release;
    /// the slot is cleared inside the non-null path. The slot
    /// is reloaded and released again near the end of the
    /// body, which is dead once the first release ran.
    pub ref_member_0x4c: *mut u8,
    /// Reference-counted member (offset 0x50), released through
    /// the checked release with no slot write.
    pub ref_member_0x50: *mut u8,
    /// Reference-counted member (offset 0x54), released through
    /// the checked release with no slot write.
    pub ref_member_0x54: *mut u8,
    /// Reference-counted member (offset 0x58). Released through
    /// the checked release first, with the slot cleared inside
    /// the non-null path; reloaded and released again after
    /// the offset 0x4c member's first release, which is dead
    /// once the first release ran.
    pub ref_member_0x58: *mut u8,
}

impl AbsorbEffectState {
    /// An empty object: no table word and null members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x2c],
            tile_member_0x30: [0; 0x10],
            list_head_0x40: ptr::null_mut(),
            reserved_0x44: [0; 8],
            ref_member_0x4c: ptr::null_mut(),
            ref_member_0x50: ptr::null_mut(),
            ref_member_0x54: ptr::null_mut(),
            ref_member_0x58: ptr::null_mut(),
        }
    }
}

/// Teardown for the absorb effect object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The pair call runs on the members at offsets 0x4c and
///    0x58, in that argument order, whether they are null or
///    not.
/// 3. When the member at offset 0x58 is non-null, it is
///    released through the checked release and its slot is
///    cleared.
/// 4. When the member at offset 0x4c is non-null, it is first
///    detached from its parent (when its parent word is
///    non-null), then reloaded and released through the
///    checked release, and its slot is cleared.
/// 5. The members at offsets 0x58, 0x54, 0x50 and 0x4c are
///    reloaded in that order and each is released through the
///    checked release, with no slot writes. The offset 0x58
///    and 0x4c slots are always null here, so those two
///    releases never have an effect.
/// 6. The effect family base teardown runs on the same object.
pub fn destroy_absorb_effect(
    state: &mut AbsorbEffectState,
    tables: &AbsorbEffectTableWords,
    hooks: &AbsorbEffectTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    (hooks.pair_call)(state.ref_member_0x4c, state.ref_member_0x58);
    if !state.ref_member_0x58.is_null() {
        checked_ref_release(state.ref_member_0x58, hooks.decrement, hooks.deleting_call);
        state.ref_member_0x58 = ptr::null_mut();
    }
    if !state.ref_member_0x4c.is_null() {
        detach_from_parent(state.ref_member_0x4c, hooks.detach);
        let member = state.ref_member_0x4c;
        if !member.is_null() {
            checked_ref_release(member, hooks.decrement, hooks.deleting_call);
            state.ref_member_0x4c = ptr::null_mut();
        }
    }
    checked_ref_release(state.ref_member_0x58, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.ref_member_0x54, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.ref_member_0x50, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.ref_member_0x4c, hooks.decrement, hooks.deleting_call);
    let owner = state as *mut AbsorbEffectState as *mut u8;
    (hooks.base_destroy)(owner);
}

/// Signature of the projectile registry detach entry. It
/// receives the projectile registry manager, the owner object
/// and the handle word read from the component member.
pub type ProjectileRegistryDetachFn = fn(*mut u8, *mut u8, u32);

/// Signature of the embedded name string's resolve entry (the
/// entry at byte offset 0x14 of the string object's table). It
/// receives the string object and the fixed arguments zero and
/// one, and returns the resolved reference value.
pub type NameStringResolveFn = fn(*mut u8, u32, u32) -> *mut u8;

/// Signature of the shared registry remove entry as called
/// from the projectile body. It receives the animation manager
/// value and the resolved reference value.
pub type RegistryRemoveRefFn = fn(*mut u8, *mut u8);

/// Signature of the projectile update entry. It receives the
/// owner object and the fixed argument zero.
pub type ProjectileUpdateFn = fn(*mut u8, u32);

/// Signature of the projectile member teardown entry. It
/// receives the owner object.
pub type ProjectileMemberTeardownFn = fn(*mut u8);

/// The table words restored by the magic projectile teardown.
pub struct MagicProjectileTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The second table word, restored at offset 0x18 right
    /// after the own table word.
    pub second_vtable: usize,
}

/// The caller-supplied hooks and globals for the magic
/// projectile teardown.
pub struct MagicProjectileTeardownHooks {
    /// The projectile registry manager value handed to the
    /// registry detach entry.
    pub projectile_manager: *mut u8,
    /// The registry detach entry, run when the component
    /// member at offset 0x60 is non-null.
    pub registry_detach: ProjectileRegistryDetachFn,
    /// The name string resolve entry, run when the named
    /// member's string length is greater than zero.
    pub name_resolve: NameStringResolveFn,
    /// The animation manager value handed to the registry
    /// remove entry (a shared global pointer, read-only here).
    pub animation_manager: *mut u8,
    /// The registry remove entry, run on the resolved name
    /// reference.
    pub registry_remove: RegistryRemoveRefFn,
    /// The game main object value; the byte at offset 0x5a9 of
    /// it gates the update entry (a shared global pointer,
    /// read-only here).
    pub game_main: *mut u8,
    /// The update entry, run with the fixed argument zero when
    /// the gate byte is clear.
    pub update: ProjectileUpdateFn,
    /// The member teardown entry, run last.
    pub member_teardown: ProjectileMemberTeardownFn,
}

/// The embedded name string carried at offset 0x18 of the
/// magic projectile's named member. In the original layout the
/// character buffer word sits at offset 4 and the length word
/// at offset 8, where the length value 0xffff means the length
/// is the number of characters before the buffer's terminating
/// zero byte.
#[repr(C)]
pub struct MagicProjectileNameString {
    /// Table word (offset 0); the resolve entry is the entry
    /// at byte offset 0x14 of this table.
    pub table_word: usize,
    /// Character buffer word.
    pub buffer: *const u8,
    /// Length word; 0xffff selects the buffer scan.
    pub length_word: u16,
    /// Trailing bytes; never touched.
    pub reserved: [u8; 6],
}

/// State of the magic projectile object, the family base of
/// the ball and missile projectile bodies. The destructor reads
/// the component member at offset 0x60 and the named member at
/// offset 0x98, and writes only the two vtable words at offsets
/// 0 and 0x18.
#[repr(C)]
pub struct MagicProjectileState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the second table word (offsets 0x04..0x18);
    /// the destructor never touches them.
    pub reserved_0x04: [u8; 0x14],
    /// Second vtable word (offset 0x18).
    pub second_vtable: usize,
    /// Bytes before the component member (offsets 0x1c..0x60);
    /// the destructor never touches them.
    pub reserved_0x1c: [u8; 0x44],
    /// Component member (offset 0x60). When non-null, its
    /// handle word at offset 0x28 is handed to the registry
    /// detach entry together with the owner. The slot is never
    /// written.
    pub component_0x60: *mut u8,
    /// Bytes before the named member (offsets 0x64..0x98); the
    /// destructor never touches them.
    pub reserved_0x64: [u8; 0x34],
    /// Named member (offset 0x98). The member carries an
    /// embedded name string at offset 0x18: the string's table
    /// word at its offset 0, its character buffer word at its
    /// offset 4, and its length word at its offset 8, where the
    /// length value 0xffff means the length is the number of
    /// characters before the buffer's terminating zero byte.
    /// The slot is never written.
    pub named_member_0x98: *mut u8,
    /// Trailing bytes (offsets 0x9c..0xa0).
    pub reserved_0x9c: [u8; 4],
}

impl MagicProjectileState {
    /// An empty object: no table words and null members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x14],
            second_vtable: 0,
            reserved_0x1c: [0; 0x44],
            component_0x60: ptr::null_mut(),
            reserved_0x64: [0; 0x34],
            named_member_0x98: ptr::null_mut(),
            reserved_0x9c: [0; 4],
        }
    }
}

/// Teardown for the magic projectile object. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0 and the
///    second table word at offset 0x18.
/// 2. When the component member at offset 0x60 is non-null,
///    the registry detach entry runs with the projectile
///    manager, the owner, and the handle word read from
///    offset 0x28 of the member.
/// 3. When the named member at offset 0x98 is non-null, the
///    length of its embedded name string is computed: the
///    length word at offset 8 of the string, or, when that
///    word equals 0xffff, the number of characters before the
///    terminating zero byte of the buffer at offset 4 of the
///    string. When the length is greater than zero, the
///    string's resolve entry runs on the string with the fixed
///    arguments zero and one, and the registry remove entry
///    runs with the animation manager and the resolved value.
/// 4. When the gate byte at offset 0x5a9 of the game main
///    object is clear, the update entry runs on the owner with
///    the fixed argument zero.
/// 5. The member teardown entry runs on the owner.
pub fn destroy_magic_projectile(
    state: &mut MagicProjectileState,
    tables: &MagicProjectileTableWords,
    hooks: &MagicProjectileTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    state.second_vtable = tables.second_vtable;
    let owner = state as *mut MagicProjectileState as *mut u8;
    if !state.component_0x60.is_null() {
        // The caller guarantees the component carries its
        // handle word at byte offset 0x28.
        let handle = unsafe { *(state.component_0x60.add(0x28) as *const u32) };
        (hooks.registry_detach)(hooks.projectile_manager, owner, handle);
    }
    if !state.named_member_0x98.is_null() {
        // The caller guarantees the named member carries its
        // embedded name string at byte offset 0x18, laid out as
        // documented on the name string type.
        let name_string = unsafe { state.named_member_0x98.add(0x18) };
        let string_ref = unsafe { &*(name_string as *const MagicProjectileNameString) };
        let length: u32 = if string_ref.length_word == 0xffff {
            let mut count: u32 = 0;
            // The caller guarantees the buffer is terminated by
            // a zero byte.
            unsafe {
                let mut cursor = string_ref.buffer;
                while *cursor != 0 {
                    count += 1;
                    cursor = cursor.add(1);
                }
            }
            count
        } else {
            string_ref.length_word as u32
        };
        if length > 0 {
            let resolved = (hooks.name_resolve)(name_string, 0, 1);
            (hooks.registry_remove)(hooks.animation_manager, resolved);
        }
    }
    // The caller guarantees the game main object carries its
    // gate byte at offset 0x5a9.
    let gate = unsafe { *(hooks.game_main.add(0x5a9)) };
    if gate == 0 {
        (hooks.update)(owner, 0);
    }
    (hooks.member_teardown)(owner);
}

/// Signature of the ball projectile's owner query entry (the
/// entry at byte offset 0x2c of the object member's table). It
/// receives the object member and returns its owner value.
pub type BallOwnerQueryFn = fn(*mut u8) -> *mut u8;

/// Signature of the ball projectile payload teardown entry. It
/// receives the payload member.
pub type BallPayloadTeardownFn = fn(*mut u8);

/// Signature of the projectile family base teardown, tail-run
/// as the ball body's last step. It receives the owner object.
pub type MagicProjectileBaseDestroyFn = fn(*mut u8);

/// The shared global values the ball projectile body reads and
/// writes. All three are caller-supplied because they are
/// shared globals, not object members.
pub struct MagicBallProjectileGlobals {
    /// The comparison value the queried owner is checked
    /// against (a shared global pointer, read-only here).
    pub comparison_value: *mut u8,
    /// The shared rate value; the amount subtracted from the
    /// accumulated value is this value clamped by the body's
    /// comparison against zero: the value itself when it is
    /// greater than zero or unordered, zero otherwise.
    pub rate_value: f32,
    /// The shared accumulated value, decreased by the clamped
    /// amount when the queried owner differs from the
    /// comparison value.
    pub accumulated_value: f32,
}

/// The table words restored by the magic ball projectile
/// teardown.
pub struct MagicBallProjectileTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The second table word, restored at offset 0x18 right
    /// after the own table word.
    pub second_vtable: usize,
}

/// The caller-supplied hooks for the magic ball projectile
/// teardown.
pub struct MagicBallProjectileTeardownHooks {
    /// The owner query entry, run on the object member at
    /// offset 0x8c when it is non-null.
    pub owner_query: BallOwnerQueryFn,
    /// The tile query entry, run on the embedded tile member
    /// at offset 0xac.
    pub tile_query: TileQueryFn,
    /// The tile release entry, run on the embedded tile member
    /// when the first query succeeds.
    pub tile_release: TileReleaseFn,
    /// The tile detach entry, run on the embedded tile member
    /// when the second query also succeeds.
    pub tile_detach: TileDetachFn,
    /// The payload teardown entry, run on the payload member
    /// at offset 0xb8 when it is non-null.
    pub payload_teardown: BallPayloadTeardownFn,
    /// The memory manager block release entry, used for the
    /// payload member after its teardown.
    pub memory_free: MemoryManagerFreeFn,
    /// The projectile family base teardown, tail-run as the
    /// body's last step on the same object.
    pub base_destroy: MagicProjectileBaseDestroyFn,
}

/// State of the magic ball projectile object. The object shares
/// the magic projectile layout in its prefix and adds the
/// object member at offset 0x8c, the embedded tile member at
/// offset 0xac and the payload member at offset 0xb8. The
/// destructor writes the two vtable words and clears the
/// payload slot unconditionally; no other slot is written.
#[repr(C)]
pub struct MagicBallProjectileState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the second table word (offsets 0x04..0x18);
    /// the destructor never touches them.
    pub reserved_0x04: [u8; 0x14],
    /// Second vtable word (offset 0x18).
    pub second_vtable: usize,
    /// Bytes before the object member (offsets 0x1c..0x8c),
    /// inherited from the projectile base; the destructor never
    /// touches them.
    pub reserved_0x1c: [u8; 0x70],
    /// Object member (offset 0x8c). When non-null, its owner
    /// query entry runs on it; when null, the queried owner is
    /// zero. The slot is never written.
    pub object_0x8c: *mut u8,
    /// Bytes before the embedded tile member (offsets
    /// 0x90..0xac); the destructor never touches them.
    pub reserved_0x90: [u8; 0x1c],
    /// Embedded tile member (offsets 0xac..0xb8); only its
    /// address is handed to the tile entries.
    pub tile_member_0xac: [u8; 0xc],
    /// Payload member (offset 0xb8). When non-null, its
    /// teardown entry runs and the block is freed through the
    /// memory manager. The slot is cleared unconditionally.
    pub payload_0xb8: *mut u8,
}

impl MagicBallProjectileState {
    /// An empty object: no table words and null members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x14],
            second_vtable: 0,
            reserved_0x1c: [0; 0x70],
            object_0x8c: ptr::null_mut(),
            reserved_0x90: [0; 0x1c],
            tile_member_0xac: [0; 0xc],
            payload_0xb8: ptr::null_mut(),
        }
    }
}

/// Teardown for the magic ball projectile object. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0 and the
///    second table word at offset 0x18.
/// 2. The queried owner is computed: the owner query entry
///    runs on the object member at offset 0x8c when it is
///    non-null, and the queried owner is zero when it is null.
///    When the queried owner differs from the comparison
///    global, the clamped rate amount is subtracted from the
///    accumulated global: the amount is the rate value when
///    it is greater than zero or unordered, and zero
///    otherwise.
/// 3. The tile query entry runs on the embedded tile member;
///    when it succeeds, the tile release entry runs on the
///    member, the tile query entry runs on it again, and when
///    that also succeeds the tile detach entry runs on it.
/// 4. When the payload member at offset 0xb8 is non-null, its
///    teardown entry runs on it and the block is freed through
///    the memory manager. The payload slot is then cleared,
///    whether it was null or not.
/// 5. The projectile family base teardown runs on the same
///    object.
pub fn destroy_magic_ball_projectile(
    state: &mut MagicBallProjectileState,
    tables: &MagicBallProjectileTableWords,
    hooks: &MagicBallProjectileTeardownHooks,
    globals: &mut MagicBallProjectileGlobals,
) {
    state.vtable = tables.own_vtable;
    state.second_vtable = tables.second_vtable;
    let queried_owner = if state.object_0x8c.is_null() {
        ptr::null_mut()
    } else {
        (hooks.owner_query)(state.object_0x8c)
    };
    if queried_owner != globals.comparison_value {
        let rate = globals.rate_value;
        let amount = if rate > 0.0 || rate.is_nan() { rate } else { 0.0 };
        globals.accumulated_value -= amount;
    }
    let owner = state as *mut MagicBallProjectileState as *mut u8;
    // The embedded tile member begins at offset 0xac.
    let tile_member = unsafe { owner.add(0xac) };
    if (hooks.tile_query)(tile_member) {
        (hooks.tile_release)(tile_member);
        if (hooks.tile_query)(tile_member) {
            (hooks.tile_detach)(tile_member);
        }
    }
    let payload = state.payload_0xb8;
    if !payload.is_null() {
        (hooks.payload_teardown)(payload);
        (hooks.memory_free)(payload);
    }
    state.payload_0xb8 = ptr::null_mut();
    (hooks.base_destroy)(owner);
}

/// Signature of the shared registry remove entry as called
/// from the hit effect body. It receives the animation manager
/// value, the name buffer, and the fixed trailing arguments
/// zero and one, in that order.
pub type RegistryRemoveNameFn = fn(*mut u8, *mut u8, u32, u32);

/// Signature of the hit effect member teardown entry, tail-run
/// as the body's last step. It receives the owner object.
pub type HitEffectMemberTeardownFn = fn(*mut u8);

/// The table words restored by the magic model hit effect
/// teardown.
pub struct MagicModelHitEffectTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
}

/// The caller-supplied hooks for the magic model hit effect
/// teardown.
pub struct MagicModelHitEffectTeardownHooks {
    /// The parent detach entry.
    pub detach: ParentDetachFn,
    /// The interlocked decrement entry used by the checked
    /// reference releases.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run on a released object when its
    /// count reaches zero.
    pub deleting_call: RefObjectDeletingCallFn,
    /// The animation manager value handed to the registry
    /// remove entry (a shared global pointer, read-only here).
    pub animation_manager: *mut u8,
    /// The registry remove entry, run on the name buffer when
    /// it is non-null and its first byte is non-zero.
    pub registry_remove: RegistryRemoveNameFn,
    /// The memory manager block release entry, used for the
    /// name buffer (when the owns-name byte is set) and for the
    /// extra member (unconditionally).
    pub memory_free: MemoryManagerFreeFn,
    /// The member teardown entry, tail-run as the body's last
    /// step.
    pub member_teardown: HitEffectMemberTeardownFn,
}

/// State of the magic model hit effect object. The destructor
/// reads the owns-name byte at offset 0x28, the name buffer at
/// offset 0x2c, the model member at offset 0x30, the controller
/// member at offset 0x34 and the extra member at offset 0x38,
/// and writes the vtable word and the slots at offsets 0x30
/// (inside its non-null path), 0x34 (inside its non-null path),
/// 0x2c and 0x38 (both unconditionally).
#[repr(C)]
pub struct MagicModelHitEffectState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the owns-name byte (offsets 0x04..0x28);
    /// the destructor never touches them.
    pub reserved_0x04: [u8; 0x24],
    /// Owns-name byte (offset 0x28); when set, the name buffer
    /// is freed through the memory manager after its registry
    /// removal.
    pub owns_name_0x28: u8,
    /// Bytes before the name buffer slot (offsets 0x29..0x2c);
    /// the destructor never touches them.
    pub reserved_0x29: [u8; 3],
    /// Name buffer (offset 0x2c), a zero-terminated character
    /// buffer. Removed from the registry when non-null and
    /// non-empty. The slot is cleared unconditionally.
    pub name_0x2c: *mut u8,
    /// Model member (offset 0x30). Detached from its parent,
    /// then released through the checked release; the slot is
    /// cleared inside the non-null path. The slot is reloaded
    /// and released again near the end of the body, which is
    /// dead once the first release ran.
    pub model_0x30: *mut u8,
    /// Controller member (offset 0x34). Released through the
    /// checked release with the slot cleared inside the
    /// non-null path; reloaded and released again near the end
    /// of the body, which is dead once the first release ran.
    pub controller_0x34: *mut u8,
    /// Extra member (offset 0x38). Freed through the memory
    /// manager unconditionally, even when null. The slot is
    /// cleared unconditionally.
    pub extra_0x38: *mut u8,
}

impl MagicModelHitEffectState {
    /// An empty object: no table word, a clear owns-name byte
    /// and null members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x24],
            owns_name_0x28: 0,
            reserved_0x29: [0; 3],
            name_0x2c: ptr::null_mut(),
            model_0x30: ptr::null_mut(),
            controller_0x34: ptr::null_mut(),
            extra_0x38: ptr::null_mut(),
        }
    }
}

/// Teardown for the magic model hit effect object. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. When the model member at offset 0x30 is non-null, it is
///    detached from its parent (when its parent word is
///    non-null), then reloaded and released through the
///    checked release, and its slot is cleared.
/// 3. When the controller member at offset 0x34 is non-null,
///    it is released through the checked release and its slot
///    is cleared.
/// 4. When the name buffer at offset 0x2c is non-null and its
///    first byte is non-zero, the registry remove entry runs
///    on it with the animation manager and the fixed arguments
///    zero and one; then, when the owns-name byte at offset
///    0x28 is set, the buffer is freed through the memory
///    manager. The name slot is then cleared, whether the
///    buffer was null, empty or removed.
/// 5. The extra member at offset 0x38 is freed through the
///    memory manager unconditionally, and its slot is cleared.
/// 6. The controller member and the model member are reloaded
///    in that order and each is released through the checked
///    release, with no slot writes; both slots are always
///    null here, so these releases never have an effect.
/// 7. The member teardown entry runs on the owner.
pub fn destroy_magic_model_hit_effect(
    state: &mut MagicModelHitEffectState,
    tables: &MagicModelHitEffectTableWords,
    hooks: &MagicModelHitEffectTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    if !state.model_0x30.is_null() {
        detach_from_parent(state.model_0x30, hooks.detach);
        let member = state.model_0x30;
        if !member.is_null() {
            checked_ref_release(member, hooks.decrement, hooks.deleting_call);
            state.model_0x30 = ptr::null_mut();
        }
    }
    if !state.controller_0x34.is_null() {
        checked_ref_release(state.controller_0x34, hooks.decrement, hooks.deleting_call);
        state.controller_0x34 = ptr::null_mut();
    }
    let name = state.name_0x2c;
    // The caller guarantees a non-null name buffer is a
    // zero-terminated character buffer.
    if !name.is_null() && unsafe { *name } != 0 {
        (hooks.registry_remove)(hooks.animation_manager, name, 0, 1);
        if state.owns_name_0x28 != 0 {
            (hooks.memory_free)(name);
        }
    }
    state.name_0x2c = ptr::null_mut();
    (hooks.memory_free)(state.extra_0x38);
    state.extra_0x38 = ptr::null_mut();
    checked_ref_release(state.controller_0x34, hooks.decrement, hooks.deleting_call);
    checked_ref_release(state.model_0x30, hooks.decrement, hooks.deleting_call);
    let owner = state as *mut MagicModelHitEffectState as *mut u8;
    (hooks.member_teardown)(owner);
}

/// Signature of the caster resource teardown entry. It
/// receives the resource member.
pub type CasterResourceTeardownFn = fn(*mut u8);

/// Signature of the caster's own teardown entry. It receives
/// the owner object.
pub type CasterOwnTeardownFn = fn(*mut u8);

/// Signature of the caster's embedded member base teardown
/// entry. It receives the embedded member at offset 0x0c.
pub type CasterMemberBaseTeardownFn = fn(*mut u8);

/// The table words restored by the non-actor magic caster
/// teardown.
pub struct NonActorMagicCasterTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The embedded member's table word, restored at offset
    /// 0x0c right after the own table word.
    pub member_vtable: usize,
    /// The base class table word, restored at offset 0 as the
    /// body's last step.
    pub base_vtable: usize,
}

/// The caller-supplied hooks and globals for the non-actor
/// magic caster teardown.
pub struct NonActorMagicCasterTeardownHooks {
    /// The game main object value; the byte at offset 0x5a9 of
    /// it gates the resource and own teardown entries (a
    /// shared global pointer, read-only here).
    pub game_main: *mut u8,
    /// The resource teardown entry, run on the resource member
    /// at offset 0x20 when the gate byte is clear and the
    /// member is non-null.
    pub resource_teardown: CasterResourceTeardownFn,
    /// The own teardown entry, run on the owner when the gate
    /// byte is clear.
    pub own_teardown: CasterOwnTeardownFn,
    /// The embedded member base teardown entry, run on the
    /// member at offset 0x0c unconditionally.
    pub member_base_teardown: CasterMemberBaseTeardownFn,
}

/// State of the non-actor magic caster object. The destructor
/// reads the resource member at offset 0x20 and writes only the
/// vtable words at offsets 0 and 0x0c.
#[repr(C)]
pub struct NonActorMagicCasterState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the embedded member (offsets 0x04..0x0c);
    /// the destructor never touches them.
    pub reserved_0x04: [u8; 8],
    /// Embedded member's vtable word (offset 0x0c).
    pub member_vtable: usize,
    /// Bytes before the resource member (offsets 0x10..0x20);
    /// the destructor never touches them.
    pub reserved_0x10: [u8; 0x10],
    /// Resource member (offset 0x20). The slot is never
    /// written.
    pub resource_0x20: *mut u8,
    /// Trailing bytes (offsets 0x24..0x28).
    pub reserved_0x24: [u8; 4],
}

impl NonActorMagicCasterState {
    /// An empty object: no table words and a null resource
    /// member.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 8],
            member_vtable: 0,
            reserved_0x10: [0; 0x10],
            resource_0x20: ptr::null_mut(),
            reserved_0x24: [0; 4],
        }
    }
}

/// Teardown for the non-actor magic caster object. The steps
/// run in exactly this order:
///
/// 1. The own table word is restored at offset 0 and the
///    embedded member's table word at offset 0x0c.
/// 2. When the gate byte at offset 0x5a9 of the game main
///    object is clear: when the resource member at offset 0x20
///    is non-null, its teardown entry runs on it; then the own
///    teardown entry runs on the owner. When the gate byte is
///    set, neither runs.
/// 3. The embedded member base teardown entry runs on the
///    member at offset 0x0c.
/// 4. The base class table word is restored at offset 0.
pub fn destroy_non_actor_magic_caster(
    state: &mut NonActorMagicCasterState,
    tables: &NonActorMagicCasterTableWords,
    hooks: &NonActorMagicCasterTeardownHooks,
) {
    state.vtable = tables.own_vtable;
    state.member_vtable = tables.member_vtable;
    // The caller guarantees the game main object carries its
    // gate byte at offset 0x5a9.
    let gate = unsafe { *(hooks.game_main.add(0x5a9)) };
    if gate == 0 {
        if !state.resource_0x20.is_null() {
            (hooks.resource_teardown)(state.resource_0x20);
        }
        let owner = state as *mut NonActorMagicCasterState as *mut u8;
        (hooks.own_teardown)(owner);
    }
    let owner = state as *mut NonActorMagicCasterState as *mut u8;
    // The embedded member begins at offset 0x0c.
    let member = unsafe { owner.add(0x0c) };
    (hooks.member_base_teardown)(member);
    state.vtable = tables.base_vtable;
}

/// Signature of the missile body's store find entry (the entry
/// at byte offset 0x9c of the resolved store object's table).
/// It receives the store object and the shared find key value,
/// and returns the found item or null.
pub type MissileStoreFindFn = fn(*mut u8, *mut u8) -> *mut u8;

/// Signature of the found item's release entry (the entry at
/// byte offset 0xe8 of the handler's table, where the handler
/// is the word at offset 0x18 of the found item). It receives
/// the handler and the found item.
pub type MissileItemReleaseFn = fn(*mut u8, *mut u8);

/// Signature of the missile member teardown entry, tail-run as
/// the body's last step. It receives the owner object.
pub type MissileMemberTeardownFn = fn(*mut u8);

/// The shared values the missile body reads. All are
/// caller-supplied because they are shared globals and
/// thread-local values, not object members.
pub struct MissileProjectileGlobals {
    /// The current target value held in the calling thread's
    /// storage block (read-only here).
    pub thread_current_target: *mut u8,
    /// The paired value held beside the current target in the
    /// calling thread's storage block (read-only here).
    pub thread_current_paired: *mut u8,
    /// The shared find key value handed to the store find
    /// entry (read-only here).
    pub find_key: *mut u8,
}

/// The table words restored by the missile projectile
/// teardown.
pub struct MissileProjectileTableWords {
    /// The object's own table word, restored at offset 0 before
    /// any other effect.
    pub own_vtable: usize,
    /// The second table word, restored at offset 0x18 right
    /// after the own table word.
    pub second_vtable: usize,
}

/// The caller-supplied hooks for the missile projectile
/// teardown.
pub struct MissileProjectileTeardownHooks {
    /// The store find entry, run on the resolved store object
    /// with the shared find key.
    pub store_find: MissileStoreFindFn,
    /// The found item release entry, run with the item's
    /// handler and the item when the find succeeds.
    pub item_release: MissileItemReleaseFn,
    /// The member teardown entry, tail-run as the body's last
    /// step.
    pub member_teardown: MissileMemberTeardownFn,
}

/// State of the missile projectile object. The destructor reads
/// the base member at offset 0x1c (whose flags word at offset
/// 0x60 is always read, with no null check in the original) and
/// the link member at offset 0x5c, and writes only the two
/// vtable words at offsets 0 and 0x18.
#[repr(C)]
pub struct MissileProjectileState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the second table word (offsets 0x04..0x18);
    /// the destructor never touches them.
    pub reserved_0x04: [u8; 0x14],
    /// Second vtable word (offset 0x18).
    pub second_vtable: usize,
    /// Base member (offset 0x1c). Its flags word at offset 0x60
    /// is read unconditionally. The slot is never written.
    pub base_member_0x1c: *mut u8,
    /// Bytes before the link member (offsets 0x20..0x5c); the
    /// destructor never touches them.
    pub reserved_0x20: [u8; 0x3c],
    /// Link member (offset 0x5c). When the current-target check
    /// does not select the thread's paired value, the store
    /// object is the word at offset 0x14 of this member, or
    /// null when the member itself is null. The slot is never
    /// written.
    pub link_member_0x5c: *mut u8,
}

impl MissileProjectileState {
    /// An empty object: no table words and null members.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x14],
            second_vtable: 0,
            base_member_0x1c: ptr::null_mut(),
            reserved_0x20: [0; 0x3c],
            link_member_0x5c: ptr::null_mut(),
        }
    }
}

/// Resolves the missile body's store object: the thread's
/// paired value when the owner equals the thread's current
/// target, otherwise the word at offset 0x14 of the link
/// member, or null when the link member is null.
fn resolve_missile_store(
    state: &MissileProjectileState,
    owner: *mut u8,
    globals: &MissileProjectileGlobals,
) -> *mut u8 {
    if owner == globals.thread_current_target {
        return globals.thread_current_paired;
    }
    let link = state.link_member_0x5c;
    if link.is_null() {
        return ptr::null_mut();
    }
    // The caller guarantees the link member carries its store
    // word at byte offset 0x14.
    unsafe { ptr::read_unaligned(link.add(0x14) as *const *mut u8) }
}

/// Teardown for the missile projectile object. The steps run
/// in exactly this order:
///
/// 1. The own table word is restored at offset 0 and the
///    second table word at offset 0x18.
/// 2. The flags word at offset 0x60 of the base member at
///    offset 0x1c is read (the original performs this read
///    with no null check on the base member). When bit 8 of
///    the flags word (the word shifted right by eight, tested
///    against one) is set: the store object is resolved (the
///    thread's paired value when the owner equals the
///    thread's current target, otherwise the word at offset
///    0x14 of the link member at offset 0x5c, or null when the
///    link member is null). When the resolved value is
///    non-null, it is resolved a second time in the same way
///    and the store find entry runs on it with the shared find
///    key; when the find returns a non-null item, the release
///    entry runs with the handler word at offset 0x18 of the
///    item and the item itself.
/// 3. The member teardown entry runs on the owner. This body
///    does not run the projectile family base teardown.
pub fn destroy_missile_projectile(
    state: &mut MissileProjectileState,
    tables: &MissileProjectileTableWords,
    hooks: &MissileProjectileTeardownHooks,
    globals: &MissileProjectileGlobals,
) {
    state.vtable = tables.own_vtable;
    state.second_vtable = tables.second_vtable;
    let owner = state as *mut MissileProjectileState as *mut u8;
    // The caller guarantees the base member is non-null and
    // carries its flags word at byte offset 0x60, as the
    // original reads it with no null check.
    let flags = unsafe { *(state.base_member_0x1c.add(0x60) as *const u32) };
    if (flags >> 8) & 1 != 0 {
        let resolved = resolve_missile_store(state, owner, globals);
        if !resolved.is_null() {
            let store = resolve_missile_store(state, owner, globals);
            let item = (hooks.store_find)(store, globals.find_key);
            if !item.is_null() {
                // The caller guarantees the found item carries
                // its handler word at byte offset 0x18.
                let handler = unsafe { *(item.add(0x18) as *const *mut u8) };
                (hooks.item_release)(handler, item);
            }
        }
    }
    (hooks.member_teardown)(owner);
}

#[cfg(test)]
mod magic_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    /// Scripted results for the tile query entry, consumed in
    /// order; an empty queue answers false.
    static TILE_RESULTS: Mutex<Vec<bool>> = Mutex::new(Vec::new());
    /// The fake game main block handed to the real projectile
    /// base adapter below.
    static GAME_MAIN: Mutex<usize> = Mutex::new(0);

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        TILE_RESULTS.lock().unwrap().clear();
        *GAME_MAIN.lock().unwrap() = 0;
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn record(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    fn set_tile_results(results: &[bool]) {
        *TILE_RESULTS.lock().unwrap() = results.to_vec();
    }

    /// Builds a fake object as a zeroed, word-aligned byte
    /// block of at least `size` bytes, leaked for the duration
    /// of the test.
    fn fake_block(size: usize) -> *mut u8 {
        let words = size.div_ceil(8).max(1);
        let block = vec![0usize; words].into_boxed_slice();
        Box::leak(block).as_mut_ptr() as *mut u8
    }

    /// Builds a fake reference-counted object: a zeroed block
    /// whose count word at byte offset 4 starts at `count`.
    fn fake_counted(count: u32) -> *mut u8 {
        let object = fake_block(16);
        unsafe {
            *(object.add(4) as *mut u32) = count;
        }
        object
    }

    /// Builds a fake counted object whose parent word at byte
    /// offset 0x18 is `parent`.
    fn fake_scene(parent: *mut u8, count: u32) -> *mut u8 {
        let object = fake_block(0x20);
        unsafe {
            *(object.add(4) as *mut u32) = count;
            *(object.add(0x18) as *mut *mut u8) = parent;
        }
        object
    }

    /// Builds a fake game main block with the gate byte at
    /// offset 0x5a9 set to `gate`.
    fn fake_game_main(gate: u8) -> *mut u8 {
        let block = fake_block(0x5b0);
        unsafe {
            *(block.add(0x5a9)) = gate;
        }
        block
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

    fn recording_detach(parent: *mut u8, object: *mut u8) {
        record(format!("detach:{}:{}", parent as usize, object as usize));
    }

    fn recording_memory_free(block: *mut u8) {
        record(format!("mem_free:{}", block as usize));
    }

    fn recording_list_head_destroy(head: *mut u8) {
        record(format!("list_destroy:{}", head as usize));
    }

    fn recording_tile_query(member: *mut u8) -> bool {
        record(format!("tile_query:{}", member as usize));
        let mut queue = TILE_RESULTS.lock().unwrap();
        if queue.is_empty() {
            false
        } else {
            queue.remove(0)
        }
    }

    fn recording_tile_release(member: *mut u8) {
        record(format!("tile_release:{}", member as usize));
    }

    fn recording_tile_detach(member: *mut u8) {
        record(format!("tile_detach:{}", member as usize));
    }

    fn active_hooks() -> ActiveEffectTeardownHooks {
        ActiveEffectTeardownHooks {
            list_head_destroy: recording_list_head_destroy,
            memory_free: recording_memory_free,
            tile_query: recording_tile_query,
            tile_release: recording_tile_release,
            tile_detach: recording_tile_detach,
        }
    }

    fn active_tables() -> ActiveEffectTableWords {
        ActiveEffectTableWords {
            own_vtable: ACTIVE_EFFECT_TABLE_WORD,
        }
    }

    /// Builds a list node with the given value and next node,
    /// leaked for the duration of the test.
    fn fake_node(
        value: *mut u8,
        next: *mut ActiveEffectListNode,
    ) -> *mut ActiveEffectListNode {
        Box::leak(Box::new(ActiveEffectListNode {
            value_0x00: value,
            next_0x04: next,
        }))
    }

    /// Builds a list item block large enough for the owner word
    /// at offset 0x18 and the active byte at offset 0x24.
    fn fake_item() -> *mut u8 {
        fake_block(0x28)
    }

    #[test]
    fn active_effect_empty_object_has_no_effects() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = ActiveEffectState::new();
        let owner = &state as *const ActiveEffectState as usize;
        destroy_active_effect(&mut state, &active_tables(), &active_hooks());
        assert_eq!(state.vtable, ACTIVE_EFFECT_TABLE_WORD);
        // Only the unconditional tile query runs (and fails,
        // so neither tile release nor tile detach follows).
        assert_eq!(events(), vec![format!("tile_query:{}", owner + 0x30)]);
    }

    #[test]
    fn active_effect_walk_marks_items_and_stops_at_empty_tail() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        set_tile_results(&[true]);
        let item1 = fake_item();
        let item2 = fake_item();
        unsafe {
            *(item1.add(0x18) as *mut usize) = 0xbeef;
            *(item2.add(0x18) as *mut usize) = 0xbeef;
        }
        let node3 = fake_node(ptr::null_mut(), ptr::null_mut());
        let node2 = fake_node(item2, node3);
        let node1 = fake_node(item1, node2);
        let mut state = ActiveEffectState::new();
        state.list_head_0x40 = node1;
        let owner = &state as *const ActiveEffectState as usize;
        destroy_active_effect(&mut state, &active_tables(), &active_hooks());
        unsafe {
            assert_eq!(*(item1.add(0x24)), 1);
            assert_eq!(*(item1.add(0x18) as *const usize), 0);
            assert_eq!(*(item2.add(0x24)), 1);
            assert_eq!(*(item2.add(0x18) as *const usize), 0);
        }
        assert_eq!(
            events(),
            vec![
                format!("list_destroy:{}", node1 as usize),
                format!("list_destroy:{}", node1 as usize),
                format!("mem_free:{}", node1 as usize),
                format!("tile_query:{}", owner + 0x30),
                format!("tile_release:{}", owner + 0x30),
                format!("tile_detach:{}", owner + 0x30),
            ]
        );
        // The list head slot is never cleared.
        assert_eq!(state.list_head_0x40, node1);
    }

    #[test]
    fn active_effect_single_empty_node_breaks_before_marking() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        set_tile_results(&[false]);
        let node1 = fake_node(ptr::null_mut(), ptr::null_mut());
        let mut state = ActiveEffectState::new();
        state.list_head_0x40 = node1;
        let owner = &state as *const ActiveEffectState as usize;
        destroy_active_effect(&mut state, &active_tables(), &active_hooks());
        // The destroy pair and the free still run; the failed
        // tile query runs neither tile release nor tile detach.
        assert_eq!(
            events(),
            vec![
                format!("list_destroy:{}", node1 as usize),
                format!("list_destroy:{}", node1 as usize),
                format!("mem_free:{}", node1 as usize),
                format!("tile_query:{}", owner + 0x30),
            ]
        );
    }

    #[test]
    fn active_effect_last_node_with_value_is_marked() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let item = fake_item();
        unsafe {
            *(item.add(0x18) as *mut usize) = 0xbeef;
        }
        let node1 = fake_node(item, ptr::null_mut());
        let mut state = ActiveEffectState::new();
        state.list_head_0x40 = node1;
        destroy_active_effect(&mut state, &active_tables(), &active_hooks());
        unsafe {
            assert_eq!(*(item.add(0x24)), 1);
            assert_eq!(*(item.add(0x18) as *const usize), 0);
        }
        assert_eq!(
            events(),
            vec![
                format!("list_destroy:{}", node1 as usize),
                format!("list_destroy:{}", node1 as usize),
                format!("mem_free:{}", node1 as usize),
                format!(
                    "tile_query:{}",
                    &state as *const ActiveEffectState as usize + 0x30
                ),
            ]
        );
    }

    fn recording_pair_call(first: *mut u8, second: *mut u8) {
        record(format!("pair:{}:{}", first as usize, second as usize));
    }

    /// The absorb base adapter: runs the real active effect
    /// teardown on the same object, as the original's tail call
    /// does.
    fn real_active_base(owner: *mut u8) {
        record(format!("active_base:{}", owner as usize));
        let state = unsafe { &mut *(owner as *mut ActiveEffectState) };
        destroy_active_effect(state, &active_tables(), &active_hooks());
    }

    fn absorb_hooks() -> AbsorbEffectTeardownHooks {
        AbsorbEffectTeardownHooks {
            pair_call: recording_pair_call,
            detach: recording_detach,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            base_destroy: real_active_base,
        }
    }

    fn absorb_tables() -> AbsorbEffectTableWords {
        AbsorbEffectTableWords {
            own_vtable: ABSORB_EFFECT_TABLE_WORD,
        }
    }

    #[test]
    fn absorb_empty_object_runs_pair_call_and_base_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = AbsorbEffectState::new();
        let owner = &state as *const AbsorbEffectState as usize;
        destroy_absorb_effect(&mut state, &absorb_tables(), &absorb_hooks());
        assert_eq!(
            events(),
            vec![
                format!("pair:{}:{}", 0_usize, 0_usize),
                format!("active_base:{}", owner),
                format!("tile_query:{}", owner + 0x30),
            ]
        );
        // The base teardown restored the base table word last.
        assert_eq!(state.vtable, ACTIVE_EFFECT_TABLE_WORD);
    }

    #[test]
    fn absorb_full_object_releases_in_binary_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let parent = fake_block(8);
        let member4c = fake_scene(parent, 1);
        let member50 = fake_counted(1);
        let member54 = fake_counted(2);
        let member58 = fake_counted(1);
        let mut state = AbsorbEffectState::new();
        state.ref_member_0x4c = member4c;
        state.ref_member_0x50 = member50;
        state.ref_member_0x54 = member54;
        state.ref_member_0x58 = member58;
        let owner = &state as *const AbsorbEffectState as usize;
        destroy_absorb_effect(&mut state, &absorb_tables(), &absorb_hooks());
        assert_eq!(
            events(),
            vec![
                format!("pair:{}:{}", member4c as usize, member58 as usize),
                format!("dec:{}", member58 as usize),
                format!("delete:{}", member58 as usize),
                format!("detach:{}:{}", parent as usize, member4c as usize),
                format!("dec:{}", member4c as usize),
                format!("delete:{}", member4c as usize),
                format!("dec:{}", member54 as usize),
                format!("dec:{}", member50 as usize),
                format!("delete:{}", member50 as usize),
                format!("active_base:{}", owner),
                format!("tile_query:{}", owner + 0x30),
            ]
        );
        assert!(state.ref_member_0x58.is_null());
        assert!(state.ref_member_0x4c.is_null());
        // The 0x50 and 0x54 slots are never written.
        assert_eq!(state.ref_member_0x50, member50);
        assert_eq!(state.ref_member_0x54, member54);
    }

    #[test]
    fn absorb_member_without_parent_skips_detach() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let member4c = fake_scene(ptr::null_mut(), 3);
        let mut state = AbsorbEffectState::new();
        state.ref_member_0x4c = member4c;
        destroy_absorb_effect(&mut state, &absorb_tables(), &absorb_hooks());
        // Count 3 -> 2, so no deleting call; the pair call saw
        // the member and a null second member.
        assert_eq!(
            events(),
            vec![
                format!("pair:{}:{}", member4c as usize, 0_usize),
                format!("dec:{}", member4c as usize),
                format!(
                    "active_base:{}",
                    &state as *const AbsorbEffectState as usize
                ),
                format!(
                    "tile_query:{}",
                    &state as *const AbsorbEffectState as usize + 0x30
                ),
            ]
        );
        assert!(state.ref_member_0x4c.is_null());
    }

    #[test]
    fn absorb_base_walk_marks_inherited_list_items() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let item = fake_item();
        let node1 = fake_node(item, ptr::null_mut());
        let member58 = fake_counted(1);
        let mut state = AbsorbEffectState::new();
        state.list_head_0x40 = node1;
        state.ref_member_0x58 = member58;
        destroy_absorb_effect(&mut state, &absorb_tables(), &absorb_hooks());
        // Blast radius: the base body, reached from the absorb
        // body, walks the inherited list on the same object.
        unsafe {
            assert_eq!(*(item.add(0x24)), 1);
        }
        let owner = &state as *const AbsorbEffectState as usize;
        assert_eq!(
            events(),
            vec![
                format!("pair:{}:{}", 0_usize, member58 as usize),
                format!("dec:{}", member58 as usize),
                format!("delete:{}", member58 as usize),
                format!("active_base:{}", owner),
                format!("list_destroy:{}", node1 as usize),
                format!("list_destroy:{}", node1 as usize),
                format!("mem_free:{}", node1 as usize),
                format!("tile_query:{}", owner + 0x30),
            ]
        );
    }

    fn recording_registry_detach(manager: *mut u8, owner: *mut u8, handle: u32) {
        record(format!(
            "registry_detach:{}:{}:{}",
            manager as usize, owner as usize, handle
        ));
    }

    fn recording_name_resolve(string: *mut u8, a: u32, b: u32) -> *mut u8 {
        record(format!("name_resolve:{}:{}:{}", string as usize, a, b));
        0x7777_usize as *mut u8
    }

    fn recording_registry_remove_ref(manager: *mut u8, value: *mut u8) {
        record(format!(
            "registry_remove:{}:{}",
            manager as usize, value as usize
        ));
    }

    fn recording_proj_update(owner: *mut u8, arg: u32) {
        record(format!("proj_update:{}:{}", owner as usize, arg));
    }

    fn recording_proj_member_teardown(owner: *mut u8) {
        record(format!("proj_teardown:{}", owner as usize));
    }

    fn projectile_hooks(game_main: *mut u8) -> MagicProjectileTeardownHooks {
        MagicProjectileTeardownHooks {
            projectile_manager: 0x3333_usize as *mut u8,
            registry_detach: recording_registry_detach,
            name_resolve: recording_name_resolve,
            animation_manager: 0x4444_usize as *mut u8,
            registry_remove: recording_registry_remove_ref,
            game_main,
            update: recording_proj_update,
            member_teardown: recording_proj_member_teardown,
        }
    }

    fn projectile_tables() -> MagicProjectileTableWords {
        MagicProjectileTableWords {
            own_vtable: MAGIC_PROJECTILE_TABLE_WORD,
            second_vtable: MAGIC_PROJECTILE_SECOND_TABLE_WORD,
        }
    }

    /// Builds a named member whose embedded name string at
    /// offset 0x18 carries the given buffer and length word.
    fn fake_named(buffer: *const u8, length_word: u16) -> *mut u8 {
        let member = fake_block(0x40);
        unsafe {
            let string = &mut *(member.add(0x18) as *mut MagicProjectileNameString);
            string.buffer = buffer;
            string.length_word = length_word;
        }
        member
    }

    #[test]
    fn projectile_empty_object_gate_clear_runs_update_and_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = MagicProjectileState::new();
        let owner = &state as *const MagicProjectileState as usize;
        destroy_magic_projectile(
            &mut state,
            &projectile_tables(),
            &projectile_hooks(fake_game_main(0)),
        );
        assert_eq!(state.vtable, MAGIC_PROJECTILE_TABLE_WORD);
        assert_eq!(state.second_vtable, MAGIC_PROJECTILE_SECOND_TABLE_WORD);
        assert_eq!(
            events(),
            vec![
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );
    }

    #[test]
    fn projectile_gate_set_skips_update_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = MagicProjectileState::new();
        let owner = &state as *const MagicProjectileState as usize;
        destroy_magic_projectile(
            &mut state,
            &projectile_tables(),
            &projectile_hooks(fake_game_main(1)),
        );
        assert_eq!(events(), vec![format!("proj_teardown:{}", owner)]);
    }

    #[test]
    fn projectile_component_detaches_with_its_handle() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let component = fake_block(0x30);
        unsafe {
            *(component.add(0x28) as *mut u32) = 0x1234;
        }
        let mut state = MagicProjectileState::new();
        state.component_0x60 = component;
        let owner = &state as *const MagicProjectileState as usize;
        destroy_magic_projectile(
            &mut state,
            &projectile_tables(),
            &projectile_hooks(fake_game_main(0)),
        );
        assert_eq!(
            events(),
            vec![
                format!(
                    "registry_detach:{}:{}:{}",
                    0x3333_usize, owner, 0x1234_u32
                ),
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );
        // The component slot is never written.
        assert_eq!(state.component_0x60, component);
    }

    #[test]
    fn projectile_named_member_stored_length_gates_resolve() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let buffer = b"abc\0".as_ptr();
        let mut state = MagicProjectileState::new();
        state.named_member_0x98 = fake_named(buffer, 0);
        let owner = &state as *const MagicProjectileState as usize;
        destroy_magic_projectile(
            &mut state,
            &projectile_tables(),
            &projectile_hooks(fake_game_main(0)),
        );
        // Length zero: no resolve, no registry remove.
        assert_eq!(
            events(),
            vec![
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );

        reset_events();
        let named = fake_named(buffer, 3);
        state.named_member_0x98 = named;
        destroy_magic_projectile(
            &mut state,
            &projectile_tables(),
            &projectile_hooks(fake_game_main(0)),
        );
        assert_eq!(
            events(),
            vec![
                format!("name_resolve:{}:0:1", named as usize + 0x18),
                format!(
                    "registry_remove:{}:{}",
                    0x4444_usize, 0x7777_usize
                ),
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );
    }

    #[test]
    fn projectile_named_member_sentinel_length_uses_buffer_scan() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let named = fake_named(b"ab\0".as_ptr(), 0xffff);
        let mut state = MagicProjectileState::new();
        state.named_member_0x98 = named;
        let owner = &state as *const MagicProjectileState as usize;
        destroy_magic_projectile(
            &mut state,
            &projectile_tables(),
            &projectile_hooks(fake_game_main(0)),
        );
        assert_eq!(
            events(),
            vec![
                format!("name_resolve:{}:0:1", named as usize + 0x18),
                format!(
                    "registry_remove:{}:{}",
                    0x4444_usize, 0x7777_usize
                ),
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );

        reset_events();
        state.named_member_0x98 = fake_named(b"\0".as_ptr(), 0xffff);
        destroy_magic_projectile(
            &mut state,
            &projectile_tables(),
            &projectile_hooks(fake_game_main(0)),
        );
        // The scanned length is zero, so nothing is resolved.
        assert_eq!(
            events(),
            vec![
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );
    }

    fn recording_owner_query(object: *mut u8) -> *mut u8 {
        record(format!("owner_query:{}", object as usize));
        // The queried owner is the word the test planted at
        // offset 0x30 of the object member.
        unsafe { *(object.add(0x30) as *const *mut u8) }
    }

    fn recording_payload_teardown(payload: *mut u8) {
        record(format!("payload_teardown:{}", payload as usize));
    }

    /// The ball base adapter: runs the real magic projectile
    /// teardown on the same object, as the original's tail call
    /// does.
    fn real_projectile_base(owner: *mut u8) {
        record(format!("projectile_base:{}", owner as usize));
        let game_main = *GAME_MAIN.lock().unwrap() as *mut u8;
        let state = unsafe { &mut *(owner as *mut MagicProjectileState) };
        destroy_magic_projectile(state, &projectile_tables(), &projectile_hooks(game_main));
    }

    fn ball_hooks() -> MagicBallProjectileTeardownHooks {
        MagicBallProjectileTeardownHooks {
            owner_query: recording_owner_query,
            tile_query: recording_tile_query,
            tile_release: recording_tile_release,
            tile_detach: recording_tile_detach,
            payload_teardown: recording_payload_teardown,
            memory_free: recording_memory_free,
            base_destroy: real_projectile_base,
        }
    }

    fn ball_tables() -> MagicBallProjectileTableWords {
        MagicBallProjectileTableWords {
            own_vtable: MAGIC_BALL_PROJECTILE_TABLE_WORD,
            second_vtable: MAGIC_BALL_PROJECTILE_SECOND_TABLE_WORD,
        }
    }

    fn ball_globals(
        comparison: *mut u8,
        rate: f32,
        accumulated: f32,
    ) -> MagicBallProjectileGlobals {
        MagicBallProjectileGlobals {
            comparison_value: comparison,
            rate_value: rate,
            accumulated_value: accumulated,
        }
    }

    #[test]
    fn ball_null_object_and_null_comparison_skip_the_global_update() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *GAME_MAIN.lock().unwrap() = fake_game_main(0) as usize;
        let mut state = MagicBallProjectileState::new();
        let mut globals = ball_globals(ptr::null_mut(), 2.5, 10.0);
        let owner = &state as *const MagicBallProjectileState as usize;
        destroy_magic_ball_projectile(&mut state, &ball_tables(), &ball_hooks(), &mut globals);
        assert_eq!(globals.accumulated_value, 10.0);
        // The real base teardown ran last on the same object,
        // so the projectile base table words stand at the end.
        assert_eq!(state.vtable, MAGIC_PROJECTILE_TABLE_WORD);
        assert_eq!(state.second_vtable, MAGIC_PROJECTILE_SECOND_TABLE_WORD);
        assert_eq!(
            events(),
            vec![
                format!("tile_query:{}", owner + 0xac),
                format!("projectile_base:{}", owner),
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );
    }

    #[test]
    fn ball_owner_equal_to_comparison_skips_the_global_update() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *GAME_MAIN.lock().unwrap() = fake_game_main(0) as usize;
        let comparison = fake_block(8);
        let object = fake_block(0x38);
        unsafe {
            *(object.add(0x30) as *mut *mut u8) = comparison;
        }
        let mut state = MagicBallProjectileState::new();
        state.object_0x8c = object;
        let mut globals = ball_globals(comparison, 2.5, 10.0);
        destroy_magic_ball_projectile(&mut state, &ball_tables(), &ball_hooks(), &mut globals);
        assert_eq!(globals.accumulated_value, 10.0);
        assert_eq!(
            events()[0],
            format!("owner_query:{}", object as usize)
        );
    }

    #[test]
    fn ball_owner_mismatch_subtracts_the_clamped_rate() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *GAME_MAIN.lock().unwrap() = fake_game_main(0) as usize;
        let comparison = fake_block(8);
        let object = fake_block(0x38);
        unsafe {
            *(object.add(0x30) as *mut *mut u8) = fake_block(8);
        }
        let mut state = MagicBallProjectileState::new();
        state.object_0x8c = object;

        let mut globals = ball_globals(comparison, 2.5, 10.0);
        destroy_magic_ball_projectile(&mut state, &ball_tables(), &ball_hooks(), &mut globals);
        assert_eq!(globals.accumulated_value, 7.5);

        // A negative rate clamps to zero: no change.
        let mut globals = ball_globals(comparison, -3.0, 10.0);
        destroy_magic_ball_projectile(&mut state, &ball_tables(), &ball_hooks(), &mut globals);
        assert_eq!(globals.accumulated_value, 10.0);

        // An unordered (NaN) rate is kept as the amount.
        let mut globals = ball_globals(comparison, f32::NAN, 10.0);
        destroy_magic_ball_projectile(&mut state, &ball_tables(), &ball_hooks(), &mut globals);
        assert!(globals.accumulated_value.is_nan());
    }

    #[test]
    fn ball_tile_sequence_and_payload_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *GAME_MAIN.lock().unwrap() = fake_game_main(0) as usize;
        set_tile_results(&[true, false]);
        let payload = fake_block(8);
        let mut state = MagicBallProjectileState::new();
        state.payload_0xb8 = payload;
        let owner = &state as *const MagicBallProjectileState as usize;
        let mut globals = ball_globals(ptr::null_mut(), 1.0, 0.0);
        destroy_magic_ball_projectile(&mut state, &ball_tables(), &ball_hooks(), &mut globals);
        // First query true, second false: release runs, detach
        // does not. The payload teardown and free precede the
        // base, and the payload slot is cleared.
        assert_eq!(
            events(),
            vec![
                format!("tile_query:{}", owner + 0xac),
                format!("tile_release:{}", owner + 0xac),
                format!("tile_query:{}", owner + 0xac),
                format!("payload_teardown:{}", payload as usize),
                format!("mem_free:{}", payload as usize),
                format!("projectile_base:{}", owner),
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );
        assert!(state.payload_0xb8.is_null());
    }

    #[test]
    fn ball_base_runs_projectile_component_detach_on_same_object() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *GAME_MAIN.lock().unwrap() = fake_game_main(0) as usize;
        set_tile_results(&[true, true]);
        let component = fake_block(0x30);
        unsafe {
            *(component.add(0x28) as *mut u32) = 0x99;
        }
        let mut state = MagicBallProjectileState::new();
        let owner = &mut state as *mut MagicBallProjectileState as *mut u8;
        // Plant the inherited component member, which the ball
        // state shares with the projectile base layout.
        unsafe {
            (*(owner as *mut MagicProjectileState)).component_0x60 = component;
        }
        let mut globals = ball_globals(ptr::null_mut(), 1.0, 0.0);
        destroy_magic_ball_projectile(&mut state, &ball_tables(), &ball_hooks(), &mut globals);
        // Blast radius: both tile entries ran, then the base
        // body detached the inherited component on this object.
        let owner = owner as usize;
        assert_eq!(
            events(),
            vec![
                format!("tile_query:{}", owner + 0xac),
                format!("tile_release:{}", owner + 0xac),
                format!("tile_query:{}", owner + 0xac),
                format!("tile_detach:{}", owner + 0xac),
                format!("projectile_base:{}", owner),
                format!(
                    "registry_detach:{}:{}:{}",
                    0x3333_usize, owner, 0x99_u32
                ),
                format!("proj_update:{}:0", owner),
                format!("proj_teardown:{}", owner),
            ]
        );
    }

    fn recording_registry_remove_name(
        manager: *mut u8,
        name: *mut u8,
        a: u32,
        b: u32,
    ) {
        record(format!(
            "registry_name:{}:{}:{}:{}",
            manager as usize, name as usize, a, b
        ));
    }

    fn recording_hit_teardown(owner: *mut u8) {
        record(format!("hit_teardown:{}", owner as usize));
    }

    fn hit_hooks() -> MagicModelHitEffectTeardownHooks {
        MagicModelHitEffectTeardownHooks {
            detach: recording_detach,
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
            animation_manager: 0x4444_usize as *mut u8,
            registry_remove: recording_registry_remove_name,
            memory_free: recording_memory_free,
            member_teardown: recording_hit_teardown,
        }
    }

    fn hit_tables() -> MagicModelHitEffectTableWords {
        MagicModelHitEffectTableWords {
            own_vtable: MAGIC_MODEL_HIT_EFFECT_TABLE_WORD,
        }
    }

    #[test]
    fn hit_effect_empty_object_frees_null_extra_and_runs_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = MagicModelHitEffectState::new();
        let owner = &state as *const MagicModelHitEffectState as usize;
        destroy_magic_model_hit_effect(&mut state, &hit_tables(), &hit_hooks());
        assert_eq!(state.vtable, MAGIC_MODEL_HIT_EFFECT_TABLE_WORD);
        assert_eq!(
            events(),
            vec![
                format!("mem_free:{}", 0_usize),
                format!("hit_teardown:{}", owner),
            ]
        );
    }

    #[test]
    fn hit_effect_full_object_runs_in_binary_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let parent = fake_block(8);
        let model = fake_scene(parent, 1);
        let controller = fake_counted(2);
        let name = fake_block(8);
        unsafe {
            *name = b'x';
        }
        let extra = fake_block(8);
        let mut state = MagicModelHitEffectState::new();
        state.owns_name_0x28 = 1;
        state.name_0x2c = name;
        state.model_0x30 = model;
        state.controller_0x34 = controller;
        state.extra_0x38 = extra;
        let owner = &state as *const MagicModelHitEffectState as usize;
        destroy_magic_model_hit_effect(&mut state, &hit_tables(), &hit_hooks());
        assert_eq!(
            events(),
            vec![
                format!("detach:{}:{}", parent as usize, model as usize),
                format!("dec:{}", model as usize),
                format!("delete:{}", model as usize),
                format!("dec:{}", controller as usize),
                format!(
                    "registry_name:{}:{}:0:1",
                    0x4444_usize, name as usize
                ),
                format!("mem_free:{}", name as usize),
                format!("mem_free:{}", extra as usize),
                format!("hit_teardown:{}", owner),
            ]
        );
        assert!(state.model_0x30.is_null());
        assert!(state.controller_0x34.is_null());
        assert!(state.name_0x2c.is_null());
        assert!(state.extra_0x38.is_null());
    }

    #[test]
    fn hit_effect_empty_name_skips_registry_and_free() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let name = fake_block(8); // first byte stays zero
        let mut state = MagicModelHitEffectState::new();
        state.owns_name_0x28 = 1;
        state.name_0x2c = name;
        let owner = &state as *const MagicModelHitEffectState as usize;
        destroy_magic_model_hit_effect(&mut state, &hit_tables(), &hit_hooks());
        assert_eq!(
            events(),
            vec![
                format!("mem_free:{}", 0_usize),
                format!("hit_teardown:{}", owner),
            ]
        );
        // The name slot is still cleared unconditionally.
        assert!(state.name_0x2c.is_null());
    }

    #[test]
    fn hit_effect_unowned_name_is_removed_but_not_freed() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let name = fake_block(8);
        unsafe {
            *name = b'y';
        }
        let extra = fake_block(8);
        let mut state = MagicModelHitEffectState::new();
        state.name_0x2c = name;
        state.extra_0x38 = extra;
        destroy_magic_model_hit_effect(&mut state, &hit_tables(), &hit_hooks());
        assert_eq!(
            events(),
            vec![
                format!(
                    "registry_name:{}:{}:0:1",
                    0x4444_usize, name as usize
                ),
                format!("mem_free:{}", extra as usize),
                format!(
                    "hit_teardown:{}",
                    &state as *const MagicModelHitEffectState as usize
                ),
            ]
        );
    }

    fn recording_resource_teardown(resource: *mut u8) {
        record(format!("resource_teardown:{}", resource as usize));
    }

    fn recording_own_teardown(owner: *mut u8) {
        record(format!("own_teardown:{}", owner as usize));
    }

    fn recording_member_base_teardown(member: *mut u8) {
        record(format!("member_base:{}", member as usize));
    }

    fn caster_hooks(game_main: *mut u8) -> NonActorMagicCasterTeardownHooks {
        NonActorMagicCasterTeardownHooks {
            game_main,
            resource_teardown: recording_resource_teardown,
            own_teardown: recording_own_teardown,
            member_base_teardown: recording_member_base_teardown,
        }
    }

    fn caster_tables() -> NonActorMagicCasterTableWords {
        NonActorMagicCasterTableWords {
            own_vtable: NON_ACTOR_MAGIC_CASTER_TABLE_WORD,
            member_vtable: NON_ACTOR_MAGIC_CASTER_MEMBER_TABLE_WORD,
            base_vtable: NON_ACTOR_MAGIC_CASTER_BASE_TABLE_WORD,
        }
    }

    #[test]
    fn caster_gate_set_runs_member_base_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let resource = fake_block(8);
        let mut state = NonActorMagicCasterState::new();
        state.resource_0x20 = resource;
        let owner = &state as *const NonActorMagicCasterState as usize;
        destroy_non_actor_magic_caster(
            &mut state,
            &caster_tables(),
            &caster_hooks(fake_game_main(1)),
        );
        assert_eq!(
            events(),
            vec![format!("member_base:{}", owner + 0x0c)]
        );
        assert_eq!(state.vtable, NON_ACTOR_MAGIC_CASTER_BASE_TABLE_WORD);
        assert_eq!(
            state.member_vtable,
            NON_ACTOR_MAGIC_CASTER_MEMBER_TABLE_WORD
        );
        assert_eq!(state.resource_0x20, resource);
    }

    #[test]
    fn caster_gate_clear_runs_resource_then_own_then_member_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let resource = fake_block(8);
        let mut state = NonActorMagicCasterState::new();
        state.resource_0x20 = resource;
        let owner = &state as *const NonActorMagicCasterState as usize;
        destroy_non_actor_magic_caster(
            &mut state,
            &caster_tables(),
            &caster_hooks(fake_game_main(0)),
        );
        assert_eq!(
            events(),
            vec![
                format!("resource_teardown:{}", resource as usize),
                format!("own_teardown:{}", owner),
                format!("member_base:{}", owner + 0x0c),
            ]
        );
    }

    #[test]
    fn caster_gate_clear_without_resource_runs_own_teardown() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let mut state = NonActorMagicCasterState::new();
        let owner = &state as *const NonActorMagicCasterState as usize;
        destroy_non_actor_magic_caster(
            &mut state,
            &caster_tables(),
            &caster_hooks(fake_game_main(0)),
        );
        assert_eq!(
            events(),
            vec![
                format!("own_teardown:{}", owner),
                format!("member_base:{}", owner + 0x0c),
            ]
        );
    }

    fn recording_store_find(store: *mut u8, key: *mut u8) -> *mut u8 {
        record(format!("store_find:{}:{}", store as usize, key as usize));
        // The found item is the word the test planted in the
        // find-result static.
        *FIND_RESULT.lock().unwrap() as *mut u8
    }

    /// Planted result for the store find entry.
    static FIND_RESULT: Mutex<usize> = Mutex::new(0);

    fn recording_item_release(handler: *mut u8, item: *mut u8) {
        record(format!(
            "item_release:{}:{}",
            handler as usize, item as usize
        ));
    }

    fn recording_missile_teardown(owner: *mut u8) {
        record(format!("missile_teardown:{}", owner as usize));
    }

    fn missile_hooks() -> MissileProjectileTeardownHooks {
        MissileProjectileTeardownHooks {
            store_find: recording_store_find,
            item_release: recording_item_release,
            member_teardown: recording_missile_teardown,
        }
    }

    fn missile_tables() -> MissileProjectileTableWords {
        MissileProjectileTableWords {
            own_vtable: MISSILE_PROJECTILE_TABLE_WORD,
            second_vtable: MISSILE_PROJECTILE_SECOND_TABLE_WORD,
        }
    }

    fn missile_globals(target: *mut u8, paired: *mut u8) -> MissileProjectileGlobals {
        MissileProjectileGlobals {
            thread_current_target: target,
            thread_current_paired: paired,
            find_key: 0x5555_usize as *mut u8,
        }
    }

    /// Builds a missile state whose base member carries the
    /// given flags word at offset 0x60.
    fn make_missile(flags: u32) -> MissileProjectileState {
        let base_member = fake_block(0x68);
        unsafe {
            *(base_member.add(0x60) as *mut u32) = flags;
        }
        let mut state = MissileProjectileState::new();
        state.base_member_0x1c = base_member;
        state
    }

    #[test]
    fn missile_flag_clear_runs_member_teardown_only() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *FIND_RESULT.lock().unwrap() = 0;
        let mut state = make_missile(0);
        let owner = &state as *const MissileProjectileState as usize;
        destroy_missile_projectile(
            &mut state,
            &missile_tables(),
            &missile_hooks(),
            &missile_globals(ptr::null_mut(), ptr::null_mut()),
        );
        assert_eq!(state.vtable, MISSILE_PROJECTILE_TABLE_WORD);
        assert_eq!(state.second_vtable, MISSILE_PROJECTILE_SECOND_TABLE_WORD);
        assert_eq!(
            events(),
            vec![format!("missile_teardown:{}", owner)]
        );
    }

    #[test]
    fn missile_owner_is_current_target_uses_paired_store() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        let handler = fake_block(8);
        let item = fake_block(0x20);
        unsafe {
            *(item.add(0x18) as *mut *mut u8) = handler;
        }
        *FIND_RESULT.lock().unwrap() = item as usize;
        let paired = fake_block(8);
        let mut state = make_missile(0x100);
        let owner = &state as *const MissileProjectileState as usize;
        destroy_missile_projectile(
            &mut state,
            &missile_tables(),
            &missile_hooks(),
            &missile_globals(owner as *mut u8, paired),
        );
        assert_eq!(
            events(),
            vec![
                format!("store_find:{}:{}", paired as usize, 0x5555_usize),
                format!(
                    "item_release:{}:{}",
                    handler as usize, item as usize
                ),
                format!("missile_teardown:{}", owner),
            ]
        );
    }

    #[test]
    fn missile_link_null_resolves_to_no_find() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *FIND_RESULT.lock().unwrap() = 0;
        let mut state = make_missile(0x100);
        let owner = &state as *const MissileProjectileState as usize;
        destroy_missile_projectile(
            &mut state,
            &missile_tables(),
            &missile_hooks(),
            &missile_globals(fake_block(8), fake_block(8)),
        );
        // The owner is not the current target and the link
        // member is null, so the resolved store is null and the
        // find never runs.
        assert_eq!(
            events(),
            vec![format!("missile_teardown:{}", owner)]
        );
    }

    #[test]
    fn missile_link_store_with_null_find_result_skips_release() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_events();
        *FIND_RESULT.lock().unwrap() = 0;
        let store = fake_block(8);
        let link = fake_block(0x20);
        unsafe {
            ptr::write_unaligned(link.add(0x14) as *mut *mut u8, store);
        }
        let mut state = make_missile(0x100);
        state.link_member_0x5c = link;
        let owner = &state as *const MissileProjectileState as usize;
        destroy_missile_projectile(
            &mut state,
            &missile_tables(),
            &missile_hooks(),
            &missile_globals(fake_block(8), fake_block(8)),
        );
        assert_eq!(
            events(),
            vec![
                format!("store_find:{}:{}", store as usize, 0x5555_usize),
                format!("missile_teardown:{}", owner),
            ]
        );
    }
}
