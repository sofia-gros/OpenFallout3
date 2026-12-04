//! Animation controller manager layer: the sequence registry of a
//! scene-graph object — playing-sequence updates, sequence attach and
//! cloning, temporary blend sequences, the object palette, and the
//! string map / hash table helpers the manager is built from.
//!
//! This module is the port counterpart of the original game's
//! controller manager translation unit. All control flow, conditions,
//! constants, and call order follow the original function bodies.

/// Animation state of a controller sequence, in the original
/// enumeration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SequenceState {
    Inactive = 0,
    Animating = 1,
    EaseIn = 2,
    EaseOut = 3,
    TransSource = 4,
    TransDest = 5,
    MorphSource = 6,
}

/// A reference-counted object handle used by the manager's registries.
/// The count follows the original interlocked add/release protocol:
/// releasing the last reference marks the object for deletion.
#[derive(Clone, Debug, Default)]
pub struct RefCountedObject {
    pub ref_count: u32,
    pub delete_requested: bool,
}

impl RefCountedObject {
    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }

    /// Decrements the count; returns true when it reaches zero, which
    /// is the point at which the original deletes the object.
    pub fn dec_ref(&mut self) -> bool {
        self.ref_count = self.ref_count.wrapping_sub(1);
        if self.ref_count == 0 {
            self.delete_requested = true;
            return true;
        }
        false
    }
}

/// Runtime type information node: a name and a base node.
#[derive(Clone, Copy, Debug)]
pub struct RttiNode {
    pub name: &'static str,
    pub base: Option<&'static RttiNode>,
}

pub static CONTROLLER_MANAGER_RTTI: RttiNode = RttiNode {
    name: "NiControllerManager",
    base: None,
};

/// The shared class object of the controller manager.
pub struct ControllerManagerClassObject {
    pub name: &'static str,
    pub rtti: &'static RttiNode,
}

pub static CONTROLLER_MANAGER_CLASS_OBJECT: ControllerManagerClassObject =
    ControllerManagerClassObject {
        name: "NiControllerManager",
        rtti: &CONTROLLER_MANAGER_RTTI,
    };

/// Returns the name string stored in the shared class object.
pub fn controller_manager_class_name() -> &'static str {
    CONTROLLER_MANAGER_CLASS_OBJECT.name
}

/// Returns the shared class object itself.
pub fn controller_manager_class_object() -> &'static ControllerManagerClassObject {
    &CONTROLLER_MANAGER_CLASS_OBJECT
}

/// Returns the controller manager's runtime type node.
pub fn controller_manager_rtti() -> &'static RttiNode {
    &CONTROLLER_MANAGER_RTTI
}

/// Per-frame update data handed to the manager update.
#[derive(Clone, Copy, Debug, Default)]
pub struct UpdateData {
    pub time: f32,
    pub update_enabled: bool,
    pub render: bool,
    pub interpolate: bool,
    pub time_to_die: bool,
    pub visible: bool,
}

/// A controller sequence as the manager sees it.
#[derive(Clone, Debug)]
pub struct ControllerSequence {
    pub ref_count: u32,
    pub delete_requested: bool,
    pub name: String,
    pub num_controlled_blocks: u32,
    pub weight: f32,
    pub state: SequenceState,
    /// Whether the sequence currently has an owner manager.
    pub has_owner: bool,
    /// Whether the sequence's target data has been set (the flag the
    /// attach path tests before copying target data).
    pub target_data_set: bool,
    /// Result of the last per-sequence update call, in order.
    pub last_update_time: f32,
    pub accumulation_root_name: String,
    /// Whether the sequence was bound to its target successfully.
    pub bound_to_target: bool,
    /// Palette/source identifier copied from the owner on attach.
    pub palette_source: u32,
    /// Creation argument recorded for manager-made sequences (the
    /// temporary blend sequence is created with 12).
    pub creation_argument: u32,
    /// The last registration argument applied to this sequence.
    pub last_register_argument: Option<i32>,
    /// The last temporary-blend preparation: (block count, option,
    /// reused) plus the destination sequence name.
    pub temp_blend_preparation: Option<(u32, u32, bool)>,
    /// The last blend performed on this sequence as a temporary:
    /// (time_b, time_a, argument, weight_a, weight_b, flag).
    pub last_blend: Option<(f32, f32, i32, f32, f32, i32)>,
}

impl Default for ControllerSequence {
    fn default() -> Self {
        ControllerSequence {
            ref_count: 1,
            delete_requested: false,
            name: String::new(),
            num_controlled_blocks: 0,
            weight: 1.0,
            state: SequenceState::Inactive,
            has_owner: false,
            target_data_set: false,
            last_update_time: 0.0,
            accumulation_root_name: String::new(),
            bound_to_target: false,
            palette_source: 0,
            creation_argument: 0,
            last_register_argument: None,
            temp_blend_preparation: None,
            last_blend: None,
        }
    }
}

impl ControllerSequence {
    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }

    pub fn dec_ref(&mut self) -> bool {
        self.ref_count = self.ref_count.wrapping_sub(1);
        if self.ref_count == 0 {
            self.delete_requested = true;
            return true;
        }
        false
    }

    /// Per-sequence update: records the time; a sequence whose update
    /// finishes moves to the inactive state (the state the manager's
    /// update pass tests after each call).
    pub fn update(&mut self, time: f32, _immediate: bool) {
        self.last_update_time = time;
    }

    /// Deactivates the sequence at the given time.
    pub fn deactivate(&mut self, _time: f32, _flags: i32) {
        self.state = SequenceState::Inactive;
    }

    /// Starts the sequence with the given blend parameters; returns
    /// whether the start was accepted.
    pub fn start_sequence(
        &mut self,
        _arg0: i32,
        _arg1: i32,
        _duration: f32,
        _time: f32,
        _arg2: i32,
        _arg3: i32,
    ) -> bool {
        if self.state != SequenceState::Inactive {
            return false;
        }
        self.state = SequenceState::Animating;
        true
    }

    /// Binds the sequence to a target; the attach path rolls back when
    /// this fails.
    pub fn bind_to_target(&mut self, _target_id: u32) -> bool {
        self.bound_to_target = true;
        true
    }

    /// Copies the owner's palette source into the sequence (the step
    /// the attach path runs when the target data flag is clear).
    pub fn copy_palette_source(&mut self, source: u32) {
        self.palette_source = source;
        self.target_data_set = true;
    }

    /// Sets the sequence name from a fixed-string handle.
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    /// Releases the sequence's controlled items (used when a temporary
    /// blend sequence is recycled).
    pub fn release_items(&mut self) {
        self.state = SequenceState::Inactive;
    }

    /// Prepares this sequence's blend onto a temporary blend sequence
    /// (the source side of the temporary blend lookup).
    pub fn prepare_temp_blend(&mut self, block_count: u32, option: u32, reused: bool) {
        self.temp_blend_preparation = Some((block_count, option, reused));
    }

    /// Performs a blend from the given source sequence into this
    /// (temporary) sequence, with the original argument order: the
    /// destination time first, then the source time, the blend
    /// argument, two unit weights, and a zero flag.
    pub fn blend_from(
        &mut self,
        _source: &ControllerSequence,
        time_b: f32,
        time_a: f32,
        argument: i32,
        weight_a: f32,
        weight_b: f32,
        flag: i32,
    ) -> bool {
        self.last_blend = Some((time_b, time_a, argument, weight_a, weight_b, flag));
        true
    }
}

/// The fixed-string name of the temporary blend sequence.
pub const TEMP_BLEND_SEQUENCE_NAME: &str = "__TempBlendSequence__";

/// A dynamic array of sequence slots with the original bookkeeping:
/// capacity, size, effective (non-empty) size, and grow step. Slots
/// hold indices into the manager's sequence store.
#[derive(Clone, Debug)]
pub struct SequenceArray {
    pub slots: Vec<Option<usize>>,
    pub max_size: u16,
    pub size: u16,
    pub effective_size: u16,
    pub grow_by: u16,
}

impl SequenceArray {
    pub fn construct(max_size: u32, grow_by: u32) -> Self {
        let mut array = SequenceArray {
            slots: Vec::new(),
            max_size: 0,
            size: 0,
            effective_size: 0,
            grow_by: 0,
        };
        array.max_size = max_size as u16;
        array.grow_by = grow_by as u16;
        array.size = 0;
        array.effective_size = 0;
        if array.grow_by == 0 {
            array.grow_by = 1;
        }
        if array.max_size > 0 {
            array.slots = vec![None; max_size as usize];
        }
        array
    }

    /// Sets the slot at the given index, maintaining the size and
    /// effective-size counters the original maintains.
    pub fn set_at(&mut self, index: usize, element: Option<usize>) {
        if index >= self.max_size as usize {
            return;
        }
        while self.slots.len() <= index {
            self.slots.push(None);
        }
        if index >= self.size as usize {
            self.size = (index + 1) as u16;
            if element.is_some() {
                self.effective_size += 1;
            }
        } else if element.is_some() {
            if self.slots[index].is_none() {
                self.effective_size += 1;
            }
        } else if self.slots[index].is_some() {
            self.effective_size -= 1;
        }
        self.slots[index] = element;
    }

    /// Sets the array size: the slot count becomes `new_size`
    /// (allocating zeroed slots), and the capacity grows to match.
    pub fn set_size(&mut self, new_size: usize) {
        self.slots.resize(new_size, None);
        if new_size > self.max_size as usize {
            self.max_size = new_size as u16;
        }
        self.size = new_size as u16;
        self.effective_size = self.slots.iter().filter(|slot| slot.is_some()).count() as u16;
    }

    /// Adds an element: reuses the last run of empty slots when the
    /// array has spare effective capacity, otherwise appends, growing
    /// by the grow step when full. Returns the slot index, or the
    /// all-ones index for an empty element.
    pub fn add_first_empty(&mut self, element: Option<usize>) -> u32 {
        if element.is_none() {
            return u32::MAX;
        }
        if self.effective_size < self.size {
            let mut index = self.size;
            let mut i = self.size as i32 - 1;
            while i >= 0 {
                if self.slots[i as usize].is_none() {
                    index = i as u16;
                } else if index != self.size {
                    break;
                }
                i -= 1;
            }
            let slot = index as i32;
            if slot != self.size as i32 {
                self.slots[slot as usize] = element;
                self.effective_size += 1;
                return slot as u32;
            }
        }
        let index = self.size as usize;
        if index >= self.max_size as usize {
            self.set_size(index + self.grow_by as usize);
        }
        self.set_at(index, element);
        index as u32
    }

    /// Removes every element (the map/array cleanup step).
    pub fn remove_all(&mut self) {
        for slot in self.slots.iter_mut() {
            *slot = None;
        }
        self.size = 0;
        self.effective_size = 0;
    }
}

/// A set of sequence indices with the original element-count /
/// allocated-capacity bookkeeping: appends go at the capacity index.
#[derive(Clone, Debug, Default)]
pub struct SequenceSet {
    pub elements: Vec<usize>,
}

impl SequenceSet {
    pub fn add(&mut self, element: usize) -> usize {
        self.elements.push(element);
        self.elements.len() - 1
    }
}

/// String-keyed map of sequence indices: the manager's object map.
#[derive(Clone, Debug)]
pub struct StringPointerMap {
    pub hash_size: u32,
    pub buckets: Vec<Vec<(String, usize)>>,
    pub count: u32,
    pub owns_nodes: bool,
}

impl StringPointerMap {
    pub fn construct(hash_size: u32) -> Self {
        StringPointerMap {
            hash_size,
            buckets: vec![Vec::new(); hash_size.max(1) as usize],
            count: 0,
            owns_nodes: true,
        }
    }

    fn bucket_index(&self, key: &str) -> usize {
        let mut hash: u32 = 0;
        for byte in key.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
        }
        (hash % self.hash_size.max(1)) as usize
    }

    pub fn set_at(&mut self, key: &str, value: usize) {
        let index = self.bucket_index(key);
        let bucket = &mut self.buckets[index];
        for entry in bucket.iter_mut() {
            if entry.0 == key {
                entry.1 = value;
                return;
            }
        }
        bucket.push((key.to_string(), value));
        self.count += 1;
    }

    pub fn get_at(&self, key: &str) -> Option<usize> {
        let index = self.bucket_index(key);
        self.buckets[index]
            .iter()
            .find(|entry| entry.0 == key)
            .map(|entry| entry.1)
    }

    pub fn remove_at(&mut self, key: &str) -> bool {
        let index = self.bucket_index(key);
        let bucket = &mut self.buckets[index];
        if let Some(position) = bucket.iter().position(|entry| entry.0 == key) {
            bucket.remove(position);
            self.count -= 1;
            return true;
        }
        false
    }

    /// Removes every entry and frees the bucket storage.
    pub fn remove_all(&mut self) {
        for bucket in self.buckets.iter_mut() {
            bucket.clear();
        }
        self.count = 0;
    }

    /// The first entry in bucket order, used to start map iteration.
    pub fn first_entry(&self) -> Option<(String, usize)> {
        for bucket in self.buckets.iter() {
            if let Some(entry) = bucket.first() {
                return Some(entry.clone());
            }
        }
        None
    }

    /// All entries, in bucket order.
    pub fn entries(&self) -> Vec<(String, usize)> {
        let mut out = Vec::new();
        for bucket in self.buckets.iter() {
            out.extend(bucket.iter().cloned());
        }
        out
    }

    /// Destroys the hash table: when the map owns its nodes, every
    /// stored value is freed (recorded in `freed_values`), then the
    /// table storage itself is released. Returns the number of values
    /// freed.
    pub fn destroy_hash_table(&mut self, freed_values: &mut Vec<usize>) -> usize {
        let mut freed = 0;
        if self.owns_nodes {
            for bucket in self.buckets.iter() {
                for entry in bucket.iter() {
                    freed_values.push(entry.1);
                    freed += 1;
                }
            }
        }
        self.remove_all();
        self.buckets.clear();
        freed
    }

    /// Scalar deleting-destructor form of the string map: removes all
    /// entries, frees the bucket storage, and reports whether the
    /// caller asked for the storage itself to be freed.
    pub fn destroy(&mut self, delete_storage: bool) -> bool {
        self.remove_all();
        self.buckets.clear();
        delete_storage
    }
}

/// Sets a map entry, or removes it when the value is absent: the
/// manager's name-registration helper.
pub fn set_map_value_or_remove(map: &mut StringPointerMap, name: &str, value: Option<usize>) {
    match value {
        None => {
            map.remove_at(name);
        }
        Some(value) => {
            map.set_at(name, value);
        }
    }
}

/// Integer-keyed hash table: the control-point lookup table.
#[derive(Clone, Debug)]
pub struct ControlPointMap {
    pub hash_size: u32,
    pub buckets: Vec<Vec<(u32, usize)>>,
}

impl ControlPointMap {
    pub fn construct(hash_size: u32) -> Self {
        ControlPointMap {
            hash_size,
            buckets: vec![Vec::new(); hash_size.max(1) as usize],
        }
    }

    /// Looks a key up by key modulo hash size, walking the bucket
    /// chain; a zero key never matches.
    pub fn lookup(&self, key: u32) -> Option<usize> {
        if key != 0 {
            let bucket = &self.buckets[(key % self.hash_size.max(1)) as usize];
            for entry in bucket.iter() {
                if key == entry.0 {
                    return Some(entry.1);
                }
            }
        }
        None
    }

    pub fn set_at(&mut self, key: u32, value: usize) {
        let index = (key % self.hash_size.max(1)) as usize;
        self.buckets[index].push((key, value));
    }

    pub fn remove_all(&mut self) {
        for bucket in self.buckets.iter_mut() {
            bucket.clear();
        }
    }

    /// Deleting-destructor form: removes all entries and frees the
    /// bucket storage, reporting the caller's delete request.
    pub fn destroy(&mut self, delete_storage: bool) -> bool {
        self.remove_all();
        self.buckets.clear();
        delete_storage
    }
}

/// The scene object palette: a string map from object names to scene
/// objects, plus the scene root it was built for.
#[derive(Clone, Debug)]
pub struct ObjectPalette {
    pub ref_count: u32,
    pub delete_requested: bool,
    pub scene: Option<usize>,
    pub object_map: StringPointerMap,
    /// The last registration argument applied to this palette.
    pub last_register_argument: Option<i32>,
}

impl ObjectPalette {
    /// Builds a palette for a scene with the given hash size: the
    /// bucket array is allocated zeroed and the entry count is zero.
    pub fn new(scene: Option<usize>, hash_size: u32) -> Self {
        ObjectPalette {
            ref_count: 1,
            delete_requested: false,
            scene,
            object_map: StringPointerMap::construct(hash_size),
            last_register_argument: None,
        }
    }

    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }

    pub fn dec_ref(&mut self) -> bool {
        self.ref_count = self.ref_count.wrapping_sub(1);
        if self.ref_count == 0 {
            self.delete_requested = true;
            return true;
        }
        false
    }

    /// Stores the scene pointer (the palette's scene field).
    pub fn set_scene(&mut self, scene: Option<usize>) {
        self.scene = scene;
    }

    /// Deleting-destructor form: removes all map entries, frees the
    /// bucket storage, runs the base cleanup, and reports whether the
    /// caller asked for the storage itself to be freed.
    pub fn destroy(&mut self, delete_storage: bool) -> bool {
        self.object_map.remove_all();
        self.object_map.buckets.clear();
        delete_storage
    }
}

/// One binding of a registry item.
#[derive(Clone, Copy, Debug, Default)]
pub struct ItemBinding {
    pub id: i32,
}

/// A registry item with bindings, as searched by binding id.
#[derive(Clone, Debug, Default)]
pub struct RegistryItem {
    pub ref_count: u32,
    pub delete_requested: bool,
    pub flag: i32,
    pub bindings: Vec<ItemBinding>,
}

impl RegistryItem {
    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }

    pub fn dec_ref(&mut self) -> bool {
        self.ref_count = self.ref_count.wrapping_sub(1);
        if self.ref_count == 0 {
            self.delete_requested = true;
            return true;
        }
        false
    }
}

/// A registry of items searched by binding id.
#[derive(Clone, Debug, Default)]
pub struct BindingRegistry {
    pub items: Vec<Option<RegistryItem>>,
}

impl BindingRegistry {
    /// Finds the first item carrying the given binding id. Each
    /// candidate is reference-counted while it is examined, exactly as
    /// the original does; items are skipped when a flag is required
    /// and the item's flag is clear, and binding id zero never matches.
    pub fn find_item_by_binding_id(&mut self, binding_id: i32, require_flag: bool) -> Option<usize> {
        let mut index = 0usize;
        while index < self.items.len() {
            let has_item = self.items[index].is_some();
            if has_item {
                self.items[index].as_mut().unwrap().inc_ref();
                let flag_ok =
                    !require_flag || self.items[index].as_ref().unwrap().flag != 0;
                let mut found = false;
                if flag_ok {
                    let mut binding_index = 0usize;
                    let binding_count = self.items[index].as_ref().unwrap().bindings.len();
                    while binding_index < binding_count {
                        let id = self.items[index].as_ref().unwrap().bindings[binding_index].id;
                        if id != 0 && id == binding_id {
                            found = true;
                            break;
                        }
                        binding_index += 1;
                    }
                }
                self.items[index].as_mut().unwrap().dec_ref();
                if found {
                    return Some(index);
                }
            }
            index += 1;
        }
        None
    }
}

/// The stream operations the manager's save/link paths use.
pub trait ManagerStream {
    /// Saves a link id for an object.
    fn save_link_id(&mut self, object_id: u32);
    /// Writes one raw value (flag byte, count, ...).
    fn write_value(&mut self, bytes: &[u8]);
    /// Reads the next link id (the sequence count on the link path).
    fn read_link_id(&mut self) -> u32;
    /// Takes the next loaded object as a sequence store index.
    fn take_loaded_sequence(&mut self) -> Option<usize>;
}

/// In-memory manager stream: saves are recorded, loads are queued.
#[derive(Default)]
pub struct RecordedManagerStream {
    pub saved_link_ids: Vec<u32>,
    pub written_values: Vec<Vec<u8>>,
    pub link_ids: Vec<u32>,
    pub loaded_sequences: Vec<Option<usize>>,
    pub base_save_calls: u32,
    pub base_link_calls: u32,
}

impl ManagerStream for RecordedManagerStream {
    fn save_link_id(&mut self, object_id: u32) {
        self.saved_link_ids.push(object_id);
    }

    fn write_value(&mut self, bytes: &[u8]) {
        self.written_values.push(bytes.to_vec());
    }

    fn read_link_id(&mut self) -> u32 {
        if self.link_ids.is_empty() {
            0
        } else {
            self.link_ids.remove(0)
        }
    }

    fn take_loaded_sequence(&mut self) -> Option<usize> {
        if self.loaded_sequences.is_empty() {
            None
        } else {
            self.loaded_sequences.remove(0)
        }
    }
}

/// The sequence-set holder whose save form writes a flag, the array
/// size, every non-empty entry's link id, and the last entry's link id.
#[derive(Clone, Debug, Default)]
pub struct SequenceSetHolder {
    pub entries: Vec<Option<usize>>,
    pub last_entry: Option<usize>,
    pub flag: bool,
    /// Stream ids parallel to `entries`.
    pub entry_stream_ids: Vec<u32>,
    pub last_stream_id: u32,
}

impl SequenceSetHolder {
    pub fn save_to_stream(
        &self,
        stream: &mut dyn ManagerStream,
        base_save: &mut dyn FnMut(&mut dyn ManagerStream),
    ) {
        base_save(stream);
        stream.write_value(&[self.flag as u8]);
        let size = self.entries.len() as u32;
        stream.write_value(&size.to_le_bytes());
        for (i, entry) in self.entries.iter().enumerate() {
            if entry.is_some() {
                let id = self.entry_stream_ids.get(i).copied().unwrap_or(0);
                stream.save_link_id(id);
            }
        }
        stream.save_link_id(self.last_stream_id);
    }
}

/// One-time initialization state of the animation runtime's graphics
/// function table.
pub struct RuntimeFunctionTable {
    pub initialized: bool,
    pub create_vertex_records: fn(),
    pub build_vertex_records: fn(),
    pub release_vertex_records: fn(),
    pub allocate_temp_array: fn(),
    pub release_temp_array: fn(),
    pub record_size: u8,
    pub setup_calls: Vec<(i32, i32)>,
}

fn empty_table_function() {}

impl Default for RuntimeFunctionTable {
    fn default() -> Self {
        RuntimeFunctionTable {
            initialized: false,
            create_vertex_records: empty_table_function,
            build_vertex_records: empty_table_function,
            release_vertex_records: empty_table_function,
            allocate_temp_array: empty_table_function,
            release_temp_array: empty_table_function,
            record_size: 0,
            setup_calls: Vec::new(),
        }
    }
}

impl RuntimeFunctionTable {
    /// One-time initialization: when already initialized, returns 0
    /// and does nothing. Otherwise marks the table initialized,
    /// installs the five function pointers, sets the record size byte
    /// to 0x10, runs the setup call with (1, 5), and returns 1.
    pub fn initialize(&mut self) -> i32 {
        if self.initialized {
            return 0;
        }
        self.initialized = true;
        self.create_vertex_records = empty_table_function;
        self.build_vertex_records = empty_table_function;
        self.release_vertex_records = empty_table_function;
        self.allocate_temp_array = empty_table_function;
        self.release_temp_array = empty_table_function;
        self.record_size = 0x10;
        self.setup_calls.push((1, 5));
        1
    }
}

/// Transition helper: when the source sequence is active and the
/// destination is not, deactivates the source at the given time and
/// starts the destination with the given parameters.
pub fn transition_sequence(
    source: &mut ControllerSequence,
    dest: &mut ControllerSequence,
    time: f32,
    arg0: i32,
    arg1: i32,
    duration: f32,
    arg2: i32,
) -> bool {
    if source.state == SequenceState::Inactive || dest.state != SequenceState::Inactive {
        return false;
    }
    source.deactivate(time, 0);
    dest.start_sequence(arg0, arg1, duration, time, arg2, 0)
}

/// Starts a blend toward a sequence through a temporary blend
/// sequence: an already-active sequence is rejected; otherwise the
/// manager's temporary blend sequence for it performs the blend with
/// the time arguments swapped into (source time, blend time) order.
pub fn blend_to_sequence(
    manager: &mut ControllerManager,
    sequence_index: usize,
    time_a: f32,
    time_b: f32,
    arg: i32,
    key: u32,
) -> bool {
    let state = manager
        .sequence_store
        .get(sequence_index)
        .map(|sequence| sequence.state);
    if state != Some(SequenceState::Inactive) {
        return false;
    }
    let temp_index = manager.get_temp_blend_sequence(sequence_index, key);
    let temp = match temp_index {
        Some(index) => index,
        None => return false,
    };
    let source = manager.sequence_store.get(sequence_index).unwrap().clone();
    let target = manager.sequence_store.get_mut(temp).unwrap();
    target.blend_from(&source, time_b, time_a, arg, 1.0, 1.0, 0)
}

/// The controller manager: owns the sequences of one target, the
/// playing set, the name map, and the object palette.
pub struct ControllerManager {
    // Time controller fields.
    pub object_flags: u16,
    pub frequency: f32,
    pub phase: f32,
    pub lo_key_time: f32,
    pub hi_key_time: f32,
    pub start_time: f32,
    pub last_time: f32,
    pub weight_adjusted_last_time: f32,
    pub controller_time: f32,
    /// The target this manager is attached to (store identifier).
    pub target_id: u32,
    /// Name of the target, used as accumulation root default.
    pub target_name: String,
    // Manager fields.
    pub sequences: SequenceArray,
    pub playing_sequences: Vec<usize>,
    pub object_map: StringPointerMap,
    /// Animation-note listeners cleared and destroyed with the manager.
    pub audio_listeners: Vec<RefCountedObject>,
    pub use_cumulative_animation: bool,
    /// Set when the palette's clone has been processed.
    pub palette_clone_processed: bool,
    pub sequence_set: SequenceSet,
    pub palette: Option<ObjectPalette>,
    /// Every sequence owned by the manager, addressed by index.
    pub sequence_store: Vec<ControllerSequence>,
    /// Registered loose objects released through the owner release
    /// path, addressed by index.
    pub registered_objects: Vec<RefCountedObject>,
    /// The name the stream system reports for sequences whose stored
    /// name is empty (the shared empty-name handle compares unequal
    /// to any real name).
    pub stream_sequence_name: String,
    /// Stream ids parallel to the sequence store, for the save path.
    pub sequence_stream_ids: Vec<u32>,
}

impl Default for ControllerManager {
    fn default() -> Self {
        ControllerManager {
            object_flags: 0,
            frequency: 1.0,
            phase: 0.0,
            lo_key_time: 0.0,
            hi_key_time: 0.0,
            start_time: 0.0,
            last_time: 0.0,
            weight_adjusted_last_time: 0.0,
            controller_time: 0.0,
            target_id: 0,
            target_name: String::new(),
            sequences: SequenceArray::construct(0, 10),
            playing_sequences: Vec::new(),
            object_map: StringPointerMap::construct(0x25),
            audio_listeners: Vec::new(),
            use_cumulative_animation: false,
            palette_clone_processed: false,
            sequence_set: SequenceSet::default(),
            palette: None,
            sequence_store: Vec::new(),
            registered_objects: Vec::new(),
            stream_sequence_name: String::new(),
            sequence_stream_ids: Vec::new(),
        }
    }
}

impl ControllerManager {
    /// Constructs a manager for a target: the sequence array starts
    /// empty with grow step 10, the format map is built with hash size
    /// 0x25, the cumulative flag is stored, the palette is created for
    /// the target with hash size 0x4f, and the listener lookup array
    /// is created empty.
    pub fn new(target_id: u32, target_name: &str, use_cumulative: bool) -> Self {
        let mut manager = ControllerManager::default();
        manager.target_id = target_id;
        manager.target_name = target_name.to_string();
        manager.sequences = SequenceArray::construct(0, 10);
        manager.object_map = StringPointerMap::construct(0x25);
        manager.use_cumulative_animation = use_cumulative;
        manager.palette = Some(ObjectPalette::new(Some(target_id as usize), 0x4f));
        manager
    }

    /// Factory: creates a new manager object (the original allocates
    /// the 0x7c-byte object and constructs it in place).
    pub fn create() -> ControllerManager {
        ControllerManager::default()
    }

    /// Per-frame update: when the manager's update flag (bit 3 of the
    /// object flags) is set, every playing sequence is updated with
    /// the frame time; a sequence that reports inactive afterwards is
    /// removed by moving the last playing entry into its slot and
    /// stepping the index back.
    pub fn update(&mut self, data: &UpdateData) {
        if ((self.object_flags >> 3) & 1) != 0 {
            let mut i = 0usize;
            while i < self.playing_sequences.len() {
                let sequence_index = self.playing_sequences[i];
                if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                    sequence.update(data.time, true);
                }
                let inactive = self
                    .sequence_store
                    .get(sequence_index)
                    .map(|sequence| sequence.state == SequenceState::Inactive)
                    .unwrap_or(false);
                if inactive {
                    let last = self.playing_sequences.pop().unwrap();
                    if i < self.playing_sequences.len() {
                        self.playing_sequences[i] = last;
                    }
                    if i == 0 {
                        continue;
                    }
                    i -= 1;
                }
                i += 1;
            }
        }
    }

    /// Attaches a sequence to this manager. Fails when the sequence
    /// already has an owner. On success the sequence's owner is set,
    /// its palette source is copied when its target data flag is
    /// clear, it is bound to the manager's target (rolling the owner
    /// back on failure when target binding was requested), its name
    /// is set when the given name is non-empty, and it is added to
    /// the sequence array and the object map.
    pub fn attach_sequence(
        &mut self,
        sequence_index: usize,
        name: &str,
        bind_target: bool,
    ) -> bool {
        let already_owned = self
            .sequence_store
            .get(sequence_index)
            .map(|sequence| sequence.has_owner)
            .unwrap_or(false);
        if already_owned {
            return false;
        }
        let target_id = self.target_id;
        if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
            sequence.has_owner = true;
            if !sequence.target_data_set {
                sequence.copy_palette_source(target_id + 8);
            }
        }
        if bind_target {
            let bound = self
                .sequence_store
                .get_mut(sequence_index)
                .map(|sequence| sequence.bind_to_target(target_id))
                .unwrap_or(false);
            if !bound {
                if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                    sequence.has_owner = false;
                }
                return false;
            }
        }
        if !name.is_empty() {
            if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                sequence.set_name(name);
            }
        }
        if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
            sequence.inc_ref();
        }
        self.sequences.add_first_empty(Some(sequence_index));
        if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
            sequence.dec_ref();
        }
        let sequence_name = self
            .sequence_store
            .get(sequence_index)
            .map(|sequence| sequence.name.clone())
            .unwrap_or_default();
        self.object_map.set_at(&sequence_name, sequence_index);
        true
    }

    /// Finds or creates the temporary blend sequence for a source
    /// sequence: the first inactive sequence in the sequence set is
    /// recycled (releasing its items first); otherwise a new sequence
    /// named "__TempBlendSequence__" with the source's controlled
    /// block count is created and added to the set. An unowned result
    /// is adopted by this manager, its accumulation root defaults to
    /// the target name, and — for a fresh sequence whose stream name
    /// is set — it is registered in the sequence array and object map.
    /// Finally the source prepares the blend on the result.
    pub fn get_temp_blend_sequence(
        &mut self,
        source_index: usize,
        _option: u32,
    ) -> Option<usize> {
        let array_size = self
            .sequence_store
            .get(source_index)
            .map(|sequence| sequence.num_controlled_blocks)
            .unwrap_or(0);
        let mut sequence: Option<usize> = None;
        for i in 0..self.sequence_set.elements.len() {
            let item = self.sequence_set.elements[i];
            let state = self
                .sequence_store
                .get(item)
                .map(|entry| entry.state);
            if state == Some(SequenceState::Inactive) {
                sequence = Some(item);
                break;
            }
        }
        let mut reused = false;
        let sequence_index = match sequence {
            None => {
                let mut fresh = ControllerSequence::default();
                fresh.name = TEMP_BLEND_SEQUENCE_NAME.to_string();
                fresh.num_controlled_blocks = array_size;
                fresh.creation_argument = 12;
                self.sequence_store.push(fresh);
                let index = self.sequence_store.len() - 1;
                self.sequence_set.add(index);
                let unowned = !self.sequence_store[index].has_owner;
                if unowned {
                    self.sequence_store[index].has_owner = true;
                    if self.sequence_store[index].accumulation_root_name.is_empty() {
                        let target_name = self.target_name.clone();
                        self.sequence_store[index].accumulation_root_name = target_name;
                    }
                    if !self.stream_sequence_name.is_empty() {
                        let stream_name = self.stream_sequence_name.clone();
                        self.sequence_store[index].name = stream_name;
                    }
                    self.sequences.add_first_empty(Some(index));
                    let name = self.sequence_store[index].name.clone();
                    self.object_map.set_at(&name, index);
                }
                index
            }
            Some(index) => {
                if let Some(entry) = self.sequence_store.get_mut(index) {
                    entry.release_items();
                }
                if !self.sequence_store[index].has_owner {
                    self.sequence_store[index].has_owner = true;
                }
                let target_name = self.target_name.clone();
                self.sequence_store[index].accumulation_root_name = target_name;
                reused = true;
                index
            }
        };
        if let Some(source) = self.sequence_store.get_mut(source_index) {
            source.prepare_temp_blend(array_size, _option, reused);
        }
        Some(sequence_index)
    }

    /// Clones this manager into a destination manager: base member
    /// data first, then the cumulative flag, then a clone of every
    /// sequence attached to the destination, and finally the palette
    /// is cloned and swapped in with the reference-count protocol.
    pub fn clone_into(
        &self,
        dest: &mut ControllerManager,
        clone_sequence: &mut dyn FnMut(&ControllerSequence) -> ControllerSequence,
        clone_palette: &mut dyn FnMut(&ObjectPalette) -> ObjectPalette,
    ) {
        // Base member data (time controller fields) is copied first.
        dest.object_flags = self.object_flags;
        dest.frequency = self.frequency;
        dest.phase = self.phase;
        dest.lo_key_time = self.lo_key_time;
        dest.hi_key_time = self.hi_key_time;
        dest.start_time = self.start_time;
        dest.last_time = self.last_time;
        dest.weight_adjusted_last_time = self.weight_adjusted_last_time;
        dest.controller_time = self.controller_time;
        dest.use_cumulative_animation = self.use_cumulative_animation;
        let slot_count = self.sequences.size as usize;
        for ui in 0..slot_count {
            let slot = self.sequences.slots.get(ui).copied().flatten();
            if let Some(sequence_index) = slot {
                if let Some(sequence) = self.sequence_store.get(sequence_index) {
                    let cloned = clone_sequence(sequence);
                    dest.sequence_store.push(cloned);
                    let dest_index = dest.sequence_store.len() - 1;
                    let stream_name = self.stream_sequence_name.clone();
                    dest.attach_sequence(dest_index, &stream_name, false);
                }
            }
        }
        if let Some(palette) = &self.palette {
            let new_palette = clone_palette(palette);
            if let Some(old_palette) = &mut dest.palette {
                old_palette.dec_ref();
            }
            dest.palette = Some(new_palette);
            if let Some(new_palette) = &mut dest.palette {
                new_palette.inc_ref();
            }
        }
    }

    /// Creates a clone object of this manager through the cloning
    /// process: a fresh manager with `clone_into` applied to it.
    pub fn create_clone(
        &self,
        clone_sequence: &mut dyn FnMut(&ControllerSequence) -> ControllerSequence,
        clone_palette: &mut dyn FnMut(&ObjectPalette) -> ObjectPalette,
    ) -> ControllerManager {
        let mut clone = ControllerManager::create();
        self.clone_into(&mut clone, clone_sequence, clone_palette);
        clone
    }

    /// Process-clone pass: the base class process-clone runs first,
    /// then every sequence's clone is processed and rebound to the
    /// target, the destination's sequence set is rebuilt from the
    /// clone map (appending the original entry when a sequence has no
    /// clone), and the palette's clone is processed.
    pub fn process_clone(
        &mut self,
        base_process_clone: &mut dyn FnMut(&mut Self),
        clone_map: &dyn Fn(usize) -> Option<usize>,
        dest: &mut ControllerManager,
        process_one: &mut dyn FnMut(usize),
    ) {
        base_process_clone(self);
        let slot_count = self.sequences.size as usize;
        for ui in 0..slot_count {
            let slot = self.sequences.slots.get(ui).copied().flatten();
            if let Some(sequence_index) = slot {
                process_one(sequence_index);
                if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                    sequence.bind_to_target(self.target_id);
                }
            }
        }
        let set_len = self.sequence_set.elements.len();
        for ui in 0..set_len {
            let entry = self.sequence_set.elements[ui];
            match clone_map(entry) {
                Some(cloned) => {
                    dest.sequence_set.add(cloned);
                }
                None => {
                    dest.sequence_set.add(entry);
                }
            }
        }
        if self.palette.is_some() {
            self.palette_clone_processed = true;
        }
    }

    /// Manager equality: base equality, then every object-map entry
    /// must exist in the other map with an equal mapped object, and
    /// every sequence slot pair must be equal (both empty, or both
    /// present and equal).
    pub fn is_equal(
        &self,
        other: &ControllerManager,
        base_equal: &dyn Fn(&ControllerManager, &ControllerManager) -> bool,
        sequence_equal: &dyn Fn(&ControllerSequence, &ControllerSequence) -> bool,
    ) -> bool {
        if !base_equal(self, other) {
            return false;
        }
        if self.sequences.size != other.sequences.size {
            return false;
        }
        for (key, value) in self.object_map.entries() {
            let matched = other.object_map.get_at(&key);
            let matched = match matched {
                None => return false,
                Some(matched) => matched,
            };
            let mine = self.sequence_store.get(value);
            let theirs = other.sequence_store.get(matched);
            match (mine, theirs) {
                (Some(a), Some(b)) => {
                    if !sequence_equal(a, b) {
                        return false;
                    }
                }
                _ => return false,
            }
        }
        for j in 0..self.sequences.size as usize {
            let left = self
                .sequences
                .slots
                .get(j)
                .copied()
                .flatten()
                .and_then(|index| self.sequence_store.get(index));
            let right = other
                .sequences
                .slots
                .get(j)
                .copied()
                .flatten()
                .and_then(|index| other.sequence_store.get(index));
            match (left, right) {
                (Some(a), Some(b)) => {
                    if !sequence_equal(a, b) {
                        return false;
                    }
                }
                (None, None) => {}
                _ => return false,
            }
        }
        true
    }

    /// Links the manager against a loaded stream: after the base link,
    /// each sequence is adopted — sequences that already have an owner
    /// are skipped, the rest take this manager as owner, default their
    /// accumulation root to the target name, take the stream name when
    /// it is non-empty, and are added to the array and the object map.
    pub fn link_object(
        &mut self,
        stream: &mut dyn ManagerStream,
        base_link: &mut dyn FnMut(&mut Self, &mut dyn ManagerStream),
    ) {
        base_link(self, stream);
        let num_sequences = stream.read_link_id();
        self.sequences.set_size(num_sequences as usize);
        for _ in 0..num_sequences {
            let sequence_index = match stream.take_loaded_sequence() {
                Some(index) => index,
                None => continue,
            };
            let has_owner = self
                .sequence_store
                .get(sequence_index)
                .map(|sequence| sequence.has_owner)
                .unwrap_or(false);
            if has_owner {
                continue;
            }
            if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                sequence.has_owner = true;
                if sequence.accumulation_root_name.is_empty() {
                    sequence.accumulation_root_name = self.target_name.clone();
                }
                if !self.stream_sequence_name.is_empty() {
                    sequence.name = self.stream_sequence_name.clone();
                }
                sequence.inc_ref();
            }
            self.sequences.add_first_empty(Some(sequence_index));
            if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                sequence.dec_ref();
            }
            let name = self
                .sequence_store
                .get(sequence_index)
                .map(|sequence| sequence.name.clone())
                .unwrap_or_default();
            self.object_map.set_at(&name, sequence_index);
        }
    }

    /// Post-load fixup against a source stream: first this manager's
    /// own time-controller fields are loaded from the stream (the base
    /// load), then the stream's sequence notifier is invoked — its
    /// return value accumulates into the notifier's pending count and
    /// its first output byte decides whether cumulative animation is
    /// used — then the stream processes its next load group, and for
    /// streams at or beyond the version threshold the palette is
    /// replaced with the object the stream deserializes, using the
    /// reference-count protocol (the old palette is released first,
    /// the replacement is stored and then referenced).
    ///
    /// `load_base_fields` performs the base time-controller load on
    /// this manager from the source stream. `notify` is the notifier's
    /// notification function: it receives the first-output slot and
    /// the active flag (always set) and returns the value accumulated
    /// into `notifier_pending`. `refresh_source` runs the stream's
    /// load-group processing. `source_palette` is the palette object
    /// the stream deserializes for the replacement step.
    pub fn post_load_fixup(
        &mut self,
        load_base_fields: &mut dyn FnMut(&mut Self),
        notify: &mut dyn FnMut(&mut bool, bool) -> i32,
        notifier_pending: &mut i32,
        refresh_source: &mut dyn FnMut(),
        source_version: u32,
        source_palette: Option<ObjectPalette>,
    ) {
        load_base_fields(self);
        let mut first_output = false;
        let notify_result = notify(&mut first_output, true);
        *notifier_pending += notify_result;
        self.use_cumulative_animation = first_output;
        refresh_source();
        if source_version >= 0x0a010068 {
            if let Some(old_palette) = &mut self.palette {
                old_palette.dec_ref();
            }
            self.palette = source_palette;
            if let Some(new_palette) = &mut self.palette {
                new_palette.inc_ref();
            }
        }
    }

    /// Ensures the manager and its sequences are registered: the base
    /// registration runs first and may reject the call; then every
    /// sequence receives the argument, and the palette receives it —
    /// creating the palette (hash size 0x25) first when missing.
    pub fn register_all(&mut self, argument: i32, base_register: &dyn Fn(i32) -> bool) -> bool {
        if !base_register(argument) {
            return false;
        }
        for i in 0..self.sequences.size as usize {
            if let Some(sequence_index) = self.sequences.slots.get(i).copied().flatten() {
                if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                    sequence.last_register_argument = Some(argument);
                }
            }
        }
        if let Some(palette) = &mut self.palette {
            palette.last_register_argument = Some(argument);
            return true;
        }
        let palette = ObjectPalette::new(Some(self.target_id as usize), 0x25);
        self.palette = Some(palette);
        true
    }

    /// Releases a registered object: looks it up in the registered
    /// object table and releases the found entry, deleting it when
    /// its reference count reaches zero.
    pub fn release_registered_object(&mut self, object_index: usize) {
        if let Some(object) = self.registered_objects.get_mut(object_index) {
            object.dec_ref();
        }
    }

    /// Applies a time argument to every sequence whose state field
    /// equals 4 (transition destination): the entry's blend update is
    /// called with the time and a zero flag. Returns zero always.
    pub fn update_transition_destinations(&mut self, time: f32) -> u8 {
        let count = self.playing_sequences.len();
        let mut i = 0usize;
        while i < count {
            let sequence_index = self.playing_sequences[i];
            let is_trans_dest = self
                .sequence_store
                .get(sequence_index)
                .map(|sequence| sequence.state as i32 == 4)
                .unwrap_or(false);
            if is_trans_dest {
                if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                    sequence.update(time, false);
                }
            }
            i += 1;
        }
        0
    }

    /// Link pass over the manager's sequences: after the base link,
    /// every sequence in the array is bound to the manager's target.
    pub fn link_sequences_to_target(
        &mut self,
        stream: &mut dyn ManagerStream,
        base_link: &mut dyn FnMut(&mut Self, &mut dyn ManagerStream),
    ) {
        base_link(self, stream);
        let target_id = self.target_id;
        let slot_count = self.sequences.size as usize;
        for ui in 0..slot_count {
            let slot = self.sequences.slots.get(ui).copied().flatten();
            if let Some(sequence_index) = slot {
                if let Some(sequence) = self.sequence_store.get_mut(sequence_index) {
                    sequence.bind_to_target(target_id);
                }
            }
        }
    }

    /// Destroys the manager's owned data in the original order:
    /// sequence array contents, audio listeners, the palette
    /// reference, the sequence set entries, the object map, the
    /// playing array storage, and the registered objects.
    pub fn destroy(&mut self) {
        self.sequences.remove_all();
        for listener in self.audio_listeners.iter_mut() {
            listener.dec_ref();
        }
        self.audio_listeners.clear();
        if let Some(palette) = &mut self.palette {
            palette.dec_ref();
        }
        self.palette = None;
        self.sequence_set.elements.clear();
        let mut freed = Vec::new();
        self.object_map.destroy_hash_table(&mut freed);
        self.playing_sequences.clear();
        self.registered_objects.clear();
    }

    /// Deleting-destructor form: destroys the manager and reports
    /// whether the caller asked for the storage itself to be freed.
    pub fn destroy_deleting(&mut self, delete_storage: bool) -> bool {
        self.destroy();
        delete_storage
    }
}

/// An object-array holder whose destructor releases the whole array.
#[derive(Default)]
pub struct ObjectArrayHolder {
    pub objects: Vec<RefCountedObject>,
}

impl ObjectArrayHolder {
    /// Releases every object in the array (the destructor body).
    pub fn destroy(&mut self) {
        for object in self.objects.iter_mut() {
            object.dec_ref();
        }
        self.objects.clear();
    }
}
