//! Rigid-body / collision-object runtime behaviour for the bhk family:
//! constraint-list management, body build configuration, per-body update
//! gating, world reset passes, cloning, and the post-load fixups applied
//! to a freshly loaded rigid body. These are the game-visible semantics
//! of the original Havok-backed objects, expressed over port-native
//! structs; the physics solver itself stays in the rapier backend.

use std::cell::Cell;
use std::rc::Rc;

// ---------------------------------------------------------------------------
// Refcounted object (atomic increment/decrement semantics of the original:
// decrement returns the new count and the object is destroyed at zero).
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub struct RefCounted {
    pub ref_count: Cell<i32>,
    pub destroyed: Cell<bool>,
}

impl RefCounted {
    pub fn new() -> Self {
        RefCounted {
            ref_count: Cell::new(1),
            destroyed: Cell::new(false),
        }
    }

    /// Increment the reference count.
    pub fn add_ref(&self) {
        self.ref_count.set(self.ref_count.get() + 1);
    }

    /// Decrement the reference count; on reaching zero the object is
    /// destroyed. Returns true when this call destroyed it.
    pub fn release(&self) -> bool {
        let new_count = self.ref_count.get() - 1;
        self.ref_count.set(new_count);
        if new_count == 0 {
            self.destroyed.set(true);
            return true;
        }
        false
    }
}

impl Default for RefCounted {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Constraint list: pop-and-release of the head entry.
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub struct ConstraintNode {
    pub entry_object: Option<Rc<RefCounted>>,
    pub own_ref: Rc<RefCounted>,
    pub next: Option<Box<ConstraintNode>>,
}

#[derive(Debug, Default)]
pub struct ConstraintList {
    pub entry_object: Option<Rc<RefCounted>>,
    pub next: Option<Box<ConstraintNode>>,
}

/// Pop the head node: the list adopts the node's entry object (releasing
/// the previously held object and acquiring the new one when they
/// differ), the node is detached, released, and returned to the pool.
/// With no node, the held entry object is released and cleared.
pub fn pop_and_release(list: &mut ConstraintList, pool: &mut Vec<ConstraintNode>) {
    if let Some(mut node) = list.next.take() {
        list.next = node.next.take();
        let differs = match (&list.entry_object, &node.entry_object) {
            (Some(a), Some(b)) => !Rc::ptr_eq(a, b),
            (None, None) => false,
            _ => true,
        };
        if differs {
            if let Some(old) = list.entry_object.take() {
                old.release();
            }
            list.entry_object = node.entry_object.clone();
            if let Some(entry) = &list.entry_object {
                entry.add_ref();
            }
        }
        node.next = None;
        node.own_ref.release();
        pool.push(*node);
    } else if let Some(obj) = list.entry_object.take() {
        obj.release();
    }
}

// ---------------------------------------------------------------------------
// Linked record value: a constraint reads field +8 of the record fetched
// through its linked body, guarded by two levels of presence.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LinkedRecord {
    pub unk00: u32,
    pub unk04: u32,
    pub unk08: u32,
}

pub trait LinkedRecordSource {
    /// The intermediate link field (must itself carry a nonzero +8 word
    /// for the fetch to happen).
    fn link_field(&self) -> Option<&LinkedRecord>;
    /// Virtual fetch of the linked record.
    fn get_linked_record(&self) -> Option<&LinkedRecord>;
}

/// Returns the linked record's +8 word, or 0 when any guard fails.
pub fn get_linked_record_value<S: LinkedRecordSource + ?Sized>(source: Option<&S>) -> u32 {
    let mut result = 0u32;
    if let Some(source) = source {
        if let Some(link) = source.link_field() {
            if link.unk08 != 0 {
                if let Some(record) = source.get_linked_record() {
                    result = record.unk08;
                }
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// Motion type names.
// ---------------------------------------------------------------------------

/// Viewer-string category under which the motion names are registered.
pub const MOTION_NAME_CATEGORY: &str = "MOTION";

/// The name registered for a motion type value.
pub fn motion_type_name(motion_type: i32) -> &'static str {
    match motion_type {
        1 => "DYNAMIC",
        2 | 3 => "SPHERE",
        4 | 5 => "BOX",
        6 => "KEYFRAMED",
        7 => "FIXED",
        8 => "THIN BOX",
        _ => "INVALID",
    }
}

/// String-array with the original container semantics: AddFirstEmpty
/// fills the first empty slot (growing when none is free), Add appends.
#[derive(Debug, Default)]
pub struct ViewerStringArray {
    pub entries: Vec<String>,
}

impl ViewerStringArray {
    pub fn add_first_empty(&mut self, value: String) {
        if let Some(slot) = self.entries.iter_mut().find(|e| e.is_empty()) {
            *slot = value;
        } else {
            self.entries.push(value);
        }
    }

    pub fn add(&mut self, value: String) {
        self.entries.push(value);
    }
}

/// Register the name for `motion_type`: named types go into the first
/// empty slot; the default (INVALID) is appended instead.
pub fn add_motion_type_name(arr: &mut ViewerStringArray, motion_type: i32) {
    let name = motion_type_name(motion_type);
    match motion_type {
        1..=8 => arr.add_first_empty(name.to_string()),
        _ => arr.add(name.to_string()),
    }
}

// ---------------------------------------------------------------------------
// Runtime rigid-body info layout (the in-memory layout, distinct from
// the NIF file serialization): 16-byte-aligned vectors, rotation stored
// before position, scalar tail in declaration order, total size 0xE0.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RigidBodyInfo {
    pub unk00: u32,
    pub unk04: u32,
    pub unk08: u32,
    /// Array data pointer slot (offset 0x0C in the 32-bit layout)
    pub data_word: u32,
    pub count: u32,
    pub capacity: u32,
    pub unk18: u32,
    pub unk1c: u32,
    pub unk20: [f32; 4],
    /// Rotation (offset 0x30) — stored BEFORE position.
    pub rotation: [f32; 4],
    /// Position (offset 0x40)
    pub position: [f32; 4],
    pub linear_velocity: [f32; 4],
    pub angular_velocity: [f32; 4],
    /// Inertia tensor as 3 rows of 4 floats (48 bytes, offset 0x70)
    pub inertia: [[f32; 4]; 3],
    pub center_of_mass: [f32; 4],
    pub mass: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub friction: f32,
    pub restitution: f32,
    pub max_linear_velocity: f32,
    pub max_angular_velocity: f32,
    pub penetration_depth: f32,
    pub motion_type: i8,
    pub unk_d5: u8,
    pub unk_d6: u8,
    pub unk_d7: u8,
    pub unk_d8: u32,
    pub unk_dc: u32,
}

/// Byte offsets of the runtime layout fields (32-bit original).
pub mod rigid_body_info_offsets {
    pub const ROTATION: usize = 0x30;
    pub const POSITION: usize = 0x40;
    pub const LINEAR_VELOCITY: usize = 0x50;
    pub const ANGULAR_VELOCITY: usize = 0x60;
    pub const INERTIA: usize = 0x70;
    pub const CENTER_OF_MASS: usize = 0xA0;
    pub const MASS: usize = 0xB0;
    pub const MAX_LINEAR_VELOCITY: usize = 0xC4;
    pub const MOTION_TYPE: usize = 0xD0;
    pub const SIZE: usize = 0xE0;
}

impl RigidBodyInfo {
    /// Swap the byte order of every scalar field (the post-load endian
    /// fixup applied when the stream is not native-endian).
    pub fn swap_endian(&mut self) {
        fn swap4(v: &mut [f32; 4]) {
            for x in v.iter_mut() {
                *x = f32::from_bits(x.to_bits().swap_bytes());
            }
        }
        for w in [
            &mut self.unk00,
            &mut self.unk04,
            &mut self.unk08,
            &mut self.data_word,
            &mut self.count,
            &mut self.capacity,
            &mut self.unk18,
            &mut self.unk1c,
            &mut self.unk_d8,
            &mut self.unk_dc,
        ] {
            *w = w.swap_bytes();
        }
        swap4(&mut self.unk20);
        swap4(&mut self.rotation);
        swap4(&mut self.position);
        swap4(&mut self.linear_velocity);
        swap4(&mut self.angular_velocity);
        for row in self.inertia.iter_mut() {
            swap4(row);
        }
        swap4(&mut self.center_of_mass);
        for f in [
            &mut self.mass,
            &mut self.linear_damping,
            &mut self.angular_damping,
            &mut self.friction,
            &mut self.restitution,
            &mut self.max_linear_velocity,
            &mut self.max_angular_velocity,
            &mut self.penetration_depth,
        ] {
            *f = f32::from_bits(f.to_bits().swap_bytes());
        }
    }
}

/// Post-load fixups for a freshly loaded rigid body, in original order:
/// 1. stream flags below 0x20 clear the byte at body+0xD5;
/// 2. a stream byte at +0x1E5 other than 1 triggers the endian swap;
/// 3. the field at body+0xC4 (max linear velocity) is clamped to 1000.0;
/// 4. when the field at body+0xB0 (mass) is 0.0 and the body's computed
///    mass is also 0.0, the motion byte at body+0xD0 is forced to 7
///    (FIXED) unless the body's type bits (value & 0x7f) are 2 or 0x1c.
pub fn apply_rigid_body_post_load_fixups(
    body: &mut RigidBodyInfo,
    stream_flags: u32,
    stream_endian_marker: u8,
    computed_mass: f32,
    body_type_bits: u32,
) {
    if stream_flags < 0x20 {
        body.unk_d5 = 0;
    }
    if stream_endian_marker != 1 {
        body.swap_endian();
    }
    if body.max_linear_velocity > 1000.0 {
        body.max_linear_velocity = 1000.0;
    }
    if body.mass == 0.0 && computed_mass == 0.0 {
        let type_value = body_type_bits & 0x7f;
        if type_value != 2 && type_value != 0x1c {
            body.motion_type = 7;
        }
    }
}

// ---------------------------------------------------------------------------
// Body build configuration.
// ---------------------------------------------------------------------------

/// Canon .rdata constants whose values are not recorded in the audit
/// ledger or the decomp source (declared extern there). They are named
/// here so the verification pass can resolve them from the binary; the
/// comparisons below use them exactly where the original does.
// TODO(verify): resolve these four values from the binary .rdata.
pub const BUILD_FIELD_D0_MAX: f64 = 0.0;
pub const BUILD_FIELD_D0_CLAMP: f32 = 0.0;
pub const BUILD_FIELD_C4_LIMIT: f64 = 0.0;
pub const BUILD_FIELD_C4_CLAMP: f32 = 0.0;
pub const BUILD_AABB_EXTENT_LIMIT: f32 = 0.0;
pub const BUILD_SCALE_THRESHOLD: f32 = 0.0;
/// Scale amount used by the shape-swap pass for the special shape kinds
/// (canon .rdata value, likewise unresolved in the ledger/decomp).
pub const SHAPE_SWAP_AMOUNT: f32 = 0.0;

#[derive(Debug, Clone, PartialEq)]
pub struct RigidBodyBuildSettings {
    pub unk00: u32,
    pub unk04: u32,
    /// Copied from unk00/unk04 at build time (the body ctor reads the
    /// transform block starting here).
    pub unk20: u32,
    pub unk24: u32,
    /// Field at +0xB0 (mass in the runtime layout)
    pub field_b0: f32,
    pub field_c4: f32,
    pub field_c8: f32,
    pub field_d0: f32,
    pub motion_type: i8,
    pub solver_deactivation: u8,
}

impl Default for RigidBodyBuildSettings {
    fn default() -> Self {
        RigidBodyBuildSettings {
            unk00: 0,
            unk04: 0,
            unk20: 0,
            unk24: 0,
            field_b0: 0.0,
            field_c4: 0.0,
            field_c8: 0.0,
            field_d0: 0.0,
            motion_type: 0,
            solver_deactivation: 0,
        }
    }
}

#[derive(Debug, Default)]
pub struct BuiltBody {
    /// Motion type applied through the saved-motion restore call
    pub applied_motion: Option<(i32, i32, i32)>,
    pub initialized: bool,
}

pub trait BodyBuilder {
    fn set_body(&mut self, body: BuiltBody);
    fn motion_quality_mut(&mut self) -> Option<&mut u8>;
    fn aabb(&self) -> ([f32; 4], [f32; 4]);
    fn scale(&self) -> f32;
    fn finish_build(&mut self, settings: &RigidBodyBuildSettings);
}

/// Configure a body from build settings: clamp the three scalar fields,
/// remap motion/solver for keyframed/fixed-style motions, build the
/// body from the settings' transform block, restore a saved motion,
/// then derive motion quality 3/4 from the AABB extent and scale.
pub fn configure_body<B: BodyBuilder>(
    builder: &mut B,
    settings: &mut RigidBodyBuildSettings,
) {
    let mut saved_motion: i32 = 10;
    if settings.field_d0 <= 1.1920928955078125e-7f32
        || settings.field_d0 as f64 > BUILD_FIELD_D0_MAX
    {
        settings.field_d0 = BUILD_FIELD_D0_CLAMP;
    }
    if settings.field_c8 < 1000.0 {
        settings.field_c8 = 1000.0;
    }
    if settings.field_c4 as f64 >= BUILD_FIELD_C4_LIMIT {
        settings.field_c4 = BUILD_FIELD_C4_CLAMP;
    }
    if settings.field_b0 != 0.0 {
        let motion = settings.motion_type as i32;
        let special = motion == 6 || motion == 7;
        if special {
            saved_motion = motion;
            settings.motion_type = 1;
            settings.solver_deactivation = 4;
        } else if settings.solver_deactivation == 0 {
            settings.solver_deactivation = 4;
        }
    } else if settings.motion_type == 7 {
        settings.solver_deactivation = 1;
    }
    settings.unk20 = settings.unk00;
    settings.unk24 = settings.unk04;
    let mut body = BuiltBody::default();
    if saved_motion != 10 {
        settings.motion_type = saved_motion as i8;
        body.applied_motion = Some((saved_motion, 1, 0));
    }
    body.initialized = true;
    builder.set_body(body);
    // The built body is initialized by the builder's set_body hook in
    // the original (a fixed second call right after SetBody).
    let motion = settings.motion_type as i32;
    if motion < 6 || motion == 8 {
        if settings.motion_type > 0 {
            if builder.motion_quality_mut().is_some() {
                let (minimum, maximum) = builder.aabb();
                let extent = [
                    maximum[0] - minimum[0],
                    maximum[1] - minimum[1],
                    maximum[2] - minimum[2],
                    maximum[3] - minimum[3],
                ];
                let axis = if extent[0] > extent[1] {
                    if extent[1] > extent[2] {
                        2
                    } else {
                        1
                    }
                } else if extent[0] > extent[2] {
                    2
                } else {
                    0
                };
                if !(extent[axis] > BUILD_AABB_EXTENT_LIMIT) {
                    let threshold = BUILD_SCALE_THRESHOLD;
                    let scale = builder.scale();
                    if !(scale < threshold) {
                        if settings.solver_deactivation == 3 {
                            if let Some(q) = builder.motion_quality_mut() {
                                *q = 4;
                            }
                            settings.solver_deactivation = 4;
                        }
                    } else {
                        if let Some(q) = builder.motion_quality_mut() {
                            *q = 3;
                        }
                        settings.solver_deactivation = 3;
                    }
                } else {
                    if let Some(q) = builder.motion_quality_mut() {
                        *q = 3;
                    }
                    settings.solver_deactivation = 3;
                }
            }
        }
    }
    builder.finish_build(settings);
}

// ---------------------------------------------------------------------------
// Scene-graph / world-object passes.
// ---------------------------------------------------------------------------

/// A scene node object participating in the bhk update/reset passes.
pub trait WorldObjectNode {
    fn update(&mut self, context: &mut dyn std::any::Any);
    fn is_kind_of(&self, kind: u32) -> bool;
    fn reset_world_object(&mut self);
}

/// Kind tags used by the passes below (the original compares against
/// two specific class RTTI objects).
pub const KIND_CONSTRAINT: u32 = 1;
pub const KIND_REF_OBJECT: u32 = 2;
pub const KIND_FILTER_A: u32 = 3;
pub const KIND_FILTER_B: u32 = 4;

/// UpdateMatchingNodes: walk the child list; when the owner's flag bit
/// (mask 4, position 2) is set, only children matching BOTH filter
/// kinds are updated; otherwise every child is updated.
pub fn update_matching_nodes(
    owner_flags: u32,
    children: &mut [Option<&mut dyn WorldObjectNode>],
    context: &mut dyn std::any::Any,
) {
    let filter_by_kind = ((owner_flags & 4) >> 2) & 1 != 0;
    for child in children.iter_mut() {
        let Some(node) = child.as_mut() else {
            break;
        };
        let node: &mut dyn WorldObjectNode = &mut **node;
        let matches = filter_by_kind
            && node.is_kind_of(KIND_FILTER_A)
            && node.is_kind_of(KIND_FILTER_B);
        if !filter_by_kind || matches {
            node.update(context);
        }
    }
}

/// One entry of the world-object list processed by ProcessListNodes.
pub trait ListProcessObject {
    /// The object's type-list chain (identity-compared against the two
    /// sentinel kinds).
    fn type_chain(&self) -> &[u32];
    fn helper_for_kind_a(&mut self) -> bool;
    fn helper_for_kind_b(&mut self) -> bool;
    /// Vtable slot 0xa0 call made when a helper returned true.
    fn apply_matched(&mut self);
}

pub const SENTINEL_KIND_A: u32 = 0xA001;
pub const SENTINEL_KIND_B: u32 = 0xB001;

pub struct ListEntry<'a> {
    pub object: Option<&'a mut dyn ListProcessObject>,
    pub next: Option<Box<ListEntry<'a>>>,
    pub has_next_word: bool,
}

/// ProcessListNodes: walk entries until one has both link words zero;
/// per object, scan its type chain for sentinel A (run helper 1) or,
/// failing that, sentinel B (run helper 2); a true helper result
/// triggers the object's slot-0xa0 call.
pub fn process_list_nodes(mut entry: Option<&mut ListEntry<'_>>) {
    while let Some(e) = entry {
        if !e.has_next_word && e.object.is_none() {
            return;
        }
        if let Some(object) = &mut e.object {
            let object: &mut dyn ListProcessObject = &mut **object;
            let mut result = false;
            let mut matched = false;
            for &kind in object.type_chain() {
                if kind == SENTINEL_KIND_A {
                    result = object.helper_for_kind_a();
                    matched = true;
                    break;
                }
            }
            if !matched {
                for &kind in object.type_chain() {
                    if kind == SENTINEL_KIND_B {
                        result = object.helper_for_kind_b();
                        matched = true;
                        break;
                    }
                }
            }
            if matched && result {
                object.apply_matched();
            }
        }
        entry = e.next.as_deref_mut();
    }
}

/// World reset pass: iterate world objects; reset only constraint-kind
/// objects carrying a constraint and ref-object-kind objects carrying
/// referenced data.
pub trait WorldResetObject: WorldObjectNode {
    fn has_constraint(&self) -> bool;
    fn has_referenced_data(&self) -> bool;
}

pub fn reset_world_objects(objects: &mut [&mut dyn WorldResetObject]) {
    for object in objects.iter_mut() {
        if object.is_kind_of(KIND_CONSTRAINT) {
            if object.has_constraint() {
                object.reset_world_object();
            }
        } else if object.is_kind_of(KIND_REF_OBJECT) {
            if object.has_referenced_data() {
                object.reset_world_object();
            }
        }
    }
}

/// A scene-graph node for the recursive passes.
pub struct SceneNode<'a> {
    /// Whether this node has a property link whose shape is a world
    pub has_linked_world: bool,
    /// The linked world's objects (reset when the link exists)
    pub world_objects: Vec<&'a mut dyn WorldResetObject>,
    pub children: Vec<SceneNode<'a>>,
}

/// Recursive world reset: when the node's property link reaches a
/// world, run the world reset pass over it; then recurse into every
/// child.
pub fn reset_object_tree(node: &mut SceneNode<'_>) {
    if node.has_linked_world {
        reset_world_objects(&mut node.world_objects[..]);
    }
    for child in node.children.iter_mut() {
        reset_object_tree(child);
    }
}

/// Recursive apply-operation: per object, run its fixed first call,
/// then dispatch on the linked shape by the operation byte (nonzero:
/// the shape-swap pass; zero: the activation pass with context), then
/// recurse into children.
pub trait HavokOperationTarget: WorldObjectNode {
    fn pre_operation_call(&mut self);
    fn linked_shape(&mut self) -> Option<&mut dyn ShapeOperation>;
}

pub trait ShapeOperation {
    fn shape_swap_pass(&mut self);
    fn activation_pass(&mut self, context: &mut dyn std::any::Any);
}

pub struct OperationNode<'a> {
    pub object: Option<&'a mut dyn HavokOperationTarget>,
    pub children: Vec<OperationNode<'a>>,
}

pub fn apply_havok_operation(
    node: &mut OperationNode<'_>,
    operation: i32,
    context: &mut dyn std::any::Any,
) {
    if let Some(object) = &mut node.object {
        let object: &mut dyn HavokOperationTarget = &mut **object;
        object.pre_operation_call();
        if let Some(shape) = object.linked_shape() {
            if operation as i8 != 0 {
                shape.shape_swap_pass();
            } else {
                shape.activation_pass(context);
            }
        }
    }
    for child in node.children.iter_mut() {
        apply_havok_operation(child, operation, context);
    }
}

// ---------------------------------------------------------------------------
// Per-body update gating.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default)]
pub struct BodyUpdateData {
    pub factor_18: f32,
    pub factor_1c: f32,
    pub count: u32,
    /// Stamped with the update context at the end of both paths
    pub last_update_stamp: u64,
}

pub trait BodyUpdateTarget {
    fn is_disabled(&self) -> bool {
        false
    }
    fn motion_type(&self) -> i32 {
        0
    }
    fn in_world(&self) -> bool {
        false
    }
    /// The main per-body update (returns its own result).
    fn update_body_main(&mut self, stamp: u64) -> bool;
    /// The transform-sync update (the UpdateMatchingNodes entry).
    fn update_transform_sync(&mut self, stamp: u64);
    /// Probed on the skip path; when true, Reset runs.
    fn probe_for_reset(&mut self) -> bool;
    fn reset(&mut self);
}

pub fn is_moving_motion(motion: i32) -> bool {
    motion > 0 && (motion <= 3 || motion == 6)
}

/// UpdateBody: resolve the body's data block, compute the unit-scale
/// flag, and either run the gated update (with the conditional
/// transform sync) or take the skip path (probe + reset, result true).
/// Both paths stamp the data block's last-update field.
pub fn update_body(
    target: &mut dyn BodyUpdateTarget,
    data: Option<&mut BodyUpdateData>,
    stamp: u64,
    global_update_flag: bool,
) -> bool {
    let (unit_scale, count) = match &data {
        Some(d) => (d.factor_18 == 1.0 && d.factor_1c == 1.0, d.count),
        None => (false, 0),
    };
    if (!unit_scale || count > 0 || global_update_flag) && !target.is_disabled() {
        let result = target.update_body_main(stamp);
        if result || (target.in_world() && is_moving_motion(target.motion_type())) {
            if (!unit_scale || count > 0) && !target.is_disabled() {
                target.update_transform_sync(stamp);
            }
        }
        if let Some(d) = data {
            d.last_update_stamp = stamp;
        }
        result
    } else {
        if target.probe_for_reset() {
            target.reset();
        }
        if let Some(d) = data {
            d.last_update_stamp = stamp;
        }
        true
    }
}

// ---------------------------------------------------------------------------
// Activation: clear flag bits, process the node list, finish.
// ---------------------------------------------------------------------------

/// The activation entry: flags word at +0x10 is masked with 0xffffff77,
/// the node list is processed, and the finishing call runs.
pub fn activate_world_object(
    flags_word: &mut u32,
    entry: Option<&mut ListEntry<'_>>,
    finish: &mut dyn FnMut(),
) {
    *flags_word &= 0xffffff77;
    process_list_nodes(entry);
    finish();
}

// ---------------------------------------------------------------------------
// Load registration: the rigid body's LoadBinary registers every
// already-loaded object whose kind is constraint or ref-object into
// the body's object list (append at tail, refcounted).
// ---------------------------------------------------------------------------

pub fn register_loaded_object(
    list: &mut Vec<Rc<RefCounted>>,
    object: Option<(Rc<RefCounted>, u32)>,
) {
    if let Some((obj, kind)) = object {
        if kind == KIND_CONSTRAINT || kind == KIND_REF_OBJECT {
            obj.add_ref();
            list.push(obj);
        }
    }
}

/// The full load pass: base load first, then read the link count and
/// register each loaded object in order.
pub fn load_rigid_body_links(
    list: &mut Vec<Rc<RefCounted>>,
    link_count: usize,
    mut next_loaded: impl FnMut() -> Option<(Rc<RefCounted>, u32)>,
) {
    for _ in 0..link_count {
        register_loaded_object(list, next_loaded());
    }
}

// ---------------------------------------------------------------------------
// Shape swap pass: replace child shapes of the special kinds with
// scaled copies attached to the owner.
// ---------------------------------------------------------------------------

pub trait ShapeSwapTarget {
    fn flag_bit_set(&self) -> bool;
    fn data_owner(&mut self) -> Option<u64>;
    fn children(&mut self) -> &mut Vec<ShapeChild>;
    fn set_flag_bit(&mut self);
}

#[derive(Debug)]
pub struct ShapeChild {
    pub id: u64,
    pub is_target_type: bool,
    /// (parent sub-object bits) — kind in low 7 bits at & 0x7f,
    /// subkind in bits 8..12
    pub parent_bits: u32,
    pub detached: bool,
    pub attached_to: Option<u64>,
}

/// For each target-type child: amount is 1.0, or the special canon
/// amount when kind is 8 or 29 and subkind is 17, 21, or 22; a created
/// copy replaces the child (original detached, copy attached to the
/// owner). The pass is skipped when the flag bit is set, and sets the
/// flag (bits |= 4) at the end.
pub fn shape_swap_pass(
    target: &mut dyn ShapeSwapTarget,
    mut create_copy: impl FnMut(u64, f32) -> Option<ShapeChild>,
) {
    if target.flag_bit_set() {
        return;
    }
    let Some(owner) = target.data_owner() else {
        return;
    };
    if owner == 0 {
        return;
    }
    let mut i = 0;
    while i < target.children().len() {
        let (selected, child_id, amount) = {
            let children = target.children();
            let child = &children[i];
            if child.id == 0 {
                break;
            }
            let selected = child.is_target_type;
            let mut amount = 1.0f32;
            if selected {
                let bits = child.parent_bits;
                let kind = bits & 0x7f;
                if kind == 8 || kind == 29 {
                    let subkind = (bits >> 8) & 0x1f;
                    if subkind == 17 || (subkind.wrapping_sub(21)) <= 1 {
                        amount = SHAPE_SWAP_AMOUNT;
                    }
                }
            }
            (selected, child.id, amount)
        };
        i += 1;
        if selected {
            if let Some(mut copy) = create_copy(child_id, amount) {
                let children = target.children();
                children[i - 1].detached = true;
                copy.attached_to = Some(owner);
                children.push(copy);
            }
        }
    }
    target.set_flag_bit();
}

// ---------------------------------------------------------------------------
// Cloning.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct ScalableBody {
    /// Four-vector at +0xA0 (scaled by s)
    pub vec_a0: [f32; 4],
    /// 3x3 block following it (each row's 0/4/8 elements scaled by s*s)
    pub block: [f32; 12],
    /// Scalar at +0xB0 (scaled by s)
    pub field_b0: f32,
    pub unk_d0_byte: u8,
}

/// Scale: s2 = s*s; the A0 vector scales by s; the block's elements
/// 0/4/8 of each row of 4 scale by s2 (elements stepped by 4 over the
/// 12 floats: indices 0,4,8 then the pointer advances one float per
/// row, giving indices 0,4,8 / 1,5,9 / 2,6,10 in the original loop);
/// field_b0 scales by s.
pub fn scale_body(body: &mut ScalableBody, s: f32) {
    let s2 = s * s;
    for v in body.vec_a0.iter_mut() {
        *v *= s;
    }
    let mut base = 0usize;
    for _ in 0..3 {
        body.block[base] *= s2;
        body.block[base + 4] *= s2;
        body.block[base + 8] *= s2;
        base += 1;
    }
    body.field_b0 *= s;
}

#[derive(Debug, Default)]
pub struct CloneContext {
    pub scale: f32,
}

#[derive(Debug, Default)]
pub struct RigidBodyCloneSource {
    pub unk10: u32,
    pub world_flags: u32,
    pub world_flag_13: bool,
}

#[derive(Debug, Default)]
pub struct RigidBodyCloneDest {
    pub unk10: u32,
    pub world_sub_flags: Option<u32>,
    pub vc0_calls: u32,
    pub attached_children: Vec<u64>,
}

/// CopyBodyToClone: flag bit 9 marks the body's +0xD0 byte; a non-unit
/// context scale scales the body; base members are copied; the dest
/// flags merge under mask 0xfffffc07; when the world flag 13 is set or
/// the scale is non-unit, the world sub-object gains flag 0x2000 and
/// the dest's VC0 update runs; each linked child is cloned and
/// attached.
pub fn copy_body_to_clone(
    source: &RigidBodyCloneSource,
    dest: &mut RigidBodyCloneDest,
    body: Option<&mut ScalableBody>,
    context: &CloneContext,
    children: &[u64],
    mut create_clone: impl FnMut(u64) -> Option<u64>,
) {
    if (source.unk10 >> 9) & 1 != 0 {
        if let Some(b) = &mut body {
            b.unk_d0_byte = 1;
        }
    }
    if let Some(b) = body {
        if context.scale != 1.0 {
            scale_body(b, context.scale);
        }
    }
    dest.unk10 = (dest.unk10 | source.unk10) & 0xfffffc07;
    if source.world_flag_13 || context.scale != 1.0 {
        let flags = source.world_flags | 0x2000;
        if let Some(sub) = &mut dest.world_sub_flags {
            *sub = flags;
        }
        dest.vc0_calls += 1;
    }
    for &child in children {
        if child == 0 {
            break;
        }
        if let Some(clone) = create_clone(child) {
            dest.attached_children.push(clone);
        }
    }
}

// ---------------------------------------------------------------------------
// Spawned collision object factory: allocation with three construction
// counters and zeroed fields at +0x0C (pair), +0x14, +0x18.
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct SpawnCounters {
    pub chain_a: u64,
    pub chain_b: u64,
    pub spawned: u64,
}

#[derive(Debug, Default)]
pub struct SpawnedObject {
    pub pair_0c: (u32, u32),
    pub field_14: u32,
    pub field_18: u32,
}

pub fn create_spawned_object(counters: &mut SpawnCounters) -> SpawnedObject {
    counters.chain_a += 1;
    counters.chain_b += 1;
    counters.spawned += 1;
    SpawnedObject {
        pair_0c: (0, 0),
        field_14: 0,
        field_18: 0,
    }
}
