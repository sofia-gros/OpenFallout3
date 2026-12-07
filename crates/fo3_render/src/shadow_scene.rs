//! Shadow scene graph: the node that decides which objects and lights take
//! part in the shadow pass, per-light shadow entries with their own rendered
//! textures, frustum/bound culling of casters, shadow-light ordering, and
//! per-point lighting accumulation.
//!
//! The port previously substituted this whole graph with a single
//! directional shadow map; this module restores the scene-node logic:
//! membership, light selection, ordering and lighting sums. GPU submission
//! itself stays in the wgpu layer.

use glam::Vec3;
use std::cell::RefCell;
use std::rc::Rc;

use fo3_gamebryo_core::NiBound;

/// Colour whose ambient and diffuse components initialise a default light
/// (the shared global colour constant of the original binary; that global
/// lives in uninitialised storage and is never written, so it reads as
/// zero on every use).
pub const DEFAULT_LIGHT_COLOR: [f32; 3] = [0.0, 0.0, 0.0];

/// Light data flag bit 0: the light has been detached from shadow work.
/// Set on a light when its shadow entry's texture is torn down; bound,
/// ordering and membership tests all skip lights carrying it.
pub const LIGHT_FLAG_DETACHED: u32 = 1;

/// Object flag bit 0: the object is disabled for scene processing.
pub const OBJECT_FLAG_DISABLED: u32 = 1;

/// Object flag set on geometry once shadow lights have been applied to it.
pub const OBJECT_FLAG_LIGHTS_APPLIED: u32 = 0x0040_0000;

/// Largest number of point lights blended into one direction estimate.
pub const MAX_BLEND_LIGHTS: usize = 100;

/// Weight at or below which a blended light does not count as positive.
pub const BLEND_WEIGHT_EPSILON: f32 = 0.01;

/// Component-wise maximum of two colours' brightest channels.
fn brightest_component(color: [f32; 3]) -> f32 {
    color[0].max(color[1]).max(color[2])
}

/// A reference-counted object handle (the port's stand-in for the original
/// refcounted scene objects): dropping the count to zero marks it deleted.
#[derive(Debug)]
pub struct RefCounted {
    pub ref_count: i32,
    pub deleted: bool,
}

impl RefCounted {
    pub fn new() -> Self {
        Self {
            ref_count: 1,
            deleted: false,
        }
    }

    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }

    /// Decrements the count; returns true when it reached zero and the
    /// object was deleted.
    pub fn dec_ref(&mut self) -> bool {
        self.ref_count -= 1;
        if self.ref_count == 0 {
            self.deleted = true;
            true
        } else {
            false
        }
    }
}

impl Default for RefCounted {
    fn default() -> Self {
        Self::new()
    }
}

pub type RefCountedRef = Rc<RefCell<RefCounted>>;

/// Assigns a refcounted object into a slot, releasing the old object and
/// retaining the new one; a no-op when the slot already holds that object.
/// (Two copies of this logic exist in the original unit, one per slot.)
pub fn assign_ref_object(slot: &mut Option<RefCountedRef>, new_object: Option<RefCountedRef>) {
    let same = match (&*slot, &new_object) {
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    if same {
        return;
    }
    if let Some(old) = slot.take() {
        old.borrow_mut().dec_ref();
    }
    if let Some(obj) = &new_object {
        obj.borrow_mut().inc_ref();
    }
    *slot = new_object;
}

/// Second-slot variant of [`assign_ref_object`]; identical element logic.
pub fn assign_secondary_ref_object(
    slot: &mut Option<RefCountedRef>,
    new_object: Option<RefCountedRef>,
) {
    assign_ref_object(slot, new_object);
}

/// A rendered shadow texture: refcounted, deleted when the count reaches 0.
#[derive(Debug)]
pub struct RenderedTexture {
    pub id: usize,
    pub ref_count: i32,
    pub deleted: bool,
}

impl RenderedTexture {
    /// Decrements the reference count; on reaching zero the texture is
    /// deleted and true is returned.
    pub fn dec_ref(&mut self) -> bool {
        self.ref_count -= 1;
        if self.ref_count == 0 {
            self.deleted = true;
            true
        } else {
            false
        }
    }
}

pub type TextureRef = Rc<RefCell<RenderedTexture>>;

/// Stand-in for the texture/shader manager singleton the shadow scene talks
/// to. GPU allocation itself is the modernisation layer; this records the
/// exact call sequence the scene logic performs against the manager.
#[derive(Debug, Default)]
pub struct ShadowTextureManager {
    /// Textures passed to the rendered-texture removal entry point, in order.
    pub removed_textures: Vec<usize>,
    /// Textures released through the per-light release entry point.
    pub released_textures: Vec<usize>,
    /// Textures detached through the node-destruction entry point.
    pub detached_textures: Vec<usize>,
    /// Number of counted-release calls on the manager itself.
    pub release_counted_calls: u32,
    next_texture_id: usize,
}

impl ShadowTextureManager {
    pub fn new() -> Self {
        Self::default()
    }

    fn record(list: &mut Vec<usize>, texture: &TextureRef) {
        let id = texture.borrow().id;
        list.push(id);
    }

    pub fn remove_rendered_texture(&mut self, texture: &TextureRef) {
        Self::record(&mut self.removed_textures, texture);
    }

    pub fn release_light_texture(&mut self, texture: &TextureRef) {
        Self::record(&mut self.released_textures, texture);
    }

    pub fn detach_texture(&mut self, texture: &TextureRef) {
        Self::record(&mut self.detached_textures, texture);
    }

    pub fn release_counted(&mut self) {
        self.release_counted_calls += 1;
    }

    /// Creates a fresh rendered texture with one outstanding reference.
    pub fn create_rendered_texture(&mut self) -> TextureRef {
        let id = self.next_texture_id;
        self.next_texture_id += 1;
        Rc::new(RefCell::new(RenderedTexture {
            id,
            ref_count: 1,
            deleted: false,
        }))
    }
}

/// The runtime kind of a light, used by the original RTTI checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    Ambient,
    Directional,
    Point,
    Other,
}

/// Data of one scene light (position, colours, radius, dimmer).
#[derive(Clone, Debug)]
pub struct LightData {
    /// Identity key; membership lookups compare against this value.
    pub id: usize,
    pub kind: LightKind,
    /// Flags word; bit 0 is [`LIGHT_FLAG_DETACHED`].
    pub flags: u32,
    pub position: Vec3,
    pub direction: Vec3,
    pub ambient: [f32; 3],
    pub diffuse: [f32; 3],
    pub radius: f32,
    /// Brightness scale (dimmer) applied to the diffuse colour.
    pub dimmer: f32,
    /// Fade value checked by the membership rebuild: below 0.05 (or with
    /// the detached flag set) the entry is detached instead of rebuilt.
    pub fade_c4: f32,
}

impl LightData {
    pub fn new(id: usize, kind: LightKind) -> Self {
        Self {
            id,
            kind,
            flags: 0,
            position: Vec3::ZERO,
            direction: Vec3::ZERO,
            ambient: [0.0; 3],
            diffuse: [0.0; 3],
            radius: 0.0,
            dimmer: 1.0,
            fade_c4: 1.0,
        }
    }

    /// Mean of the dimmer-scaled diffuse components.
    pub fn brightness(&self) -> f32 {
        let r = self.diffuse[0] * self.dimmer;
        let g = self.diffuse[1] * self.dimmer;
        let b = self.diffuse[2] * self.dimmer;
        (r + g + b) / 3.0
    }
}

pub type LightRef = Rc<RefCell<LightData>>;

/// One shadow-scene entry wrapping a scene light: holds the light, its
/// rendered shadow texture and the fade/cull state used by ordering.
#[derive(Debug)]
pub struct ShadowSceneLight {
    /// The wrapped scene light, if any.
    pub light: Option<LightRef>,
    /// Rendered shadow texture owned by this entry.
    pub texture: Option<TextureRef>,
    /// Whether this entry casts a shadow (set by `set_shadow_enabled`).
    pub shadow_enabled: bool,
    /// Whether this entry may receive a rendered shadow texture.
    pub cast_shadows: bool,
    /// Wrapped light is a point light (distance falloff applies).
    pub is_point_light: bool,
    /// Wrapped light is an ambient light.
    pub is_ambient_light: bool,
    /// A world position was cached when the light was wrapped.
    pub has_cached_position: bool,
    /// Cached world position of the wrapped light.
    pub cached_position: Vec3,
    /// Constant attenuation term; reset to 1.0 for non-point lights.
    pub constant_attenuation: f32,
    /// Primary ordering key: normalised fade factor in [0, 1].
    pub fade_factor: f32,
    /// Secondary ordering key: fade distance, compared against the node's
    /// shadow sort range.
    pub fade_distance: f32,
    /// Cull/enable state; 0xff marks the entry as out of range.
    pub cull_state: u16,
    /// Attenuation cached by the last per-point evaluation.
    pub last_attenuation: f32,
    /// Shader-property references cleared when the entry is torn down.
    pub shader_property_refs: Vec<usize>,
    /// Secondary shadow flag byte, cleared when a shadow light is created
    /// for a source light.
    pub shadow_flag_ed: bool,
    /// Number of detach calls issued for this entry.
    pub detach_calls: u32,
    /// Number of self-refresh calls issued at membership rebuild.
    pub self_refresh_calls: u32,
    /// Token of the scene root this entry was last rebuilt against.
    pub root_token: usize,
    /// Ids of scene items this entry affects (membership rebuild output).
    pub affected_items: Vec<usize>,
    /// Ids of sub-items this entry affects.
    pub affected_sub_items: Vec<usize>,
    /// Ids of sub-item owners this entry affects.
    pub affected_owners: Vec<usize>,
    /// Number of affect-registration calls made for this entry.
    pub register_affected_calls: u32,
}

impl ShadowSceneLight {
    pub fn new() -> Self {
        Self {
            light: None,
            texture: None,
            shadow_enabled: false,
            cast_shadows: false,
            is_point_light: false,
            is_ambient_light: false,
            has_cached_position: false,
            cached_position: Vec3::ZERO,
            constant_attenuation: 0.0,
            fade_factor: 0.0,
            fade_distance: 0.0,
            cull_state: 0,
            last_attenuation: 0.0,
            shader_property_refs: Vec::new(),
            shadow_flag_ed: false,
            detach_calls: 0,
            self_refresh_calls: 0,
            root_token: 0,
            affected_items: Vec::new(),
            affected_sub_items: Vec::new(),
            affected_owners: Vec::new(),
            register_affected_calls: 0,
        }
    }

    /// The identity key of the wrapped light (0 when none is wrapped).
    pub fn key(&self) -> usize {
        self.light.as_ref().map_or(0, |light| light.borrow().id)
    }

    /// Wraps a scene light: records its kind flags, and either caches its
    /// world position (point lights with a cached position) or resets the
    /// constant attenuation to 1.0 (all other lights).
    pub fn wrap_light(&mut self, light: Option<LightRef>) {
        self.light = light.clone();
        let (is_point, is_ambient, position) = match &light {
            Some(light) => {
                let light = light.borrow();
                (
                    light.kind == LightKind::Point,
                    light.kind == LightKind::Ambient,
                    light.position,
                )
            }
            None => (false, false, Vec3::ZERO),
        };
        self.is_point_light = is_point;
        if is_point {
            if self.has_cached_position {
                self.cached_position = position;
            }
        } else {
            self.constant_attenuation = 1.0;
        }
        self.is_ambient_light = is_ambient;
    }

    /// Attenuation this entry contributes at a world point.
    ///
    /// Zero when the entry is the ignored light or is shadow-enabled;
    /// otherwise the brightest dimmed diffuse component, scaled by
    /// `1 - d^2` over the light radius for point lights.
    pub fn compute_light_attenuation(&mut self, point: Vec3, ignore: Option<&LightRef>) -> f32 {
        let light = match &self.light {
            Some(light) => light.clone(),
            None => return 0.0,
        };
        if let Some(ignore) = ignore {
            if Rc::ptr_eq(&light, ignore) {
                return 0.0;
            }
        }
        if self.shadow_enabled {
            return 0.0;
        }
        let light = light.borrow();
        let mut factor = 1.0f32;
        self.last_attenuation = 1.0;
        if self.is_point_light {
            let distance = (point - light.position).length() / light.radius;
            let clamped = if distance < 0.0 {
                0.0
            } else if distance > 1.0 {
                1.0
            } else {
                distance
            };
            factor = 1.0 - clamped * clamped;
            self.last_attenuation = factor;
        }
        let brightest = brightest_component([
            light.diffuse[0] * light.dimmer,
            light.diffuse[1] * light.dimmer,
            light.diffuse[2] * light.dimmer,
        ]);
        self.last_attenuation = brightest * self.last_attenuation;
        self.last_attenuation
    }

    /// Enables or disables shadow casting for this entry. When the result
    /// is "no shadows" (entry not previously enabled and being disabled,
    /// or the renderer level / global shadow flag do not allow shadows),
    /// any rendered shadow texture is removed from the manager and dropped.
    pub fn set_shadow_enabled(
        &mut self,
        enable: bool,
        renderer_level: i32,
        shadows_globally_enabled: bool,
        texture_manager: &mut ShadowTextureManager,
    ) {
        let mut shadows = false;
        if (!self.shadow_enabled || enable) && renderer_level >= 3 {
            shadows = shadows_globally_enabled;
        }
        if !shadows {
            if let Some(texture) = self.texture.take() {
                texture_manager.remove_rendered_texture(&texture);
                texture.borrow_mut().dec_ref();
            }
        }
        self.shadow_enabled = enable;
    }
}

impl Default for ShadowSceneLight {
    fn default() -> Self {
        Self::new()
    }
}

pub type ShadowLightRef = Rc<RefCell<ShadowSceneLight>>;

/// Node of the intrusive light list; nodes are addressed by stable handles
/// so list surgery (move-before, remembered anchors) matches the original.
#[derive(Debug)]
struct LightListNode {
    light: Option<ShadowLightRef>,
    next: Option<usize>,
    prev: Option<usize>,
    in_list: bool,
}

/// Doubly linked list of shadow light entries with head/tail bookkeeping
/// and a maintained element count.
#[derive(Debug, Default)]
pub struct LightList {
    nodes: Vec<LightListNode>,
    head: Option<usize>,
    tail: Option<usize>,
    count: usize,
}

impl LightList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn head_node(&self) -> Option<usize> {
        self.head
    }

    pub fn next_node(&self, node: usize) -> Option<usize> {
        self.nodes.get(node).and_then(|n| n.next)
    }

    pub fn light_at_node(&self, node: usize) -> Option<ShadowLightRef> {
        self.nodes.get(node).and_then(|n| n.light.clone())
    }

    fn alloc_node(&mut self, light: Option<ShadowLightRef>) -> usize {
        let mut reuse = None;
        for (index, node) in self.nodes.iter().enumerate() {
            if !node.in_list {
                reuse = Some(index);
                break;
            }
        }
        if let Some(index) = reuse {
            let node = &mut self.nodes[index];
            node.light = light;
            node.next = None;
            node.prev = None;
            node.in_list = true;
            return index;
        }
        self.nodes.push(LightListNode {
            light,
            next: None,
            prev: None,
            in_list: true,
        });
        self.nodes.len() - 1
    }

    /// Appends an entry at the tail; returns its node handle.
    pub fn add_tail(&mut self, light: ShadowLightRef) -> usize {
        let node = self.alloc_node(Some(light));
        let old_tail = self.tail;
        self.nodes[node].prev = old_tail;
        self.nodes[node].next = None;
        if let Some(tail) = old_tail {
            self.nodes[tail].next = Some(node);
        } else {
            self.head = Some(node);
        }
        self.tail = Some(node);
        self.count += 1;
        node
    }

    /// Inserts an entry at the head; returns its node handle.
    pub fn add_head(&mut self, light: ShadowLightRef) -> usize {
        let node = self.alloc_node(Some(light));
        let old_head = self.head;
        self.nodes[node].next = old_head;
        self.nodes[node].prev = None;
        if let Some(head) = old_head {
            self.nodes[head].prev = Some(node);
        } else {
            self.tail = Some(node);
        }
        self.head = Some(node);
        self.count += 1;
        node
    }

    fn unlink(&mut self, node: usize) {
        let (prev, next) = {
            let n = &self.nodes[node];
            (n.prev, n.next)
        };
        if let Some(p) = prev {
            self.nodes[p].next = next;
        } else if self.head == Some(node) {
            self.head = next;
        }
        if let Some(n) = next {
            self.nodes[n].prev = prev;
        } else if self.tail == Some(node) {
            self.tail = prev;
        }
        self.nodes[node].next = None;
        self.nodes[node].prev = None;
    }

    /// Removes a node from the list (its handle stays valid for reuse).
    pub fn remove_node(&mut self, node: usize) {
        if node >= self.nodes.len() || !self.nodes[node].in_list {
            return;
        }
        self.unlink(node);
        self.nodes[node].in_list = false;
        self.nodes[node].light = None;
        self.count -= 1;
    }

    /// Removes the first node holding the given entry, if present.
    pub fn remove_light(&mut self, light: &ShadowLightRef) -> bool {
        let mut current = self.head;
        while let Some(node) = current {
            let next = self.nodes[node].next;
            let holds = self.nodes[node]
                .light
                .as_ref()
                .is_some_and(|entry| Rc::ptr_eq(entry, light));
            if holds {
                self.remove_node(node);
                return true;
            }
            current = next;
        }
        false
    }

    /// Moves an existing node so it sits immediately before `target`.
    pub fn move_node_before(&mut self, node: usize, target: usize) {
        if node == target || node >= self.nodes.len() || !self.nodes[node].in_list {
            return;
        }
        self.unlink(node);
        let prev = self.nodes[target].prev;
        self.nodes[node].next = Some(target);
        self.nodes[node].prev = prev;
        if let Some(p) = prev {
            self.nodes[p].next = Some(node);
        } else {
            self.head = Some(node);
        }
        self.nodes[target].prev = Some(node);
    }

    /// Variant of [`LightList::move_node_before`] used by the ordering pass
    /// for entries that are not the pass's own anchor entry.
    pub fn move_before(&mut self, node: usize, target: usize) {
        self.move_node_before(node, target);
    }

    /// Empties the list.
    pub fn remove_all(&mut self) {
        for node in &mut self.nodes {
            node.in_list = false;
            node.light = None;
            node.next = None;
            node.prev = None;
        }
        self.head = None;
        self.tail = None;
        self.count = 0;
    }

    /// Finds the node holding the entry with the given light key.
    pub fn find_node_by_key(&self, key: usize) -> Option<usize> {
        let mut current = self.head;
        while let Some(node) = current {
            if let Some(entry) = &self.nodes[node].light {
                if entry.borrow().key() == key {
                    return Some(node);
                }
            }
            current = self.nodes[node].next;
        }
        None
    }

    /// Collects the entries in list order.
    pub fn entries_in_order(&self) -> Vec<ShadowLightRef> {
        let mut out = Vec::with_capacity(self.count);
        let mut current = self.head;
        while let Some(node) = current {
            if let Some(entry) = &self.nodes[node].light {
                out.push(entry.clone());
            }
            current = self.nodes[node].next;
        }
        out
    }
}

/// Returns the entry at `index` in a light list, or none when the index is
/// out of range; the walk goes through the list nodes in order.
pub fn list_item_at(list: &LightList, index: usize) -> Option<ShadowLightRef> {
    if index >= list.count() {
        return None;
    }
    let mut node = list.head_node();
    let mut item = node.and_then(|n| list.light_at_node(n));
    for _ in 0..index {
        node = node.and_then(|n| list.next_node(n));
        item = node.and_then(|n| list.light_at_node(n));
    }
    item
}

/// Counts list entries whose wrapped object is present and whose state id
/// is not the 0xff out-of-range sentinel.
pub fn count_active_items(list: &LightList) -> i32 {
    let mut count = 0i32;
    for entry in list.entries_in_order() {
        let entry = entry.borrow();
        if entry.light.is_some() && entry.cull_state != 0xff {
            count += 1;
        }
    }
    count
}

/// Finds the first list entry whose light key equals `key`.
pub fn find_item_by_key(list: &LightList, key: usize) -> Option<ShadowLightRef> {
    for entry in list.entries_in_order() {
        if entry.borrow().key() == key {
            return Some(entry);
        }
    }
    None
}

/// Calls `set_shadow_enabled` on the first list entry whose light key
/// equals `key`, then stops.
pub fn set_shadow_enabled_by_key(
    list: &LightList,
    key: usize,
    enable: bool,
    renderer_level: i32,
    shadows_globally_enabled: bool,
    texture_manager: &mut ShadowTextureManager,
) {
    let mut node = list.head_node();
    while let Some(handle) = node {
        let next = list.next_node(handle);
        if let Some(entry) = list.light_at_node(handle) {
            let mut entry = entry.borrow_mut();
            if entry.light.is_some() && entry.key() == key {
                entry.set_shadow_enabled(
                    enable,
                    renderer_level,
                    shadows_globally_enabled,
                    texture_manager,
                );
                return;
            }
        }
        node = next;
    }
}

/// Scans `items` from `start`, returning the first index whose element
/// satisfies `predicate`, or -1 when none does.
pub fn find_first_match<T>(
    items: &[T],
    start: usize,
    mut predicate: impl FnMut(&T) -> bool,
) -> i32 {
    let mut index = start;
    if index < items.len() {
        loop {
            if predicate(&items[index]) {
                return index as i32;
            }
            index += 1;
            if index >= items.len() {
                break;
            }
        }
    }
    -1
}

/// A cursor over a list of optional entries, mirroring the original
/// head/cursor list walkers that skip to the first usable entry.
#[derive(Debug)]
pub struct EntryCursor<T> {
    pub entries: Vec<Option<T>>,
    pub head_index: usize,
    pub cursor_index: usize,
}

/// Returns the first entry whose "present" marker is set, advancing the
/// cursor past every entry examined; the last examined entry is returned
/// even when no entry is marked.
pub fn first_marked_entry<T: Clone>(
    cursor: &mut EntryCursor<T>,
    is_marked: impl Fn(&T) -> bool,
) -> Option<T> {
    if cursor.entries.is_empty() || cursor.head_index >= cursor.entries.len() {
        return None;
    }
    let mut node = cursor.head_index;
    cursor.cursor_index = node;
    let mut next = node + 1;
    cursor.cursor_index = next;
    let mut item = cursor.entries[node].clone();
    while next < cursor.entries.len() {
        if let Some(entry) = &item {
            if is_marked(entry) {
                break;
            }
        }
        node = cursor.cursor_index;
        next = node + 1;
        cursor.cursor_index = next;
        item = cursor.entries[node].clone();
    }
    item
}

/// Pops entries from the head of a free list until one with a set marker
/// is found; returns the last popped entry when the list runs out.
pub fn pop_first_marked_entry<T: Clone>(
    free_list: &mut Vec<Option<T>>,
    is_marked: impl Fn(&T) -> bool,
) -> Option<T> {
    let mut item = None;
    if !free_list.is_empty() {
        item = free_list.remove(0);
        while !free_list.is_empty() {
            if let Some(entry) = &item {
                if is_marked(entry) {
                    return item;
                }
            }
            item = free_list.remove(0);
        }
    }
    item
}

/// Growable word array with the original capacity policy: the first
/// allocation holds 4 elements; growth doubles capacity up to 1024 and
/// adds 1024 beyond that.
#[derive(Debug, Default)]
pub struct GrowableArray<T: Clone> {
    pub data: Vec<T>,
    pub size: usize,
    pub capacity: usize,
}

impl<T: Clone + Default> GrowableArray<T> {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            size: 0,
            capacity: 0,
        }
    }

    /// Ensures room for one more element (growing by the canon policy when
    /// full), then claims the next slot and returns its index.
    pub fn append_slot(&mut self) -> usize {
        if self.size == self.capacity {
            if self.capacity == 0 {
                self.capacity = 4;
            } else {
                self.capacity = if self.capacity > 0x400 {
                    self.capacity + 0x400
                } else {
                    self.capacity * 2
                };
            }
            if self.data.len() < self.capacity {
                self.data.resize_with(self.capacity, T::default);
            }
        }
        self.size += 1;
        self.size - 1
    }
}

/// Overlap-safe element move: copies forward when the destination lies
/// below the source and backward when it lies above it.
pub fn move_elements(data: &mut [u32], dst: usize, src: usize, count: usize) {
    if count == 0 || dst == src {
        return;
    }
    if dst < src {
        for i in 0..count {
            data[dst + i] = data[src + i];
        }
    } else {
        for i in (0..count).rev() {
            data[dst + i] = data[src + i];
        }
    }
}

/// Word array supporting the original removal policy.
#[derive(Debug, Default)]
pub struct RemovableArray {
    pub data: Vec<u32>,
    pub count: usize,
    pub capacity: usize,
}

impl RemovableArray {
    /// Removes the element at `index`. When `shrink` is set and the count
    /// has fallen to the shrink threshold (count <= capacity - 2048 for
    /// capacity > 1024, otherwise count <= capacity / 4), the buffer is
    /// first rebuilt at the reduced capacity (capacity - 1024 when
    /// capacity > 2048, else capacity / 2) without the removed element.
    pub fn remove_at(&mut self, index: usize, shrink: bool) {
        if shrink {
            let cap = self.capacity;
            let should_resize = if cap > 0x400 {
                self.count <= cap.wrapping_sub(0x800)
            } else {
                !(self.count > (cap >> 2))
            };
            if should_resize {
                let new_capacity = if self.capacity > 0x800 {
                    self.capacity - 0x400
                } else {
                    self.capacity >> 1
                };
                let mut new_data = vec![0u32; new_capacity];
                let head = index.min(self.count);
                new_data[..head].copy_from_slice(&self.data[..head]);
                // The second copy moves count - 1 elements, not just the
                // valid tail: the stale slots beyond the old count are
                // carried into the new buffer past its new count as well.
                let second_count = self.count - 1;
                let copy_len = second_count
                    .min(new_data.len().saturating_sub(head))
                    .min(self.data.len().saturating_sub(index + 1));
                if copy_len > 0 {
                    new_data[head..head + copy_len]
                        .copy_from_slice(&self.data[index + 1..index + 1 + copy_len]);
                }
                self.count -= 1;
                self.data = new_data;
                self.capacity = new_capacity;
                return;
            }
        }
        let tail = self.count - index - 1;
        let mut buffer = std::mem::take(&mut self.data);
        move_elements(&mut buffer, index, index + 1, tail);
        self.data = buffer;
        self.count -= 1;
    }

    /// Removes `n` elements starting at `start` by copying the last
    /// `min(remaining, n)` elements over the gap, then reducing the count
    /// by `n`.
    pub fn remove_range(&mut self, start: usize, n: usize) {
        let mut m = self.count - start - n;
        if m >= n {
            m = n;
        }
        let mut buffer = std::mem::take(&mut self.data);
        move_elements(&mut buffer, start, self.count - m, m);
        self.data = buffer;
        self.count -= n;
    }
}

/// Kind of a scene-graph object for the shadow traversals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneObjectKind {
    Node,
    Geometry,
}

/// Which child-container class an object's child link points at; the two
/// classes carry identical element logic but separate light arrays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildContainerKind {
    TypeA,
    TypeB,
    None,
}

/// Shader-property state of a geometry for the light-application pass.
#[derive(Clone, Debug, Default)]
pub struct GeometryShaderState {
    pub has_shader_property: bool,
    pub has_lighting_property: bool,
    pub lighting_reset_calls: u32,
    pub remove_items_after_calls: u32,
    pub applied_light_keys: Vec<usize>,
}

/// Sub-object chain state of a geometry for the candidate-light pass.
#[derive(Clone, Debug)]
pub struct GeometryApplyTarget {
    /// Type word of the sub-object; -1 means absent, 1..=11 is valid.
    pub sub_type: i32,
    pub begin_calls: u32,
    pub end_calls: u32,
    pub applied_candidate_count: u32,
}

/// A scene-graph object as seen by the shadow scene traversals.
#[derive(Clone, Debug)]
pub struct SceneObject {
    pub kind: SceneObjectKind,
    pub bound: Option<NiBound>,
    pub flags: u32,
    pub children: Vec<SceneObject>,
    /// Switch nodes expose exactly one active child (see
    /// [`switch_active_child`]).
    pub is_switch_node: bool,
    /// Index of the active child for switch nodes; out of range = none.
    pub switch_index: i32,
    /// State id; 0xff is the out-of-range sentinel skipped by collectors.
    pub id: u8,
    /// Membership key used by bound tests.
    pub key: i32,
    /// Child link whose container class drives the collector's source.
    pub child_link: Option<Box<SceneObject>>,
    pub container_kind: ChildContainerKind,
    /// Lights carried by a TypeA/TypeB child container.
    pub container_lights: Vec<ShadowLightRef>,
    /// Whether the collector's predicate routes this object to the
    /// shader-apply path instead of the recursive bound check.
    pub predicate_is_geometry: bool,
    /// Whether this object is of the geometry subclass the timed update
    /// pass looks for.
    pub is_target_geometry_kind: bool,
    /// Whether a geometry view is available for the timed update pass.
    pub has_geometry_view: bool,
    pub prepare_calls: u32,
    pub update_calls: u32,
    pub rev_id: u32,
    pub update_vector: Vec3,
    /// Frustum acceptance used by the cull process stand-in.
    pub passes_frustum: bool,
    pub cull_calls: u32,
    pub append_calls: u32,
    pub pass_calls: u32,
    /// Stand-in validity flag read by the candidate check.
    pub candidate_valid: bool,
    pub shader: Option<GeometryShaderState>,
    pub apply_target: Option<GeometryApplyTarget>,
    /// Cull state written by the camera cull-state pass (1 or 2).
    pub cull_state: i32,
    pub bound_test_passes: bool,
    pub point_test_passes: bool,
}

impl SceneObject {
    pub fn new(kind: SceneObjectKind) -> Self {
        Self {
            kind,
            bound: None,
            flags: 0,
            children: Vec::new(),
            is_switch_node: false,
            switch_index: 0,
            id: 0,
            key: 0,
            child_link: None,
            container_kind: ChildContainerKind::None,
            container_lights: Vec::new(),
            predicate_is_geometry: false,
            is_target_geometry_kind: false,
            has_geometry_view: false,
            prepare_calls: 0,
            update_calls: 0,
            rev_id: 0,
            update_vector: Vec3::ZERO,
            passes_frustum: false,
            cull_calls: 0,
            append_calls: 0,
            pass_calls: 0,
            candidate_valid: false,
            shader: None,
            apply_target: None,
            cull_state: 0,
            bound_test_passes: false,
            point_test_passes: false,
        }
    }

    pub fn is_scene_node(&self) -> bool {
        self.kind == SceneObjectKind::Node
    }

    pub fn is_geometry(&self) -> bool {
        self.kind == SceneObjectKind::Geometry
    }

    fn own_bound(&self) -> NiBound {
        self.bound.unwrap_or_default()
    }

    /// Sphere test of the collector's working bound against this object's
    /// bound: passes when the centre distance less the scaled working
    /// radius is below this object's radius.
    pub fn test_bound(&self, bound: &NiBound, _key: i32, scale: f32) -> bool {
        let own = self.own_bound();
        let distance = (own.center - bound.center).length();
        distance - bound.radius * scale < own.radius
    }

    /// Merges this object's bound into the working bound.
    pub fn accumulate_bound(&self, bound: &mut NiBound) {
        let own = self.own_bound();
        if bound.radius == 0.0 {
            *bound = own;
            return;
        }
        if own.radius == 0.0 {
            return;
        }
        let delta = own.center - bound.center;
        let distance = delta.length();
        if distance + own.radius <= bound.radius {
            return;
        }
        if distance + bound.radius <= own.radius {
            *bound = own;
            return;
        }
        let new_radius = (distance + bound.radius + own.radius) * 0.5;
        let t = if distance > 0.0 {
            (new_radius - bound.radius) / distance
        } else {
            0.0
        };
        bound.center = bound.center + delta * t;
        bound.radius = new_radius;
    }
}

impl Default for SceneObject {
    fn default() -> Self {
        Self::new(SceneObjectKind::Node)
    }
}

/// Returns the switch node's active child: the child at the node's index
/// when it lies in [0, child count), otherwise none.
pub fn switch_active_child(node: &SceneObject) -> Option<&SceneObject> {
    if node.switch_index >= 0 && (node.switch_index as usize) < node.children.len() {
        Some(&node.children[node.switch_index as usize])
    } else {
        None
    }
}

/// Validity check applied to geometry children by the drain traversal.
pub fn candidate_is_valid(object: &SceneObject) -> u32 {
    object.candidate_valid as u32
}

/// Walks a node's children: geometry children get the candidate validity
/// check, node children are recursed into.
pub fn process_node_children(node: &SceneObject) {
    for child in &node.children {
        if child.is_geometry() {
            let _ = candidate_is_valid(child);
        } else if child.is_scene_node() {
            process_node_children(child);
        }
    }
}

/// When the object resolves to a scene node, processes that node's
/// children with [`process_node_children`].
pub fn process_object_children(object: &SceneObject) {
    if object.is_scene_node() {
        process_node_children(object);
    }
}

/// Camera data for the cull-state pass.
#[derive(Clone, Copy, Debug)]
pub struct ShadowCamera {
    pub world_translate: Vec3,
    pub frustum: [f32; 7],
}

/// Cull-state pass over an externally owned node list: each node's state
/// becomes 1 when both its bound test against the shared cull data and its
/// point test against the camera position pass, and 2 otherwise.
pub fn update_node_cull_states(nodes: &mut [SceneObject], camera: &ShadowCamera) {
    let _ = camera.world_translate;
    let _ = camera.frustum;
    for node in nodes {
        let passes = node.bound_test_passes && node.point_test_passes;
        node.cull_state = if passes { 1 } else { 2 };
    }
}

/// Applies the collected candidate objects to one geometry through its
/// sub-object chain. A missing chain or a missing sub-object is a pass;
/// a present sub-object whose type word is -1 or outside 1..=11 fails.
/// On success the geometry is flagged as lights-applied.
pub fn apply_candidates_to_geometry(geometry: &mut SceneObject, candidates: &[SceneObject]) -> bool {
    let target = match &mut geometry.apply_target {
        Some(target) => target,
        None => return true,
    };
    if target.sub_type == -1 || !(1..=11).contains(&target.sub_type) {
        return false;
    }
    target.begin_calls += 1;
    for _candidate in candidates {
        target.applied_candidate_count += 1;
    }
    target.end_calls += 1;
    geometry.flags |= OBJECT_FLAG_LIGHTS_APPLIED;
    true
}

/// Recursive bound check: an object passes trivially when absent (handled
/// by callers), fails when it has no bound, a zero-radius bound, the
/// disabled flag, or is not a scene node. Switch nodes recurse only into
/// their active child; other nodes recurse into every child, sending
/// geometry children to [`apply_candidates_to_geometry`].
pub fn check_bound_and_children(
    object: &mut SceneObject,
    candidates: &[SceneObject],
    skip_flagged: bool,
) -> bool {
    let bound_ok = object.bound.is_some_and(|b| b.radius != 0.0);
    if !bound_ok || (object.flags & OBJECT_FLAG_DISABLED) != 0 || !object.is_scene_node() {
        return false;
    }
    let mut result = true;
    if object.is_switch_node {
        let index = object.switch_index;
        if index >= 0 && (index as usize) < object.children.len() {
            let mut children = std::mem::take(&mut object.children);
            result &= check_bound_and_children(
                &mut children[index as usize],
                candidates,
                skip_flagged,
            );
            object.children = children;
        }
    } else {
        let mut children = std::mem::take(&mut object.children);
        for child in &mut children {
            if child.is_geometry() {
                result &= apply_candidates_to_geometry(child, candidates);
            } else {
                result &= check_bound_and_children(child, candidates, skip_flagged);
            }
        }
        object.children = children;
    }
    result
}

/// Applies shadow lights to a geometry through its shader property:
/// fails when a shader property exists but has no lighting property;
/// otherwise resets the lighting property, applies every light from the
/// first available source (owner A, owner B, or the scene's light list)
/// against a copy of the geometry's world bound, trims the property's
/// item list, and flags the geometry as lights-applied.
pub fn apply_shader_lights_to_geometry(
    geometry: &mut SceneObject,
    scene_lights: &[ShadowLightRef],
    owner_a_lights: Option<&[ShadowLightRef]>,
    owner_b_lights: Option<&[ShadowLightRef]>,
) -> bool {
    {
        let shader = match &mut geometry.shader {
            Some(shader) => shader,
            None => return true,
        };
        if !shader.has_lighting_property {
            return false;
        }
        shader.lighting_reset_calls += 1;
    }
    let _bound_copy = geometry.own_bound();
    let source: &[ShadowLightRef] = if let Some(lights) = owner_a_lights {
        lights
    } else if let Some(lights) = owner_b_lights {
        lights
    } else {
        scene_lights
    };
    for light in source {
        if let Some(shader) = &mut geometry.shader {
            shader.applied_light_keys.push(light.borrow().key());
        }
    }
    if let Some(shader) = &mut geometry.shader {
        shader.remove_items_after_calls += 1;
    }
    geometry.flags |= OBJECT_FLAG_LIGHTS_APPLIED;
    true
}

/// Twin of [`check_bound_and_children`] whose geometry children go through
/// the shader-property application instead of the candidate chain.
pub fn check_bound_and_children_via_shader(
    object: &mut SceneObject,
    scene_lights: &[ShadowLightRef],
    owner_a_lights: Option<&[ShadowLightRef]>,
    owner_b_lights: Option<&[ShadowLightRef]>,
) -> bool {
    let bound_ok = object.bound.is_some_and(|b| b.radius != 0.0);
    if !bound_ok || (object.flags & OBJECT_FLAG_DISABLED) != 0 || !object.is_scene_node() {
        return false;
    }
    let mut result = true;
    if object.is_switch_node {
        let index = object.switch_index;
        if index >= 0 && (index as usize) < object.children.len() {
            let mut children = std::mem::take(&mut object.children);
            result &= check_bound_and_children_via_shader(
                &mut children[index as usize],
                scene_lights,
                owner_a_lights,
                owner_b_lights,
            );
            object.children = children;
        }
    } else {
        let mut children = std::mem::take(&mut object.children);
        for child in &mut children {
            if child.is_geometry() {
                result &= apply_shader_lights_to_geometry(
                    child,
                    scene_lights,
                    owner_a_lights,
                    owner_b_lights,
                );
            } else {
                result &= check_bound_and_children_via_shader(
                    child,
                    scene_lights,
                    owner_a_lights,
                    owner_b_lights,
                );
            }
        }
        object.children = children;
    }
    result
}

/// Collects the objects that affect `object` and applies them.
///
/// With `test_bound` set, the source is the child container's array when
/// the child link is a TypeA/TypeB container, else the supplied list;
/// entries with the 0xff state id are skipped when `skip_flagged` is set.
/// Passing entries are collected, each accumulating into the working
/// bound; the collection is sorted by the float at offset 0xC of each
/// entry (its bound radius), then the tree walk runs. Without
/// `test_bound`, the object goes to the shader-apply path when its
/// predicate marks it as geometry, else to the recursive bound check.
pub fn collect_and_apply_lights(
    object: &mut SceneObject,
    list: &[SceneObject],
    scene_lights: &[ShadowLightRef],
    skip_flagged: bool,
    test_bound: bool,
) -> bool {
    let (container_a, container_b) = match &object.child_link {
        Some(link) => (
            object.container_kind == ChildContainerKind::TypeA,
            object.container_kind == ChildContainerKind::TypeB,
        ),
        None => (false, false),
    };
    let _ = (container_a, container_b);
    if test_bound {
        let mut bound = object.bound.unwrap_or_default();
        let mut collected: Vec<SceneObject> = Vec::new();
        let source: Vec<SceneObject> = if object.child_link.is_some()
            && object.container_kind != ChildContainerKind::None
        {
            object
                .child_link
                .as_ref()
                .map(|link| link.children.clone())
                .unwrap_or_default()
        } else {
            list.to_vec()
        };
        for item in &source {
            if skip_flagged && item.id == 0xff {
                continue;
            }
            if item.test_bound(&bound, item.key, 1.0) {
                collected.push(item.clone());
                item.accumulate_bound(&mut bound);
            }
        }
        collected.sort_unstable_by(|a, b| {
            a.own_bound()
                .radius
                .partial_cmp(&b.own_bound().radius)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        return check_bound_and_children(object, &collected, skip_flagged);
    }
    let container_lights = object.container_lights.clone();
    let owner_a = if object.container_kind == ChildContainerKind::TypeA {
        Some(container_lights.as_slice())
    } else {
        None
    };
    let owner_b = if object.container_kind == ChildContainerKind::TypeB {
        Some(container_lights.as_slice())
    } else {
        None
    };
    if object.predicate_is_geometry {
        apply_shader_lights_to_geometry(object, scene_lights, owner_a, owner_b);
    } else {
        check_bound_and_children_via_shader(object, scene_lights, owner_a, owner_b);
    }
    true
}

/// Whether a light affects a bound: directional lights always do;
/// otherwise the light position offset by the scene's world offset must
/// land within the light's radius of the bound, after subtracting the
/// scaled bound radius from the distance.
pub fn light_affects_bound(
    bound: &NiBound,
    light: Option<&LightData>,
    default_light: &LightData,
    scene_offset: Vec3,
    scale: f32,
) -> bool {
    let light = light.unwrap_or(default_light);
    if light.kind == LightKind::Directional {
        return true;
    }
    let delta = light.position - bound.center;
    let shifted = scene_offset + delta;
    let length = shifted.length();
    let value = length - bound.radius * scale;
    value < light.radius
}

/// Timed geometry update: recurses into child nodes; for each child of
/// the target geometry kind, prepares and updates it, then bumps its
/// revision id and stores the update vector (time, 0, 0) when a geometry
/// view is available. Returns the number of geometries updated.
pub fn update_geometry_tree(node: &mut SceneObject, time: f32) -> i32 {
    let mut count = 0i32;
    let mut children = std::mem::take(&mut node.children);
    for child in &mut children {
        if child.is_scene_node() {
            count += update_geometry_tree(child, time);
            continue;
        }
        if !child.is_target_geometry_kind {
            continue;
        }
        child.prepare_calls += 1;
        child.update_calls += 1;
        if child.has_geometry_view {
            child.rev_id += 1;
            child.update_vector = Vec3::new(time, 0.0, 0.0);
        }
        count += 1;
    }
    node.children = children;
    count
}

/// Data block of one geometry in a shadow pass.
#[derive(Clone, Copy, Debug)]
pub struct ShadowPassData {
    pub count: i32,
}

/// One geometry slot of a shadow pass.
#[derive(Clone, Copy, Debug)]
pub struct ShadowPassGeometry {
    /// Property type word; 1 marks the slot enabled.
    pub property_type: i32,
    pub data: Option<ShadowPassData>,
}

/// Which data the shadow pass submits after selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadowPassSelection {
    None,
    FirstOnly,
    SecondOnly,
    Pair,
}

/// Runs the shadow-pass data selection: the pass begins, then a slot that
/// is enabled but has an empty data block ends the pass early. Otherwise
/// the single usable slot is submitted, or both when both are usable.
/// Returns the selection and whether the pass ended early.
pub fn select_shadow_pass_data(
    first: Option<&ShadowPassGeometry>,
    second: Option<&ShadowPassGeometry>,
    default_enabled: bool,
    default_data: &ShadowPassData,
) -> (ShadowPassSelection, bool) {
    let enabled_a = first.map_or(default_enabled, |g| g.property_type == 1);
    let enabled_b = second.map_or(default_enabled, |g| g.property_type == 1);
    let use_a = first.map_or(default_data.count == 0, |g| enabled_a && g.data.is_some());
    let use_b = second.map_or(default_data.count == 0, |g| enabled_b && g.data.is_some());
    let data_a = first.and_then(|g| g.data).unwrap_or(*default_data);
    let data_b = second.and_then(|g| g.data).unwrap_or(*default_data);
    if enabled_a && data_a.count == 0 {
        return (ShadowPassSelection::None, true);
    }
    if enabled_b && data_b.count == 0 {
        return (ShadowPassSelection::None, true);
    }
    let selection = if use_a && !use_b {
        ShadowPassSelection::FirstOnly
    } else if !use_a && use_b {
        ShadowPassSelection::SecondOnly
    } else if use_a && use_b {
        ShadowPassSelection::Pair
    } else {
        ShadowPassSelection::None
    };
    (selection, false)
}

/// A multi-bound entry: a bound plus the owner that registered it.
#[derive(Debug)]
pub struct MultiBound {
    pub owner_key: usize,
    pub object: RefCountedRef,
    /// Whether the bound carries a scene object (registration is ignored
    /// when it does not).
    pub object_present: bool,
    pub center: Vec3,
    pub radius: f32,
}

/// Lock stand-in for the multi-bound manager's global lock: the original
/// unlock path decrements the count and, at zero, clears the owner word
/// with a compare-exchange.
#[derive(Debug, Default)]
pub struct MultiBoundLock {
    pub lock_count: u32,
    pub owner: u32,
}

impl MultiBoundLock {
    pub fn lock(&mut self) {
        self.lock_count += 1;
    }

    pub fn unlock(&mut self) {
        if self.lock_count > 0 {
            self.lock_count -= 1;
        }
        if self.lock_count == 0 {
            self.owner = 0;
        }
    }
}

/// Manager for multi-bounds: registered bounds, a deferred pending list,
/// the visible set, and the object lists fed by the membership passes.
#[derive(Debug, Default)]
pub struct MultiBoundManager {
    pub bounds: Vec<MultiBound>,
    pub pending: Vec<MultiBound>,
    pub visible: Vec<MultiBound>,
    pub visible_first: u32,
    pub visible_last: u32,
    pub defer_updates: bool,
    pub updates_enabled: bool,
    pub lock: MultiBoundLock,
    /// Refcounted objects tracked by the membership passes.
    pub tracked_objects: Vec<RefCountedRef>,
    /// Source objects walked by the membership pass.
    pub pass_source: Vec<RefCountedRef>,
    /// Primary object list (flag-clear route of the add-object pass).
    pub objects_primary: Vec<RefCountedRef>,
    /// Secondary object list (flag-set route of the add-object pass).
    pub objects_secondary: Vec<RefCountedRef>,
    /// Global recursion counter of the add-object pass; hitting zero
    /// releases the pass lock's owner word.
    pub add_recursion_depth: u32,
    pub refresh_calls: u32,
}

impl MultiBoundManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a bound: ignored when the bound has no owner object or
    /// when updates are disabled; the global lock is taken around the
    /// append.
    pub fn add_bound(&mut self, bound: MultiBound) {
        if !bound.object_present {
            return;
        }
        if !self.updates_enabled {
            return;
        }
        self.lock.lock();
        self.bounds.push(bound);
        self.lock.unlock();
    }

    /// Removes the first bound registered by `owner_key`.
    pub fn remove_bound_by_owner(&mut self, owner_key: usize) {
        if owner_key == 0 {
            return;
        }
        if let Some(index) = self.bounds.iter().position(|b| b.owner_key == owner_key) {
            self.bounds.remove(index);
        }
    }

    /// Flush: every registered bound moves to the pending list when
    /// updates are deferred; the visible set is then cleared and the
    /// refresh runs (twice, per the original sequence).
    pub fn flush_bounds(&mut self) {
        let bounds = std::mem::take(&mut self.bounds);
        for bound in bounds {
            if self.defer_updates {
                self.lock.lock();
                self.pending.push(bound);
                self.lock.unlock();
            }
        }
        self.refresh();
        self.visible.clear();
        self.visible_first = 0;
        self.visible_last = 0;
        self.refresh();
    }

    fn refresh(&mut self) {
        self.refresh_calls += 1;
    }

    /// Tracks an object unconditionally (used by the per-item membership
    /// pass).
    pub fn track_object(&mut self, object: RefCountedRef) {
        self.tracked_objects.push(object);
    }

    /// Tracks an object only when it is not already tracked, then drops
    /// one reference from it (the list entry is non-owning).
    pub fn track_object_if_absent(&mut self, object: RefCountedRef) {
        let present = self
            .tracked_objects
            .iter()
            .any(|entry| Rc::ptr_eq(entry, &object));
        if !present {
            self.tracked_objects.push(object.clone());
            object.borrow_mut().dec_ref();
        }
    }

    /// Adds an object to one of the two pass lists under the pass lock:
    /// the primary list when `flag` is clear, the secondary when set.
    /// The recursion counter drops by one; at zero the lock owner clears.
    pub fn add_object_to_pass_list(&mut self, object: RefCountedRef, flag: bool) {
        if !flag {
            self.objects_primary.push(object);
        } else {
            self.objects_secondary.push(object);
        }
        self.add_recursion_depth = self.add_recursion_depth.wrapping_sub(1);
        if self.add_recursion_depth == 0 {
            self.lock.owner = 0;
        }
    }

    /// Membership pass over tracked objects: each is forwarded to the
    /// per-item handler; when `flush_after` is clear the bound flush runs
    /// at the end.
    pub fn run_membership_pass(&mut self, active: bool, flush_after: bool) {
        if active {
            let objects = self.pass_source.clone();
            for object in objects {
                self.track_object(object);
            }
            if !flush_after {
                self.flush_bounds();
            }
        }
    }
}

/// Fog property created with the shadow scene node.
#[derive(Clone, Debug)]
pub struct ShadowFogProperty {
    pub near: f32,
    pub far: f32,
    pub power: f32,
    pub water_near: f32,
    pub water_far: f32,
    pub color: [f32; 3],
    pub water_color: [f32; 3],
}

impl Default for ShadowFogProperty {
    fn default() -> Self {
        Self {
            near: 500000.0,
            far: 500000.0,
            power: 1.0,
            water_near: 500000.0,
            water_far: 500000.0,
            color: [0.5, 0.5, 0.5],
            water_color: [0.5, 0.5, 0.5],
        }
    }
}

/// The global shader-object singleton handed out by the original unit's
/// accessor (used by the stats pass as its formatting context).
#[derive(Debug)]
pub struct ShadowGlobalObject {
    pub header_text: String,
}

static SHADOW_GLOBAL_OBJECT: std::sync::OnceLock<ShadowGlobalObject> = std::sync::OnceLock::new();

/// Returns the shared global object.
pub fn shadow_global_object() -> &'static ShadowGlobalObject {
    SHADOW_GLOBAL_OBJECT.get_or_init(|| ShadowGlobalObject {
        header_text: String::new(),
    })
}

/// One-time global initialisation of the shadow scene unit (initialises
/// the unit's global list).
pub fn shadow_scene_static_init() {
    let _ = shadow_global_object();
}

/// A light's weighted evaluation of a point toward a target.
///
/// Returns zero when the entry's light is the ignored light, when the
/// entry is shadow-enabled, or when the light is detached. Otherwise the
/// entry's cached attenuation is 1 for non-point lights and
/// `1 - clamp01(distance / radius)^2` for point lights, and the result is
/// that attenuation times a direction factor times the brightest
/// dimmer-scaled diffuse component. The direction factor is the dot of
/// the negated unit point-to-target direction with the unit
/// point-minus-light-position direction, clamped to [0, 1].
fn evaluate_light_weighted(
    entry: &mut ShadowSceneLight,
    position: Vec3,
    target: Vec3,
    ignore: Option<&LightRef>,
) -> f32 {
    let light = match &entry.light {
        Some(light) => light.clone(),
        None => return 0.0,
    };
    if let Some(ignore) = ignore {
        if Rc::ptr_eq(&light, ignore) {
            return 0.0;
        }
    }
    if entry.shadow_enabled {
        return 0.0;
    }
    let data = light.borrow();
    if (data.flags & LIGHT_FLAG_DETACHED) != 0 {
        return 0.0;
    }
    let brightest = brightest_component([
        data.diffuse[0] * data.dimmer,
        data.diffuse[1] * data.dimmer,
        data.diffuse[2] * data.dimmer,
    ]);
    let mut attenuation = 1.0f32;
    if entry.is_point_light {
        let delta = position - data.position;
        let ratio = delta.length() / data.radius;
        let clamped = if ratio < 0.0 {
            0.0
        } else if ratio > 1.0 {
            1.0
        } else {
            ratio
        };
        attenuation = 1.0 - clamped * clamped;
    }
    entry.last_attenuation = attenuation;
    let to_target = (target - position).normalize_or_zero();
    let from_light = (position - data.position).normalize_or_zero();
    let dot = (-to_target).dot(from_light);
    let factor = if dot > 1.0 {
        1.0
    } else if dot < 0.0 {
        0.0
    } else {
        dot
    };
    entry.last_attenuation = entry.last_attenuation * factor * brightest;
    entry.last_attenuation
}

/// The shadow scene node: owns the scene's light list, the shadow light
/// list, the ambient/directional defaults, and decides shadow membership.
#[derive(Debug)]
pub struct ShadowSceneNode {
    pub name: String,
    pub lights: LightList,
    pub shadow_lights: LightList,
    pub ambient_light: ShadowLightRef,
    pub secondary_light: ShadowLightRef,
    pub directional_light: ShadowLightRef,
    pub fog: ShadowFogProperty,
    pub bound: NiBound,
    pub flags: u32,
    pub position: Vec3,
    pub offset: Vec3,
    /// Index of this node in the global scene registry (used at destroy).
    pub registry_index: usize,
    /// Refcounted object released through the texture manager at destroy.
    pub registered_object: Option<TextureRef>,
    pub unknown_12c: u32,
    pub flag_130: bool,
    pub flag_131: bool,
    pub flag_1dc: bool,
    pub flag_1fc: bool,
    pub unknown_1e0: u32,
    pub shadow_count: u32,
    pub shadow_count2: u32,
    /// Ordering anchors: remembered list nodes of the two anchor entries.
    pub anchor_primary_node: Option<usize>,
    pub anchor_secondary_node: Option<usize>,
    pub anchor_primary_light: Option<ShadowLightRef>,
    pub anchor_secondary_light: Option<ShadowLightRef>,
    /// Range the ordering pass compares fade distances against (a global
    /// setting in the original, written by shader-manager initialisation).
    pub shadow_sort_range: f32,
    /// World offset applied by the light-affects-bound test.
    pub world_offset: Vec3,
    pub multi_bound: MultiBoundManager,
    /// Whether this node is the "special" node in the cull pass.
    pub special: bool,
    pub children: Vec<SceneObject>,
    /// Whether this node is the global scene node (selects the sparse
    /// fallback route in membership rebuilds).
    pub is_global_scene_node: bool,
    /// This node's own element array for membership fallback routes.
    pub own_elements: Vec<Option<MembershipOwner>>,
}

impl ShadowSceneNode {
    /// Creates the node with the original defaults: name "shadow scene
    /// node", two ambient entries, a directional entry wrapping a light
    /// whose ambient and diffuse are the default colour, bound radius 1,
    /// object flags 0x800 | 0x2000, and a fog property ranging to 500000
    /// with mid-grey colours.
    pub fn new() -> Self {
        let ambient_light = Rc::new(RefCell::new(ShadowSceneLight::new()));
        let secondary_light = Rc::new(RefCell::new(ShadowSceneLight::new()));
        let mut default_light_data = LightData::new(0, LightKind::Directional);
        default_light_data.ambient = DEFAULT_LIGHT_COLOR;
        default_light_data.diffuse = DEFAULT_LIGHT_COLOR;
        let default_light = Rc::new(RefCell::new(default_light_data));
        let directional_light = Rc::new(RefCell::new(ShadowSceneLight::new()));
        directional_light.borrow_mut().wrap_light(Some(default_light));
        let mut bound = NiBound::default();
        bound.radius = 1.0;
        Self {
            name: "shadow scene node".to_string(),
            lights: LightList::new(),
            shadow_lights: LightList::new(),
            ambient_light,
            secondary_light,
            directional_light,
            fog: ShadowFogProperty::default(),
            bound,
            flags: 0x800 | 0x2000,
            position: Vec3::ZERO,
            offset: Vec3::ZERO,
            registry_index: 0,
            registered_object: None,
            unknown_12c: 0,
            flag_130: false,
            flag_131: false,
            flag_1dc: true,
            flag_1fc: true,
            unknown_1e0: 0,
            shadow_count: 0,
            shadow_count2: 0,
            anchor_primary_node: None,
            anchor_secondary_node: None,
            anchor_primary_light: None,
            anchor_secondary_light: None,
            shadow_sort_range: 1.0,
            world_offset: Vec3::ZERO,
            multi_bound: MultiBoundManager::new(),
            special: false,
            children: Vec::new(),
            is_global_scene_node: false,
            own_elements: Vec::new(),
        }
    }

    /// Destruction sequence: unregister from the global registry when this
    /// node is the registered one, clear the manager's current-node slot
    /// when it points here, flush multi-bounds, detach the registered
    /// object through the texture manager, and clear the three lists.
    pub fn destroy(
        &mut self,
        registry: &mut [Option<usize>],
        current_node: &mut Option<usize>,
        texture_manager: &mut ShadowTextureManager,
        node_token: usize,
    ) {
        if registry.get(self.registry_index) == Some(&Some(node_token)) {
            if let Some(slot) = registry.get_mut(self.registry_index) {
                *slot = None;
            }
        }
        if *current_node == Some(node_token) {
            *current_node = None;
        }
        self.multi_bound.flush_bounds();
        self.anchor_primary_node = None;
        self.anchor_secondary_node = None;
        if let Some(object) = self.registered_object.take() {
            texture_manager.detach_texture(&object);
        }
        self.lights.remove_all();
        self.shadow_lights.remove_all();
        self.multi_bound.tracked_objects.clear();
        self.unknown_1e0 = 0;
    }

    /// Replaces the node's sun entry: any existing entry is dropped, then
    /// a new entry wraps the given directional light — or a default
    /// directional light whose ambient and diffuse colours are the
    /// default colour when none is given.
    pub fn set_sun_light(&mut self, light: Option<LightRef>, next_light_id: &mut usize) {
        let entry = Rc::new(RefCell::new(ShadowSceneLight::new()));
        match light {
            Some(light) => entry.borrow_mut().wrap_light(Some(light)),
            None => {
                let mut data = LightData::new(*next_light_id, LightKind::Directional);
                *next_light_id += 1;
                data.ambient = DEFAULT_LIGHT_COLOR;
                data.diffuse = DEFAULT_LIGHT_COLOR;
                entry.borrow_mut().wrap_light(Some(Rc::new(RefCell::new(data))));
            }
        }
        self.directional_light = entry;
    }

    /// Adds an object to the shadow scene: null and disabled objects are
    /// ignored; anything else is removed from regular scene processing.
    pub fn add_object(&mut self, object: Option<&mut SceneObject>, removed: &mut Vec<usize>) {
        let object = match object {
            Some(object) => object,
            None => return,
        };
        if (object.flags & OBJECT_FLAG_DISABLED) != 0 {
            return;
        }
        removed.push(object.key as usize);
    }

    /// Releases every shadow light's texture through the manager, clears
    /// the shadow light list, and resets both shadow counts.
    pub fn update_shadow_lights(&mut self, texture_manager: &mut ShadowTextureManager) {
        for entry in self.shadow_lights.entries_in_order() {
            let mut entry = entry.borrow_mut();
            if let Some(texture) = entry.texture.take() {
                texture_manager.remove_rendered_texture(&texture);
                texture.borrow_mut().dec_ref();
            }
        }
        self.shadow_lights.remove_all();
        self.shadow_count = 0;
        self.shadow_count2 = 0;
    }

    /// Releases the textures of every entry in the shadow light list
    /// through the manager's per-light entry point, then releases the
    /// manager's counted reference once.
    pub fn release_shadow_textures(&mut self, texture_manager: &mut ShadowTextureManager) {
        for entry in self.shadow_lights.entries_in_order() {
            let mut entry = entry.borrow_mut();
            if let Some(texture) = entry.texture.take() {
                texture_manager.release_light_texture(&texture);
                texture.borrow_mut().dec_ref();
            }
        }
        texture_manager.release_counted();
    }

    /// Tears down each shadow-list entry that wraps a light: removes its
    /// rendered texture, marks the wrapped light detached, and clears the
    /// entry's shader-property references.
    pub fn release_light_textures_and_mark(&mut self, texture_manager: &mut ShadowTextureManager) {
        for entry in self.shadow_lights.entries_in_order() {
            let mut entry = entry.borrow_mut();
            if entry.light.is_none() {
                continue;
            }
            if let Some(texture) = entry.texture.take() {
                texture_manager.remove_rendered_texture(&texture);
                texture.borrow_mut().dec_ref();
            }
            if let Some(light) = &entry.light {
                light.borrow_mut().flags |= LIGHT_FLAG_DETACHED;
            }
            entry.shader_property_refs.clear();
        }
    }

    /// Sums the per-point attenuation of every light in the light list
    /// (skipping `ignore`), counting cumulative-positive contributions,
    /// and reports the sun entry's brightest ambient and diffuse
    /// components (the sun entry is the one `set_sun_light` replaces; it
    /// always wraps a light).
    pub fn calculate_lighting_at_point(
        &mut self,
        point: Vec3,
        count: &mut i32,
        ignore: Option<&LightRef>,
    ) -> (f32, f32, f32) {
        let mut total = 0.0f32;
        for entry in self.lights.entries_in_order() {
            let mut entry = entry.borrow_mut();
            total += entry.compute_light_attenuation(point, ignore);
            if total > 0.0 {
                *count += 1;
            }
        }
        let sun_entry = self.directional_light.borrow();
        let sun_light = sun_entry
            .light
            .as_ref()
            .expect("the sun entry always wraps a light");
        let sun_light = sun_light.borrow();
        let ambient = brightest_component(sun_light.ambient);
        let diffuse = brightest_component(sun_light.diffuse);
        (total, ambient, diffuse)
    }

    /// Weighted lighting at a point toward a target: sums each light's
    /// weighted evaluation, counting only increases of the running total;
    /// adds a quarter of the sun entry's brightest ambient component;
    /// then blends in the diffuse term by the angle between the
    /// normalised point-to-target direction (scaled by 0.75) and the
    /// sun entry light's direction, with the factor offset by 0.25,
    /// clamped to [0, 1] and inverted. The sun entry is the one
    /// `set_sun_light` replaces; it always wraps a light.
    pub fn calculate_lighting_weighted(
        &mut self,
        position: Vec3,
        target: Vec3,
        ignore: Option<&LightRef>,
    ) -> (f32, i32, f32, f32) {
        let mut total = 0.0f32;
        let mut previous = 0.0f32;
        let mut count = 0i32;
        for entry in self.lights.entries_in_order() {
            let mut entry = entry.borrow_mut();
            if entry.light.is_some() {
                total += evaluate_light_weighted(&mut entry, position, target, ignore);
                if total > previous {
                    count += 1;
                    previous = total;
                }
            }
        }
        let (ambient_color, diffuse_color, direction) = {
            let sun_entry = self.directional_light.borrow();
            let sun_light = sun_entry
                .light
                .as_ref()
                .expect("the sun entry always wraps a light");
            let sun_light = sun_light.borrow();
            (sun_light.ambient, sun_light.diffuse, sun_light.direction)
        };
        let ambient = brightest_component(ambient_color);
        total += ambient * 0.25;
        let diffuse = brightest_component(diffuse_color);
        let mut to_target = target - position;
        to_target = to_target.normalize_or_zero();
        let direction = direction.normalize_or_zero();
        let scaled = to_target * 0.75;
        let mut factor = scaled.dot(direction);
        factor += 0.25;
        let clamped = if 1.0 < factor { 1.0 } else { factor };
        factor = if clamped < 0.0 { 0.0 } else { clamped };
        factor = 1.0 - factor;
        (factor * diffuse + total, count, ambient, diffuse)
    }
}

impl Default for ShadowSceneNode {
    fn default() -> Self {
        Self::new()
    }
}

/// A scene item taking part in light-membership rebuilds: it records the
/// keys of lights that affect it and owns sub-items.
#[derive(Debug, Default)]
pub struct MembershipItem {
    pub id: usize,
    /// Keys of lights currently registered on this item.
    pub light_keys: Vec<usize>,
    pub sub_items: Vec<MembershipSubItem>,
    /// Bound test against a point (first membership test).
    pub point_test_passes: bool,
    /// Sphere test against a point+radius (second membership test).
    pub sphere_test_passes: bool,
}

/// A sub-item of a membership item, owned by a membership owner.
#[derive(Debug, Default)]
pub struct MembershipSubItem {
    pub id: usize,
    pub owner: MembershipOwner,
}

/// Owner of membership sub-items, recording its own light keys.
#[derive(Debug, Default)]
pub struct MembershipOwner {
    pub id: usize,
    pub light_keys: Vec<usize>,
    /// Result of the owner's scene-object accessor in the fallback route;
    /// none means the accessor returned nothing.
    pub vfn3_result: Option<usize>,
    /// Flag word checked by the fallback route's root-element pass.
    pub flag_18: u32,
}

/// The scene root the membership rebuild walks: item lists and arrays
/// plus the plain element array used by the fallback route.
#[derive(Debug, Default)]
pub struct MembershipRoot {
    pub token: usize,
    pub items: Vec<MembershipItem>,
    pub loose_sub_items: Vec<MembershipSubItem>,
    pub array_items: Vec<MembershipItem>,
    pub elements: Vec<Option<MembershipOwner>>,
}

/// Container node whose light containers are searched by the
/// remove-light pass.
#[derive(Debug, Default)]
pub struct LightContainerNode {
    /// First container array: each container holds object keys.
    pub containers_a: Vec<Vec<usize>>,
    /// Second container array, searched through sub-containers.
    pub containers_b: Vec<Vec<usize>>,
    /// Whether this node routes removals to the shadow light list.
    pub is_shadow_container: bool,
}

/// Search object for the eligibility pass.
#[derive(Debug)]
pub struct EligibilitySource<J: EligibilityJudge> {
    /// Acceptance threshold compared against the target's state.
    pub threshold: u16,
    pub inner: Option<EligibilityInner<J>>,
}

/// Inner record of an eligibility source, holding the target object.
#[derive(Debug)]
pub struct EligibilityInner<J: EligibilityJudge> {
    pub object: EligibilityObject<J>,
}

/// Object judged by the eligibility pass. Its two tests are virtual in
/// the original: the acceptance test sits at vtable offset 0x9c and the
/// frustum test at vtable offset 0xa0, and the decompiled record models
/// the class only as an unnamed stand-in with those two slots, so the
/// port dispatches them through the `EligibilityJudge` trait — the same
/// form this codebase uses for other virtual dispatch — and the calls
/// happen at the original call points.
pub struct EligibilityObject<J: EligibilityJudge> {
    pub state: u32,
    /// The object's test implementation (its vtable, in the original).
    pub judge: J,
}

impl<J: EligibilityJudge> std::fmt::Debug for EligibilityObject<J> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EligibilityObject")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// The judged object's virtual test interface: the acceptance test
/// (vtable offset 0x9c, called with the target's payload) and the
/// frustum test (vtable offset 0xa0, called with a clip frustum built
/// from a check-list entry and the pass point).
pub trait EligibilityJudge {
    /// Acceptance test: decides whether the judged object accepts the
    /// target carrying this payload.
    fn acceptance_test(&self, payload: &EligibilityPayload) -> bool;
    /// Frustum test: decides whether the judged object intersects the
    /// given clip frustum.
    fn frustum_test(&self, frustum: &ClipFrustum) -> bool;
}

/// Target judged by the eligibility pass.
#[derive(Clone, Copy, Debug, Default)]
pub struct EligibilityTarget {
    pub target_type: u32,
    /// Payload handed to the judged object's acceptance test (the
    /// target word the original passes by pointer from target + 0x2c).
    pub payload: EligibilityPayload,
}

/// Payload of a target judged by the eligibility pass.
#[derive(Clone, Copy, Debug, Default)]
pub struct EligibilityPayload {
    pub word: u32,
}

/// A plane of a clip frustum: a normal and the constant the signed
/// distance is measured against (distance = normal · point - constant).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipPlane {
    pub normal: Vec3,
    pub constant: f32,
}

impl ClipPlane {
    /// Builds the plane through three points: the normal is the cross
    /// product of the edge from the first to the second point with the
    /// edge from the second to the third, and the constant is the
    /// normal dotted with the first point.
    pub fn from_points(a: Vec3, b: Vec3, c: Vec3) -> Self {
        let edge1 = b - a;
        let edge2 = c - b;
        let normal = edge1.cross(edge2);
        ClipPlane {
            normal,
            constant: normal.dot(a),
        }
    }

    /// Signed distance of a point from the plane.
    pub fn distance(&self, point: Vec3) -> f32 {
        self.normal.dot(point) - self.constant
    }

    /// Which side of the plane a point lies on: 2 when the distance is
    /// negative, 1 when positive, 0 when exactly zero.
    pub fn which_side(&self, point: Vec3) -> u32 {
        let distance = self.distance(point);
        if distance < 0.0 {
            2
        } else if distance > 0.0 {
            1
        } else {
            0
        }
    }
}

/// A clip frustum record: six planes plus the mask of active planes.
/// A freshly initialised record has all six planes active (mask 0x3f);
/// the frustum build then writes planes 0, 2, 3, 4 and 5 and clears
/// the active bits of the planes it does not use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipFrustum {
    pub planes: [ClipPlane; 6],
    pub active_planes: u32,
}

impl ClipFrustum {
    /// The record initialiser: default planes, every plane active.
    pub fn new() -> Self {
        ClipFrustum {
            planes: [ClipPlane::default(); 6],
            active_planes: 0x3f,
        }
    }
}

impl Default for ClipFrustum {
    fn default() -> Self {
        Self::new()
    }
}

/// One entry of the eligibility pass's check list: a rectangle clip
/// (centre, half extents and orientation) that can build the clip
/// frustum of a pass point. The frustum and corner results are cached
/// against the last point seen while the clip is unchanged.
#[derive(Clone, Debug, PartialEq)]
pub struct RectangleClip {
    /// Only entries of item type 1 take part in the plane check.
    pub item_type: u32,
    pub center: Vec3,
    pub half_width: f32,
    pub half_height: f32,
    /// Orientation as a row-major 3x3 matrix applied to column vectors.
    pub rotation: [[f32; 3]; 3],
    /// Edge-open flags: a set flag deactivates the corresponding
    /// frustum side plane (planes 2..5) in the frustum build.
    pub edge_open: [bool; 4],
    cached_corners: [Vec3; 4],
    cached_frustum: ClipFrustum,
    cached_position: Vec3,
    /// Whether the cached corners and frustum are stale.
    pub dirty: bool,
}

impl Default for RectangleClip {
    fn default() -> Self {
        RectangleClip {
            item_type: 0,
            center: Vec3::ZERO,
            half_width: 0.0,
            half_height: 0.0,
            rotation: [[0.0; 3]; 3],
            edge_open: [false; 4],
            cached_corners: [Vec3::ZERO; 4],
            cached_frustum: ClipFrustum::new(),
            cached_position: Vec3::ZERO,
            dirty: true,
        }
    }
}

impl RectangleClip {
    fn rotate(&self, vector: Vec3) -> Vec3 {
        Vec3::new(
            self.rotation[0][0] * vector.x
                + self.rotation[0][1] * vector.y
                + self.rotation[0][2] * vector.z,
            self.rotation[1][0] * vector.x
                + self.rotation[1][1] * vector.y
                + self.rotation[1][2] * vector.z,
            self.rotation[2][0] * vector.x
                + self.rotation[2][1] * vector.y
                + self.rotation[2][2] * vector.z,
        )
    }

    /// The clip's four corners: while the clip is unchanged the cached
    /// corners are returned; otherwise they are recomputed as the
    /// centre plus and minus the rotated half-width and half-height
    /// axes, in the order (+w +h), (+w -h), (-w -h), (-w +h).
    pub fn corners(&mut self) -> [Vec3; 4] {
        if !self.dirty {
            return self.cached_corners;
        }
        let horizontal = self.rotate(Vec3::new(self.half_width, 0.0, 0.0));
        let vertical = self.rotate(Vec3::new(0.0, 0.0, self.half_height));
        let mut out = [Vec3::ZERO; 4];
        out[3] = self.center - horizontal + vertical;
        out[2] = self.center - horizontal - vertical;
        out[1] = self.center + horizontal - vertical;
        out[0] = self.center + horizontal + vertical;
        self.cached_corners = out;
        self.dirty = false;
        out
    }

    /// Builds the clip frustum of a point into the record: the frustum
    /// through the point and the clip's corners. When the clip is
    /// unchanged and the point matches the cached one, the cached
    /// frustum is copied instead. Plane 0 is the clip's own plane
    /// (wound towards the point), planes 2..5 run from each corner
    /// pair through the point, plane 1 is never written and its active
    /// bit is always cleared, and each set edge-open flag clears the
    /// active bit of its side plane.
    pub fn build_frustum(&mut self, point: Vec3, frustum: &mut ClipFrustum) {
        if !self.dirty && point == self.cached_position {
            *frustum = self.cached_frustum;
            return;
        }
        let corners = self.corners();
        frustum.active_planes = 0x3f;
        frustum.planes[0] = ClipPlane::from_points(corners[0], corners[1], corners[2]);
        if frustum.planes[0].which_side(point) != 1 {
            frustum.planes[0] = ClipPlane::from_points(corners[0], corners[1], corners[2]);
            frustum.active_planes &= !2;
            frustum.planes[2] = ClipPlane::from_points(corners[0], corners[1], point);
            frustum.planes[3] = ClipPlane::from_points(corners[2], corners[3], point);
            frustum.planes[4] = ClipPlane::from_points(corners[3], corners[0], point);
            frustum.planes[5] = ClipPlane::from_points(corners[1], corners[2], point);
        } else {
            frustum.planes[0] = ClipPlane::from_points(corners[1], corners[0], corners[2]);
            frustum.active_planes &= !2;
            frustum.planes[2] = ClipPlane::from_points(corners[1], corners[0], point);
            frustum.planes[3] = ClipPlane::from_points(corners[3], corners[2], point);
            frustum.planes[4] = ClipPlane::from_points(corners[0], corners[3], point);
            frustum.planes[5] = ClipPlane::from_points(corners[2], corners[1], point);
        }
        if self.edge_open[0] {
            frustum.active_planes &= !4;
        }
        if self.edge_open[1] {
            frustum.active_planes &= !8;
        }
        if self.edge_open[2] {
            frustum.active_planes &= !0x10;
        }
        if self.edge_open[3] {
            frustum.active_planes &= !0x20;
        }
        self.cached_position = point;
        self.cached_frustum = *frustum;
        self.dirty = false;
    }
}

/// Cull process state for the scene cull pass.
#[derive(Debug, Default)]
pub struct CullProcess {
    pub mode: i32,
    pub state: i32,
    pub base_cull_calls: u32,
    pub base_append_calls: u32,
    pub visible_keys: Vec<i32>,
}

/// A group of lights culled together by the scene manager.
#[derive(Debug, Default)]
pub struct SceneGroup {
    pub lights: Vec<GroupLightEntry>,
    pub cull_calls: u32,
}

/// One light entry of a scene group.
#[derive(Debug, Default)]
pub struct GroupLightEntry {
    pub object: SceneObject,
}

/// Scene manager data the cull pass walks.
#[derive(Debug, Default)]
pub struct SceneManager {
    pub elements: Vec<SceneObject>,
    pub extra: Option<SceneObject>,
    pub groups_far: Vec<SceneGroup>,
    pub groups_near: Vec<SceneGroup>,
}

impl ShadowSceneNode {
    /// Computes a blended light direction at a point: when the main
    /// (directional) light's brightness is above zero the result is the
    /// point plus the negated, normalised main direction scaled by 1000.
    /// Otherwise every non-detached point light contributes a weight of
    /// clamped attenuation times facing times brightness; when any weight
    /// exceeds 0.01 the direction is the weight-normalised sum of light
    /// deltas, else the main-light fallback is used. Returns 1 when any
    /// direction contributor was used, otherwise 0.
    pub fn blend_light_direction(
        &self,
        point: Vec3,
        normal: Vec3,
        result: &mut Vec3,
    ) -> u32 {
        let main_data = self
            .directional_light
            .borrow()
            .light
            .as_ref()
            .map(|light| light.borrow().clone());
        let main_data = match main_data {
            Some(data) => data,
            None => {
                *result = point;
                return 0;
            }
        };
        let mut direction = Vec3::ZERO;
        let mut used: u32 = 0;
        if main_data.brightness() > 0.0 {
            let mut tmp = -main_data.direction;
            tmp = tmp.normalize_or_zero();
            direction = tmp * 1000.0;
            used = 1;
        } else {
            let maximum = 0.0f32;
            let mut positive = 0u32;
            let mut total = 0.0f32;
            let mut weights = [0.0f32; MAX_BLEND_LIGHTS];
            let mut deltas = [Vec3::ZERO; MAX_BLEND_LIGHTS];
            let entries = self.lights.entries_in_order();
            let count = entries.len();
            let mut index = 0usize;
            while index < count {
                if used as usize >= MAX_BLEND_LIGHTS {
                    break;
                }
                let entry = entries[index].borrow();
                if let Some(light) = &entry.light {
                    let data = light.borrow();
                    if (data.flags & LIGHT_FLAG_DETACHED) == 0 {
                        let delta = data.position - point;
                        let unit = delta.normalize_or_zero();
                        let mut dot = normal.x * unit.x + normal.y * unit.y + normal.z * unit.z;
                        if dot < 0.0 {
                            dot = 0.0;
                        }
                        let luminance = data.brightness();
                        let length_squared =
                            delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
                        let distance = length_squared.sqrt();
                        let attenuation = 1.0 - (distance - maximum) / data.radius;
                        let lower = if attenuation < 0.0 { 0.0 } else { attenuation };
                        let upper = if 1.0 < lower { 1.0 } else { lower };
                        let weight = upper * dot * luminance;
                        weights[used as usize] = weight;
                        if weight > BLEND_WEIGHT_EPSILON {
                            positive += 1;
                        }
                        total += weight;
                        deltas[used as usize] = delta;
                        used += 1;
                    }
                }
                index += 1;
            }
            if positive > 0 {
                for i in 0..used as usize {
                    let fraction = weights[i] / total;
                    if fraction > 0.0 {
                        direction += deltas[i] * fraction;
                    }
                }
            } else {
                let mut tmp = -main_data.direction;
                tmp = tmp.normalize_or_zero();
                direction = tmp * 1000.0;
                used = 1;
            }
        }
        *result = point + direction;
        u32::from(used > 0)
    }

    /// Reorders the shadow light list around the two anchor entries.
    ///
    /// The anchors are the node's two reserved entries: each is inserted
    /// at the head when first needed, or moved before the current head
    /// when it already has a list node. Every later entry is then moved
    /// before the secondary anchor when its fade factor is at most 0.1
    /// and its fade distance is inside the sort range; before the
    /// secondary anchor as well when its fade factor is at least 0.9, its
    /// fade distance is inside the range, and the normalised fade ratio
    /// exceeds 0.1; and before the primary anchor when its light is not
    /// detached and it did not take the 0.9 route — using the node-move
    /// for the pass's own light and the plain move for the others.
    pub fn reorder_shadow_lights(&mut self, own_light: Option<&ShadowLightRef>) {
        if self.anchor_primary_node.is_none() {
            let entry = self
                .anchor_primary_light
                .get_or_insert_with(|| Rc::new(RefCell::new(ShadowSceneLight::new())))
                .clone();
            let node = self.shadow_lights.add_head(entry);
            self.anchor_primary_node = Some(node);
        } else if let Some(anchor) = self.anchor_primary_node {
            if let Some(head) = self.shadow_lights.head_node() {
                self.shadow_lights.move_node_before(anchor, head);
            }
        }
        if self.anchor_secondary_node.is_none() {
            let entry = self
                .anchor_secondary_light
                .get_or_insert_with(|| Rc::new(RefCell::new(ShadowSceneLight::new())))
                .clone();
            let node = self.shadow_lights.add_head(entry);
            self.anchor_secondary_node = Some(node);
        } else if let Some(anchor) = self.anchor_secondary_node {
            if let Some(head) = self.shadow_lights.head_node() {
                self.shadow_lights.move_node_before(anchor, head);
            }
        }
        let primary = match self.anchor_primary_node {
            Some(node) => node,
            None => return,
        };
        let secondary = self.anchor_secondary_node;
        let range = self.shadow_sort_range;
        let mut current = self.shadow_lights.next_node(primary);
        while let Some(node) = current {
            let next = self.shadow_lights.next_node(node);
            current = next;
            let entry = match self.shadow_lights.light_at_node(node) {
                Some(entry) => entry,
                None => continue,
            };
            let (fade_factor, fade_distance, detached) = {
                let entry = entry.borrow();
                let detached = entry
                    .light
                    .as_ref()
                    .is_some_and(|light| (light.borrow().flags & LIGHT_FLAG_DETACHED) != 0);
                (entry.fade_factor, entry.fade_distance, detached)
            };
            if fade_factor <= 0.10000000149011612 && fade_distance < range {
                if let Some(secondary_node) = secondary {
                    if node != secondary_node {
                        self.shadow_lights.move_node_before(node, secondary_node);
                    }
                }
                continue;
            }
            if fade_factor >= 0.8999999761581421 && fade_distance < range {
                let value = if fade_factor > 0.0 {
                    fade_distance / range
                } else {
                    1.0 - fade_distance / range
                };
                if value > 0.10000000149011612 {
                    if let Some(secondary_node) = secondary {
                        self.shadow_lights.move_before(node, secondary_node);
                    }
                    continue;
                }
            }
            if !detached {
                if !(fade_factor >= 0.8999999761581421 && fade_distance < range) {
                    let is_own = own_light.is_some_and(|own| Rc::ptr_eq(own, &entry));
                    if is_own {
                        self.shadow_lights.move_node_before(node, primary);
                    } else {
                        self.shadow_lights.move_before(node, primary);
                    }
                }
            }
        }
    }

    /// Adds a shadow light entry, deduplicating on the wrapped light:
    /// when an existing entry wraps the same light data, the new entry's
    /// cached-position flag is copied over, the existing entry's
    /// membership is rebuilt, and it is returned. Otherwise the entry is
    /// appended, receives a rendered texture when it casts shadows, its
    /// membership is rebuilt, and none is returned.
    pub fn add_shadow_light(
        &mut self,
        new_light: ShadowLightRef,
        root: Option<&mut MembershipRoot>,
        use_rendered_shadows: bool,
        texture_manager: &mut ShadowTextureManager,
    ) -> Option<ShadowLightRef> {
        let new_data = new_light.borrow().light.clone();
        let mut existing_found: Option<ShadowLightRef> = None;
        for existing in self.lights.entries_in_order() {
            let existing_data = existing.borrow().light.clone();
            let same = match (&existing_data, &new_data) {
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                _ => false,
            };
            if same {
                existing_found = Some(existing);
                break;
            }
        }
        if let Some(existing) = existing_found {
            let cached = new_light.borrow().has_cached_position;
            existing.borrow_mut().has_cached_position = cached;
            self.refresh_light_membership(&existing, root);
            return Some(existing);
        }
        self.lights.add_tail(new_light.clone());
        if new_light.borrow().cast_shadows {
            let texture = texture_manager.create_rendered_texture();
            let old = new_light.borrow_mut().texture.replace(texture);
            if let Some(old) = old {
                old.borrow_mut().dec_ref();
            }
            let _ = use_rendered_shadows;
        }
        self.refresh_light_membership(&new_light, root);
        None
    }

    /// Removes a light from this node: when the ambient light has a
    /// container owner, the object is first searched for in the container
    /// node's first container array (removing it where found) and in the
    /// second array's sub-containers. The light itself is then removed
    /// from the shadow light list when the node is a shadow container,
    /// and from the plain light list otherwise.
    pub fn remove_light_from_node(
        &mut self,
        node: &mut LightContainerNode,
        object_key: usize,
        light: &ShadowLightRef,
    ) {
        if self.ambient_light.borrow().light.is_some() {
            for container in &mut node.containers_a {
                if !container.is_empty() {
                    if let Some(index) = container.iter().position(|key| *key == object_key) {
                        container.remove(index);
                    }
                }
            }
            for container in &mut node.containers_b {
                if !container.is_empty() {
                    if let Some(index) = container.iter().position(|key| *key == object_key) {
                        container.remove(index);
                    }
                }
            }
        }
        if node.is_shadow_container {
            self.shadow_lights.remove_light(light);
        } else {
            self.lights.remove_light(light);
        }
    }

    /// Gate for membership rebuilds: only point entries with a cached
    /// position that are not shadow-enabled are considered; a detached
    /// light is detached outright, and a light whose cached position no
    /// longer matches its data position (and whose cull state is not the
    /// 0xff sentinel) re-caches the position and rebuilds.
    pub fn refresh_light_if_moved(
        &mut self,
        entry: &ShadowLightRef,
        root: Option<&mut MembershipRoot>,
    ) {
        let should_rebuild = {
            let mut entry_mut = entry.borrow_mut();
            if !(entry_mut.is_point_light
                && entry_mut.has_cached_position
                && !entry_mut.shadow_enabled)
            {
                return;
            }
            let data = match &entry_mut.light {
                Some(light) => light.borrow().clone(),
                None => return,
            };
            if (data.flags & LIGHT_FLAG_DETACHED) != 0 {
                entry_mut.detach_calls += 1;
                return;
            }
            if entry_mut.cached_position != data.position && entry_mut.cull_state != 0xff {
                entry_mut.cached_position = data.position;
                true
            } else {
                false
            }
        };
        if should_rebuild {
            self.refresh_light_membership(entry, root);
        }
    }

    /// Rebuilds one light entry's membership against the scene root.
    ///
    /// A detached light, or one whose fade value is below 0.05, is
    /// detached instead. Otherwise the entry records the root and
    /// refreshes itself. When the root is present and its item list is
    /// non-empty, the entry's affected sets are cleared and re-derived:
    /// items failing both membership tests lose the entry (and their
    /// sub-items' owners lose it too, for sub-items the entry does not
    /// track), while passing items gain it and register their sub-items
    /// and owners; the root's array items, loose sub-items and elements
    /// are registered as well. Otherwise the fallback route registers
    /// this node's own elements — all of them for a non-global node,
    /// only elements 3 and 6 for the global node — plus, when a root is
    /// present, every root element whose flag word is zero. A final
    /// registration closes the rebuild.
    pub fn refresh_light_membership(
        &mut self,
        entry: &ShadowLightRef,
        root: Option<&mut MembershipRoot>,
    ) {
        let key = entry.borrow().key();
        {
            let mut entry_mut = entry.borrow_mut();
            let data = match &entry_mut.light {
                Some(light) => light.borrow().clone(),
                None => return,
            };
            if (data.flags & LIGHT_FLAG_DETACHED) != 0 || data.fade_c4 < 0.05 {
                entry_mut.detach_calls += 1;
                return;
            }
            entry_mut.root_token = root.as_ref().map_or(0, |root| root.token);
            entry_mut.self_refresh_calls += 1;
        }
        // Registers one sub-item of the rebuild: the owner gains the key
        // when absent, and the entry records owner and sub-item.
        fn register_sub_item(
            entry_mut: &mut ShadowSceneLight,
            sub: &mut MembershipSubItem,
            key: usize,
        ) {
            if !sub.owner.light_keys.contains(&key) {
                sub.owner.light_keys.push(key);
            }
            let owner_id = sub.owner.id;
            if !entry_mut.affected_owners.contains(&owner_id) {
                entry_mut.register_affected_calls += 1;
                entry_mut.affected_owners.push(owner_id);
            }
            if !entry_mut.affected_sub_items.contains(&sub.id) {
                entry_mut.affected_sub_items.push(sub.id);
            }
        }
        let mut entry_mut = entry.borrow_mut();
        match root {
            Some(root) if !root.items.is_empty() => {
                entry_mut.affected_items.clear();
                entry_mut.affected_sub_items.clear();
                entry_mut.affected_owners.clear();
                for item in &mut root.items {
                    let index = item.light_keys.iter().position(|k| *k == key);
                    if !item.point_test_passes && !item.sphere_test_passes {
                        if index.is_some() {
                            item.light_keys.retain(|k| *k != key);
                            for sub in &mut item.sub_items {
                                if !entry_mut.affected_sub_items.contains(&sub.id) {
                                    sub.owner.light_keys.retain(|k| *k != key);
                                }
                            }
                        }
                    } else {
                        if index.is_none() {
                            item.light_keys.push(key);
                        }
                        for sub in &mut item.sub_items {
                            register_sub_item(&mut entry_mut, sub, key);
                        }
                        entry_mut.register_affected_calls += 1;
                        entry_mut.affected_items.push(item.id);
                    }
                }
                for _item in &root.array_items {
                    entry_mut.register_affected_calls += 1;
                }
                for sub in &mut root.loose_sub_items {
                    register_sub_item(&mut entry_mut, sub, key);
                }
                for element in &root.elements {
                    if element.is_some() {
                        entry_mut.register_affected_calls += 1;
                    }
                }
            }
            root => {
                if !self.is_global_scene_node {
                    for element in &self.own_elements {
                        if let Some(owner) = element {
                            if owner.vfn3_result.is_some() {
                                entry_mut.register_affected_calls += 1;
                            }
                        }
                    }
                } else {
                    if self.own_elements.len() > 3 {
                        if let Some(owner) = &self.own_elements[3] {
                            if owner.vfn3_result.is_some() {
                                entry_mut.register_affected_calls += 1;
                            }
                        }
                    }
                    if self.own_elements.len() > 6 {
                        if let Some(owner) = &self.own_elements[6] {
                            if owner.vfn3_result.is_some() {
                                entry_mut.register_affected_calls += 1;
                            }
                        }
                    }
                }
                if let Some(root) = root {
                    for element in &root.elements {
                        if let Some(owner) = element {
                            if owner.flag_18 == 0 {
                                entry_mut.register_affected_calls += 1;
                            }
                        }
                    }
                }
            }
        }
        entry_mut.register_affected_calls += 1;
    }

    /// Appends this node's viewer stats: the base class stats, the global
    /// object's header line, a "light count" line, and a
    /// "shadow light count" line counting entries whose shadow flag is
    /// set.
    pub fn append_light_stats(&self, strings: &mut Vec<String>, base_stats: &[String]) {
        strings.extend(base_stats.iter().cloned());
        strings.push(shadow_global_object().header_text.clone());
        let count = self.lights.count();
        strings.push(format!("light count = {}", count as u16));
        let mut shadow_light_count = 0i32;
        for i in 0..(count as u16) {
            if let Some(entry) = list_item_at(&self.lights, i as usize) {
                if entry.borrow().shadow_enabled {
                    shadow_light_count += 1;
                }
            }
        }
        strings.push(format!("shadow light count = {}", shadow_light_count));
    }

    /// Scene cull: runs the base cull, then — when a manager is present —
    /// marks every manager element (and the extra object) disabled, culls
    /// either the far groups with their light passes (normal modes on a
    /// non-special node) or the mode-appropriate group list, restores the
    /// saved flags while appending the previously enabled elements, and
    /// unmarks the extra object.
    pub fn cull(&mut self, process: &mut CullProcess, manager: Option<&mut SceneManager>) {
        process.base_cull_calls += 1;
        let manager = match manager {
            Some(manager) => manager,
            None => {
                process.base_append_calls += 1;
                return;
            }
        };
        let mut saved_flags: Vec<bool> = Vec::with_capacity(manager.elements.len());
        for element in &mut manager.elements {
            saved_flags.push((element.flags & OBJECT_FLAG_DISABLED) != 0);
            element.flags |= OBJECT_FLAG_DISABLED;
        }
        if let Some(extra) = &mut manager.extra {
            extra.flags |= OBJECT_FLAG_DISABLED;
        }
        if !self.special && process.mode != 1 && process.mode != 3 {
            for group in &mut manager.groups_far {
                group.cull_calls += 1;
                if !group.lights.is_empty() {
                    for entry in &mut group.lights {
                        if entry.object.passes_frustum {
                            entry.object.pass_calls += 1;
                            entry.object.cull_calls += 1;
                        }
                    }
                }
                process.state = 0;
            }
            for child in self.children.iter_mut().skip(4) {
                child.append_calls += 1;
                process.visible_keys.push(child.key);
            }
        } else {
            process.base_append_calls += 1;
            let groups = if process.mode == 1 || process.mode == 3 {
                &mut manager.groups_near
            } else {
                &mut manager.groups_far
            };
            for group in groups.iter_mut() {
                if !group.lights.is_empty() {
                    for entry in &mut group.lights {
                        if entry.object.passes_frustum {
                            entry.object.cull_calls += 1;
                        }
                    }
                }
                process.state = 0;
            }
        }
        for (index, element) in manager.elements.iter_mut().enumerate() {
            if !saved_flags[index] {
                element.flags &= !OBJECT_FLAG_DISABLED;
                element.append_calls += 1;
                process.visible_keys.push(element.key);
            }
        }
        if let Some(extra) = &mut manager.extra {
            extra.flags &= !OBJECT_FLAG_DISABLED;
        }
    }
}

/// Creates a shadow light entry for a source light: the entry's
/// cached-position flag is set first (so wrapping caches the position), a
/// fresh light data with the detached flag cleared is wrapped, shadow
/// casting is enabled, the secondary shadow flag is cleared, the entry
/// joins the owner's list, and one reference is dropped.
pub fn create_shadow_light(
    owner_list: &mut LightList,
    entry: ShadowLightRef,
    fresh_light: LightRef,
    renderer_level: i32,
    shadows_globally_enabled: bool,
    texture_manager: &mut ShadowTextureManager,
) -> ShadowLightRef {
    {
        let mut entry_mut = entry.borrow_mut();
        entry_mut.has_cached_position = true;
        fresh_light.borrow_mut().flags &= !LIGHT_FLAG_DETACHED;
        entry_mut.wrap_light(Some(fresh_light));
        entry_mut.set_shadow_enabled(
            true,
            renderer_level,
            shadows_globally_enabled,
            texture_manager,
        );
        entry_mut.shadow_flag_ed = false;
    }
    owner_list.add_tail(entry.clone());
    entry
}

/// State-and-plane check for one check-list entry: targets of type 3
/// or 1 pass at once. Otherwise, when an entry is present, a fresh clip
/// frustum record is initialised, the entry builds the frustum of the
/// pass point into it, and the judged object (reached through the
/// source's inner record, as in the eligibility pass) frustum-tests
/// the record; when the test succeeds the object's state is set to 2
/// and the check fails. All other paths pass.
pub fn check_proc_state_and_plane<J: EligibilityJudge>(
    source: &mut EligibilitySource<J>,
    point: Vec3,
    target: &EligibilityTarget,
    item: Option<&mut RectangleClip>,
) -> bool {
    if target.target_type == 3 || target.target_type == 1 {
        return true;
    }
    if let Some(item) = item {
        let mut record = ClipFrustum::new();
        item.build_frustum(point, &mut record);
        // The original dereferences the source's object chain
        // unconditionally here; the eligibility pass, the only caller,
        // has already established that the chain exists.
        if let Some(inner) = &mut source.inner {
            let object = &mut inner.object;
            if object.judge.frustum_test(&record) {
                object.state = 2;
                return false;
            }
        }
    }
    true
}

/// Eligibility pass over a search target: when the target type is not 1
/// or 3, the judged object's state is zero, and the source threshold
/// exceeds that state, the object's acceptance test runs with the
/// target's payload and the state becomes 1 on acceptance or 2 on
/// rejection. On acceptance, the check list is walked in order and the
/// walk stops at the first type-1 entry whose state-and-plane check
/// fails.
pub fn process_target_if_eligible<J: EligibilityJudge>(
    source: &mut EligibilitySource<J>,
    point: Vec3,
    target: &EligibilityTarget,
    check_list: &mut [RectangleClip],
) {
    let accepted = {
        let inner = match &mut source.inner {
            Some(inner) => inner,
            None => return,
        };
        let object = &mut inner.object;
        let state = object.state;
        if target.target_type != 1
            && target.target_type != 3
            && state == 0
            && source.threshold > state as u16
        {
            let accepted = object.judge.acceptance_test(&target.payload);
            object.state = if accepted { 1 } else { 2 };
            accepted
        } else {
            false
        }
    };
    if accepted {
        for item in check_list.iter_mut() {
            if item.item_type == 1
                && !check_proc_state_and_plane(source, point, target, Some(item))
            {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    /// Test double for the judged object's virtual tests: records the
    /// payloads and frustum masks it was called with and answers from
    /// scripted results.
    #[derive(Debug, Default)]
    struct ScriptedJudge {
        accept: bool,
        frustum_results: RefCell<VecDeque<bool>>,
        accept_calls: RefCell<Vec<u32>>,
        frustum_masks: RefCell<Vec<u32>>,
    }

    impl ScriptedJudge {
        fn new(accept: bool, frustum_results: &[bool]) -> Self {
            ScriptedJudge {
                accept,
                frustum_results: RefCell::new(frustum_results.iter().copied().collect()),
                accept_calls: RefCell::new(Vec::new()),
                frustum_masks: RefCell::new(Vec::new()),
            }
        }
    }

    impl EligibilityJudge for ScriptedJudge {
        fn acceptance_test(&self, payload: &EligibilityPayload) -> bool {
            self.accept_calls.borrow_mut().push(payload.word);
            self.accept
        }

        fn frustum_test(&self, frustum: &ClipFrustum) -> bool {
            self.frustum_masks.borrow_mut().push(frustum.active_planes);
            self.frustum_results
                .borrow_mut()
                .pop_front()
                .unwrap_or(false)
        }
    }

    fn identity_clip(item_type: u32) -> RectangleClip {
        RectangleClip {
            item_type,
            center: Vec3::ZERO,
            half_width: 2.0,
            half_height: 1.0,
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            ..RectangleClip::default()
        }
    }

    fn eligibility_source(
        threshold: u16,
        state: u32,
        judge: ScriptedJudge,
    ) -> EligibilitySource<ScriptedJudge> {
        EligibilitySource {
            threshold,
            inner: Some(EligibilityInner {
                object: EligibilityObject { state, judge },
            }),
        }
    }

    fn target(target_type: u32) -> EligibilityTarget {
        EligibilityTarget {
            target_type,
            payload: EligibilityPayload { word: 7 },
        }
    }

    #[test]
    fn shadow_clip_plane_from_points_and_sides() {
        let plane = ClipPlane::from_points(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
        );
        assert_eq!(plane.normal, Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(plane.constant, 0.0);
        assert_eq!(plane.which_side(Vec3::new(0.0, 0.0, 1.0)), 1);
        assert_eq!(plane.which_side(Vec3::new(0.0, 0.0, -1.0)), 2);
        assert_eq!(plane.which_side(Vec3::new(5.0, 5.0, 0.0)), 0);
    }

    #[test]
    fn shadow_rectangle_clip_corners_and_cache() {
        let mut clip = identity_clip(1);
        let corners = clip.corners();
        assert_eq!(corners[0], Vec3::new(2.0, 0.0, 1.0));
        assert_eq!(corners[1], Vec3::new(2.0, 0.0, -1.0));
        assert_eq!(corners[2], Vec3::new(-2.0, 0.0, -1.0));
        assert_eq!(corners[3], Vec3::new(-2.0, 0.0, 1.0));
        // While the clip is unchanged the cached corners are returned,
        // even if the clip's fields were moved in the meantime.
        clip.center = Vec3::new(100.0, 0.0, 0.0);
        assert_eq!(clip.corners(), corners);
    }

    #[test]
    fn shadow_rectangle_clip_frustum_branches_and_masks() {
        // Point on the zero-distance side of the clip plane: the first
        // (unswapped) winding is used.
        let mut clip = identity_clip(1);
        let mut frustum = ClipFrustum::new();
        clip.build_frustum(Vec3::new(0.0, 0.0, 5.0), &mut frustum);
        assert_eq!(frustum.active_planes, 0x3d);
        assert_eq!(frustum.planes[1], ClipPlane::default());
        assert_eq!(frustum.planes[0].normal, Vec3::new(0.0, 8.0, 0.0));
        assert_eq!(frustum.planes[2].normal, Vec3::new(0.0, 4.0, 0.0));
        let first_branch_plane0 = frustum.planes[0];
        // Point on the positive side: the swapped winding is used, so
        // plane 0 runs the other way and the side planes differ.
        let mut clip = identity_clip(1);
        let mut frustum = ClipFrustum::new();
        clip.build_frustum(Vec3::new(0.0, 5.0, 0.0), &mut frustum);
        assert_eq!(frustum.active_planes, 0x3d);
        assert_eq!(frustum.planes[0].normal, -first_branch_plane0.normal);
        assert_eq!(frustum.planes[2].normal, Vec3::new(-10.0, -4.0, 0.0));
        // Edge-open flags clear their side planes' active bits.
        let mut clip = identity_clip(1);
        clip.edge_open = [true, false, true, false];
        let mut frustum = ClipFrustum::new();
        clip.build_frustum(Vec3::new(0.0, 0.0, 5.0), &mut frustum);
        assert_eq!(frustum.active_planes, 0x3d & !4 & !0x10);
    }

    #[test]
    fn shadow_rectangle_clip_frustum_cache() {
        let mut clip = identity_clip(1);
        let point = Vec3::new(0.0, 0.0, 5.0);
        let mut first = ClipFrustum::new();
        clip.build_frustum(point, &mut first);
        // Same point on an unchanged clip: the cached frustum is
        // copied even though the clip's extents changed underneath.
        clip.half_width = 9.0;
        let mut second = ClipFrustum::new();
        clip.build_frustum(point, &mut second);
        assert_eq!(second, first);
        // A different point rebuilds the frustum.
        let mut third = ClipFrustum::new();
        clip.build_frustum(Vec3::new(0.0, 5.0, 0.0), &mut third);
        assert_ne!(third, first);
    }

    #[test]
    fn shadow_check_proc_state_and_plane_branches() {
        // Types 3 and 1 pass at once, without any frustum test.
        for target_type in [3, 1] {
            let mut source = eligibility_source(1, 0, ScriptedJudge::new(true, &[]));
            let mut clip = identity_clip(1);
            assert!(check_proc_state_and_plane(
                &mut source,
                Vec3::ZERO,
                &target(target_type),
                Some(&mut clip)
            ));
            let object = &source.inner.as_ref().unwrap().object;
            assert!(object.judge.frustum_masks.borrow().is_empty());
            assert_eq!(object.state, 0);
        }
        // No entry present: passes, no frustum test.
        let mut source = eligibility_source(1, 0, ScriptedJudge::new(true, &[]));
        assert!(check_proc_state_and_plane::<ScriptedJudge>(
            &mut source,
            Vec3::ZERO,
            &target(2),
            None
        ));
        assert!(source
            .inner
            .as_ref()
            .unwrap()
            .object
            .judge
            .frustum_masks
            .borrow()
            .is_empty());
        // Frustum test fails to intersect: passes, state untouched, and
        // the judge saw the built frustum's mask.
        let mut source = eligibility_source(1, 0, ScriptedJudge::new(true, &[false]));
        let mut clip = identity_clip(1);
        assert!(check_proc_state_and_plane(
            &mut source,
            Vec3::new(0.0, 0.0, 5.0),
            &target(2),
            Some(&mut clip)
        ));
        let object = &source.inner.as_ref().unwrap().object;
        assert_eq!(object.state, 0);
        assert_eq!(*object.judge.frustum_masks.borrow(), vec![0x3d]);
        // Frustum test intersects: the check fails and the object's
        // state is set to 2.
        let mut source = eligibility_source(1, 0, ScriptedJudge::new(true, &[true]));
        let mut clip = identity_clip(1);
        assert!(!check_proc_state_and_plane(
            &mut source,
            Vec3::new(0.0, 0.0, 5.0),
            &target(2),
            Some(&mut clip)
        ));
        assert_eq!(source.inner.as_ref().unwrap().object.state, 2);
    }

    #[test]
    fn shadow_process_target_gate_and_rejection() {
        // Types 1 and 3 never reach the acceptance test.
        for target_type in [1, 3] {
            let mut source = eligibility_source(1, 0, ScriptedJudge::new(true, &[]));
            process_target_if_eligible(
                &mut source,
                Vec3::ZERO,
                &target(target_type),
                &mut [],
            );
            let object = &source.inner.as_ref().unwrap().object;
            assert!(object.judge.accept_calls.borrow().is_empty());
            assert_eq!(object.state, 0);
        }
        // A nonzero state, or a threshold that does not exceed it,
        // keeps the pass out as well.
        for (threshold, state) in [(1u16, 5u32), (0u16, 0u32)] {
            let mut source = eligibility_source(threshold, state, ScriptedJudge::new(true, &[]));
            process_target_if_eligible(&mut source, Vec3::ZERO, &target(2), &mut []);
            let object = &source.inner.as_ref().unwrap().object;
            assert!(object.judge.accept_calls.borrow().is_empty());
            assert_eq!(object.state, state);
        }
        // Rejection: state becomes 2 and the check list is not walked.
        let mut source = eligibility_source(1, 0, ScriptedJudge::new(false, &[]));
        let mut list = [identity_clip(1)];
        process_target_if_eligible(
            &mut source,
            Vec3::new(0.0, 0.0, 5.0),
            &target(2),
            &mut list,
        );
        let object = &source.inner.as_ref().unwrap().object;
        assert_eq!(*object.judge.accept_calls.borrow(), vec![7]);
        assert_eq!(object.state, 2);
        assert!(object.judge.frustum_masks.borrow().is_empty());
        // No inner record: the pass returns without doing anything.
        let mut source: EligibilitySource<ScriptedJudge> = EligibilitySource {
            threshold: 1,
            inner: None,
        };
        process_target_if_eligible(&mut source, Vec3::ZERO, &target(2), &mut []);
        assert!(source.inner.is_none());
    }

    #[test]
    fn shadow_process_target_acceptance_walks_check_list_in_order() {
        // Accepted: state becomes 1, then the walk runs the
        // state-and-plane check for type-1 entries only, in order, and
        // stops at the first failure (which sets the state to 2).
        let judge = ScriptedJudge::new(true, &[false, true, true]);
        let mut source = eligibility_source(1, 0, judge);
        let mut list = [
            identity_clip(2),
            identity_clip(1),
            identity_clip(1),
            identity_clip(1),
        ];
        process_target_if_eligible(
            &mut source,
            Vec3::new(0.0, 0.0, 5.0),
            &target(2),
            &mut list,
        );
        let object = &source.inner.as_ref().unwrap().object;
        assert_eq!(*object.judge.accept_calls.borrow(), vec![7]);
        // Two checks ran (the type-2 entry was skipped, the fourth
        // entry was never reached after the second check failed).
        assert_eq!(object.judge.frustum_masks.borrow().len(), 2);
        assert_eq!(object.state, 2);
        // Accepted with every check passing: the state stays 1.
        let judge = ScriptedJudge::new(true, &[false, false]);
        let mut source = eligibility_source(1, 0, judge);
        let mut list = [identity_clip(1), identity_clip(1)];
        process_target_if_eligible(
            &mut source,
            Vec3::new(0.0, 0.0, 5.0),
            &target(2),
            &mut list,
        );
        let object = &source.inner.as_ref().unwrap().object;
        assert_eq!(object.judge.frustum_masks.borrow().len(), 2);
        assert_eq!(object.state, 1);
    }
}
