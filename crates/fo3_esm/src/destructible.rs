//! Stage-component and ranked-selection bodies: the random range
//! helpers, the form-type switch that locates a form's stage
//! component, the stage list scans built on it, the component
//! element copy, the projection transpose, the ranked table
//! selections, and the small handle/node helpers.

use crate::plugin_file::round_up_float;

/// One divided-by-2^32 unit, the scale applied to a raw 32-bit
/// random value.
const RANDOM_SCALE: f64 = 2.3283064365386963e-10;

/// A random float in `[minimum, maximum)`: the generator's next
/// 32-bit value (drawn with the all-ones bound) is converted to a
/// double exactly, then `minimum + (maximum - minimum) * value *
/// scale` is evaluated in double precision and stored as a float.
pub fn random_range(next_random: &dyn Fn() -> u32, minimum: f32, maximum: f32) -> f32 {
    let value = next_random() as f64;
    (minimum as f64 + (maximum as f64 - minimum as f64) * value * RANDOM_SCALE) as f32
}

/// The same range computation drawing from the shared generator
/// singleton instead of a generator instance.
pub fn random_range_shared(next_random: &dyn Fn() -> u32, lower: f32, upper: f32) -> f32 {
    let value = next_random() as f64;
    (lower as f64 + (upper as f64 - lower as f64) * value * RANDOM_SCALE) as f32
}

/// The address of a form's stage component, selected by the type
/// byte stored in the form: each listed type yields the form
/// address plus a fixed offset (two types go through a secondary
/// base adjustment with its own null check), and every other type
/// — or a null form — yields 0.
pub fn stage_component_address(form_address: usize, form_type: u8) -> usize {
    if form_address == 0 {
        return 0;
    }
    match form_type {
        29 | 30 => form_address + 0x94,
        47 => form_address + 0xa4,
        40 => form_address + 0xb4,
        31 | 46 | 50 => form_address + 0x84,
        27 => form_address + 0x7c,
        26 => form_address + 0x144,
        25 => form_address + 0x9c,
        24 => form_address + 0x14c,
        21 | 22 | 23 | 28 | 39 => form_address + 0x68,
        41 => form_address + 0x88,
        34 => {
            let adjusted = form_address.wrapping_sub(0x14);
            if adjusted == 0 {
                0
            } else {
                adjusted + 0x0c
            }
        }
        37 => form_address + 0x54,
        38 => {
            let adjusted = form_address.wrapping_sub(0x0c);
            if adjusted == 0 {
                0
            } else {
                adjusted + 0x74
            }
        }
        51 => form_address + 0x58,
        42 | 43 => form_address + 0x104,
        _ => 0,
    }
}

/// One stage entry: a value byte and a level byte at the start,
/// a flag byte, and dwords at the fixed offsets the stage scans
/// read (the last of them is the entry's key / effect value).
#[derive(Clone, Copy, Default)]
pub struct StageEntry {
    pub value: u8,
    pub level: u8,
    pub flag_byte: u8,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_14: u32,
}

/// A stage list header: a total dword followed by the entries
/// (the original count is a byte at a fixed offset; the entry
/// vector's length carries it).
#[derive(Clone, Default)]
pub struct StageList {
    pub total: i32,
    pub entries: Vec<Option<StageEntry>>,
}

/// The stage component located by `stage_component_address`; it
/// holds at most one stage list.
#[derive(Clone, Default)]
pub struct StageComponent {
    pub list: Option<StageList>,
}

/// The index of the stage entry whose key dword equals `key`:
/// -1 when the component or its list is missing, and -1 on a
/// miss. Present entries are dereferenced unconditionally by the
/// original, so a missing entry panics here.
pub fn stage_index_of_key(component: Option<&StageComponent>, key: u32) -> i32 {
    let Some(component) = component else {
        return -1;
    };
    let Some(list) = component.list.as_ref() else {
        return -1;
    };
    for (index, entry) in list.entries.iter().enumerate() {
        if entry.unwrap().field_14 == key {
            return index as i32;
        }
    }
    -1
}

/// The key dword of the stage entry at `index`: 0 when the
/// component or its list is missing, when the index is -1, or
/// when the index is not below the entry count.
pub fn stage_value_at(component: Option<&StageComponent>, index: i32) -> u32 {
    let Some(component) = component else {
        return 0;
    };
    if index == -1 {
        return 0;
    }
    let Some(list) = component.list.as_ref() else {
        return 0;
    };
    if index < list.entries.len() as i32 {
        return list.entries[index as usize].unwrap().field_14;
    }
    0
}

impl StageComponent {
    /// Whether any stage entry is active: an entry counts when
    /// any of its three dwords is non-zero or its flag byte has
    /// bit 1 set; missing entries are skipped, and a missing
    /// list is inactive.
    pub fn has_active_stage(&self) -> bool {
        let Some(list) = self.list.as_ref() else {
            return false;
        };
        for entry in &list.entries {
            if let Some(entry) = entry {
                if entry.field_14 != 0
                    || entry.field_08 != 0
                    || entry.field_0c != 0
                    || (entry.flag_byte & 2) != 0
                {
                    return true;
                }
            }
        }
        false
    }

    /// The component's scaled total for an object: when the
    /// object's active test passes, the object's own scaled
    /// amount (read through the sub-object at a fixed offset,
    /// called with 0x10) converted to an integer with truncation
    /// toward zero and taken as its low dword; otherwise the
    /// total dword read through the component's list pointer
    /// (dereferenced unconditionally by the original, so a
    /// missing list panics here).
    pub fn scaled_total(&self, object: &dyn ScaledObject) -> u32 {
        if object.is_active() {
            (object.scaled_amount() as i64) as u32
        } else {
            self.list.as_ref().unwrap().total as u32
        }
    }
}

/// The two virtual calls the scaled-total body makes on the
/// object it is asked about.
pub trait ScaledObject {
    /// The object's active test (a boolean virtual call).
    fn is_active(&self) -> bool;
    /// The scaled amount from the object's sub-object, called
    /// with the constant 0x10.
    fn scaled_amount(&self) -> f32;
}

/// Whether the form behind `component` has an active stage:
/// false when the component lookup found nothing, otherwise the
/// component's own active-stage test.
pub fn form_has_active_stage(component: Option<&StageComponent>) -> bool {
    match component {
        None => false,
        Some(component) => component.has_active_stage(),
    }
}

/// An object the stage scans query: its form's stage component,
/// a timer value, the scaled-total virtual pair, and the calls
/// the stage-apply bodies make.
pub trait LeveledObject: ScaledObject {
    /// The stage component of this object's form, resolved
    /// through the form-type switch; `None` when the switch
    /// found no component.
    fn stage_component(&self) -> Option<&StageComponent>;
    /// The object's timer value (the sentinel -1.0 means unset).
    fn timer_value(&self) -> f32;
    /// Whether the object currently has a 3D representation.
    fn has_3d(&self) -> bool;
    /// The object's 3D node token, fetched fresh at each call.
    fn node_token(&self) -> usize;
    /// Sets the object's timer value.
    fn set_timer_value(&mut self, value: f32);
    /// The object's apply virtual call, invoked with (0, 1).
    fn apply_virtual(&mut self);
    /// Starts an effect on the object with the given effect
    /// value and the object's stored token.
    fn start_effect(&mut self, effect: u32, token: u32);
    /// The dword stored in the object that effect calls carry.
    fn token(&self) -> u32;
}

/// The round-up conversion shared by the stage scans: the
/// rounded float truncated to an integer, taken as its low byte.
fn stage_limit(scaled: f32) -> u8 {
    (round_up_float(scaled) as i32) as u8
}

/// The index of the first stage whose level is below the limit
/// derived from the object's timer value: -1 when the object,
/// its component, or its list is missing, or when the timer is
/// unset (-1.0); otherwise the entry count when no stage is
/// below the limit. The scaled value is
/// `(time * 100.0) / scaled_total` in double precision, stored
/// as a float before the round-up conversion.
pub fn stage_index_for_object(object: Option<&dyn LeveledObject>) -> i32 {
    let Some(object) = object else {
        return -1;
    };
    let Some(component) = object.stage_component() else {
        return -1;
    };
    let Some(list) = component.list.as_ref() else {
        return -1;
    };
    let time = object.timer_value();
    if time == -1.0 {
        return -1;
    }
    let scaled = ((time as f64 * 100.0) / (component.scaled_total(object) as f64)) as f32;
    let limit = stage_limit(scaled);
    for (index, entry) in list.entries.iter().enumerate() {
        if entry.unwrap().level < limit {
            return index as i32;
        }
    }
    list.entries.len() as i32
}

/// The stage value for an amount: 0 when the object is missing
/// or the amount is zero, when the component or list is missing;
/// otherwise the stored dword of the last stage whose level is
/// not below the limit derived from the amount (0 when the
/// first stage is already below it). The scaled value is
/// `(value * 100.0) / scaled_total` in double precision, stored
/// as a float before the round-up conversion.
pub fn stage_value_for_object(object: Option<&dyn LeveledObject>, value: f32) -> u32 {
    let mut result = 0;
    if let Some(object) = object {
        if value != 0.0 {
            if let Some(component) = object.stage_component() {
                if let Some(list) = component.list.as_ref() {
                    let scaled =
                        ((value as f64 * 100.0) / (component.scaled_total(object) as f64)) as f32;
                    let limit = stage_limit(scaled);
                    for entry in &list.entries {
                        let entry = entry.unwrap();
                        if entry.level < limit {
                            break;
                        }
                        result = entry.field_04;
                    }
                }
            }
        }
    }
    result
}

/// The nested heap object a component element can hold: it is
/// released through one virtual slot (called with 1) and copied
/// through another.
pub trait NestedObject {
    /// Releases this object; the argument is the constant 1.
    fn release(&mut self, argument: u32);
    /// Copies the source object's state into this one.
    fn copy_from(&mut self, source: &dyn NestedObject);
}

/// One component element: three bytes, four dwords, and an
/// optional nested heap object, in a 24-byte layout.
pub struct ComponentElement {
    pub byte_0: u8,
    pub byte_1: u8,
    pub byte_2: u8,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
    pub nested: Option<Box<dyn NestedObject>>,
}

impl ComponentElement {
    /// A zeroed element, as the element factory produces.
    pub fn zeroed() -> Self {
        ComponentElement {
            byte_0: 0,
            byte_1: 0,
            byte_2: 0,
            field_04: 0,
            field_08: 0,
            field_0c: 0,
            field_10: 0,
            nested: None,
        }
    }

    /// Copies another element into this one: the scalar fields
    /// in the original's order (byte at +1, dword at +4, byte at
    /// +0, byte at +2, then the dwords at +8, +0x0c, +0x10); a
    /// held nested object is released with 1 and cleared; a
    /// source nested object is recreated through the factory and
    /// copied from the source's. A missing source copies nothing.
    pub fn copy_from(
        &mut self,
        source: Option<&ComponentElement>,
        make_nested: &dyn Fn() -> Box<dyn NestedObject>,
    ) {
        let Some(source) = source else {
            return;
        };
        self.byte_1 = source.byte_1;
        self.field_04 = source.field_04;
        self.byte_0 = source.byte_0;
        self.byte_2 = source.byte_2;
        self.field_08 = source.field_08;
        self.field_0c = source.field_0c;
        self.field_10 = source.field_10;
        if let Some(mut nested) = self.nested.take() {
            nested.release(1);
        }
        if let Some(source_nested) = source.nested.as_deref() {
            let mut nested = make_nested();
            nested.copy_from(source_nested);
            self.nested = Some(nested);
        }
    }
}

/// Builds `count` zeroed component elements; a zero count
/// yields no array at all.
pub fn make_component_elements(count: u8) -> Option<Vec<ComponentElement>> {
    if count == 0 {
        return None;
    }
    Some((0..count).map(|_| ComponentElement::zeroed()).collect())
}

/// A nine-element projection matrix stored by rows.
#[derive(Clone, Copy, Default)]
pub struct ProjectionMatrix {
    pub elements: [f32; 9],
}

impl ProjectionMatrix {
    /// The transposed matrix: the result's rows are the source's
    /// columns, element for element.
    pub fn transposed(&self) -> ProjectionMatrix {
        let s = &self.elements;
        ProjectionMatrix {
            elements: [s[0], s[3], s[6], s[1], s[4], s[7], s[2], s[5], s[8]],
        }
    }
}

/// A bound value with its state: the value at the first offset
/// is used unchanged when the state's flag bit 0 is set, and is
/// multiplied by the supplied global scale otherwise. The second
/// value is a plain threshold value.
#[derive(Clone, Copy, Default)]
pub struct BoundData {
    pub bound: f32,
    pub threshold: f32,
    pub state_flags: u32,
}

impl BoundData {
    /// This data's effective bound under the global scale.
    pub fn effective_bound(&self, scale: f32) -> f32 {
        scaled_bound(self.bound, self.state_flags, scale)
    }
}

/// The effective bound of a single value under its state flags
/// and the global scale: unchanged when flag bit 0 is set,
/// multiplied by the scale otherwise.
pub fn scaled_bound(value: f32, state_flags: u32, scale: f32) -> f32 {
    if (state_flags & 1) != 0 {
        value
    } else {
        value * scale
    }
}

/// A handle whose only state is a zeroed dword.
#[derive(Clone, Copy, Default)]
pub struct ZeroedHandle {
    pub field_04: u32,
}

impl ZeroedHandle {
    /// A new handle: the (ownership-model) vtable install is not
    /// carried as data; the dword starts at zero.
    pub fn new() -> Self {
        ZeroedHandle { field_04: 0 }
    }
}

/// Applies the stage walk to an object: false when the object
/// has no 3D representation; when the timer is unset (-1.0),
/// false unless forced, in which case the walk runs with value
/// 0; otherwise the value is the last non-zero value byte among
/// the stages not below the limit derived from the timer, and
/// value 0 without force is false. The walk itself is the
/// host's scene operation, called with a freshly fetched node
/// token and the value; success returns true.
pub fn apply_stage_walk(
    component: &StageComponent,
    object: &dyn LeveledObject,
    force: bool,
    apply: &dyn Fn(usize, u32),
) -> bool {
    if !object.has_3d() {
        return false;
    }
    let time = object.timer_value();
    let mut value: u32 = 0;
    if time == -1.0 {
        if !force {
            return false;
        }
    } else {
        let list = component.list.as_ref().unwrap();
        let scaled = ((time as f64 * 100.0) / (list.total as u32 as f64)) as f32;
        let limit = stage_limit(scaled);
        for entry in &list.entries {
            let entry = entry.unwrap();
            if entry.level < limit {
                break;
            }
            if entry.value != 0 {
                value = entry.value as u32;
            }
        }
        if value == 0 && !force {
            return false;
        }
    }
    apply(object.node_token(), value);
    true
}

/// Clamps an object to its current stage: nothing happens when
/// the timer is unset (-1.0). The percentage is
/// `(100.0 * health) / maximum` in double precision stored as a
/// float (maximum is the list total converted to a float), and
/// its round-up byte drives a scan that remembers the previous
/// stage's stored dword (breaking when a below-limit threshold
/// is met with none remembered), the last non-zero effect dword
/// below the limit, and the last threshold seen. When the final
/// threshold is below the value, the timer is set to
/// `threshold / 100 * maximum` in double precision stored as a
/// float (maximum is already the float-rounded total, so its
/// double conversion is exact), a remembered effect fires the
/// object's apply virtual call and its effect start, and the
/// stage walk is applied with force off.
pub fn clamp_object_to_stage(
    component: &StageComponent,
    object: &mut dyn LeveledObject,
    apply: &dyn Fn(usize, u32),
) {
    let health = object.timer_value();
    if health == -1.0 {
        return;
    }
    let list = component.list.as_ref().unwrap();
    let maximum = (list.total as u32 as f64) as f32;
    let percent = ((health as f64 * 100.0) / (maximum as f64)) as f32;
    let value = stage_limit(percent);
    let mut remembered: u32 = 0;
    let mut enabled: u8 = 100;
    let mut effect: u32 = 0;
    for entry in &list.entries {
        let entry = entry.unwrap();
        let current = entry.level;
        if current < value {
            if remembered == 0 {
                break;
            }
            if entry.field_14 != 0 {
                effect = entry.field_14;
            }
        }
        remembered = entry.field_04;
        enabled = current;
    }
    if enabled < value {
        object.set_timer_value(((enabled as f64 / 100.0) * (maximum as f64)) as f32);
        if effect != 0 {
            object.apply_virtual();
            let token = object.token();
            object.start_effect(effect, token);
        }
        apply_stage_walk(component, &*object, false, apply);
    }
}

/// An object in a markable subtree: an optional kind code (the
/// host resolves it through the object's info chain), a flags
/// dword, and the child objects of its node, when it has one.
pub struct MarkableObject {
    pub kind: Option<u32>,
    pub flags: u32,
    pub children: Option<Vec<MarkableObject>>,
}

/// Marks a subtree whose kind matches: when the object's kind
/// code, masked to seven bits, equals 0x13, the object's flags
/// gain bit 0 and the result is true without descending;
/// otherwise every child object is visited in order and the
/// result is whether any of them matched. A missing object is
/// false.
pub fn mark_kind_subtree(object: Option<&mut MarkableObject>) -> bool {
    let Some(object) = object else {
        return false;
    };
    if let Some(kind) = object.kind {
        if (kind & 0x7f) == 0x13 {
            object.flags |= 1;
            return true;
        }
    }
    let mut found = false;
    if let Some(children) = object.children.as_mut() {
        for child in children.iter_mut() {
            if mark_kind_subtree(Some(child)) {
                found = true;
            }
        }
    }
    found
}

/// One ranked entry: a rank byte, a count dword, and an
/// optional data object.
#[derive(Clone, Default)]
pub struct RankedEntry {
    pub rank: u8,
    pub count: u32,
    pub data: Option<BoundData>,
}

/// A ranked table header: a total dword and the entries (the
/// original count is a byte at a fixed offset; the entry
/// vector's length carries it).
#[derive(Clone, Default)]
pub struct RankedTable {
    pub total: i32,
    pub entries: Vec<RankedEntry>,
}

/// The owner of a ranked table, reached through a pointer the
/// selection bodies dereference unconditionally (a missing
/// table panics here).
#[derive(Clone, Default)]
pub struct RankedOwner {
    pub table: Option<RankedTable>,
}

/// Selects the first ranked entry below the rank limit whose
/// data clears both minima (its effective bound against the
/// first, its threshold value against the second): the result
/// is `(rank / 100.0) * total` in double precision stored as a
/// float, and the entry's data is written to `selected` when a
/// slot is given. No qualifying entry yields -1.0.
pub fn select_ranked(
    owner: &RankedOwner,
    rank_limit: u8,
    minimum_bound: f32,
    minimum_threshold: f32,
    scale: f32,
    selected: Option<&mut Option<BoundData>>,
) -> f32 {
    let table = owner.table.as_ref().unwrap();
    for entry in &table.entries {
        if entry.rank < rank_limit {
            if let Some(data) = &entry.data {
                if data.effective_bound(scale) >= minimum_bound
                    && data.threshold >= minimum_threshold
                {
                    let result =
                        ((entry.rank as f64 / 100.0) * (table.total as u32 as f64)) as f32;
                    if let Some(selected) = selected {
                        *selected = Some(*data);
                    }
                    return result;
                }
            }
        }
    }
    -1.0
}

/// The weighted stage value over a ranked table: starting from
/// `prev = total * level / 100.0` (stored as a float) and a
/// zero previous count, each entry below the level contributes
/// `(prev - cur) / prev_count` to the running sum (kept as a
/// float, the step evaluated in double precision) — but an
/// entry below the level met with a zero previous count ends
/// the scan at -1.0, as does reaching the end. An entry whose
/// data clears both minima returns the sum at once, writing the
/// data to `out` when a slot is given. Every entry, processed
/// or skipped, leaves its count as the next previous count.
pub fn weighted_stage_value(
    owner: &RankedOwner,
    level: u8,
    minimum_value: f32,
    minimum_threshold: f32,
    scale: f32,
    out: Option<&mut Option<BoundData>>,
) -> f32 {
    let table = owner.table.as_ref().unwrap();
    let mut sum: f32 = 0.0;
    let mut prev: f32 = (((table.total as u32 as f64) * (level as f64)) / 100.0) as f32;
    let mut prev_count: u32 = 0;
    for entry in &table.entries {
        if entry.rank < level {
            if prev_count == 0 {
                return -1.0;
            }
            let cur: f32 = (((table.total as u32 as f64) * (entry.rank as f64)) / 100.0) as f32;
            sum = (((prev as f64 - cur as f64) / (prev_count as f64)) + sum as f64) as f32;
            prev = cur;
            if let Some(data) = &entry.data {
                if data.effective_bound(scale) >= minimum_value
                    && data.threshold >= minimum_threshold
                {
                    if let Some(out) = out {
                        *out = Some(*data);
                    }
                    return sum;
                }
            }
        }
        prev_count = entry.count;
    }
    -1.0
}

/// The inner counted object of a reference target: its own
/// count, destroyed through a host call when a release brings
/// it to zero.
#[derive(Clone, Copy, Default)]
pub struct CountedInner {
    pub count: i32,
}

/// A reference target: a count and an optional inner object.
#[derive(Clone, Copy, Default)]
pub struct CountedTarget {
    pub count: i32,
    pub inner: Option<CountedInner>,
}

/// A handle holding at most one reference target.
#[derive(Clone, Copy, Default)]
pub struct RefHandle {
    pub target: Option<CountedTarget>,
}

/// Releases a reference handle: nothing happens when there is
/// no target or the target has no inner object. The target's
/// count is decremented (interlocked in the original); while
/// it stays positive nothing more happens. At zero or below,
/// the inner object's count is decremented, the destroy call
/// runs when that reaches zero, and the inner pointer is
/// cleared either way.
pub fn release_ref_handle(handle: &mut RefHandle, destroy: &dyn Fn(&CountedInner)) {
    let Some(target) = handle.target.as_mut() else {
        return;
    };
    if target.inner.is_none() {
        return;
    }
    target.count = target.count.wrapping_sub(1);
    if target.count > 0 {
        return;
    }
    if let Some(inner) = target.inner.as_mut() {
        inner.count = inner.count.wrapping_sub(1);
        if inner.count == 0 {
            destroy(inner);
        }
    }
    target.inner = None;
}

/// A holder for a single callback pointer and two dwords.
#[derive(Clone, Copy, Default)]
pub struct CallbackHolder {
    pub callback: Option<u32>,
    pub field_08: u32,
    pub field_0c: u32,
}

impl CallbackHolder {
    /// Releases the held callback through the host's free
    /// function, then clears the callback and both dwords (in
    /// the original's order: callback, +0x0c, +0x08). With no
    /// callback held, nothing changes.
    pub fn release_callback(&mut self, free: &dyn Fn(u32)) {
        if let Some(callback) = self.callback {
            free(callback);
            self.callback = None;
            self.field_0c = 0;
            self.field_08 = 0;
        }
    }
}

/// A lazily built node: a dword, two bytes, and three dwords in
/// a 20-byte layout, all zero at construction.
#[derive(Clone, Copy, Default)]
pub struct LazyNode {
    pub field_00: u32,
    pub byte_04: u8,
    pub byte_05: u8,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
}

impl LazyNode {
    /// A zeroed node, as the allocation produces.
    pub fn zeroed() -> Self {
        LazyNode::default()
    }
}

/// A holder that builds its node on first use.
#[derive(Clone, Copy, Default)]
pub struct LazyNodeHolder {
    pub node: Option<LazyNode>,
}

impl LazyNodeHolder {
    /// Ensures the node exists: when it does not, the allocator
    /// is asked for one (a failed allocation leaves the holder
    /// empty, as in the original).
    pub fn ensure_node(&mut self, allocate: &dyn Fn() -> Option<LazyNode>) {
        if self.node.is_none() {
            self.node = allocate();
        }
    }
}

/// An object that may expose a scene node.
pub struct SceneObject {
    pub node: Option<Box<SceneNode>>,
}

/// A scene node: an identity token, an optional name pointer,
/// and its child objects.
pub struct SceneNode {
    pub token: usize,
    pub name: Option<usize>,
    pub children: Vec<SceneObject>,
}

/// The output of the name walk: node tokens appended one slot
/// at a time (the append-index call of the original is the
/// reservation of the next slot).
#[derive(Default)]
pub struct NodeCollector {
    pub entries: Vec<usize>,
}

impl NodeCollector {
    fn reserve(&mut self) -> usize {
        self.entries.push(0);
        self.entries.len() - 1
    }
}

/// Collects the nodes whose name pointer equals the target name
/// pointer: a missing object or node collects nothing; a
/// matching node is appended to the collector; every child
/// object of the node is then walked in order, matched or not.
pub fn collect_named_nodes(
    input: Option<&SceneObject>,
    target_name: usize,
    collector: &mut NodeCollector,
) {
    let Some(input) = input else {
        return;
    };
    let Some(node) = input.node.as_deref() else {
        return;
    };
    if let Some(name) = node.name {
        if name == target_name {
            let index = collector.reserve();
            collector.entries[index] = node.token;
        }
    }
    for child in &node.children {
        collect_named_nodes(Some(child), target_name, collector);
    }
}

/// A component holding a single dword, the shape the cast-copy
/// body reads and writes.
#[derive(Clone, Copy, Default)]
pub struct DwordComponent {
    pub value_04: u32,
}

/// Copies the dword of a successfully cast source component
/// into this one; a failed cast copies nothing. (The cast
/// itself is the host's runtime-type check, supplied here as
/// its result.)
pub fn copy_value_from_casted(target: &mut DwordComponent, casted: Option<&DwordComponent>) {
    if let Some(casted) = casted {
        target.value_04 = casted.value_04;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn component_address_matches_type_table() {
        let base = 0x1000usize;
        assert_eq!(stage_component_address(0, 29), 0);
        assert_eq!(stage_component_address(base, 29), base + 0x94);
        assert_eq!(stage_component_address(base, 30), base + 0x94);
        assert_eq!(stage_component_address(base, 47), base + 0xa4);
        assert_eq!(stage_component_address(base, 40), base + 0xb4);
        assert_eq!(stage_component_address(base, 31), base + 0x84);
        assert_eq!(stage_component_address(base, 46), base + 0x84);
        assert_eq!(stage_component_address(base, 50), base + 0x84);
        assert_eq!(stage_component_address(base, 27), base + 0x7c);
        assert_eq!(stage_component_address(base, 26), base + 0x144);
        assert_eq!(stage_component_address(base, 25), base + 0x9c);
        assert_eq!(stage_component_address(base, 24), base + 0x14c);
        assert_eq!(stage_component_address(base, 21), base + 0x68);
        assert_eq!(stage_component_address(base, 39), base + 0x68);
        assert_eq!(stage_component_address(base, 41), base + 0x88);
        assert_eq!(stage_component_address(base, 37), base + 0x54);
        assert_eq!(stage_component_address(base, 51), base + 0x58);
        assert_eq!(stage_component_address(base, 42), base + 0x104);
        assert_eq!(stage_component_address(base, 43), base + 0x104);
        assert_eq!(stage_component_address(base, 32), 0);
        assert_eq!(stage_component_address(base, 20), 0);
        assert_eq!(stage_component_address(base, 52), 0);
        // The two adjusted cases: secondary base, then forward.
        assert_eq!(stage_component_address(base, 34), base - 0x14 + 0x0c);
        assert_eq!(stage_component_address(base, 38), base - 0x0c + 0x74);
        assert_eq!(stage_component_address(0x14, 34), 0);
        assert_eq!(stage_component_address(0x0c, 38), 0);
    }

    #[test]
    fn random_range_uses_exact_fraction() {
        assert_eq!(random_range(&|| 0, 2.0, 6.0), 2.0);
        assert_eq!(random_range(&|| 0x8000_0000, 2.0, 6.0), 4.0);
        assert_eq!(random_range_shared(&|| 0x8000_0000, -1.0, 1.0), 0.0);
        assert_eq!(random_range(&|| 0x4000_0000, 0.0, 8.0), 2.0);
    }

    fn entry(level: u8, field_04: u32, field_14: u32) -> Option<StageEntry> {
        Some(StageEntry {
            level,
            field_04,
            field_14,
            ..Default::default()
        })
    }

    fn component(total: i32, entries: Vec<Option<StageEntry>>) -> StageComponent {
        StageComponent {
            list: Some(StageList { total, entries }),
        }
    }

    #[test]
    fn stage_scans_by_key_and_index() {
        let c = component(100, vec![entry(10, 1, 7), entry(20, 2, 9)]);
        assert_eq!(stage_index_of_key(Some(&c), 9), 1);
        assert_eq!(stage_index_of_key(Some(&c), 8), -1);
        assert_eq!(stage_index_of_key(None, 9), -1);
        assert_eq!(stage_value_at(Some(&c), 0), 7);
        assert_eq!(stage_value_at(Some(&c), -1), 0);
        assert_eq!(stage_value_at(Some(&c), 2), 0);
        assert_eq!(stage_value_at(None, 0), 0);
    }

    #[test]
    fn active_stage_detection() {
        let mut c = component(0, vec![None, entry(0, 0, 0)]);
        assert!(!c.has_active_stage());
        assert!(!form_has_active_stage(None));
        c.list.as_mut().unwrap().entries[1].as_mut().unwrap().flag_byte = 2;
        assert!(c.has_active_stage());
        assert!(form_has_active_stage(Some(&c)));
        let empty = StageComponent::default();
        assert!(!empty.has_active_stage());
    }

    struct TestObject {
        component: Option<StageComponent>,
        timer: f32,
        active: bool,
        amount: f32,
        has_3d: bool,
        node: usize,
        set_values: Vec<f32>,
        virtual_calls: u32,
        effects: Vec<(u32, u32)>,
    }

    impl ScaledObject for TestObject {
        fn is_active(&self) -> bool {
            self.active
        }
        fn scaled_amount(&self) -> f32 {
            self.amount
        }
    }

    impl LeveledObject for TestObject {
        fn stage_component(&self) -> Option<&StageComponent> {
            self.component.as_ref()
        }
        fn timer_value(&self) -> f32 {
            self.timer
        }
        fn has_3d(&self) -> bool {
            self.has_3d
        }
        fn node_token(&self) -> usize {
            self.node
        }
        fn set_timer_value(&mut self, value: f32) {
            self.set_values.push(value);
        }
        fn apply_virtual(&mut self) {
            self.virtual_calls += 1;
        }
        fn start_effect(&mut self, effect: u32, token: u32) {
            self.effects.push((effect, token));
        }
        fn token(&self) -> u32 {
            0x1234
        }
    }

    fn test_object(timer: f32, entries: Vec<Option<StageEntry>>) -> TestObject {
        TestObject {
            component: Some(component(100, entries)),
            timer,
            active: false,
            amount: 0.0,
            has_3d: true,
            node: 77,
            set_values: Vec::new(),
            virtual_calls: 0,
            effects: Vec::new(),
        }
    }

    #[test]
    fn scaled_total_paths() {
        let c = component(250, vec![]);
        let mut object = test_object(0.0, vec![]);
        assert_eq!(c.scaled_total(&object), 250);
        object.active = true;
        object.amount = 2.9;
        assert_eq!(c.scaled_total(&object), 2);
        object.amount = -2.9;
        assert_eq!(c.scaled_total(&object), (-2i64) as u32);
    }

    #[test]
    fn stage_index_and_value_for_object() {
        // Timer 50 of total 100 -> scaled 50 -> limit 50.
        let object = test_object(50.0, vec![entry(60, 11, 0), entry(40, 22, 0)]);
        assert_eq!(stage_index_for_object(Some(&object)), 1);
        assert_eq!(stage_value_for_object(Some(&object), 50.0), 11);
        let unset = test_object(-1.0, vec![entry(40, 22, 0)]);
        assert_eq!(stage_index_for_object(Some(&unset)), -1);
        assert_eq!(stage_index_for_object(None), -1);
        assert_eq!(stage_value_for_object(Some(&object), 0.0), 0);
        assert_eq!(stage_value_for_object(None, 50.0), 0);
    }

    #[test]
    fn walk_and_clamp() {
        let applied = RefCell::new(Vec::new());
        let apply = |token: usize, value: u32| applied.borrow_mut().push((token, value));
        let object = test_object(
            50.0,
            vec![
                Some(StageEntry {
                    value: 3,
                    level: 60,
                    field_04: 1,
                    field_14: 0,
                    ..Default::default()
                }),
                Some(StageEntry {
                    value: 0,
                    level: 40,
                    field_04: 2,
                    field_14: 0,
                    ..Default::default()
                }),
            ],
        );
        let comp = object.component.clone().unwrap();
        assert!(apply_stage_walk(&comp, &object, false, &apply));
        assert_eq!(*applied.borrow(), vec![(77, 3)]);
        // Unset timer without force fails; with force it applies 0.
        let unset = test_object(-1.0, vec![]);
        let comp2 = unset.component.clone().unwrap();
        assert!(!apply_stage_walk(&comp2, &unset, false, &apply));
        assert!(apply_stage_walk(&comp2, &unset, true, &apply));
        assert_eq!(applied.borrow().last(), Some(&(77, 0)));
        // No 3D -> false.
        let mut no3d = test_object(50.0, vec![]);
        no3d.has_3d = false;
        let comp3 = no3d.component.clone().unwrap();
        assert!(!apply_stage_walk(&comp3, &no3d, false, &apply));

        // Clamp: health 50 -> value 50; entries at levels 80 (stored 5)
        // and 25 (effect 9): threshold ends at 25 < 50, so the timer is
        // set to 25/100 * 100 = 25 and the effect fires.
        let mut clamped = test_object(
            50.0,
            vec![
                Some(StageEntry {
                    value: 0,
                    level: 80,
                    field_04: 5,
                    field_14: 0,
                    ..Default::default()
                }),
                Some(StageEntry {
                    value: 0,
                    level: 25,
                    field_04: 6,
                    field_14: 9,
                    ..Default::default()
                }),
            ],
        );
        let comp4 = clamped.component.clone().unwrap();
        clamp_object_to_stage(&comp4, &mut clamped, &apply);
        assert_eq!(clamped.set_values, vec![25.0]);
        assert_eq!(clamped.virtual_calls, 1);
        assert_eq!(clamped.effects, vec![(9, 0x1234)]);
    }

    #[test]
    fn clamp_timer_value_uses_single_rounding() {
        // The timer value is threshold / 100 * maximum evaluated
        // in double precision with one rounding to float. Cases
        // where a float-only evaluation rounds twice and lands
        // one step lower (expected bits derived from the double
        // formula): 3 / 100 * 3 and 1 / 100 * 9 are both the
        // float nearest 0.09, and 3 / 100 * 10 is the float
        // nearest 0.3. Health is half the total, so the limit
        // is 50 and the second entry's level is the threshold.
        let applied = RefCell::new(Vec::new());
        let apply = |token: usize, value: u32| applied.borrow_mut().push((token, value));
        for (total, health, threshold, expected_bits) in [
            (3i32, 1.5f32, 3u8, 0x3db8_51ecu32),
            (9, 4.5, 1, 0x3db8_51ec),
            (10, 5.0, 3, 0x3e99_999a),
        ] {
            let mut object = TestObject {
                component: Some(component(
                    total,
                    vec![entry(80, 5, 0), entry(threshold, 6, 0)],
                )),
                timer: health,
                active: false,
                amount: 0.0,
                has_3d: true,
                node: 77,
                set_values: Vec::new(),
                virtual_calls: 0,
                effects: Vec::new(),
            };
            let comp = object.component.clone().unwrap();
            clamp_object_to_stage(&comp, &mut object, &apply);
            assert_eq!(object.set_values.len(), 1);
            assert_eq!(object.set_values[0].to_bits(), expected_bits);
        }
    }

    #[test]
    fn element_factory_and_copy() {
        assert!(make_component_elements(0).is_none());
        let elements = make_component_elements(2).unwrap();
        assert_eq!(elements.len(), 2);
        assert_eq!(elements[0].field_10, 0);
        assert!(elements[0].nested.is_none());

        struct FakeNested {
            released: Vec<u32>,
            copied_from: u32,
        }
        impl NestedObject for FakeNested {
            fn release(&mut self, argument: u32) {
                self.released.push(argument);
            }
            fn copy_from(&mut self, source: &dyn NestedObject) {
                let _ = source;
                self.copied_from += 1;
            }
        }
        let mut target = ComponentElement::zeroed();
        target.nested = Some(Box::new(FakeNested {
            released: Vec::new(),
            copied_from: 0,
        }));
        let mut source = ComponentElement::zeroed();
        source.byte_0 = 1;
        source.byte_1 = 2;
        source.byte_2 = 3;
        source.field_04 = 4;
        source.field_08 = 8;
        source.nested = Some(Box::new(FakeNested {
            released: Vec::new(),
            copied_from: 0,
        }));
        target.copy_from(Some(&source), &|| {
            Box::new(FakeNested {
                released: Vec::new(),
                copied_from: 0,
            })
        });
        assert_eq!(target.byte_0, 1);
        assert_eq!(target.byte_1, 2);
        assert_eq!(target.byte_2, 3);
        assert_eq!(target.field_04, 4);
        assert_eq!(target.field_08, 8);
        assert!(target.nested.is_some());
        target.copy_from(None, &|| panic!("factory must not run"));
        assert_eq!(target.byte_0, 1);
    }

    #[test]
    fn transpose_and_bounds() {
        let m = ProjectionMatrix {
            elements: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
        };
        assert_eq!(
            m.transposed().elements,
            [1.0, 4.0, 7.0, 2.0, 5.0, 8.0, 3.0, 6.0, 9.0]
        );
        assert_eq!(scaled_bound(10.0, 1, 12.0), 10.0);
        assert_eq!(scaled_bound(10.0, 0, 12.0), 120.0);
        assert_eq!(ZeroedHandle::new().field_04, 0);
    }

    #[test]
    fn marking_subtree() {
        let mut root = MarkableObject {
            kind: Some(0x20),
            flags: 0,
            children: Some(vec![
                MarkableObject {
                    kind: Some(0x93),
                    flags: 0,
                    children: None,
                },
                MarkableObject {
                    kind: None,
                    flags: 0,
                    children: None,
                },
            ]),
        };
        assert!(mark_kind_subtree(Some(&mut root)));
        assert_eq!(root.children.as_ref().unwrap()[0].flags & 1, 1);
        assert_eq!(root.flags & 1, 0);
        assert!(!mark_kind_subtree(None));
        let mut direct = MarkableObject {
            kind: Some(0x13),
            flags: 0,
            children: None,
        };
        assert!(mark_kind_subtree(Some(&mut direct)));
        assert_eq!(direct.flags, 1);
    }

    #[test]
    fn ranked_selection() {
        let owner = RankedOwner {
            table: Some(RankedTable {
                total: 200,
                entries: vec![
                    RankedEntry {
                        rank: 90,
                        count: 1,
                        data: None,
                    },
                    RankedEntry {
                        rank: 50,
                        count: 1,
                        data: Some(BoundData {
                            bound: 30.0,
                            threshold: 40.0,
                            state_flags: 1,
                        }),
                    },
                ],
            }),
        };
        let mut selected = None;
        let result = select_ranked(&owner, 60, 20.0, 40.0, 12.0, Some(&mut selected));
        assert_eq!(result, 100.0);
        assert_eq!(selected.unwrap().bound, 30.0);
        assert_eq!(select_ranked(&owner, 40, 20.0, 40.0, 12.0, None), -1.0);
    }

    #[test]
    fn weighted_selection() {
        let owner = RankedOwner {
            table: Some(RankedTable {
                total: 100,
                entries: vec![
                    RankedEntry {
                        rank: 60,
                        count: 4,
                        data: None,
                    },
                    RankedEntry {
                        rank: 40,
                        count: 2,
                        data: Some(BoundData {
                            bound: 10.0,
                            threshold: 5.0,
                            state_flags: 1,
                        }),
                    },
                ],
            }),
        };
        let mut out = None;
        // prev = 100*50/100 = 50; first entry is not below 50 and
        // leaves count 4; second: cur = 40, sum += (50-40)/4 = 2.5.
        assert_eq!(
            weighted_stage_value(&owner, 50, 10.0, 5.0, 12.0, Some(&mut out)),
            2.5
        );
        assert!(out.is_some());
        // A below-level first entry with no previous count ends at -1.
        let owner2 = RankedOwner {
            table: Some(RankedTable {
                total: 100,
                entries: vec![RankedEntry {
                    rank: 10,
                    count: 1,
                    data: None,
                }],
            }),
        };
        assert_eq!(weighted_stage_value(&owner2, 50, 0.0, 0.0, 1.0, None), -1.0);
    }

    #[test]
    fn handle_callback_and_lazy_node() {
        let destroyed = RefCell::new(0);
        let destroy = |_: &CountedInner| *destroyed.borrow_mut() += 1;
        let mut handle = RefHandle {
            target: Some(CountedTarget {
                count: 2,
                inner: Some(CountedInner { count: 1 }),
            }),
        };
        release_ref_handle(&mut handle, &destroy);
        assert_eq!(handle.target.unwrap().count, 1);
        assert!(handle.target.unwrap().inner.is_some());
        release_ref_handle(&mut handle, &destroy);
        assert_eq!(*destroyed.borrow(), 1);
        assert!(handle.target.unwrap().inner.is_none());

        let freed = RefCell::new(Vec::new());
        let mut holder = CallbackHolder {
            callback: Some(42),
            field_08: 8,
            field_0c: 12,
        };
        holder.release_callback(&|value| freed.borrow_mut().push(value));
        assert_eq!(*freed.borrow(), vec![42]);
        assert_eq!(holder.callback, None);
        assert_eq!(holder.field_08, 0);
        assert_eq!(holder.field_0c, 0);

        let mut lazy = LazyNodeHolder::default();
        lazy.ensure_node(&|| Some(LazyNode::zeroed()));
        assert!(lazy.node.is_some());
        let mut lazy_failed = LazyNodeHolder::default();
        lazy_failed.ensure_node(&|| None);
        assert!(lazy_failed.node.is_none());
    }

    #[test]
    fn named_node_collection() {
        let leaf = |token: usize, name: Option<usize>| SceneObject {
            node: Some(Box::new(SceneNode {
                token,
                name,
                children: Vec::new(),
            })),
        };
        let root = SceneObject {
            node: Some(Box::new(SceneNode {
                token: 1,
                name: Some(500),
                children: vec![leaf(2, Some(900)), leaf(3, Some(500))],
            })),
        };
        let mut collector = NodeCollector::default();
        collect_named_nodes(Some(&root), 500, &mut collector);
        assert_eq!(collector.entries, vec![1, 3]);
        collect_named_nodes(None, 500, &mut collector);
        assert_eq!(collector.entries, vec![1, 3]);
    }

    #[test]
    fn cast_copy() {
        let mut target = DwordComponent::default();
        copy_value_from_casted(&mut target, None);
        assert_eq!(target.value_04, 0);
        copy_value_from_casted(&mut target, Some(&DwordComponent { value_04: 77 }));
        assert_eq!(target.value_04, 77);
    }
}
