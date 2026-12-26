//! # Runtime scene graph
//!
//! Runtime scene-graph objects: a visual object base (name, parent,
//! collision object, world bound, object flags, local/world transforms,
//! property list, controller chain) and a group node that adds an ordered
//! child array. This module implements the scene-graph behaviour of the
//! original engine: hierarchical update passes (full, selected, rigid),
//! world-bound propagation, property-state building and downward passes,
//! cloning, child-array editing, name lookup, equality comparison and
//! binary stream save/load support.
//!
//! Objects live in a flat arena inside [`SceneGraph`] and refer to each
//! other by [`SceneObjectId`]; properties and controllers live in their
//! own arenas. Virtual dispatch of the original class hierarchy is
//! reproduced by branching on the object's node flag wherever the
//! original code calls a virtual function that the node class overrides.

use crate::{NiBound, NiTransform};
use glam::{Mat3, Vec3};
use std::collections::HashMap;

/// Index of a scene object inside [`SceneGraph`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SceneObjectId(pub u32);

/// Index of a property inside [`SceneGraph`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScenePropertyId(pub u32);

/// Index of a time controller inside [`SceneGraph`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SceneControllerId(pub u32);

/// Object flag bit: the object is application-culled (hidden).
pub const FLAG_APP_CULLED: u32 = 0x0000_0001;
/// Object flag bit: selective update is selected for this object.
pub const FLAG_SELECTED: u32 = 0x0000_0002;
/// Object flag bit: the local transform must be pushed to the world
/// transform during update passes.
pub const FLAG_TRANSFORM: u32 = 0x0000_0004;
/// Object flag bit: rigid selective update.
pub const FLAG_RIGID: u32 = 0x0000_0010;
/// Object flag bit: a transform-controller override is present.
pub const FLAG_TRANSFORM_OVERRIDE: u32 = 0x0000_0080;
/// Object flag bit: the world bound is excluded from parent merging.
pub const FLAG_BOUND_EXCLUDED: u32 = 0x0000_2000;
/// Object flag bit: the object carries property controllers.
pub const FLAG_HAS_PROPERTY_CONTROLLERS: u32 = 0x0004_0000;
/// Object flag bit: a world bound object is installed.
pub const FLAG_HAS_WORLD_BOUND: u32 = 0x0008_0000;
/// Object flag bit cleared when a node loads from a binary stream.
pub const FLAG_NODE_LOAD_CLEAR: u32 = 0x0020_0000;
/// Flag word installed by the visual-object constructor: the low flag
/// nibble defaults plus the bound-related bits, with bit 4 cleared.
pub const DEFAULT_OBJECT_FLAGS: u32 = 0x0008_000e;
/// Handle value of the empty global fixed string.
pub const EMPTY_NAME_HANDLE: u32 = 0;
/// The shared zero bound returned for objects without a world bound.
pub const ZERO_BOUND: NiBound = NiBound {
    center: Vec3::ZERO,
    radius: 0.0,
};

/// Per-frame update parameters shared by every update pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UpdateData {
    /// Current time in seconds.
    pub time: f32,
    /// Whether time controllers may advance.
    pub update_enabled: bool,
    /// Whether this pass is a render pass.
    pub render: bool,
    /// Whether interpolation is requested.
    pub interpolate: bool,
    /// Whether animated objects should be retired.
    pub time_to_die: bool,
    /// Whether the object tree is visible.
    pub visible: bool,
    /// Whether controllers update during this pass.
    pub update_controllers: bool,
    /// Whether world updates are forced.
    pub force_update: bool,
}

impl Default for UpdateData {
    fn default() -> Self {
        Self {
            time: 0.0,
            update_enabled: false,
            render: false,
            interpolate: false,
            time_to_die: false,
            visible: false,
            update_controllers: false,
            force_update: false,
        }
    }
}

/// A scene-graph property (material, alpha, stencil, ...). Properties
/// are kept in an ordered list on each visual object and are looked up
/// by type; valid lookup types are 0..=6.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneProperty {
    /// Property type code.
    pub property_type: u32,
    /// Slot index this property occupies in a property state (0..=7).
    pub state_index: u32,
    /// Data word scanned by the property-controller presence checks;
    /// nonzero means the property carries live controller data.
    pub data_value: i32,
    /// Whether a property controller chain is attached.
    pub has_property_controller: bool,
    /// Key reported for this property in viewer string lists.
    pub viewer_key: u32,
    /// Payload compared by the recursive equality test.
    pub equality_value: i32,
}

impl SceneProperty {
    /// Creates a property of the given type with an empty payload.
    pub fn new(property_type: u32) -> Self {
        Self {
            property_type,
            state_index: property_type,
            data_value: 0,
            has_property_controller: false,
            viewer_key: 0,
            equality_value: 0,
        }
    }
}

/// A time controller in an object's controller chain.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneController {
    /// Whether this controller drives the object's transform.
    pub is_transform_controller: bool,
    /// Result of this controller's chain test used by the
    /// any-controller predicate.
    pub chain_test_result: bool,
    /// Next controller in the chain.
    pub next: Option<SceneControllerId>,
    /// Number of times the controller has been updated.
    pub update_count: u32,
    /// Time of the most recent update.
    pub last_update_time: f32,
    /// Number of times the controller root entry point has run.
    pub root_update_count: u32,
}

impl SceneController {
    /// Creates an idle controller.
    pub fn new() -> Self {
        Self {
            is_transform_controller: false,
            chain_test_result: false,
            next: None,
            update_count: 0,
            last_update_time: 0.0,
            root_update_count: 0,
        }
    }
}

impl Default for SceneController {
    fn default() -> Self {
        Self::new()
    }
}

/// The six global default properties captured into a fresh property
/// state, in capture order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DefaultPropertySet {
    /// Default alpha property.
    pub alpha: Option<ScenePropertyId>,
    /// Default culling property.
    pub culling: Option<ScenePropertyId>,
    /// Default material property.
    pub material: Option<ScenePropertyId>,
    /// Default shading property.
    pub shading: Option<ScenePropertyId>,
    /// Default stencil property.
    pub stencil: Option<ScenePropertyId>,
    /// Default depth property.
    pub depth: Option<ScenePropertyId>,
}

/// A snapshot of the properties that apply to a subtree: eight slots
/// addressed by each property's state index.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropertyState {
    /// Property occupying each state slot.
    pub slots: [Option<ScenePropertyId>; 8],
}

impl PropertyState {
    /// Creates an empty property state.
    pub fn new() -> Self {
        Self { slots: [None; 8] }
    }

    /// Stores a property in the slot given by its state index. A null
    /// property, or an index above 7, leaves the state unchanged.
    pub fn set_slot(&mut self, graph: &SceneGraph, property: Option<ScenePropertyId>) {
        if let Some(property_id) = property {
            let index = graph.properties[property_id.0 as usize].state_index;
            if index <= 7 {
                self.slots[index as usize] = Some(property_id);
            }
        }
    }

    /// Captures the six global default properties into this state, in
    /// the order alpha, culling, material, shading, stencil, depth.
    pub fn capture_defaults(&mut self, graph: &SceneGraph, defaults: &DefaultPropertySet) {
        self.set_slot(graph, defaults.alpha);
        self.set_slot(graph, defaults.culling);
        self.set_slot(graph, defaults.material);
        self.set_slot(graph, defaults.shading);
        self.set_slot(graph, defaults.stencil);
        self.set_slot(graph, defaults.depth);
    }
}

/// Shared lock guarding property-state construction. Acquiring the
/// lock raises the hold count; when the count returns to zero the
/// lock owner is cleared.
#[derive(Clone, Copy, Debug, Default)]
pub struct PropertyStateLock {
    /// Whether the lock is currently held.
    pub held: bool,
    /// Number of outstanding holds.
    pub hold_count: u32,
}

impl PropertyStateLock {
    /// Acquires the lock.
    pub fn acquire(&mut self) {
        self.held = true;
        self.hold_count += 1;
    }

    /// Releases one hold; the owner is cleared when the count reaches
    /// zero.
    pub fn release(&mut self) {
        self.hold_count = self.hold_count.saturating_sub(1);
        if self.hold_count == 0 {
            self.held = false;
        }
    }
}

/// Bookkeeping shared by the cloning operations: which source objects
/// and properties already have a clone.
#[derive(Clone, Debug, Default)]
pub struct CloningProcess {
    /// Clone created for each source object.
    pub object_clones: HashMap<SceneObjectId, SceneObjectId>,
    /// Clone created for each source property.
    pub property_clones: HashMap<ScenePropertyId, ScenePropertyId>,
}

impl CloningProcess {
    /// Creates an empty cloning process.
    pub fn new() -> Self {
        Self::default()
    }

    /// Clone filter consulted while walking a property list: returns
    /// true when the property still needs its clone processed (it has
    /// no clone registered yet).
    pub fn property_needs_clone(&self, property: ScenePropertyId) -> bool {
        !self.property_clones.contains_key(&property)
    }
}

/// Receiver for the objects a culling pass visits.
pub trait CullingProcess {
    /// Called for each object that survives the cull test.
    fn process_object(&mut self, graph: &SceneGraph, object: SceneObjectId);
}

/// Receiver for renderer operations driven by the scene graph.
pub trait SceneRenderer {
    /// Applies a property to the renderer's current property state.
    fn apply_property(&mut self, graph: &SceneGraph, property: ScenePropertyId);
    /// Purges one object's cached renderer data.
    fn purge_object(&mut self, graph: &SceneGraph, object: SceneObjectId);
}

/// Registry used by the streamable-registration walk. Registering a
/// token returns whether registration succeeded.
pub trait StreamRegistry {
    /// Registers one streamable token.
    fn register_streamable(&mut self, token: u32) -> bool;
}

/// Sink used by the binary save walk.
pub trait BinarySink {
    /// Writes one 32-bit value.
    fn write_u32(&mut self, value: u32);
    /// Writes one float value.
    fn write_f32(&mut self, value: f32);
    /// Writes the link id of an object (0 for a null object).
    fn save_link_id(&mut self, object: Option<SceneObjectId>);
}

/// A runtime visual object. Group nodes are objects with `is_node`
/// set; only nodes use the child array.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneObject {
    /// Whether this object is a group node.
    pub is_node: bool,
    /// Object name.
    pub name: String,
    /// Global fixed-string handle of the name.
    pub name_handle: u32,
    /// Parent node, if attached.
    pub parent: Option<SceneObjectId>,
    /// Temporary parent used by eventual-parent updates.
    pub eventual_parent: Option<SceneObjectId>,
    /// Attached collision object.
    pub collision_object: Option<SceneObjectId>,
    /// World-space bound, when one has been installed.
    pub world_bound: Option<NiBound>,
    /// Local-space bound supplied by the object's geometry.
    pub local_bound: Option<NiBound>,
    /// Object flag word.
    pub flags: u32,
    /// Local transform.
    pub local: NiTransform,
    /// World transform.
    pub world: NiTransform,
    /// Ordered property list.
    pub properties: Vec<ScenePropertyId>,
    /// Extra-data streamable tokens, in registration order.
    pub extra_data: Vec<u32>,
    /// Head of the time-controller chain.
    pub controller_chain: Option<SceneControllerId>,
    /// Streamed controller token registered with the streamables.
    pub streamed_controller: Option<u32>,
    /// Child array (nodes only); empty slots are kept as `None`.
    pub children: Vec<Option<SceneObjectId>>,
    /// Property state built for this object by the last downward
    /// property pass.
    pub active_property_state: Option<PropertyState>,
    /// Number of times the collision object's root update ran.
    pub collision_update_calls: u32,
    /// Number of times a parent was notified of a bound change.
    pub bound_change_notifications: u32,
    /// Single-byte state field written by the byte setter.
    pub state_byte: u8,
}

impl SceneObject {
    /// Creates a visual object with the constructor defaults: parent,
    /// collision object and controllers cleared, local and world
    /// transforms reset to identity, and the default flag word
    /// installed (the constructor clears flag bit 4 and sets the
    /// default bits 0x8000e).
    pub fn new() -> Self {
        Self {
            is_node: false,
            name: String::new(),
            name_handle: EMPTY_NAME_HANDLE,
            parent: None,
            eventual_parent: None,
            collision_object: None,
            world_bound: None,
            local_bound: None,
            flags: DEFAULT_OBJECT_FLAGS,
            local: NiTransform::default(),
            world: NiTransform::default(),
            properties: Vec::new(),
            extra_data: Vec::new(),
            controller_chain: None,
            streamed_controller: None,
            children: Vec::new(),
            active_property_state: None,
            collision_update_calls: 0,
            bound_change_notifications: 0,
            state_byte: 0,
        }
    }

    /// Creates a group node with the constructor defaults.
    pub fn new_node() -> Self {
        let mut object = Self::new();
        object.is_node = true;
        object
    }

    /// Whether the selective-update flag (bit 1) is set.
    pub fn selective_update(&self) -> bool {
        (self.flags >> 1) & 1 != 0
    }

    /// Whether the selective-update-transforms flag (bit 2) is set.
    pub fn selective_update_transforms(&self) -> bool {
        (self.flags >> 2) & 1 != 0
    }

    /// Whether the selected flag (bit 1) is set.
    pub fn selected_flag(&self) -> bool {
        (self.flags >> 1) & 1 != 0
    }

    /// Whether the rigid flag (bit 4) is set.
    pub fn rigid_flag(&self) -> bool {
        (self.flags >> 4) & 1 != 0
    }

    /// Whether the transform flag (bit 2) is set.
    pub fn transform_flag(&self) -> bool {
        (self.flags >> 2) & 1 != 0
    }

    /// Whether bound flag 13 is set.
    pub fn bound_flag13(&self) -> bool {
        (self.flags >> 13) & 1 != 0
    }

    /// Whether bound flag 19 is set.
    pub fn bound_flag19(&self) -> bool {
        (self.flags >> 19) & 1 != 0
    }

    /// Sets or clears one flag bit.
    pub fn set_flag_bit(&mut self, value: bool, mask: u32) {
        if value {
            self.flags |= mask;
        } else {
            self.flags &= !mask;
        }
    }

    /// Reads a flag bit as a boolean.
    pub fn get_flag_bit(&self, mask: u32, position: u32) -> bool {
        ((self.flags & mask) >> position) != 0
    }

    /// The world bound, or the shared zero bound when none is
    /// installed.
    pub fn bound(&self) -> NiBound {
        self.world_bound.unwrap_or(ZERO_BOUND)
    }

    /// Installs a new world bound object, dropping the previous one,
    /// and sets or clears flag bit 0x80000 to match its presence.
    pub fn set_bound_object(&mut self, bound: Option<NiBound>) {
        self.world_bound = bound;
        if bound.is_some() {
            self.flags |= 0x0008_0000;
        } else {
            self.flags &= !0x0008_0000u32;
        }
    }

    /// Clears the parent field regardless of the argument (the
    /// argument is accepted and ignored, matching the original
    /// helper).
    pub fn clear_parent_field(&mut self, _ignored: i32) {
        self.parent = None;
    }

    /// Writes the single-byte state field and returns self.
    pub fn set_state_byte(&mut self, value: u8) -> &mut Self {
        self.state_byte = value;
        self
    }

    /// Returns true when this object's name handle equals the given
    /// handle; the empty handle never matches.
    pub fn name_handle_matches(&self, handle: u32) -> bool {
        if handle == EMPTY_NAME_HANDLE {
            return false;
        }
        self.name_handle == handle
    }

    /// Number of child slots in the child array, including empty
    /// slots.
    pub fn child_slot_count(&self) -> usize {
        self.children.len()
    }

    /// Number of non-empty child slots.
    pub fn child_count(&self) -> usize {
        self.children.iter().filter(|child| child.is_some()).count()
    }
}

impl Default for SceneObject {
    fn default() -> Self {
        Self::new()
    }
}

/// A sort-adjust node: a group node carrying near/far planes and the
/// coefficients of its sort adjustment, plus the list of geometry
/// that has not been sorted yet.
#[derive(Clone, Debug, PartialEq)]
pub struct SortAdjustNode {
    /// Base scene object (a group node).
    pub base: SceneObject,
    /// Near plane distance; FLT_MAX after construction.
    pub near_plane: f32,
    /// Far plane distance; FLT_MAX after construction.
    pub far_plane: f32,
    /// First adjustment coefficient.
    pub coefficient_a: f32,
    /// Second adjustment coefficient.
    pub coefficient_b: f32,
    /// Third adjustment coefficient.
    pub coefficient_c: f32,
    /// Fourth adjustment coefficient.
    pub coefficient_d: f32,
    /// First integer parameter.
    pub value_e: i32,
    /// Second integer parameter.
    pub value_f: i32,
    /// Third integer parameter; zeroed by the constructor.
    pub value_g: i32,
    /// Geometry waiting to be sorted.
    pub unsorted_geometry: Vec<SceneObjectId>,
}

impl SortAdjustNode {
    /// Creates a sort-adjust node with no children: near and far
    /// planes are FLT_MAX, the base flag bits 0x2c000 are cleared,
    /// and every coefficient and integer parameter is zero.
    pub fn new() -> Self {
        let mut base = SceneObject::new_node();
        base.flags &= !0x0002_c000;
        Self {
            base,
            near_plane: f32::MAX,
            far_plane: f32::MAX,
            coefficient_a: 0.0,
            coefficient_b: 0.0,
            coefficient_c: 0.0,
            coefficient_d: 0.0,
            value_e: 0,
            value_f: 0,
            value_g: 0,
            unsorted_geometry: Vec::new(),
        }
    }
}

impl Default for SortAdjustNode {
    fn default() -> Self {
        Self::new()
    }
}

/// Holder that forwards a scene-object update to the object it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeldSceneObject {
    /// The held object, if any.
    pub object: Option<SceneObjectId>,
}

/// The shared global token whose address the global getter returns.
pub struct SharedSceneGlobal {
    /// Opaque payload.
    pub value: u32,
}

static SHARED_SCENE_GLOBAL: SharedSceneGlobal = SharedSceneGlobal { value: 0 };

/// Returns the shared global token.
pub fn shared_scene_global() -> &'static SharedSceneGlobal {
    &SHARED_SCENE_GLOBAL
}

/// Returns the class name string of the group node class.
pub fn node_class_name() -> &'static str {
    "NiNode"
}

/// Returns the class name string of the visual object class.
pub fn visual_object_class_name() -> &'static str {
    "NiAVObject"
}

/// Empty three-argument hook; the body is intentionally empty.
pub fn empty_three_argument_hook(_first: i32, _second: i32, _third: i32) {}

/// Empty twin of [`empty_three_argument_hook`].
pub fn empty_three_argument_hook_twin(_first: i32, _second: i32, _third: i32) {}

/// Updates a bound by a transform: the center is the translation plus
/// the rotated center scaled after rotation, and the radius is
/// scaled.
pub fn bound_updated_by_transform(bound: &NiBound, transform: &NiTransform) -> NiBound {
    NiBound {
        center: transform.translation + (transform.rotation * bound.center) * transform.scale,
        radius: bound.radius * transform.scale,
    }
}

/// Grows a bound so it also contains the other bound (sphere merge).
pub fn merge_bounds(bound: &mut NiBound, other: &NiBound) {
    let difference = other.center - bound.center;
    let distance = difference.length();
    if distance + other.radius <= bound.radius {
        return;
    }
    if distance + bound.radius <= other.radius {
        *bound = *other;
        return;
    }
    if distance == 0.0 {
        bound.radius = other.radius;
        return;
    }
    let new_radius = (distance + bound.radius + other.radius) * 0.5;
    let shift = (new_radius - bound.radius) / distance;
    bound.center += difference * shift;
    bound.radius = new_radius;
}

/// The scene-graph arena: all objects, properties and controllers.
#[derive(Clone, Debug, Default)]
pub struct SceneGraph {
    /// All scene objects, addressed by [`SceneObjectId`].
    pub objects: Vec<SceneObject>,
    /// All properties, addressed by [`ScenePropertyId`].
    pub properties: Vec<SceneProperty>,
    /// All controllers, addressed by [`SceneControllerId`].
    pub controllers: Vec<SceneController>,
    /// The six global default properties.
    pub default_properties: DefaultPropertySet,
}

impl SceneGraph {
    /// Creates an empty scene graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a visual object and returns its id.
    pub fn add_object(&mut self, object: SceneObject) -> SceneObjectId {
        let id = SceneObjectId(self.objects.len() as u32);
        self.objects.push(object);
        id
    }

    /// Adds a group node and returns its id.
    pub fn add_node(&mut self) -> SceneObjectId {
        self.add_object(SceneObject::new_node())
    }

    /// Adds a property and returns its id.
    pub fn add_property(&mut self, property: SceneProperty) -> ScenePropertyId {
        let id = ScenePropertyId(self.properties.len() as u32);
        self.properties.push(property);
        id
    }

    /// Adds a controller and returns its id.
    pub fn add_controller(&mut self, controller: SceneController) -> SceneControllerId {
        let id = SceneControllerId(self.controllers.len() as u32);
        self.controllers.push(controller);
        id
    }

    /// Borrows an object.
    pub fn object(&self, id: SceneObjectId) -> &SceneObject {
        &self.objects[id.0 as usize]
    }

    /// Mutably borrows an object.
    pub fn object_mut(&mut self, id: SceneObjectId) -> &mut SceneObject {
        &mut self.objects[id.0 as usize]
    }

    // -----------------------------------------------------------------
    // Visual object behaviour
    // -----------------------------------------------------------------

    /// Returns the first property whose type equals the requested
    /// type. Types of 7 or above never match.
    pub fn get_property(
        &self,
        object: SceneObjectId,
        property_type: u32,
    ) -> Option<ScenePropertyId> {
        if property_type >= 7 {
            return None;
        }
        for &property in &self.object(object).properties {
            if self.properties[property.0 as usize].property_type == property_type {
                return Some(property);
            }
        }
        None
    }

    /// Pushes the object's type-2 property to the renderer, when the
    /// object has one.
    pub fn push_property_to_renderer(
        &self,
        object: SceneObjectId,
        renderer: &mut dyn SceneRenderer,
    ) {
        if let Some(property) = self.get_property(object, 2) {
            renderer.apply_property(self, property);
        }
    }

    /// Sets the object's parent. When an old parent exists, the old
    /// parent first detaches the object through its detach entry
    /// point; the parent field is then overwritten either way.
    pub fn set_parent(&mut self, object: SceneObjectId, parent: Option<SceneObjectId>) {
        let old_parent = self.object(object).parent;
        if let Some(old_parent_id) = old_parent {
            self.detach_child(old_parent_id, object);
        }
        self.object_mut(object).parent = parent;
    }

    /// Directly writes the parent field without any detach work (the
    /// parent-node setter used by the child-array operations).
    pub fn set_parent_node_field(
        &mut self,
        object: SceneObjectId,
        parent: Option<SceneObjectId>,
    ) {
        self.object_mut(object).parent = parent;
    }

    /// オブジェクトの下降更新パスを実行した後、親ノード (`+0x18: m_pkParent`) が
    /// 存在すれば親の境界更新通知 (vtable[63]) を呼ぶ。
    /// 参照: `OpenFallout3-source/src/gamebryo2.2/corelibs/nimain/niavobject.cpp:89-96` (`FUN_00a59c90`)
    pub fn update(&mut self, object: SceneObjectId, data: &mut UpdateData) {
        self.update_downward_pass(object, data, 0);
        if let Some(parent) = self.object(object).parent {
            self.on_child_bound_changed(parent);
        }
    }

    /// Sets the eventual parent, updates the object against it, then
    /// clears the eventual parent again.
    pub fn update_with_parent(
        &mut self,
        object: SceneObjectId,
        eventual_parent: Option<SceneObjectId>,
        data: &mut UpdateData,
    ) {
        self.object_mut(object).eventual_parent = eventual_parent;
        self.update_downward_pass(object, data, 0);
        self.object_mut(object).eventual_parent = None;
    }

    /// Sets the eventual parent field, refreshes the scene object,
    /// then clears the field.
    pub fn set_eventual_parent(
        &mut self,
        object: SceneObjectId,
        eventual_parent: Option<SceneObjectId>,
    ) {
        self.object_mut(object).eventual_parent = eventual_parent;
        self.update_scene_object(object);
        self.object_mut(object).eventual_parent = None;
    }

    /// Recomputes the object's world transform (and world bound) from
    /// its local transform and its effective parent — the eventual
    /// parent when one is set, otherwise the parent.
    pub fn update_scene_object(&mut self, object: SceneObjectId) {
        let effective_parent = {
            let entry = self.object(object);
            entry.eventual_parent.or(entry.parent)
        };
        let local = self.object(object).local;
        let world = match effective_parent {
            Some(parent) => {
                let parent_world = self.object(parent).world;
                parent_world.compose(&local)
            }
            None => local,
        };
        let local_bound = self.object(object).local_bound;
        let entry = self.object_mut(object);
        entry.world = world;
        if let Some(local_bound) = local_bound {
            entry.world_bound = Some(bound_updated_by_transform(&local_bound, &world));
            entry.flags |= FLAG_HAS_WORLD_BOUND;
        }
    }

    /// Forwards a scene-object update to the held object. The
    /// forwarding is unconditional: a holder with no held object is
    /// a hard failure (a panic here), never a silent skip.
    pub fn update_held_scene_object(&mut self, held: &HeldSceneObject) {
        let object = held.object.unwrap();
        self.update_scene_object(object);
    }

    /// Culls the object: the culling process is invoked for the
    /// object only when its application-culled flag bit (bit 0) is
    /// clear. Nodes instead run their visible pass.
    pub fn cull(&mut self, object: SceneObjectId, culler: &mut dyn CullingProcess) {
        if self.object(object).flags & FLAG_APP_CULLED != 0 {
            return;
        }
        if self.object(object).is_node {
            self.on_visible(object, culler);
        } else {
            culler.process_object(self, object);
        }
    }

    /// Node visible pass: when the node's world bound exists and its
    /// radius is nonzero, every child is culled in order.
    pub fn on_visible(&mut self, node: SceneObjectId, culler: &mut dyn CullingProcess) {
        let bound = self.object(node).world_bound;
        if let Some(bound) = bound {
            if bound.radius != 0.0 {
                let children: Vec<Option<SceneObjectId>> = self.object(node).children.clone();
                for child in children.into_iter().flatten() {
                    self.cull(child, culler);
                }
            }
        }
    }

    /// Updates the object's time controllers: every controller in the
    /// chain is updated in order. The downward flag is accepted for
    /// signature parity with the original call.
    pub fn update_time_controllers(
        &mut self,
        object: SceneObjectId,
        data: &UpdateData,
        _downward: bool,
    ) {
        let mut current = self.object(object).controller_chain;
        while let Some(controller_id) = current {
            let controller = &mut self.controllers[controller_id.0 as usize];
            controller.update_count += 1;
            controller.last_update_time = data.time;
            current = controller.next;
        }
    }

    /// Wrapper that only updates the object's time controllers.
    pub fn update_controllers_only(&mut self, object: SceneObjectId, data: &UpdateData) {
        self.update_time_controllers(object, data, true);
    }

    /// Updates every child's controllers: the node's own time
    /// controllers run first, then each child receives the controller
    /// update entry point.
    pub fn update_child_controllers(&mut self, node: SceneObjectId, data: &UpdateData) {
        self.update_time_controllers(node, data, true);
        let children: Vec<Option<SceneObjectId>> = self.object(node).children.clone();
        for child in children.into_iter().flatten() {
            self.update_controllers(child, data);
        }
    }

    /// Controller update entry point: nodes recurse into their
    /// children; other objects update their own time controllers.
    pub fn update_controllers(&mut self, object: SceneObjectId, data: &UpdateData) {
        if self.object(object).is_node {
            self.update_child_controllers(object, data);
        } else {
            self.update_time_controllers(object, data, true);
        }
    }

    /// Whether any controller in the object's chain passes its chain
    /// test.
    pub fn any_controller_passes_chain_test(&self, object: SceneObjectId) -> bool {
        let mut current = self.object(object).controller_chain;
        while let Some(controller_id) = current {
            let controller = &self.controllers[controller_id.0 as usize];
            if controller.chain_test_result {
                return true;
            }
            current = controller.next;
        }
        false
    }

    /// Whether the controller chain contains a transform controller.
    pub fn has_transform_controller(&self, object: SceneObjectId) -> bool {
        let mut current = self.object(object).controller_chain;
        while let Some(controller_id) = current {
            let controller = &self.controllers[controller_id.0 as usize];
            if controller.is_transform_controller {
                return true;
            }
            current = controller.next;
        }
        false
    }

    /// Whether any property in the object's property list has a
    /// nonzero data word.
    pub fn has_property_with_nonzero_value(&self, object: SceneObjectId) -> bool {
        for &property in &self.object(object).properties {
            let entry = &self.properties[property.0 as usize];
            if entry.data_value != 0 {
                return true;
            }
        }
        false
    }

    /// Whether any property in the object's property list carries a
    /// property controller chain.
    pub fn has_property_controller(&self, object: SceneObjectId) -> bool {
        for &property in &self.object(object).properties {
            if self.properties[property.0 as usize].has_property_controller {
                return true;
            }
        }
        false
    }

    /// Recomputes flag bit 0x40000 from the property list: the bit is
    /// set when any property has a nonzero data word, and cleared
    /// otherwise.
    pub fn recompute_property_controller_flag(&mut self, object: SceneObjectId) {
        if self.has_property_with_nonzero_value(object) {
            self.object_mut(object).flags |= FLAG_HAS_PROPERTY_CONTROLLERS;
        } else {
            self.object_mut(object).flags &= !FLAG_HAS_PROPERTY_CONTROLLERS;
        }
    }

    /// Derives the object's selective-update flags in place and
    /// reports them through the output parameters: rigidity is the
    /// absence of a transform controller together with the transform
    /// override bit (bit 7) being clear; a false transforms input is
    /// raised when the object is not rigid; the selective result is
    /// raised by property controllers, a true transforms value, or an
    /// attached controller chain. The transforms input arrives by
    /// value: its recomputed form feeds the results below but is not
    /// written back to the caller. The results are written back to
    /// flag masks 2, 4 and 8, and mask 0x10 is always set.
    pub fn derive_selective_update_flags(
        &mut self,
        object: SceneObjectId,
        selective_update: &mut bool,
        selective_update_transforms: bool,
        rigid: &mut bool,
    ) {
        let has_transform = self.has_transform_controller(object);
        let has_property = self.has_property_controller(object);
        let has_chain = self.object(object).controller_chain.is_some();
        let override_set = self.object(object).get_flag_bit(0x80, 7);
        *rigid = !has_transform && !override_set;
        let mut transforms = selective_update_transforms;
        if !transforms {
            transforms = !*rigid;
        }
        if has_property || transforms || has_chain {
            *selective_update = true;
        } else {
            *selective_update = false;
        }
        let entry = self.object_mut(object);
        let selective = *selective_update;
        entry.set_flag_bit(selective, 2);
        entry.set_flag_bit(transforms, 4);
        entry.set_flag_bit(has_property, 8);
        entry.set_flag_bit(true, 0x10);
    }

    /// Selective-update dispatch: when flag bit 2 is set, the
    /// downward pass runs with the argument, followed by the world
    /// bound update.
    pub fn dispatch_when_selective(
        &mut self,
        object: SceneObjectId,
        data: &mut UpdateData,
    ) {
        let flags = self.object(object).flags;
        if ((flags >> 2) as u8) & 1 != 0 {
            self.update_downward_pass(object, data, 0);
            self.update_world_bound(object);
        }
    }

    /// Downward update entry point for one object. Nodes run the node
    /// pass; other objects update their time controllers when the
    /// update data is enabled, then their world data, then their
    /// world bound.
    pub fn update_downward_pass(
        &mut self,
        object: SceneObjectId,
        data: &mut UpdateData,
        flags: u32,
    ) {
        if self.object(object).is_node {
            self.node_update_downward_pass(object, data, flags);
        } else {
            if data.update_enabled {
                self.update_time_controllers(object, data, true);
            }
            self.update_world_data(object, data);
            self.update_world_bound(object);
        }
    }

    /// Downward update that honours the selective-update flags: the
    /// update data's enabled flag is temporarily replaced by this
    /// object's selective-update-transforms flag (bit 2) while its
    /// time controllers run, then restored; when the selective flag
    /// (bit 1) is set and this is not a render pass, the downward
    /// pass and the world bound update run.
    pub fn update_downward_pass_if_selective(
        &mut self,
        object: SceneObjectId,
        data: &mut UpdateData,
    ) {
        let saved_enabled = data.update_enabled;
        data.update_enabled = self.object(object).selective_update_transforms();
        self.update_time_controllers(object, data, true);
        data.update_enabled = saved_enabled;
        if self.object(object).selective_update() && !data.render {
            self.update_downward_pass(object, data, 0);
            self.update_world_bound(object);
        }
    }

    /// Recomputes the world transform from the local transform and
    /// the effective parent's world transform, and refreshes the
    /// world bound from the local bound.
    pub fn update_world_data(&mut self, object: SceneObjectId, _data: &UpdateData) {
        self.update_scene_object(object);
    }

    /// Ensures a world bound exists, creating a zero bound (and
    /// raising flag bit 0x80000) when missing.
    pub fn ensure_world_bound(&mut self, object: SceneObjectId) {
        let entry = self.object_mut(object);
        if entry.world_bound.is_none() {
            entry.world_bound = Some(ZERO_BOUND);
            entry.flags |= FLAG_HAS_WORLD_BOUND;
        }
    }

    /// Updates the world bound: nodes recompute theirs from their
    /// children; other objects refresh theirs from the local bound
    /// through the world transform.
    pub fn update_world_bound(&mut self, object: SceneObjectId) {
        if self.object(object).is_node {
            self.update_world_bound_from_children(object);
        } else {
            let local_bound = self.object(object).local_bound;
            if let Some(local_bound) = local_bound {
                let world = self.object(object).world;
                let updated = bound_updated_by_transform(&local_bound, &world);
                self.object_mut(object).set_bound_object(Some(updated));
            }
        }
    }

    /// Runs the object's own world bound update, then notifies the
    /// parent (when one exists) that a child's bound changed.
    pub fn update_world_bound_and_notify_parent(&mut self, object: SceneObjectId) {
        self.update_world_bound(object);
        if let Some(parent) = self.object(object).parent {
            self.on_child_bound_changed(parent);
        }
    }

    /// Parent-side handler for a child's bound change: the parent's
    /// notification count rises and its world bound is recomputed
    /// from its children.
    pub fn on_child_bound_changed(&mut self, parent: SceneObjectId) {
        self.object_mut(parent).bound_change_notifications += 1;
        if self.object(parent).is_node {
            self.update_world_bound_from_children(parent);
        }
    }

    // -----------------------------------------------------------------
    // Property states
    // -----------------------------------------------------------------

    /// Builds a property state for one object from a source state.
    /// When the object has no properties, the source state is used
    /// unchanged and `None` is returned. Otherwise the result starts
    /// as a fresh default-filled state (when `allocate` is set) or as
    /// a copy of the source, and every own property whose state index
    /// is at most 7 is overlaid by index. The shared property-state
    /// lock is held while the overlay runs.
    pub fn build_property_state(
        &mut self,
        object: SceneObjectId,
        source: Option<&PropertyState>,
        allocate: bool,
        lock: &mut PropertyStateLock,
    ) -> Option<PropertyState> {
        let properties = self.object(object).properties.clone();
        if properties.is_empty() {
            return None;
        }
        lock.acquire();
        let mut result = if allocate {
            let mut fresh = PropertyState::new();
            let defaults = self.default_properties;
            fresh.capture_defaults(self, &defaults);
            fresh
        } else {
            source.cloned().unwrap_or_default()
        };
        for property in properties {
            let index = self.properties[property.0 as usize].state_index;
            if index <= 7 {
                result.slots[index as usize] = Some(property);
            }
        }
        lock.release();
        Some(result)
    }

    /// Entry point that builds the full property state for an
    /// object: the property-controller flag (bit 0x40000) is first
    /// recomputed from the property list; the parent state is then
    /// obtained by recursing to the parent, or by capturing the
    /// global defaults when there is no parent; finally this object's
    /// state is built over the parent state.
    pub fn build_property_state_entry(
        &mut self,
        object: SceneObjectId,
        lock: &mut PropertyStateLock,
    ) -> PropertyState {
        self.recompute_property_controller_flag(object);
        let parent = self.object(object).parent;
        let parent_state = match parent {
            Some(parent_id) => self.build_property_state_entry(parent_id, lock),
            None => {
                let mut fresh = PropertyState::new();
                let defaults = self.default_properties;
                fresh.capture_defaults(self, &defaults);
                fresh
            }
        };
        match self.build_property_state(object, Some(&parent_state), false, lock) {
            Some(state) => state,
            None => parent_state,
        }
    }

    /// Attaches a property state to the object: the shared lock is
    /// acquired, the state is built through the parent chain, the
    /// downward property pass runs with it, the temporary state is
    /// released, and the lock hold count is decremented (clearing
    /// the lock when it reaches zero).
    pub fn attach_property_state(&mut self, object: SceneObjectId, lock: &mut PropertyStateLock) {
        lock.acquire();
        let state = self.build_property_state_entry(object, lock);
        self.update_properties_downward_pass(object, &state, lock);
        drop(state);
        lock.release();
    }

    /// Downward property pass: nodes first run the base behaviour
    /// (building and storing their own state), then build a local
    /// state over the incoming one and push it to every child; the
    /// local state is discarded afterwards when it differs from the
    /// incoming state. Other objects only run the base behaviour.
    pub fn update_properties_downward_pass(
        &mut self,
        object: SceneObjectId,
        state: &PropertyState,
        lock: &mut PropertyStateLock,
    ) {
        if let Some(built) = self.build_property_state(object, Some(state), true, lock) {
            self.object_mut(object).active_property_state = Some(built);
        }
        if self.object(object).is_node {
            let local = self.build_property_state(object, Some(state), true, lock);
            let effective: &PropertyState = match &local {
                Some(local_state) => local_state,
                None => state,
            };
            let children: Vec<Option<SceneObjectId>> = self.object(object).children.clone();
            for child in children.into_iter().flatten() {
                self.update_properties_downward_pass(child, effective, lock);
            }
            drop(local);
        }
    }

    // -----------------------------------------------------------------
    // Cloning
    // -----------------------------------------------------------------

    /// Processes the clone of one property: when the clone filter
    /// reports the property still needs a clone, a copy is created
    /// and registered in the cloning process.
    pub fn process_property_clone(
        &mut self,
        property: ScenePropertyId,
        cloning: &mut CloningProcess,
    ) {
        if cloning.property_needs_clone(property) {
            let copy = self.properties[property.0 as usize].clone();
            let clone_id = self.add_property(copy);
            cloning.property_clones.insert(property, clone_id);
        }
    }

    /// Walks a property list applying the clone filter: every
    /// property the filter rejects (one that already has a clone) is
    /// skipped; the rest are clone-processed.
    pub fn process_property_list_clone(
        &mut self,
        properties: &[ScenePropertyId],
        cloning: &mut CloningProcess,
    ) {
        for &property in properties {
            if !cloning.property_needs_clone(property) {
                continue;
            }
            self.process_property_clone(property, cloning);
        }
    }

    /// Processes the clone of an object: the base registration runs
    /// first (a clone shell is created and recorded), then the
    /// property list is clone-processed when non-empty, then the
    /// collision object is clone-processed when present. Nodes also
    /// clone-process every child after looking their own clone up in
    /// the clone map.
    pub fn process_clone(&mut self, object: SceneObjectId, cloning: &mut CloningProcess) {
        if !cloning.object_clones.contains_key(&object) {
            let shell = {
                let source = self.object(object);
                let mut shell = SceneObject::new();
                shell.is_node = source.is_node;
                shell.name = source.name.clone();
                shell.name_handle = source.name_handle;
                shell.flags = source.flags;
                shell.local = source.local;
                shell
            };
            let clone_id = self.add_object(shell);
            cloning.object_clones.insert(object, clone_id);
        }
        let properties = self.object(object).properties.clone();
        if !properties.is_empty() {
            self.process_property_list_clone(&properties, cloning);
        }
        if let Some(collision) = self.object(object).collision_object {
            self.process_clone(collision, cloning);
        }
        if self.object(object).is_node {
            let _own_clone = cloning.object_clones.get(&object).copied();
            let children: Vec<Option<SceneObjectId>> = self.object(object).children.clone();
            for child in children.into_iter().flatten() {
                self.process_clone(child, cloning);
            }
        }
    }

    /// Copies the base member data of an object into a target object:
    /// name, name handle, flags and the local transform.
    pub fn copy_member_data_av(&mut self, source: SceneObjectId, target: SceneObjectId) {
        let (name, name_handle, flags, local) = {
            let entry = self.object(source);
            (
                entry.name.clone(),
                entry.name_handle,
                entry.flags,
                entry.local,
            )
        };
        let entry = self.object_mut(target);
        entry.name = name;
        entry.name_handle = name_handle;
        entry.flags = flags;
        entry.local = local;
    }

    /// Copies a node's member data into a target node: the base copy
    /// runs first, then every child is cloned and installed in the
    /// target at the same index.
    pub fn copy_member_data(
        &mut self,
        source: SceneObjectId,
        target: SceneObjectId,
        cloning: &mut CloningProcess,
    ) {
        self.copy_member_data_av(source, target);
        let children: Vec<Option<SceneObjectId>> = self.object(source).children.clone();
        for (index, child) in children.iter().enumerate() {
            if let Some(child_id) = child {
                let clone = self.make_clone(*child_id, cloning);
                let _displaced = self.set_child_at(target, index, Some(clone));
            }
        }
    }

    /// Creates a clone of an object: a fresh object of the same kind
    /// is allocated and the member data is copied into it.
    pub fn make_clone(
        &mut self,
        object: SceneObjectId,
        cloning: &mut CloningProcess,
    ) -> SceneObjectId {
        let is_node = self.object(object).is_node;
        let mut fresh = SceneObject::new();
        fresh.is_node = is_node;
        let clone = self.add_object(fresh);
        if is_node {
            self.copy_member_data(object, clone, cloning);
        } else {
            self.copy_member_data_av(object, clone);
        }
        clone
    }

    // -----------------------------------------------------------------
    // Lookup and equality
    // -----------------------------------------------------------------

    /// Finds an object by name handle: the object itself is tested
    /// first; nodes then search their children depth-first and return
    /// the first match.
    pub fn get_object_by_name(
        &self,
        object: SceneObjectId,
        name_handle: u32,
    ) -> Option<SceneObjectId> {
        if self.object(object).name_handle_matches(name_handle) {
            return Some(object);
        }
        if self.object(object).is_node {
            for child in self.object(object).children.iter().flatten() {
                if let Some(found) = self.get_object_by_name(*child, name_handle) {
                    return Some(found);
                }
            }
        }
        None
    }

    /// Recursive equality test. The base test requires the name and
    /// extra-data lists to match, flag bit 0 to agree, the local
    /// transforms to be component-identical, the property lists to be
    /// pairwise equal, and the collision objects to be equal (or both
    /// absent). Nodes additionally require equal child counts and
    /// pairwise-equal children with matching empty slots.
    pub fn is_equal(&self, first: SceneObjectId, second: SceneObjectId) -> bool {
        let a = self.object(first);
        let b = self.object(second);
        if a.name != b.name || a.name_handle != b.name_handle || a.extra_data != b.extra_data {
            return false;
        }
        if (a.flags ^ b.flags) & 1 != 0 {
            return false;
        }
        if a.local.rotation != b.local.rotation
            || a.local.translation != b.local.translation
            || a.local.scale != b.local.scale
        {
            return false;
        }
        if a.properties.len() != b.properties.len() {
            return false;
        }
        for (&pa, &pb) in a.properties.iter().zip(b.properties.iter()) {
            let property_a = &self.properties[pa.0 as usize];
            let property_b = &self.properties[pb.0 as usize];
            if property_a.property_type != property_b.property_type
                || property_a.equality_value != property_b.equality_value
            {
                return false;
            }
        }
        match (a.collision_object, b.collision_object) {
            (Some(ca), Some(cb)) => {
                if !self.is_equal(ca, cb) {
                    return false;
                }
            }
            (None, None) => {}
            _ => return false,
        }
        if a.is_node || b.is_node {
            if a.children.len() != b.children.len() {
                return false;
            }
            for (child_a, child_b) in a.children.iter().zip(b.children.iter()) {
                match (child_a, child_b) {
                    (Some(x), Some(y)) => {
                        if !self.is_equal(*x, *y) {
                            return false;
                        }
                    }
                    (None, None) => {}
                    _ => return false,
                }
            }
        }
        true
    }

    // -----------------------------------------------------------------
    // Streamables and binary save
    // -----------------------------------------------------------------

    /// Registers the object's streamables: the object's own
    /// registration gates the walk (failure returns false at once);
    /// then every extra-data token and the streamed controller are
    /// registered. Nodes register the base streamables first (a
    /// failure propagates), then every child's streamables.
    pub fn register_streamables(
        &mut self,
        object: SceneObjectId,
        registry: &mut dyn StreamRegistry,
    ) -> bool {
        if !registry.register_streamable(object.0) {
            return false;
        }
        let extra_data = self.object(object).extra_data.clone();
        for token in extra_data {
            registry.register_streamable(token);
        }
        if let Some(controller) = self.object(object).streamed_controller {
            registry.register_streamable(controller);
        }
        if self.object(object).is_node {
            let children: Vec<Option<SceneObjectId>> = self.object(object).children.clone();
            for child in children.into_iter().flatten() {
                self.register_streamables(child, registry);
            }
        }
        true
    }

    /// Saves the object in binary stream form: the base link data
    /// (name link token, extra-data links, controller link), the flag
    /// word, the local translation, the local rotation matrix, the
    /// local scale, then the property link ids in reverse list order,
    /// and finally the collision object link id. Nodes additionally
    /// write their child count, each child's link id in order, and a
    /// terminating zero count.
    pub fn save_binary(&self, object: SceneObjectId, sink: &mut dyn BinarySink) {
        let entry = self.object(object);
        sink.save_link_id(Some(object));
        sink.write_u32(entry.extra_data.len() as u32);
        for &token in &entry.extra_data {
            sink.write_u32(token);
        }
        match entry.streamed_controller {
            Some(controller) => sink.write_u32(controller),
            None => sink.write_u32(u32::MAX),
        }
        sink.write_u32(entry.flags);
        sink.write_f32(entry.local.translation.x);
        sink.write_f32(entry.local.translation.y);
        sink.write_f32(entry.local.translation.z);
        let rotation = entry.local.rotation;
        let columns = [rotation.x_axis, rotation.y_axis, rotation.z_axis];
        for row in 0..3 {
            for column in &columns {
                sink.write_f32([column.x, column.y, column.z][row]);
            }
        }
        sink.write_f32(entry.local.scale);
        sink.write_u32(entry.properties.len() as u32);
        for &property in entry.properties.iter().rev() {
            sink.write_u32(property.0);
        }
        sink.save_link_id(entry.collision_object);
        if entry.is_node {
            sink.write_u32(entry.children.len() as u32);
            for child in &entry.children {
                sink.save_link_id(*child);
            }
            sink.write_u32(0);
        }
    }

    // -----------------------------------------------------------------
    // Viewer strings
    // -----------------------------------------------------------------

    /// Builds the viewer string list for an object, in the original
    /// order: base entries, the class name, the application-culled
    /// flag, the conditional flag-11 entry, the local translation,
    /// rotation and scale, the world translation, rotation and scale,
    /// the collision object entry, the selective flag entries (bits
    /// 1, 2, 4, 3), one entry per property, the collision entry when
    /// a collision object is present, and the conditional flag-10
    /// and flag-13 entries. Nodes append their class name and the
    /// visual flag (world bound present with nonzero radius).
    pub fn viewer_strings(&self, object: SceneObjectId) -> Vec<String> {
        let entry = self.object(object);
        let mut strings = Vec::new();
        strings.push(format!("m_kName = {}", entry.name));
        strings.push(visual_object_class_name().to_string());
        strings.push(format!(
            "m_bAppCulled = {}",
            entry.flags & 1 != 0
        ));
        if (entry.flags >> 11) & 1 != 0 {
            strings.push("m_bFlag11 = true".to_string());
        }
        strings.push(format!(
            "m_kLocalTranslate = ({}, {}, {})",
            entry.local.translation.x, entry.local.translation.y, entry.local.translation.z
        ));
        strings.push(format!(
            "m_kLocalRotate = ({}, {}, {}; {}, {}, {}; {}, {}, {})",
            entry.local.rotation.x_axis.x,
            entry.local.rotation.x_axis.y,
            entry.local.rotation.x_axis.z,
            entry.local.rotation.y_axis.x,
            entry.local.rotation.y_axis.y,
            entry.local.rotation.y_axis.z,
            entry.local.rotation.z_axis.x,
            entry.local.rotation.z_axis.y,
            entry.local.rotation.z_axis.z
        ));
        strings.push(format!("m_kLocalScale = {}", entry.local.scale));
        strings.push(format!(
            "m_kWorldTranslate = ({}, {}, {})",
            entry.world.translation.x, entry.world.translation.y, entry.world.translation.z
        ));
        strings.push(format!(
            "m_kWorldRotate = ({}, {}, {}; {}, {}, {}; {}, {}, {})",
            entry.world.rotation.x_axis.x,
            entry.world.rotation.x_axis.y,
            entry.world.rotation.x_axis.z,
            entry.world.rotation.y_axis.x,
            entry.world.rotation.y_axis.y,
            entry.world.rotation.y_axis.z,
            entry.world.rotation.z_axis.x,
            entry.world.rotation.z_axis.y,
            entry.world.rotation.z_axis.z
        ));
        strings.push(format!("m_kWorldScale = {}", entry.world.scale));
        strings.push(format!(
            "m_spCollisionObject = {}",
            entry.collision_object.is_some()
        ));
        strings.push(format!(
            "m_bSelectiveUpdate = {}",
            (entry.flags >> 1) & 1 != 0
        ));
        strings.push(format!(
            "m_bSelectiveUpdateTransforms = {}",
            (entry.flags >> 2) & 1 != 0
        ));
        strings.push(format!(
            "m_bSelectiveUpdateRigid = {}",
            (entry.flags >> 4) & 1 != 0
        ));
        strings.push(format!(
            "m_bSelectiveUpdatePropertyControllers = {}",
            (entry.flags >> 3) & 1 != 0
        ));
        for &property in &entry.properties {
            let property_entry = &self.properties[property.0 as usize];
            strings.push(format!(
                "Property {} = {}",
                property_entry.viewer_key, property_entry.property_type
            ));
        }
        if entry.collision_object.is_some() {
            strings.push("m_spCollisionObject present".to_string());
        }
        if (entry.flags >> 10) & 1 != 0 {
            strings.push("m_bFlag10 = true".to_string());
        }
        if (entry.flags >> 13) & 1 != 0 {
            strings.push("m_bFlag13 = true".to_string());
        }
        if entry.is_node {
            strings.push(node_class_name().to_string());
            let visual = matches!(entry.world_bound, Some(bound) if bound.radius != 0.0);
            strings.push(format!("m_bVisual = {}", visual));
        }
        strings
    }

    // -----------------------------------------------------------------
    // Node update passes
    // -----------------------------------------------------------------

    /// First bound phase shared by the node update passes: zeroes
    /// the world bound radius, then walks children until the first
    /// one with a nonzero world bound radius; that child's bound is
    /// copied into this node's world bound and the walk stops.
    /// Returns the index the second phase should resume from. When
    /// bound flag 13 is set, the world bound is only ensured.
    fn bound_phase_one(
        &mut self,
        node: SceneObjectId,
        resume: &mut usize,
        count: usize,
        zero_radius: bool,
        mut visit: impl FnMut(&mut SceneGraph, SceneObjectId),
    ) {
        if !self.object(node).bound_flag19() {
            return;
        }
        if self.object(node).bound_flag13() {
            self.ensure_world_bound(node);
            return;
        }
        if zero_radius && self.object(node).world_bound.is_some() {
            self.object_mut(node).world_bound.as_mut().unwrap().radius = 0.0;
        }
        while *resume < count {
            let child = self.object(node).children[*resume];
            if let Some(child_id) = child {
                visit(self, child_id);
                let child_bound = self.object(child_id).world_bound;
                if let Some(child_bound) = child_bound {
                    if child_bound.radius != 0.0 {
                        self.ensure_world_bound(node);
                        let bound = self.object(child_id).bound();
                        self.object_mut(node).world_bound =
                            Some(NiBound { center: bound.center, radius: bound.radius });
                        *resume += 1;
                        break;
                    }
                }
            }
            *resume += 1;
        }
    }

    /// Second bound phase shared by the node update passes: walks
    /// the remaining children and merges every nonzero child world
    /// bound into this node's world bound, gated on bound flags 13
    /// (clear) and 19 (set).
    fn bound_phase_two(
        &mut self,
        node: SceneObjectId,
        resume: &mut usize,
        count: usize,
        mut visit: impl FnMut(&mut SceneGraph, SceneObjectId),
    ) {
        while *resume < count {
            let child = self.object(node).children[*resume];
            if let Some(child_id) = child {
                visit(self, child_id);
                if !self.object(node).bound_flag13() && self.object(node).bound_flag19() {
                    let child_bound = self.object(child_id).world_bound;
                    if let Some(child_bound) = child_bound {
                        if child_bound.radius != 0.0 {
                            self.ensure_world_bound(node);
                            let mut own = self.object(node).world_bound.unwrap();
                            merge_bounds(&mut own, &child_bound);
                            self.object_mut(node).world_bound = Some(own);
                        }
                    }
                }
            }
            *resume += 1;
        }
    }

    /// Node downward pass: time controllers run when the update data
    /// enables them, world data is updated, flag bit 0 propagates
    /// into the pass flags, and the children are updated with the
    /// two-phase world bound set/merge.
    pub fn node_update_downward_pass(
        &mut self,
        node: SceneObjectId,
        data: &mut UpdateData,
        mut flags: u32,
    ) {
        if data.update_controllers {
            self.update_time_controllers(node, data, true);
        }
        self.update_world_data(node, data);
        if self.object(node).flags as u8 & 1 != 0 {
            flags |= 1;
        }
        let count = self.object(node).children.len();
        let mut index = 0usize;
        self.bound_phase_one(node, &mut index, count, true, |graph, child| {
            graph.update_downward_pass(child, data, flags);
        });
        self.bound_phase_two(node, &mut index, count, |graph, child| {
            graph.update_downward_pass(child, data, flags);
        });
    }

    /// Node selected downward pass: the update data's controller
    /// flag is temporarily replaced by this node's flag bit 3 while
    /// its own time controllers run, then restored; world data is
    /// updated only when the transform flag is set and the pass is
    /// not forced; only selected children are recursed into (rigid
    /// children through the rigid pass), with the world bound
    /// set/merge phases gated on the same update-bounds condition.
    pub fn node_update_selected_downward_pass(
        &mut self,
        node: SceneObjectId,
        data: &mut UpdateData,
        mut flags: u32,
    ) {
        let saved_controllers = data.update_controllers;
        data.update_controllers = (self.object(node).flags >> 3) & 1 != 0;
        self.update_time_controllers(node, data, true);
        data.update_controllers = saved_controllers;
        let update_bounds = !data.force_update;
        if self.object(node).transform_flag() && update_bounds {
            self.update_world_data(node, data);
        }
        if self.object(node).flags as u8 & 1 != 0 {
            flags |= 1;
        }
        let count = self.object(node).children.len();
        let mut index = 0usize;
        if self.object(node).bound_flag19() && !self.object(node).bound_flag13() {
            if update_bounds && self.object(node).world_bound.is_some() {
                self.object_mut(node).world_bound.as_mut().unwrap().radius = 0.0;
            }
            while index < count {
                let child = self.object(node).children[index];
                if let Some(child_id) = child {
                    if self.object(child_id).selected_flag() {
                        if self.object(child_id).rigid_flag() {
                            self.update_rigid_downward_pass(child_id, data, flags);
                        } else if self.object(child_id).is_node {
                            self.node_update_selected_downward_pass(child_id, data, flags);
                        } else {
                            self.update_selected_downward_pass_leaf(child_id, data, flags);
                        }
                    }
                    let child_bound = self.object(child_id).world_bound;
                    if let Some(child_bound) = child_bound {
                        if child_bound.radius != 0.0 && update_bounds {
                            self.ensure_world_bound(node);
                            let bound = self.object(child_id).bound();
                            self.object_mut(node).world_bound =
                                Some(NiBound { center: bound.center, radius: bound.radius });
                            index += 1;
                            break;
                        }
                    }
                }
                index += 1;
            }
        } else if self.object(node).bound_flag19() {
            self.ensure_world_bound(node);
        }
        while index < count {
            let child = self.object(node).children[index];
            if let Some(child_id) = child {
                if self.object(child_id).selected_flag() {
                    if self.object(child_id).rigid_flag() {
                        self.update_rigid_downward_pass(child_id, data, flags);
                    } else if self.object(child_id).is_node {
                        self.node_update_selected_downward_pass(child_id, data, flags);
                    } else {
                        self.update_selected_downward_pass_leaf(child_id, data, flags);
                    }
                }
                if !self.object(node).bound_flag13() && self.object(node).bound_flag19() {
                    let child_bound = self.object(child_id).world_bound;
                    if let Some(child_bound) = child_bound {
                        if child_bound.radius != 0.0 {
                            self.ensure_world_bound(node);
                            let mut own = self.object(node).world_bound.unwrap();
                            merge_bounds(&mut own, &child_bound);
                            self.object_mut(node).world_bound = Some(own);
                        }
                    }
                }
            }
            index += 1;
        }
    }

    /// Selected downward pass for a non-node object: its time
    /// controllers run with the controller flag taken from its own
    /// flag bit 3, and its world data updates when its transform
    /// flag is set and the pass is not forced.
    pub fn update_selected_downward_pass_leaf(
        &mut self,
        object: SceneObjectId,
        data: &mut UpdateData,
        _flags: u32,
    ) {
        let saved_controllers = data.update_controllers;
        data.update_controllers = (self.object(object).flags >> 3) & 1 != 0;
        self.update_time_controllers(object, data, true);
        data.update_controllers = saved_controllers;
        if self.object(object).transform_flag() && !data.force_update {
            self.update_world_data(object, data);
        }
    }

    /// Rigid downward pass: the update data's controller flag is
    /// temporarily replaced by the object's flag bit 3 while its time
    /// controllers run, then restored; world data updates only when
    /// flag bit 2 is set; flag bit 0 propagates into the pass flags;
    /// a node then recurses only into children whose flag bit 1 is
    /// set.
    pub fn update_rigid_downward_pass(
        &mut self,
        object: SceneObjectId,
        data: &mut UpdateData,
        mut flags: u32,
    ) {
        let node_flags = self.object(object).flags;
        let saved_controllers = data.update_controllers;
        data.update_controllers = ((node_flags >> 3) & 1) != 0;
        self.update_time_controllers(object, data, true);
        data.update_controllers = saved_controllers;
        let current_flags = self.object(object).flags;
        if ((current_flags >> 2) & 1) != 0 {
            self.update_world_data(object, data);
        }
        if self.object(object).flags & 1 != 0 {
            flags |= 1;
        }
        if self.object(object).is_node {
            let count = self.object(object).children.len();
            for index in 0..count {
                if let Some(child_id) = self.object(object).children[index] {
                    let child_flags = self.object(child_id).flags;
                    if ((child_flags >> 1) & 1) != 0 {
                        self.update_rigid_downward_pass(child_id, data, flags);
                    }
                }
            }
        }
    }

    /// Transform-and-bounds update: world data is updated only when
    /// the transform flag is set, then the children are updated with
    /// the two-phase world bound set/merge.
    pub fn node_update_transform_and_bounds(
        &mut self,
        node: SceneObjectId,
        data: &mut UpdateData,
    ) {
        if self.object(node).transform_flag() {
            self.update_world_data(node, data);
        }
        let count = self.object(node).children.len();
        let mut index = 0usize;
        self.bound_phase_one(node, &mut index, count, true, |graph, child| {
            graph.update_transform_and_bounds(child, data);
        });
        self.bound_phase_two(node, &mut index, count, |graph, child| {
            graph.update_transform_and_bounds(child, data);
        });
    }

    /// Transform-and-bounds entry point for any object.
    pub fn update_transform_and_bounds(
        &mut self,
        object: SceneObjectId,
        data: &mut UpdateData,
    ) {
        if self.object(object).is_node {
            self.node_update_transform_and_bounds(object, data);
        } else {
            if self.object(object).transform_flag() {
                self.update_world_data(object, data);
            }
            self.update_world_bound(object);
        }
    }

    /// Recomputes a node's world bound from its children, gated on
    /// bound flag 19 set and flag 13 clear: the bound is set from
    /// the first child with a nonzero world bound radius, and every
    /// later nonzero child bound is merged in.
    pub fn update_world_bound_from_children(&mut self, node: SceneObjectId) {
        if self.object(node).bound_flag13() || !self.object(node).bound_flag19() {
            return;
        }
        let count = self.object(node).children.len();
        let mut index = 0usize;
        while index < count {
            let child = self.object(node).children[index];
            let mut advanced = false;
            if let Some(child_id) = child {
                let child_bound = self.object(child_id).world_bound;
                if let Some(child_bound) = child_bound {
                    if child_bound.radius != 0.0 {
                        self.ensure_world_bound(node);
                        let bound = self.object(child_id).bound();
                        self.object_mut(node).world_bound =
                            Some(NiBound { center: bound.center, radius: bound.radius });
                        index += 1;
                        while index < count {
                            let other = self.object(node).children[index];
                            if let Some(other_id) = other {
                                let other_bound = self.object(other_id).world_bound;
                                if let Some(other_bound) = other_bound {
                                    if other_bound.radius != 0.0 {
                                        let mut own =
                                            self.object(node).world_bound.unwrap();
                                        merge_bounds(&mut own, &other_bound);
                                        self.object_mut(node).world_bound = Some(own);
                                    }
                                }
                            }
                            index += 1;
                        }
                        advanced = true;
                    }
                }
            }
            if !advanced {
                index += 1;
            } else {
                break;
            }
        }
    }

    /// Computes a node's selective-update flags bottom-up: transform
    /// controllers come from the controller chain test, combined with
    /// the transform override bit (bit 7) when the incoming
    /// transforms flag is false; children are visited with the
    /// node's transforms value, aggregating their selective and
    /// rigid results; property controllers (a property with a nonzero
    /// data word, or an attached controller chain) force the
    /// selective result; the results are stored through the flag
    /// setters (masks 2, 4, 8, 0x10), and the rigid output is forced
    /// false when transform controllers exist.
    pub fn node_set_selective_update_flags(
        &mut self,
        node: SceneObjectId,
        selective_update: &mut bool,
        selective_update_transforms: &mut bool,
        rigid: &mut bool,
    ) {
        let transform_controllers = self.any_controller_passes_chain_test(node);
        if !*selective_update_transforms {
            let override_set = self.object(node).get_flag_bit(0x80, 7);
            *selective_update_transforms = transform_controllers || override_set;
        }
        *selective_update = *selective_update_transforms;
        *rigid = true;
        let children: Vec<Option<SceneObjectId>> = self.object(node).children.clone();
        for child in children.into_iter().flatten() {
            let mut child_selective = false;
            let mut child_rigid = true;
            let transforms_value = *selective_update_transforms;
            self.set_selective_update_flags(
                child,
                &mut child_selective,
                transforms_value,
                &mut child_rigid,
            );
            if child_selective {
                *selective_update = true;
            }
            if !child_rigid {
                *rigid = false;
            }
        }
        let property_controllers = self.has_property_with_nonzero_value(node);
        let has_chain = self.object(node).controller_chain.is_some();
        if property_controllers || has_chain {
            *selective_update = true;
        }
        let selective = *selective_update;
        let transforms = *selective_update_transforms;
        let rigid_value = *rigid;
        let entry = self.object_mut(node);
        entry.set_flag_bit(selective, 2);
        entry.set_flag_bit(transforms, 4);
        entry.set_flag_bit(property_controllers, 8);
        entry.set_flag_bit(rigid_value, 0x10);
        if transform_controllers {
            *rigid = false;
        }
    }

    /// Selective-update flag entry point for any object: nodes run
    /// the bottom-up node computation; other objects run the base
    /// derivation.
    pub fn set_selective_update_flags(
        &mut self,
        object: SceneObjectId,
        selective_update: &mut bool,
        selective_update_transforms: bool,
        rigid: &mut bool,
    ) {
        let mut transforms = selective_update_transforms;
        if self.object(object).is_node {
            self.node_set_selective_update_flags(
                object,
                selective_update,
                &mut transforms,
                rigid,
            );
        } else {
            self.derive_selective_update_flags(
                object,
                selective_update,
                transforms,
                rigid,
            );
        }
    }

    // -----------------------------------------------------------------
    // Transform application
    // -----------------------------------------------------------------

    /// Applies a rotation/translation pair to an object's local
    /// transform. With `on_left`, the pair composes on the left of
    /// the local transform (rotation multiplied in front, translation
    /// rotated and added); otherwise it composes on the right
    /// through the local rotation and scale.
    pub fn apply_transform(
        &mut self,
        object: SceneObjectId,
        matrix: &Mat3,
        translation: Vec3,
        on_left: bool,
    ) {
        let entry = self.object_mut(object);
        if on_left {
            let new_rotation = *matrix * entry.local.rotation;
            let new_translation = *matrix * entry.local.translation + translation;
            entry.local.rotation = new_rotation;
            entry.local.translation = new_translation;
        } else {
            let new_rotation = entry.local.rotation * *matrix;
            let new_translation =
                entry.local.translation + entry.local.rotation * (translation * entry.local.scale);
            entry.local.rotation = new_rotation;
            entry.local.translation = new_translation;
        }
    }

    /// Applies a transform to every child of a node. When `on_left`
    /// is set, the pair is first composed with this node's own local
    /// transform: the matrix becomes the local rotation transposed
    /// times (the pair matrix times the local rotation), and the
    /// translation becomes the pair-transformed local translation,
    /// offset by the pair translation minus the local translation,
    /// multiplied by the local rotation and divided by the local
    /// scale. Each child then receives the composed pair with
    /// `on_left` set; without `on_left`, children receive the pair
    /// unchanged (still with `on_left` set).
    pub fn apply_transform_to_children(
        &mut self,
        node: SceneObjectId,
        matrix: &Mat3,
        translation: Vec3,
        on_left: bool,
    ) {
        let (local_rotation, local_translation, local_scale) = {
            let entry = self.object(node);
            (
                entry.local.rotation,
                entry.local.translation,
                entry.local.scale,
            )
        };
        let children: Vec<Option<SceneObjectId>> = self.object(node).children.clone();
        if on_left {
            let composed_matrix =
                local_rotation.transpose() * (*matrix * local_rotation);
            let composed_translation = (local_rotation.transpose()
                * (*matrix * local_translation + translation - local_translation))
                / local_scale;
            for child in children.into_iter().flatten() {
                self.apply_transform(child, &composed_matrix, composed_translation, true);
            }
        } else {
            for child in children.into_iter().flatten() {
                self.apply_transform(child, matrix, translation, true);
            }
        }
    }

    // -----------------------------------------------------------------
    // Child array operations
    // -----------------------------------------------------------------

    /// Adds an element to a child array reusing the first empty
    /// slot, or appends it when no slot is free. A null element is
    /// rejected with `u32::MAX`; otherwise the used index is
    /// returned.
    pub fn child_array_add_first_available(
        array: &mut Vec<Option<SceneObjectId>>,
        element: Option<SceneObjectId>,
    ) -> u32 {
        if element.is_none() {
            return u32::MAX;
        }
        for (index, slot) in array.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = element;
                return index as u32;
            }
        }
        let index = array.len();
        array.push(element);
        index as u32
    }

    /// Inserts an element into a child array at the given index,
    /// shifting later entries up by one, and returns the index. A
    /// null element is rejected with `u32::MAX`. An index beyond
    /// the current size grows the array to hold the element at
    /// exactly that index, leaving empty slots in the gap.
    pub fn child_array_insert_at(
        array: &mut Vec<Option<SceneObjectId>>,
        index: usize,
        element: Option<SceneObjectId>,
    ) -> u32 {
        if element.is_none() {
            return u32::MAX;
        }
        if index < array.len() {
            array.insert(index, element);
        } else {
            while array.len() < index {
                array.push(None);
            }
            array.push(element);
        }
        index as u32
    }

    /// Attaches a child to a node: the child's parent is set to the
    /// node (with the full detach-from-old-parent behaviour), then
    /// the child is placed in the first available slot when
    /// `first_available` is set, or appended otherwise.
    pub fn attach_child(
        &mut self,
        node: SceneObjectId,
        child: Option<SceneObjectId>,
        first_available: bool,
    ) {
        if let Some(child_id) = child {
            self.set_parent(child_id, Some(node));
            if first_available {
                let mut children = std::mem::take(&mut self.object_mut(node).children);
                Self::child_array_add_first_available(&mut children, child);
                self.object_mut(node).children = children;
            } else {
                self.object_mut(node).children.push(child);
            }
        }
    }

    /// Attaches a child to a node at a specific index: the child's
    /// parent is set to the node, then the child is inserted at the
    /// index, shifting later children up.
    pub fn attach_child_at(
        &mut self,
        node: SceneObjectId,
        index: usize,
        child: Option<SceneObjectId>,
    ) {
        if let Some(child_id) = child {
            self.set_parent_node_field(child_id, Some(node));
            let mut children = std::mem::take(&mut self.object_mut(node).children);
            Self::child_array_insert_at(&mut children, index, child);
            self.object_mut(node).children = children;
        }
    }

    /// Inserts a child into a node and returns the displaced child,
    /// if any (the insert form used by the free-function wrapper:
    /// the child is appended and no child is displaced).
    pub fn insert_child(
        &mut self,
        node: SceneObjectId,
        child: SceneObjectId,
    ) -> Option<SceneObjectId> {
        self.attach_child(node, Some(child), false);
        None
    }

    /// Sets the child at an index, growing the array when the index
    /// is beyond its size, and returns the displaced child. The new
    /// child's parent field is written directly; a displaced child's
    /// parent field is cleared directly.
    pub fn set_child_at(
        &mut self,
        node: SceneObjectId,
        index: usize,
        child: Option<SceneObjectId>,
    ) -> Option<SceneObjectId> {
        if index >= self.object(node).children.len() {
            if let Some(child_id) = child {
                self.set_parent_node_field(child_id, Some(node));
            }
            let mut children = std::mem::take(&mut self.object_mut(node).children);
            while children.len() <= index {
                children.push(None);
            }
            children[index] = child;
            self.object_mut(node).children = children;
            None
        } else {
            let displaced = self.object(node).children[index];
            if let Some(displaced_id) = displaced {
                self.set_parent_node_field(displaced_id, None);
            }
            if let Some(child_id) = child {
                self.set_parent_node_field(child_id, Some(node));
            }
            self.object_mut(node).children[index] = child;
            displaced
        }
    }

    /// Free-function form of the child setter: sets the child at the
    /// index and releases the displaced child.
    pub fn set_child_at_releasing(
        &mut self,
        node: SceneObjectId,
        index: usize,
        child: Option<SceneObjectId>,
    ) {
        let _displaced = self.set_child_at(node, index, child);
    }

    /// Removes a child from a node by identity: the child's parent
    /// field is cleared, the slot is removed, and the removed child
    /// is returned (absent when the child was not found).
    pub fn remove_child(
        &mut self,
        node: SceneObjectId,
        child: SceneObjectId,
    ) -> Option<SceneObjectId> {
        let position = self
            .object(node)
            .children
            .iter()
            .position(|slot| *slot == Some(child));
        match position {
            Some(index) => {
                self.set_parent_node_field(child, None);
                self.object_mut(node).children.remove(index);
                Some(child)
            }
            None => None,
        }
    }

    /// Removes the child at an index and returns it, clearing its
    /// parent field.
    pub fn remove_child_at(
        &mut self,
        node: SceneObjectId,
        index: usize,
    ) -> Option<SceneObjectId> {
        if index >= self.object(node).children.len() {
            return None;
        }
        let removed = self.object_mut(node).children.remove(index);
        if let Some(child_id) = removed {
            self.set_parent_node_field(child_id, None);
        }
        removed
    }

    /// Free-function form of the indexed removal: removes the child
    /// at the index and releases it.
    pub fn remove_child_at_releasing(&mut self, node: SceneObjectId, index: usize) {
        let _removed = self.remove_child_at(node, index);
    }

    /// Detaches a child from its parent node: the child slot is
    /// removed and the child's parent field is cleared. This is the
    /// detach entry point invoked when an object is reparented.
    pub fn detach_child(&mut self, parent: SceneObjectId, child: SceneObjectId) {
        let _removed = self.remove_child(parent, child);
    }

    /// Returns the child at an index, or `None` when the index is
    /// out of range or the slot is empty.
    pub fn get_child(&self, node: SceneObjectId, index: usize) -> Option<SceneObjectId> {
        self.object(node).children.get(index).copied().flatten()
    }

    /// Purges renderer data for a subtree: the node's own type-2
    /// property is pushed to the renderer first, then every child is
    /// purged recursively. Non-node objects purge their own cached
    /// data.
    pub fn purge_renderer_data(
        &mut self,
        object: SceneObjectId,
        renderer: &mut dyn SceneRenderer,
    ) {
        if self.object(object).is_node {
            self.push_property_to_renderer(object, renderer);
            let children: Vec<Option<SceneObjectId>> = self.object(object).children.clone();
            for child in children.into_iter().flatten() {
                self.purge_renderer_data(child, renderer);
            }
        } else {
            renderer.purge_object(self, object);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph_with_node_and_children() -> (SceneGraph, SceneObjectId, SceneObjectId, SceneObjectId) {
        let mut graph = SceneGraph::new();
        let node = graph.add_node();
        let first = graph.add_object(SceneObject::new());
        let second = graph.add_object(SceneObject::new());
        graph.attach_child(node, Some(first), false);
        graph.attach_child(node, Some(second), false);
        (graph, node, first, second)
    }

    #[test]
    fn constructor_installs_default_flags() {
        let object = SceneObject::new();
        assert_eq!(object.flags, 0x0008_000e);
        assert_eq!(object.local, NiTransform::default());
        assert_eq!(object.world, NiTransform::default());
        assert!(object.parent.is_none());
        assert!(object.collision_object.is_none());
    }

    #[test]
    fn sort_adjust_constructor_defaults() {
        let node = SortAdjustNode::new();
        assert_eq!(node.near_plane, f32::MAX);
        assert_eq!(node.far_plane, f32::MAX);
        assert_eq!(node.base.flags & 0x2c000, 0);
        assert_eq!(node.coefficient_a, 0.0);
        assert_eq!(node.value_g, 0);
    }

    #[test]
    fn get_property_type_seven_never_matches() {
        let mut graph = SceneGraph::new();
        let object = graph.add_object(SceneObject::new());
        let property = graph.add_property(SceneProperty::new(7));
        graph.object_mut(object).properties.push(property);
        assert_eq!(graph.get_property(object, 7), None);
        let property3 = graph.add_property(SceneProperty::new(3));
        graph.object_mut(object).properties.push(property3);
        assert_eq!(graph.get_property(object, 3), Some(property3));
    }

    #[test]
    fn set_bound_object_toggles_flag_bit() {
        let mut object = SceneObject::new();
        object.set_bound_object(Some(NiBound { center: Vec3::ZERO, radius: 2.0 }));
        assert_eq!(object.flags & 0x80000, 0x80000);
        object.set_bound_object(None);
        assert_eq!(object.flags & 0x80000, 0);
    }

    #[test]
    fn attach_and_remove_child() {
        let (mut graph, node, first, second) = graph_with_node_and_children();
        assert_eq!(graph.object(node).children.len(), 2);
        assert_eq!(graph.object(first).parent, Some(node));
        let removed = graph.remove_child(node, first);
        assert_eq!(removed, Some(first));
        assert_eq!(graph.object(first).parent, None);
        assert_eq!(graph.get_child(node, 0), Some(second));
        assert_eq!(graph.remove_child(node, first), None);
    }

    #[test]
    fn attach_child_first_available_reuses_slot() {
        let (mut graph, node, first, _second) = graph_with_node_and_children();
        let _ = graph.set_child_at(node, 0, None);
        assert_eq!(graph.object(first).parent, None);
        let third = graph.add_object(SceneObject::new());
        graph.attach_child(node, Some(third), true);
        assert_eq!(graph.get_child(node, 0), Some(third));
        assert_eq!(graph.object(node).children.len(), 2);
    }

    #[test]
    fn child_array_insert_at_shifts() {
        let mut array: Vec<Option<SceneObjectId>> =
            vec![Some(SceneObjectId(1)), Some(SceneObjectId(2))];
        let result = SceneGraph::child_array_insert_at(&mut array, 0, Some(SceneObjectId(3)));
        assert_eq!(result, 0);
        assert_eq!(
            array,
            vec![
                Some(SceneObjectId(3)),
                Some(SceneObjectId(1)),
                Some(SceneObjectId(2))
            ]
        );
        assert_eq!(
            SceneGraph::child_array_insert_at(&mut array, 0, None),
            u32::MAX
        );
        assert_eq!(
            SceneGraph::child_array_add_first_available(&mut array, None),
            u32::MAX
        );
    }

    #[test]
    fn set_child_at_grow_and_replace() {
        let (mut graph, node, first, _second) = graph_with_node_and_children();
        let third = graph.add_object(SceneObject::new());
        let displaced = graph.set_child_at(node, 4, Some(third));
        assert_eq!(displaced, None);
        assert_eq!(graph.object(node).children.len(), 5);
        assert_eq!(graph.object(third).parent, Some(node));
        let displaced = graph.set_child_at(node, 0, Some(third));
        assert_eq!(displaced, Some(first));
        assert_eq!(graph.object(first).parent, None);
    }

    #[test]
    fn selective_flag_derivation() {
        let mut graph = SceneGraph::new();
        let object = graph.add_object(SceneObject::new());
        let mut selective = false;
        let transforms = false;
        let mut rigid = false;
        graph.derive_selective_update_flags(object, &mut selective, transforms, &mut rigid);
        // No controllers: rigid holds, transforms and selective stay
        // clear, and only mask 0x10 is set among masks 2, 4, 8, 0x10.
        assert!(rigid);
        assert!(!selective);
        let flags = graph.object(object).flags;
        assert_eq!(flags & 2, 0);
        assert_eq!(flags & 4, 0);
        assert_eq!(flags & 8, 0);
        assert_ne!(flags & 0x10, 0);
    }

    #[test]
    fn downward_pass_merges_child_bounds() {
        let (mut graph, node, first, second) = graph_with_node_and_children();
        graph.object_mut(node).flags |= FLAG_HAS_WORLD_BOUND;
        graph.object_mut(first).world_bound = Some(NiBound {
            center: Vec3::new(0.0, 0.0, 0.0),
            radius: 1.0,
        });
        graph.object_mut(second).world_bound = Some(NiBound {
            center: Vec3::new(4.0, 0.0, 0.0),
            radius: 1.0,
        });
        let mut data = UpdateData::default();
        graph.node_update_downward_pass(node, &mut data, 0);
        let bound = graph.object(node).world_bound.unwrap();
        // Set from the first child (center 0, radius 1), then merged
        // with the second (center 4, radius 1): radius 3, center 2.
        assert!((bound.radius - 3.0).abs() < 1e-5);
        assert!((bound.center.x - 2.0).abs() < 1e-5);
    }

    #[test]
    fn world_bound_from_children_gated_by_flags() {
        let (mut graph, node, first, _second) = graph_with_node_and_children();
        graph.object_mut(first).world_bound = Some(NiBound {
            center: Vec3::ZERO,
            radius: 1.0,
        });
        // Flag 19 clear: nothing happens.
        graph.object_mut(node).flags &= !FLAG_HAS_WORLD_BOUND;
        graph.update_world_bound_from_children(node);
        assert!(graph.object(node).world_bound.is_none());
        graph.object_mut(node).flags |= FLAG_HAS_WORLD_BOUND;
        graph.update_world_bound_from_children(node);
        assert_eq!(graph.object(node).world_bound.unwrap().radius, 1.0);
    }

    #[test]
    fn get_object_by_name_depth_first() {
        let (mut graph, node, first, _second) = graph_with_node_and_children();
        graph.object_mut(first).name_handle = 42;
        graph.object_mut(node).name_handle = 7;
        assert_eq!(graph.get_object_by_name(node, 42), Some(first));
        assert_eq!(graph.get_object_by_name(node, 7), Some(node));
        assert_eq!(graph.get_object_by_name(node, 99), None);
        assert_eq!(graph.get_object_by_name(node, EMPTY_NAME_HANDLE), None);
    }

    #[test]
    fn is_equal_detects_differences() {
        let (mut graph, node, _first, _second) = graph_with_node_and_children();
        let clone_source = node;
        let mut cloning = CloningProcess::new();
        let clone = graph.make_clone(clone_source, &mut cloning);
        assert!(graph.is_equal(node, clone));
        graph.object_mut(clone).flags ^= 1;
        assert!(!graph.is_equal(node, clone));
    }

    #[test]
    fn property_state_build_and_capture() {
        let mut graph = SceneGraph::new();
        let alpha = graph.add_property(SceneProperty::new(0));
        graph.default_properties.alpha = Some(alpha);
        let object = graph.add_object(SceneObject::new());
        let material = graph.add_property(SceneProperty::new(3));
        graph.object_mut(object).properties.push(material);
        let mut lock = PropertyStateLock::default();
        let state = graph.build_property_state_entry(object, &mut lock);
        assert_eq!(state.slots[0], Some(alpha));
        assert_eq!(state.slots[3], Some(material));
        assert!(!lock.held);
    }

    #[test]
    fn process_clone_registers_children() {
        let (mut graph, node, first, _second) = graph_with_node_and_children();
        let mut cloning = CloningProcess::new();
        graph.process_clone(node, &mut cloning);
        assert!(cloning.object_clones.contains_key(&node));
        assert!(cloning.object_clones.contains_key(&first));
    }

    #[test]
    fn rigid_pass_only_recurses_into_bit1_children() {
        let (mut graph, node, first, second) = graph_with_node_and_children();
        let controller = graph.add_controller(SceneController::new());
        graph.object_mut(first).controller_chain = Some(controller);
        graph.object_mut(first).flags |= FLAG_SELECTED;
        let mut data = UpdateData::default();
        graph.update_rigid_downward_pass(node, &mut data, 0);
        // Only the bit-1 child was visited by the rigid pass, and its
        // controller chain ran.
        assert_eq!(graph.controllers[controller.0 as usize].update_count, 1);
        let _ = second;
    }
}
