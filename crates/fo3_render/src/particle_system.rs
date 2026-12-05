//! Canon runtime for the particle-system core: the particle system update
//! loop and modifier list, the emitter controller with its interpolators,
//! and the shared stream/clone/viewer-string shells those classes use.
//!
//! Behaviour is implemented element-for-element from the canon bodies of
//! the Gamebryo particle core (system update, reset-on-loop, emitter
//! controller update and interval emission, blend interpolation). Where a
//! canon body calls into a base class whose body lives in another canon
//! file, the call is kept as a named hook/counter so the call order and
//! conditions stay visible.

use glam::{Mat3, Vec3};

use super::particle_mesh_emitter::{MeshEmitter, MeshGeometryData};
use std::cell::Cell;
use std::collections::{HashMap, VecDeque};

/// Canon "no time yet" sentinel: -3.402823466e+38 (negative FLT_MAX).
pub const NEG_TIME: f32 = -f32::MAX;
/// Divisor for the canon random source (RAND_MAX as a double).
pub const RAND_DIVISOR: f64 = 32767.0;
/// Range of the canon zero-phase randomization: the unit random is
/// scaled by this value (in double precision) before being stored
/// as the controller phase.
pub const PHASE_RANDOM_RANGE: f64 = 100.0;
/// Returned when an interpolator controller id matches nothing.
pub const INVALID_INTERPOLATOR_INDEX: u16 = 0xFFFF;
/// Object flag set on ancestors when a system gains its first particles.
pub const ANCESTOR_PARTICLE_FLAG: u32 = 0x0040_0000;

/// Source of canon random integers (the CRT rand range 0..=32767).
pub trait CanonRandom {
    fn next_int(&mut self) -> i32;
}

/// Unit-interval random: (float)rand() / 32767.0, evaluated in double.
pub fn unit_random<R: CanonRandom + ?Sized>(rng: &mut R) -> f32 {
    (rng.next_int() as f64 / RAND_DIVISOR) as f32
}

/// Double-precision unit random used by the mesh-emitter index picks.
pub fn unit_random_f64<R: CanonRandom + ?Sized>(rng: &mut R) -> f64 {
    rng.next_int() as f64 / RAND_DIVISOR
}

// ---------------------------------------------------------------------------
// Transforms (rotation / translation / uniform scale)
// ---------------------------------------------------------------------------

/// A rotation + translation + uniform-scale transform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub rotation: Mat3,
    pub translation: Vec3,
    pub scale: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Transform::IDENTITY
    }
}

impl Transform {
    pub const IDENTITY: Transform = Transform {
        rotation: Mat3::IDENTITY,
        translation: Vec3::ZERO,
        scale: 1.0,
    };

    /// Point transform: rotation * (scale * p) + translation.
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        self.rotation * (p * self.scale) + self.translation
    }

    /// Rotation-only vector transform (no scale, no translation).
    pub fn rotate_vector(&self, v: Vec3) -> Vec3 {
        self.rotation * v
    }

    /// Inverse transform: transposed rotation, reciprocal scale, and
    /// translation -(R^T * t) / scale.
    pub fn inverse(&self) -> Transform {
        let inv_rotation = self.rotation.transpose();
        let inv_scale = 1.0 / self.scale;
        Transform {
            rotation: inv_rotation,
            translation: (inv_rotation * (-self.translation)) * inv_scale,
            scale: inv_scale,
        }
    }

    /// Composition: applies `other` first, then `self`.
    pub fn compose(&self, other: &Transform) -> Transform {
        Transform {
            rotation: self.rotation * other.rotation,
            translation: self.rotation * (other.translation * self.scale) + self.translation,
            scale: self.scale * other.scale,
        }
    }
}

/// Unitizes `v` in place and returns its original length.
pub fn unitize(v: &mut Vec3) -> f32 {
    let len = v.length();
    if len > 0.0 {
        *v /= len;
    }
    len
}

/// Returns `v` scaled so its length becomes `target` (zero stays zero).
pub fn scaled_to_length(v: Vec3, target: f32) -> Vec3 {
    let len = v.length();
    if len == 0.0 {
        Vec3::ZERO
    } else {
        v * (target / len)
    }
}

// ---------------------------------------------------------------------------
// Viewer strings (the debug string list the canon GetViewerStrings fills)
// ---------------------------------------------------------------------------

/// Growable string list with the canon grow-by behaviour.
#[derive(Clone, Debug, Default)]
pub struct ViewerStrings {
    pub strings: Vec<String>,
    pub max_size: usize,
    pub grow_by: usize,
}

impl ViewerStrings {
    pub fn new(grow_by: usize) -> Self {
        ViewerStrings {
            strings: Vec::new(),
            max_size: 0,
            grow_by,
        }
    }

    pub fn set_size(&mut self, new_max: usize) {
        self.max_size = new_max;
    }

    pub fn set_at(&mut self, index: usize, value: String) {
        if index == self.strings.len() {
            self.strings.push(value);
        } else if index < self.strings.len() {
            self.strings[index] = value;
        }
    }

    /// Appends a string, growing capacity by grow_by when full.
    pub fn add(&mut self, value: String) -> usize {
        let index = self.strings.len();
        if index >= self.max_size {
            self.set_size(index + self.grow_by);
        }
        self.set_at(index, value);
        index
    }

    /// Axis entries use the same append path as canon's axis helper.
    pub fn add_axis(&mut self, value: String) -> usize {
        self.add(value)
    }
}

/// "label = value" viewer entry for text values.
pub fn viewer_string_text(label: &str, value: &str) -> String {
    format!("{} = {}", label, value)
}

/// "label = value" viewer entry for unsigned values.
pub fn viewer_string_uint(label: &str, value: u32) -> String {
    format!("{} = {}", label, value)
}

/// "label = value" viewer entry for float values.
pub fn viewer_string_float(label: &str, value: f32) -> String {
    format!("{} = {}", label, value)
}

// ---------------------------------------------------------------------------
// Float primitive set (growable float array used for emission ages)
// ---------------------------------------------------------------------------

/// Growable float array: capacity doubles on growth, starting from 1.
#[derive(Clone, Debug, Default)]
pub struct FloatArray {
    pub items: Vec<f32>,
    pub capacity: usize,
}

impl FloatArray {
    pub fn new() -> Self {
        FloatArray {
            items: Vec::new(),
            capacity: 0,
        }
    }

    /// Resizes the allocation, copying the live elements across.
    pub fn set_size(&mut self, new_capacity: usize) {
        if new_capacity == self.capacity {
            return;
        }
        let mut next = Vec::with_capacity(new_capacity);
        next.extend_from_slice(&self.items);
        self.items = next;
        self.capacity = new_capacity;
    }

    /// Appends a value, growing to capacity*2 (or 1) when full.
    pub fn push_back(&mut self, value: f32) {
        if self.items.len() == self.capacity {
            let n = if self.capacity > 0 {
                self.capacity + self.capacity
            } else {
                1
            };
            self.set_size(n);
        }
        self.items.push(value);
    }

    /// Drops the element count back to zero, keeping the allocation.
    pub fn reset_count(&mut self) {
        self.items.clear();
    }
}

// ---------------------------------------------------------------------------
// Interpolators
// ---------------------------------------------------------------------------

/// One float animation key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatKey {
    pub time: f32,
    pub value: f32,
}

/// One boolean animation key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoolKey {
    pub time: f32,
    pub value: bool,
}

/// Float interpolator: posed (constant) or keyed with linear blending.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatInterpolator {
    pub keys: Vec<FloatKey>,
    pub posed_value: f32,
    pub key_type: u32,
}

impl FloatInterpolator {
    pub fn new(posed_value: f32) -> Self {
        FloatInterpolator {
            keys: Vec::new(),
            posed_value,
            key_type: 0,
        }
    }

    pub fn is_posed(&self) -> bool {
        self.keys.is_empty()
    }

    /// Replaces the key array (the link step steals the source array).
    pub fn set_animation_keys(&mut self, keys: Vec<FloatKey>, key_type: u32) {
        self.keys = keys;
        self.key_type = key_type;
    }

    pub fn value_at(&self, time: f32) -> f32 {
        if self.keys.is_empty() {
            return self.posed_value;
        }
        let keys = &self.keys;
        if time <= keys[0].time {
            return keys[0].value;
        }
        for w in keys.windows(2) {
            if time <= w[1].time {
                let (t0, v0) = (w[0].time, w[0].value);
                let (t1, v1) = (w[1].time, w[1].value);
                if t1 <= t0 {
                    return v1;
                }
                return v0 + (v1 - v0) * ((time - t0) / (t1 - t0));
            }
        }
        keys[keys.len() - 1].value
    }

    /// Canon update entry: writes the sampled value, always succeeds.
    pub fn update_value(&self, time: f32, out: &mut f32) -> bool {
        *out = self.value_at(time);
        true
    }

    pub fn time_range(&self) -> (f32, f32) {
        match (self.keys.first(), self.keys.last()) {
            (Some(first), Some(last)) => (first.time, last.time),
            _ => (0.0, 0.0),
        }
    }
}

/// Key data held by a boolean interpolator: the key array, its
/// count (the array length) and its key type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoolKeyData {
    pub keys: Vec<BoolKey>,
    pub key_type: u32,
    /// Set from the key type by the data's own key setup.
    pub key_type_byte: u8,
}

impl BoolKeyData {
    /// Key setup on the data object: the previous key array is
    /// released first (through the cleanup for the previous key
    /// type); then, when both a key array and a nonzero key type
    /// are supplied, the array and type are stored and the mapped
    /// type byte is set; otherwise the array, count, type and type
    /// byte are all cleared.
    pub fn set_keys(&mut self, keys: Vec<BoolKey>, key_type: u32) {
        if !keys.is_empty() && key_type != 0 {
            self.key_type_byte = key_type as u8;
            self.keys = keys;
            self.key_type = key_type;
        } else {
            self.keys = Vec::new();
            self.key_type = 0;
            self.key_type_byte = 0;
        }
    }
}

/// Boolean interpolator: posed (constant) or keyed with step blending.
#[derive(Clone, Debug, PartialEq)]
pub struct BoolInterpolator {
    pub keys: Vec<BoolKey>,
    pub posed_value: bool,
    pub key_type: u32,
    /// Lazily created key-data object; absent until the key setup
    /// step first needs it.
    pub key_data: Option<Box<BoolKeyData>>,
    /// Cleared by the key setup step after it stores new keys.
    pub key_data_changed: bool,
}

impl BoolInterpolator {
    pub fn new(posed_value: bool) -> Self {
        BoolInterpolator {
            keys: Vec::new(),
            posed_value,
            key_type: 0,
            key_data: None,
            key_data_changed: false,
        }
    }

    /// Key setup: when the key type is nonzero, the key-data object
    /// is created if it does not exist yet, its key setup runs with
    /// the supplied keys and type, and the changed flag is cleared;
    /// when the key type is zero, the existing key-data object (if
    /// any) is set up with no keys instead.
    pub fn setup_key_data(&mut self, keys: Vec<BoolKey>, key_type: u32) {
        if key_type > 0 {
            if self.key_data.is_none() {
                self.key_data = Some(Box::new(BoolKeyData::default()));
            }
            if let Some(data) = &mut self.key_data {
                data.set_keys(keys, key_type);
            }
            self.key_data_changed = false;
        } else if let Some(data) = &mut self.key_data {
            data.set_keys(Vec::new(), 0);
        }
    }

    pub fn is_posed(&self) -> bool {
        self.keys.is_empty()
    }

    pub fn set_animation_keys(&mut self, keys: Vec<BoolKey>, key_type: u32) {
        self.keys = keys;
        self.key_type = key_type;
    }

    pub fn value_at(&self, time: f32) -> bool {
        interpolate_bool_key(time, &self.keys, &mut 0).unwrap_or(self.posed_value)
    }

    /// Canon update entry: writes the sampled value, always succeeds.
    pub fn update_value(&self, time: f32, out: &mut bool) -> bool {
        *out = self.value_at(time);
        true
    }

    pub fn time_range(&self) -> (f32, f32) {
        match (self.keys.first(), self.keys.last()) {
            (Some(first), Some(last)) => (first.time, last.time),
            _ => (0.0, 0.0),
        }
    }
}

/// Step interpolation over boolean keys with a carried last-index hint:
/// the value of the last key at or before `time` (the first key's value
/// when `time` precedes every key). Returns None for an empty key array.
pub fn interpolate_bool_key(time: f32, keys: &[BoolKey], last_index: &mut u32) -> Option<bool> {
    if keys.is_empty() {
        return None;
    }
    let mut i = (*last_index as usize).min(keys.len() - 1);
    if keys[i].time > time {
        i = 0;
    }
    while i + 1 < keys.len() && keys[i + 1].time <= time {
        i += 1;
    }
    *last_index = i as u32;
    Some(keys[i].value)
}

/// Which blend flavour a blend interpolator carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendKind {
    Float,
    Bool,
}

/// One blend channel: a stored value plus raw/normalized weights and the
/// channel's own interpolator.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendEntry {
    pub value: f32,
    pub weight: f32,
    pub normalized_weight: f32,
    pub interpolator: Option<Box<Interpolator>>,
}

/// Blend interpolator: weighted channels with a highest-weight pick.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendInterpolator {
    pub kind: BlendKind,
    pub entries: Vec<BlendEntry>,
    /// Single-channel shortcut: when set, the stored index/value pair is
    /// returned directly by value lookups.
    pub single_channel: bool,
    pub single_index: u8,
    pub single_value: f32,
    /// The single interpolator, kept apart from the channel array:
    /// when exactly one channel is present, range propagation goes
    /// to this interpolator alone.
    pub single_interpolator: Option<Box<Interpolator>>,
    /// When set, the highest-weight search returns the fixed index.
    pub fixed: bool,
    pub fixed_index: u8,
    pub accumulate: bool,
    pub manager_controlled: bool,
    pub weight_threshold: f32,
    pub lo_key_time: f32,
    pub hi_key_time: f32,
}

impl BlendInterpolator {
    pub fn new(
        kind: BlendKind,
        accumulate: bool,
        manager_controlled: bool,
        weight_threshold: f32,
        array_size: u8,
    ) -> Self {
        let mut entries = Vec::new();
        entries.resize_with(array_size as usize, || BlendEntry {
            value: 0.0,
            weight: 0.0,
            normalized_weight: 0.0,
            interpolator: None,
        });
        BlendInterpolator {
            kind,
            entries,
            single_channel: false,
            single_index: 0,
            single_value: 0.0,
            single_interpolator: None,
            fixed: false,
            fixed_index: 0,
            accumulate,
            manager_controlled,
            weight_threshold,
            lo_key_time: NEG_TIME,
            hi_key_time: NEG_TIME,
        }
    }

    /// Recomputes normalized weights as weight / total weight.
    pub fn update_normalized_weights(&mut self) {
        let total: f32 = self.entries.iter().map(|e| e.weight).sum();
        for e in &mut self.entries {
            e.normalized_weight = if total != 0.0 {
                e.weight / total
            } else {
                0.0
            };
        }
    }

    /// Highest-weight channel: the fixed index when fixed, else the first
    /// channel whose weight beats the running best (starting at 0.0);
    /// 0xFF when no channel has positive weight.
    pub fn find_highest_weight_index(&self) -> u8 {
        if self.fixed {
            return self.fixed_index;
        }
        let mut best_weight = 0.0f32;
        let mut best_index: u8 = 0xFF;
        for (i, e) in self.entries.iter().enumerate() {
            if e.weight > best_weight {
                best_weight = e.weight;
                best_index = i as u8;
            }
        }
        if best_index == 0xFF {
            return 0xFF;
        }
        best_index
    }

    /// Stored value for a channel, with the single-channel shortcut.
    pub fn get_value_for_index(&self, index: u8) -> f32 {
        if self.single_channel && index == self.single_index {
            return self.single_value;
        }
        self.entries[index as usize].value
    }

    /// Active time-range propagation: when exactly one channel is
    /// present, the range goes only to the single interpolator and
    /// no channel entry is touched; otherwise the range goes to
    /// every present channel interpolator, in channel order. The
    /// blend itself stores no range.
    pub fn set_time_range(&mut self, lo: f32, hi: f32) {
        if self.single_channel {
            if let Some(interp) = &mut self.single_interpolator {
                interp.set_time_range(lo, hi);
            }
            return;
        }
        for e in &mut self.entries {
            if let Some(interp) = &mut e.interpolator {
                interp.set_time_range(lo, hi);
            }
        }
    }

    pub fn time_range(&self) -> (f32, f32) {
        (self.lo_key_time, self.hi_key_time)
    }
}

/// Any interpolator the particle controllers can hold.
#[derive(Clone, Debug, PartialEq)]
pub enum Interpolator {
    Float(FloatInterpolator),
    Bool(BoolInterpolator),
    Blend(Box<BlendInterpolator>),
}

impl Interpolator {
    pub fn is_posed(&self) -> bool {
        match self {
            Interpolator::Float(f) => f.is_posed(),
            Interpolator::Bool(b) => b.is_posed(),
            Interpolator::Blend(_) => false,
        }
    }

    pub fn as_blend_mut(&mut self) -> Option<&mut BlendInterpolator> {
        match self {
            Interpolator::Blend(b) => Some(b),
            _ => None,
        }
    }

    pub fn time_range(&self) -> (f32, f32) {
        match self {
            Interpolator::Float(f) => f.time_range(),
            Interpolator::Bool(b) => b.time_range(),
            Interpolator::Blend(b) => b.time_range(),
        }
    }

    pub fn set_time_range(&mut self, lo: f32, hi: f32) {
        if let Interpolator::Blend(b) = self {
            b.set_time_range(lo, hi);
        }
    }

    /// Active time-range propagation entry: forwards the range to
    /// this interpolator's own range handling.
    pub fn set_active_time_range(&mut self, start: f32, end: f32) {
        self.set_time_range(start, end);
    }

    /// Clone processing for this interpolator: records the call on
    /// the clone process.
    pub fn process_clone(&mut self, process: &mut CloneProcess) {
        process.process_clone_calls += 1;
    }

    /// Streamable registration for this interpolator: records the
    /// call on the shared registration counter.
    pub fn register_streamables(&mut self, register_calls: &mut u32) {
        *register_calls += 1;
    }

    /// Viewer strings: the class name line for this interpolator.
    pub fn append_viewer_strings(&self, strings: &mut ViewerStrings) {
        let name = match self {
            Interpolator::Float(_) => "NiFloatInterpolator",
            Interpolator::Bool(_) => "NiBoolInterpolator",
            Interpolator::Blend(b) => match b.kind {
                BlendKind::Float => "NiBlendFloatInterpolator",
                BlendKind::Bool => "NiBlendBoolInterpolator",
            },
        };
        strings.add(name.to_string());
    }
}

/// Resolves the effective interpolator behind a possibly-blend
/// interpolator: for a blend, the highest-weight channel's interpolator
/// (after a normalized-weight refresh); otherwise the interpolator
/// itself. Returns the channel index used, when a blend was resolved.
pub fn resolve_effective_interpolator(interp: &mut Interpolator) -> Option<u8> {
    if let Interpolator::Blend(blend) = interp {
        blend.update_normalized_weights();
        let index = blend.find_highest_weight_index();
        if index == 0xFF {
            return None;
        }
        return Some(index);
    }
    Some(0)
}

// ---------------------------------------------------------------------------
// Stream / clone support shells
// ---------------------------------------------------------------------------

/// Link-resolution stream model: loaded objects and link ids are queued
/// by the loader; the canon LinkObject/LoadModifiers steps consume them
/// in order.
#[derive(Default)]
pub struct LinkStream {
    pub nif_version: u32,
    pub link_ids: VecDeque<u32>,
    pub loaded_modifiers: VecDeque<RuntimeModifier>,
    pub loaded_interpolators: VecDeque<Option<Interpolator>>,
    pub reset_state_calls: u32,
}

impl LinkStream {
    pub fn reset_stream_state(&mut self) {
        self.reset_state_calls += 1;
    }

    pub fn get_link_id(&mut self) -> u32 {
        self.link_ids.pop_front().unwrap_or(0)
    }

    pub fn take_loaded_modifier(&mut self) -> Option<RuntimeModifier> {
        self.loaded_modifiers.pop_front()
    }

    pub fn take_loaded_interpolator(&mut self) -> Option<Interpolator> {
        self.loaded_interpolators.pop_front().flatten()
    }
}

/// Byte sink for the canon SaveBinary bodies, with link-id recording.
#[derive(Default)]
pub struct SaveSink {
    pub bytes: Vec<u8>,
    pub links: Vec<Option<u32>>,
    pub base_save_calls: u32,
}

impl SaveSink {
    pub fn write_u8(&mut self, v: u8) {
        self.bytes.push(v);
    }

    pub fn write_u16(&mut self, v: u16) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_f32(&mut self, v: f32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_color4(&mut self, c: [f32; 4]) {
        for v in c {
            self.write_f32(v);
        }
    }

    pub fn save_link(&mut self, id: Option<u32>) {
        self.links.push(id);
    }
}

/// Clone-process model: an object-to-object clone map plus call
/// counters so the canon ProcessClone/CopyMemberData traversal
/// order stays observable. Lookups return the cloned object itself
/// (a geometry clone, or the emitter clone that clone-items writes
/// into), never just a mapped id.
#[derive(Default)]
pub struct CloneProcess {
    pub geometry_clones: HashMap<u32, MeshGeometryData>,
    pub emitter_clones: HashMap<u32, MeshEmitter>,
    pub process_clone_calls: u32,
    /// Base clone-items calls: clone-items records its base call
    /// here, first and unconditionally, because the process is the
    /// call's argument and is present on every run — including the
    /// runs where the emitter's own clone is absent from the map.
    pub base_clone_items_calls: u32,
}

impl CloneProcess {
    /// Records the cloned geometry for a source geometry id.
    pub fn register_geometry_clone(&mut self, source_id: u32, clone: MeshGeometryData) {
        self.geometry_clones.insert(source_id, clone);
    }

    /// The cloned geometry object recorded for a source geometry
    /// id, when the clone map holds one.
    pub fn lookup_geometry_clone(&self, source_id: u32) -> Option<&MeshGeometryData> {
        self.geometry_clones.get(&source_id)
    }

    /// Records the cloned emitter for a source emitter id.
    pub fn register_emitter_clone(&mut self, source_id: u32, clone: MeshEmitter) {
        self.emitter_clones.insert(source_id, clone);
    }

    /// The cloned emitter object recorded for a source emitter
    /// id, when the clone map holds one.
    pub fn lookup_emitter_clone(&self, source_id: u32) -> Option<&MeshEmitter> {
        self.emitter_clones.get(&source_id)
    }

    /// The cloned emitter object recorded for a source emitter
    /// id, when the clone map holds one.
    pub fn lookup_emitter_clone_mut(&mut self, source_id: u32) -> Option<&mut MeshEmitter> {
        self.emitter_clones.get_mut(&source_id)
    }
}

// ---------------------------------------------------------------------------
// Particle system runtime (system update, modifier list, reset)
// ---------------------------------------------------------------------------

/// One runtime modifier in a particle system's ordered list.
#[derive(Clone, Debug, Default)]
pub struct RuntimeModifier {
    pub name: String,
    /// Interned name key compared by the key-based modifier lookup.
    pub name_key: u32,
    /// Sort key (the modifier order) for sorted insertion.
    pub order: u32,
    pub active: bool,
    /// True for the bound-update modifier, whose update is deferred to
    /// run after every other modifier in the system update.
    pub is_bound_update: bool,
    /// Set when the modifier has been attached to its target system.
    pub target_attached: bool,
    pub update_calls: u32,
    pub reset_calls: u32,
    pub process_clone_calls: u32,
    pub register_streamable_calls: u32,
    /// Behaviour hook run by the system update for this modifier.
    pub on_update: Option<fn(&mut ParticleSystemData, f32)>,
}

impl RuntimeModifier {
    /// Construction forwards the modifier name to the base modifier
    /// state, which stores it; every other field starts at its
    /// default.
    pub fn new(name: &str) -> Self {
        RuntimeModifier {
            name: name.to_string(),
            ..RuntimeModifier::default()
        }
    }

    pub fn update(&mut self, time: f32, data: &mut ParticleSystemData) {
        self.update_calls += 1;
        if let Some(f) = self.on_update {
            f(data, time);
        }
    }

    pub fn reset(&mut self) {
        self.reset_calls += 1;
    }

    pub fn process_clone(&mut self, _process: &mut CloneProcess) {
        self.process_clone_calls += 1;
    }

    pub fn register_streamables(&mut self) {
        self.register_streamable_calls += 1;
    }
}

/// Particle data block state the system update drives.
#[derive(Clone, Debug, Default)]
pub struct ParticleSystemData {
    pub particle_count: usize,
    pub max_particles: usize,
    /// Time value consulted by the scheduled-update path.
    pub accumulated_time: f32,
    pub geometry_flag: bool,
    pub reset_word_a: u16,
    pub reset_word_b: u16,
    pub prepare_calls: u32,
    pub finish_codes: Vec<u32>,
    pub process_clone_calls: u32,
}

impl ParticleSystemData {
    /// Pre-update data hook run before the modifier pass.
    pub fn prepare_update(&mut self) {
        self.prepare_calls += 1;
    }

    /// Post-update data hook; the system update passes code 7.
    pub fn finish_update(&mut self, code: u32) {
        self.finish_codes.push(code);
    }

    pub fn set_geometry_flag(&mut self, value: bool) {
        self.geometry_flag = value;
    }

    pub fn process_clone(&mut self, _process: &mut CloneProcess) {
        self.process_clone_calls += 1;
    }
}

/// A controller chained on the system, for the reset-on-loop pass.
#[derive(Clone, Debug, Default)]
pub struct RuntimeController {
    /// True when the controller dynamic-casts to the particle-system
    /// controller family that reset-on-loop notifies.
    pub is_particle_controller: bool,
    pub reset_calls: u32,
}

impl RuntimeController {
    pub fn reset(&mut self) {
        self.reset_calls += 1;
    }
}

/// An ancestor node for the first-particles notification walk.
#[derive(Clone, Debug, Default)]
pub struct AncestorNode {
    /// The ancestor test the update walk performs (geometry-bearing).
    pub is_geometry: bool,
    pub object_flags: u32,
}

/// Runtime particle system: ordered modifier list plus update state.
#[derive(Clone, Debug, Default)]
pub struct ParticleSystemRuntime {
    pub modifiers: Vec<RuntimeModifier>,
    pub data: ParticleSystemData,
    pub controllers: Vec<RuntimeController>,
    /// Ancestors from nearest to farthest.
    pub ancestors: Vec<AncestorNode>,
    pub last_time: f32,
    pub has_accumulation: bool,
    pub world_space: bool,
    pub object_flags: u32,
    /// Set by sorted insertion when a bound-update modifier attaches.
    pub bound_update_attached: bool,
    /// Accumulated emitter time offset read by the emitter controller.
    pub emitter_time_offset: f32,
    loop_reset_time: f32,
    pub base_load_calls: u32,
    pub base_register_calls: u32,
    pub base_process_clone_calls: u32,
}

impl ParticleSystemRuntime {
    pub fn new() -> Self {
        ParticleSystemRuntime {
            last_time: NEG_TIME,
            loop_reset_time: NEG_TIME,
            ..Default::default()
        }
    }

    /// System update: resets on time rewind or pending accumulation,
    /// runs active modifiers in list order with the bound-update
    /// modifier deferred to last, and notifies the first geometry
    /// ancestor when the system gains its first particles.
    pub fn update(&mut self, time: f32) {
        let was_empty = self.data.particle_count == 0;
        self.data.prepare_update();
        if self.has_accumulation || self.last_time > time {
            self.reset_on_loop();
            self.has_accumulation = false;
        }
        if self.last_time == NEG_TIME {
            self.last_time = time;
        }
        // Split the modifier list out so modifiers can mutate the data;
        // list order is preserved, only the update timing is deferred.
        let mut modifiers = std::mem::take(&mut self.modifiers);
        let mut deferred_index: Option<usize> = None;
        for (i, modifier) in modifiers.iter_mut().enumerate() {
            if modifier.is_bound_update {
                deferred_index = Some(i);
            } else if modifier.active {
                modifier.update(time, &mut self.data);
            }
        }
        if let Some(i) = deferred_index {
            if modifiers[i].active {
                modifiers[i].update(time, &mut self.data);
            }
        }
        self.modifiers = modifiers;
        self.data.finish_update(7);
        self.last_time = time;
        if was_empty && self.data.particle_count != 0 {
            for ancestor in &mut self.ancestors {
                if ancestor.is_geometry {
                    ancestor.object_flags |= ANCESTOR_PARTICLE_FLAG;
                    break;
                }
            }
        }
    }

    /// Reset-on-loop: clears the data reset words and the loop time,
    /// resets every modifier, then resets each chained controller that
    /// belongs to the particle-controller family.
    pub fn reset_on_loop(&mut self) {
        self.data.set_geometry_flag(false);
        self.data.reset_word_a = 0;
        self.data.reset_word_b = 0;
        self.loop_reset_time = NEG_TIME;
        for modifier in &mut self.modifiers {
            modifier.reset();
        }
        for controller in &mut self.controllers {
            if controller.is_particle_controller {
                controller.reset();
            }
        }
    }

    /// Selective-update flags: forces selective update on and rigid
    /// off, then folds them into the object flags word (bit 1 from
    /// selective, bits 2-3 always set, bit 4 from rigid).
    pub fn set_selective_update_flags(
        &mut self,
        selective_update: &mut bool,
        _selective_update_transforms: bool,
        rigid: &mut bool,
    ) {
        *selective_update = true;
        *rigid = false;
        if *selective_update {
            self.object_flags |= 2;
        } else {
            self.object_flags &= !2;
        }
        self.object_flags |= 0xC;
        if *rigid {
            self.object_flags |= 0x10;
        } else {
            self.object_flags &= !0x10;
        }
    }

    /// Key-based modifier lookup over the ordered list.
    pub fn find_modifier_by_key(&self, key: u32) -> Option<usize> {
        self.modifiers.iter().position(|m| m.name_key == key)
    }

    /// Name-based modifier lookup over the ordered list.
    pub fn find_modifier_by_name(&self, name: &str) -> Option<usize> {
        self.modifiers.iter().position(|m| m.name == name)
    }

    /// Sorted insertion by modifier order; the modifier is attached to
    /// this system, and attaching a bound-update modifier raises the
    /// system's bound-update flag.
    pub fn insert_modifier_sorted(&mut self, mut modifier: RuntimeModifier) {
        modifier.target_attached = true;
        if modifier.is_bound_update {
            self.bound_update_attached = true;
        }
        let pos = self
            .modifiers
            .iter()
            .position(|m| m.order > modifier.order)
            .unwrap_or(self.modifiers.len());
        self.modifiers.insert(pos, modifier);
    }

    /// Load-time modifier wiring: base load hook, then the modifier
    /// count as a link id, then that many loaded modifiers inserted
    /// sorted (and attached) one by one.
    pub fn load_modifiers(&mut self, stream: &mut LinkStream) {
        self.base_load_calls += 1;
        let num_modifiers = stream.get_link_id();
        if num_modifiers > 0 {
            for _ in 0..num_modifiers {
                if let Some(modifier) = stream.take_loaded_modifier() {
                    self.insert_modifier_sorted(modifier);
                }
            }
        }
    }

    /// Streamable registration: base first, then every modifier.
    pub fn register_streamables(&mut self, base_ok: bool) -> bool {
        if !base_ok {
            return false;
        }
        self.base_register_calls += 1;
        for modifier in &mut self.modifiers {
            modifier.register_streamables();
        }
        true
    }

    /// Clone processing: base first, then every modifier in list
    /// order, then the particle data.
    pub fn process_clone(&mut self, process: &mut CloneProcess) {
        self.base_process_clone_calls += 1;
        process.process_clone_calls += 1;
        for modifier in &mut self.modifiers {
            modifier.process_clone(process);
        }
        self.data.process_clone(process);
    }

    /// Scheduled update: when a task system is present and enabled, the
    /// data has accumulated time, and this is the main thread, the
    /// update is queued as a task; a failed queue (or no free task)
    /// falls through to the direct update.
    pub fn update_scheduled(&mut self, time: f32, tasks: Option<&mut UpdateTaskSystem>) {
        if let Some(tasks) = tasks {
            if tasks.enabled && self.data.accumulated_time > 0.0 && tasks.is_main_thread {
                if let Some(mut task) = tasks.pop_task() {
                    task.assign(self as *const ParticleSystemRuntime as usize, time);
                    if tasks.queue(&task) {
                        return;
                    }
                    task.release();
                }
            }
        }
        self.update(time);
    }

    /// Viewer strings for the system: class name, world-space flag,
    /// modifier count, live particle count, and particle capacity.
    pub fn get_viewer_strings(&self, strings: &mut ViewerStrings) {
        strings.add("NiParticleSystem".to_string());
        strings.add(viewer_string_text(
            "World Space",
            if self.world_space { "true" } else { "false" },
        ));
        strings.add(viewer_string_uint(
            "NumMods",
            self.modifiers.len() as u32,
        ));
        strings.add(viewer_string_uint(
            "NumParticles",
            self.data.particle_count as u32,
        ));
        strings.add(viewer_string_uint(
            "MaxParticles",
            self.data.max_particles as u32,
        ));
    }

    /// RTTI accessor for this address: the object it returns is
    /// the geometry morpher controller's, so the name table is
    /// that class and its base chain (geometry morpher controller,
    /// interpolator controller, time controller, object).
    pub fn class_names() -> &'static [&'static str] {
        &[
            "NiGeomMorpherController",
            "NiInterpController",
            "NiTimeController",
            "NiObject",
        ]
    }
}

/// Reference-object state: the scalar fields a reference object's
/// initialization zeroes, plus the base-initialization hook.
#[derive(Clone, Debug, Default)]
pub struct RefObject {
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub base_init_calls: u32,
}

impl RefObject {
    /// Initialization: the base initialization runs first, then
    /// field_08 is zeroed, the class-table word is assigned (the
    /// binary's vtable model; the port records the assignment by
    /// the base hook above and carries no vtable word), field_0c
    /// and field_10 are zeroed, and the object itself is returned.
    pub fn initialize(&mut self) -> &mut Self {
        self.base_init_calls += 1;
        self.field_08 = 0;
        self.field_0c = 0;
        self.field_10 = 0;
        self
    }
}

/// Class name table for the boolean key-data class, returned by
/// its static-data accessor.
pub fn bool_data_class_names() -> &'static [&'static str] {
    &["NiBoolData"]
}

/// Free-task pool + queue used by the scheduled update path.
#[derive(Default)]
pub struct UpdateTaskSystem {
    pub enabled: bool,
    pub is_main_thread: bool,
    pub free_tasks: Vec<UpdateTask>,
    pub queued: Vec<UpdateTask>,
    /// When true the next queue attempt fails (canon queue-full path).
    pub fail_next_queue: bool,
}

impl UpdateTaskSystem {
    pub fn pop_task(&mut self) -> Option<UpdateTask> {
        self.free_tasks.pop()
    }

    pub fn queue(&mut self, task: &UpdateTask) -> bool {
        if self.fail_next_queue {
            self.fail_next_queue = false;
            return false;
        }
        self.queued.push(task.clone());
        true
    }
}

/// One queued particle-system update task.
#[derive(Clone, Debug, Default)]
pub struct UpdateTask {
    pub system_id: usize,
    pub time: f32,
    pub released: bool,
}

impl UpdateTask {
    pub fn assign(&mut self, system_id: usize, time: f32) {
        self.system_id = system_id;
        self.time = time;
    }

    pub fn release(&mut self) {
        self.released = true;
    }
}

// ---------------------------------------------------------------------------
// Scene-graph shells filed with the particle system unit
// ---------------------------------------------------------------------------

/// World-transform state for a scene object: local and world transforms
/// plus the previous world transform.
#[derive(Clone, Debug, Default)]
pub struct WorldTransformState {
    pub local: Transform,
    pub world: Transform,
    pub previous_world: Transform,
    pub base_update_calls: u32,
}

impl WorldTransformState {
    /// World update: the base update runs first (it composes the
    /// world transform from the parent's world and the local
    /// transform), then the previous world becomes the current
    /// world, and when the object's world-space flag is set the
    /// world rotation and translation are reset to the identity
    /// transform's (the scale is left untouched).
    pub fn update_world(&mut self, parent: Option<&WorldTransformState>, world_space: bool) {
        self.base_update_calls += 1;
        self.world = match parent {
            Some(p) => p.world.compose(&self.local),
            None => self.local,
        };
        self.previous_world = self.world;
        if world_space {
            self.world.rotation = Mat3::IDENTITY;
            self.world.translation = Vec3::ZERO;
        }
    }
}

/// A bound in world space (center + radius).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldBound {
    pub center: Vec3,
    pub radius: f32,
}

impl WorldBound {
    /// Bound update from a source bound through a transform.
    pub fn update_from(&mut self, source: &WorldBound, transform: &Transform) {
        self.center = transform.transform_point(source.center);
        self.radius = source.radius * transform.scale;
    }
}

/// Bound propagation state for a scene object.
#[derive(Clone, Debug, Default)]
pub struct BoundPropagation {
    pub bound: WorldBound,
    pub bound_dirty: bool,
    /// When set, the world bound is copied from the parent's bound and
    /// scaled; otherwise it is updated through the local transform.
    pub use_parent_bound: bool,
    pub bound_scale: f32,
    pub base_update_calls: u32,
}

impl BoundPropagation {
    pub fn update_world_bound(
        &mut self,
        parent_bound: &WorldBound,
        local_transform: &Transform,
    ) {
        self.base_update_calls += 1;
        if !self.bound_dirty {
            return;
        }
        if self.use_parent_bound {
            self.bound = *parent_bound;
            self.bound.center *= self.bound_scale;
            self.bound.radius *= self.bound_scale;
        } else {
            self.bound.update_from(parent_bound, local_transform);
        }
    }
}

/// Selective scene-update dispatch state.
#[derive(Clone, Debug, Default)]
pub struct SceneUpdateState {
    pub object_flags: u32,
    pub world_data_calls: u32,
    pub downward_pass_calls: u32,
}

impl SceneUpdateState {
    /// Downward update pass: an already-updated marker short-circuits
    /// (setting the propagated flag); otherwise, when the selective
    /// bit (bit 2) is set, world data is updated, and the downward
    /// pass runs either way.
    pub fn update_downward(
        &mut self,
        args: &mut SceneUpdateArgs,
        _selective_arg: u32,
    ) {
        if args.already_updated {
            args.propagated = true;
            return;
        }
        let selective_on = ((self.object_flags >> 2) & 1) != 0;
        if selective_on {
            self.world_data_calls += 1;
        }
        self.downward_pass_calls += 1;
    }
}

/// Arguments for the downward update pass.
#[derive(Clone, Debug, Default)]
pub struct SceneUpdateArgs {
    pub already_updated: bool,
    pub propagated: bool,
}

/// A scene child entry for the controller-update traversal.
#[derive(Clone, Debug, Default)]
pub struct ControllerChild {
    pub update_calls: u32,
    pub last_time_bits: u32,
}

impl ControllerChild {
    pub fn update_selected(&mut self, first_value: u32, arg: u32) {
        self.update_calls += 1;
        self.last_time_bits = first_value ^ arg;
    }
}

/// A scene node whose children receive selected-controller updates.
#[derive(Clone, Debug, Default)]
pub struct ControllerNode {
    pub first_value: u32,
    pub children: Vec<ControllerChild>,
}

impl ControllerNode {
    pub fn update_controllers(&mut self, arg: u32) {
        let first = self.first_value;
        for child in &mut self.children {
            child.update_selected(first, arg);
        }
    }
}

// ---------------------------------------------------------------------------
// Reference-counted list (the intrusive list shells in the system unit)
// ---------------------------------------------------------------------------

/// Reference-counted pointer-list model: insertion primitives mirror
/// the canon list operations (add head, insert before, add tail).
#[derive(Clone, Debug, Default)]
pub struct RefList<T> {
    pub items: Vec<T>,
}

impl<T> RefList<T> {
    pub fn add_head(&mut self, item: T) {
        self.items.insert(0, item);
    }

    pub fn insert_before(&mut self, index: usize, item: T) {
        self.items.insert(index, item);
    }

    pub fn add_tail(&mut self, item: T) {
        self.items.push(item);
    }

    /// Anchor insertion: a new node holding `item` is linked in
    /// directly after the anchor node at `anchor`. The new node's
    /// previous link is the anchor and its next link is the node
    /// that followed the anchor; that following node's previous
    /// link becomes the new node, or, when the anchor was the tail,
    /// the list tail becomes the new node. The element count grows
    /// by one and the new node's index is returned.
    pub fn insert_after_anchor(&mut self, anchor: usize, item: T) -> usize {
        let index = anchor + 1;
        self.items.insert(index, item);
        index
    }

    pub fn remove_all(&mut self) {
        self.items.clear();
    }
}

// ---------------------------------------------------------------------------
// Multi-bound node (bound list, equality, cloning, streaming)
// ---------------------------------------------------------------------------

/// One bound in a multi-bound node, keyed for sorted insertion.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiBound {
    pub key: u32,
    pub center: Vec3,
    pub radius: f32,
    pub attached_node: Option<u32>,
}

impl MultiBound {
    pub fn is_equal(&self, other: Option<&MultiBound>) -> bool {
        match other {
            None => false,
            Some(o) => self.key == o.key && self.center == o.center && self.radius == o.radius,
        }
    }

    pub fn attach(&mut self, node_id: u32) {
        self.attached_node = Some(node_id);
    }
}

/// Multi-bound scene node: a type/mode pair plus a key-sorted bound
/// list and an optional cloned multi-bound.
#[derive(Clone, Debug, Default)]
pub struct MultiBoundNode {
    pub node_id: u32,
    pub node_type: u8,
    pub mode: u8,
    pub bounds: RefList<MultiBound>,
    pub flag_c4: bool,
    pub value_d4: f32,
    pub flag_d9: bool,
    pub multi_bound: Option<Box<MultiBound>>,
    /// Streamed fields used by the save body.
    pub stream_flag: bool,
    pub stream_enum: u32,
    pub base_equal_calls: u32,
    pub base_copy_calls: u32,
    pub base_save_calls: u32,
    pub base_destroy_calls: u32,
}

impl MultiBoundNode {
    /// Factory construction: the base construction, then the
    /// world-space flag starts set and the d4 time field starts at
    /// the negative-time sentinel; the bound list starts empty.
    pub fn create() -> Self {
        let mut node = MultiBoundNode::default();
        node.flag_c4 = true;
        node.value_d4 = NEG_TIME;
        node
    }

    /// Sorted insertion by bound key: into an empty list at the head,
    /// before the first bound with a greater key, else at the tail;
    /// the bound is then attached to this node.
    pub fn insert_sorted(&mut self, mut bound: MultiBound) {
        if self.bounds.items.is_empty() {
            self.bounds.add_head(bound.clone());
        } else {
            let key = bound.key;
            let pos = self.bounds.items.iter().position(|b| b.key > key);
            match pos {
                Some(i) => self.bounds.insert_before(i, bound.clone()),
                None => self.bounds.add_tail(bound.clone()),
            }
        }
        bound.attach(self.node_id);
        // Keep the stored copy's attachment in step with the argument.
        if let Some(stored) = self
            .bounds
            .items
            .iter_mut()
            .find(|b| b.key == bound.key)
        {
            stored.attached_node = bound.attached_node;
        }
    }

    fn find_bound<'a>(list: &'a RefList<MultiBound>, probe: &MultiBound) -> Option<&'a MultiBound> {
        list.items.iter().find(|b| b.key == probe.key)
    }

    /// Equality: base equality, same type and mode, and every bound
    /// equal to the matching bound (by key) in the other node.
    pub fn is_equal(&self, other: &MultiBoundNode, base_equal: bool) -> bool {
        if !base_equal {
            return false;
        }
        if self.node_type != other.node_type || self.mode != other.mode {
            return false;
        }
        for bound in &self.bounds.items {
            let matched = Self::find_bound(&other.bounds, bound);
            if !bound.is_equal(matched) {
                return false;
            }
        }
        true
    }

    /// Member copy for cloning: base copy, the c4 flag, each bound
    /// cloned into the destination list, then the d4/d9 fields and
    /// the cloned multi-bound.
    pub fn copy_member_data(&self, dest: &mut MultiBoundNode, _process: &mut CloneProcess) {
        dest.base_copy_calls += 1;
        dest.flag_c4 = self.flag_c4;
        for bound in &self.bounds.items {
            dest.bounds.add_tail(bound.clone());
        }
        dest.value_d4 = self.value_d4;
        dest.flag_d9 = self.flag_d9;
        dest.multi_bound = self.multi_bound.clone();
    }

    pub fn create_clone(&self, process: &mut CloneProcess) -> MultiBoundNode {
        let mut clone = MultiBoundNode::create();
        self.copy_member_data(&mut clone, process);
        clone
    }

    /// Destruction shell: the bound list is emptied first, then the
    /// base destruction runs (the conditional self-delete is
    /// ownership in the port).
    pub fn destroy(&mut self) {
        self.bounds.remove_all();
        self.base_destroy_calls += 1;
    }

    /// Save body: base save, the stream flag byte, the enum value,
    /// then one link id per bound in list order.
    pub fn save_binary(&self, sink: &mut SaveSink) {
        sink.base_save_calls += 1;
        sink.write_u8(self.stream_flag as u8);
        sink.write_u32(self.stream_enum);
        for bound in &self.bounds.items {
            sink.save_link(Some(bound.key));
        }
    }
}

// ---------------------------------------------------------------------------
// Blend controller (key time range + current value resolution)
// ---------------------------------------------------------------------------

/// Two-interpolator blend controller.
#[derive(Clone, Debug, Default)]
pub struct BlendController {
    pub manager_controlled: bool,
    pub lo_key_time: f32,
    pub hi_key_time: f32,
    pub first: Option<Interpolator>,
    pub second: Option<Interpolator>,
}

impl BlendController {
    /// Merges both interpolators' time ranges into the controller's
    /// lo/hi key times; manager-controlled controllers keep theirs.
    pub fn update_key_time_range(&mut self) {
        if self.manager_controlled {
            return;
        }
        if let Some(first) = &self.first {
            let (lo, hi) = first.time_range();
            self.lo_key_time = lo;
            self.hi_key_time = hi;
        }
        if let Some(second) = &self.second {
            let (lo, hi) = second.time_range();
            if lo < self.lo_key_time {
                self.lo_key_time = lo;
            }
            if hi > self.hi_key_time {
                self.hi_key_time = hi;
            }
        }
    }

    /// Current value: a direct (non-zero) value wins; otherwise the
    /// blend's highest-weight channel value; otherwise zero.
    pub fn get_value(direct_value: i32, blend: Option<&BlendInterpolator>) -> i32 {
        if direct_value == 0 {
            if let Some(blend) = blend {
                let key = blend.find_highest_weight_index();
                if key != 0xFF {
                    if blend.single_channel && key == blend.single_index {
                        return blend.single_value as i32;
                    }
                    return blend.entries[key as usize].value as i32;
                }
            }
            return 0;
        }
        direct_value
    }
}

// ---------------------------------------------------------------------------
// Emitter controller
// ---------------------------------------------------------------------------

/// Controller ids for the emitter controller's two interpolator slots.
/// Slot 0 is the birth-rate (float) channel, slot 1 the emitter-active
/// (bool) channel.
pub const EMITTER_BIRTH_RATE_ID: &str = "BirthRate";
pub const EMITTER_ACTIVE_ID: &str = "EmitterActive";

/// Case-insensitive controller-id lookup: birth rate -> 0, emitter
/// active -> 1, anything else -> the invalid index.
pub fn get_interp_controller_index(id: &str) -> u16 {
    if id.eq_ignore_ascii_case(EMITTER_BIRTH_RATE_ID) {
        return 0;
    }
    if id.eq_ignore_ascii_case(EMITTER_ACTIVE_ID) {
        return 1;
    }
    INVALID_INTERPOLATOR_INDEX
}

/// Controller id string by index (None outside the two slots).
pub fn interp_controller_id(index: u16) -> Option<&'static str> {
    match index {
        0 => Some(EMITTER_BIRTH_RATE_ID),
        1 => Some(EMITTER_ACTIVE_ID),
        _ => None,
    }
}

/// Interpolator factory by slot index: 0 -> float, 1 -> bool.
pub fn create_interpolator_by_index(index: u16) -> Option<Interpolator> {
    match index {
        0 => Some(Interpolator::Float(FloatInterpolator::new(0.0))),
        1 => Some(Interpolator::Bool(BoolInterpolator::new(false))),
        _ => None,
    }
}

/// Blend interpolator factory by variant: 0 -> float blend, 1 -> bool
/// blend. The manager-controlled flag is received but not passed to
/// either variant constructor, so a blend produced here is never
/// manager-controlled.
pub fn create_blend_interpolator(
    variant: u16,
    accumulate: bool,
    manager_controlled: bool,
    weight_threshold: f32,
    array_size: u8,
) -> Option<BlendInterpolator> {
    let _ = manager_controlled;
    let kind = match variant {
        0 => BlendKind::Float,
        1 => BlendKind::Bool,
        _ => return None,
    };
    Some(BlendInterpolator::new(
        kind,
        accumulate,
        false,
        weight_threshold,
        array_size,
    ))
}

/// RTTI flavour used by the target-modifier / channel checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelKind {
    FloatKeys,
    BlendFloat,
    BoolKeys,
    BlendBool,
}

/// Interpolator channel check: index 0 accepts float-key or
/// blend-float channels only; index 1 accepts bool-key channels or
/// the blend-bool channel; every other index accepts nothing.
pub fn interpolator_channel_matches(present: &[ChannelKind], index: u16) -> bool {
    let has = |k: ChannelKind| present.contains(&k);
    match index {
        0 => has(ChannelKind::FloatKeys) || has(ChannelKind::BlendFloat),
        1 => has(ChannelKind::BoolKeys) || has(ChannelKind::BlendBool),
        _ => false,
    }
}

/// RTTI identity the target-modifier checks compare against: the
/// emitter class's RTTI object, identified by its canon address.
/// Its class chain is the emitter class, its modifier base, then
/// the root object (see `emitter_class_names`).
pub const EMITTER_CLASS_ID: u32 = 0x0116_EC38;

/// Class name chain of the emitter class the target-modifier
/// checks compare against: emitter, modifier, object.
pub fn emitter_class_names() -> &'static [&'static str] {
    &["NiPSysEmitter", "NiPSysModifier", "NiObject"]
}

/// Target-modifier check: the target must be a particle system (when
/// that check applies), it must contain a modifier under the
/// controller's key, and that modifier's RTTI chain must contain
/// the emitter class identity (`EMITTER_CLASS_ID`) — the compared
/// class is fixed, not supplied by the caller.
pub fn is_target_modifier(
    target_is_particle_system: bool,
    require_system_check: bool,
    system: &ParticleSystemRuntime,
    modifier_key: u32,
    modifier_rtti_chain: &[u32],
) -> bool {
    if require_system_check && !target_is_particle_system {
        return false;
    }
    if system.find_modifier_by_key(modifier_key).is_none() {
        return false;
    }
    for entry in modifier_rtti_chain {
        if *entry == EMITTER_CLASS_ID {
            return true;
        }
    }
    false
}

/// Legacy emitter-controller data block: the key arrays that old-format
/// streams carry inline and the link step converts into interpolators.
#[derive(Clone, Debug, Default)]
pub struct EmitterCtlrData {
    pub float_key_count: u32,
    pub float_keys: Vec<FloatKey>,
    pub float_key_type: u32,
    pub float_present: bool,
    pub bool_key_type: u32,
    pub bool_keys: Vec<BoolKey>,
    pub bool_key_count: u32,
    pub bool_present: bool,
}

impl EmitterCtlrData {
    /// Takes the float key array out, clearing count/type/presence.
    pub fn take_float_keys(&mut self) -> (Vec<FloatKey>, u32) {
        let keys = std::mem::take(&mut self.float_keys);
        let key_type = self.float_key_type;
        self.float_key_count = 0;
        self.float_key_type = 0;
        self.float_present = false;
        (keys, key_type)
    }

    /// Takes the bool key array out, clearing type/presence. The
    /// bool key count is deliberately left as-is: the canon steal
    /// clears only the key type, the key array and the presence byte.
    pub fn take_bool_keys(&mut self) -> (Vec<BoolKey>, u32) {
        let keys = std::mem::take(&mut self.bool_keys);
        let key_type = self.bool_key_type;
        self.bool_key_type = 0;
        self.bool_present = false;
        (keys, key_type)
    }
}

/// Sink the emitter controller emits into (the target emitter's
/// update-emitter entry point).
pub trait EmitterSink {
    /// Spawns `count` particles with the given per-particle ages.
    fn update_emitter(&mut self, time: f32, count: u32, ages: &[f32]);
}

/// Thread-local result cache of the canon scaled-time computation:
/// the previous call's key fields (hi/lo key times, the pre-transform
/// scaled value, the cycle type) and its final result. Canon keeps
/// these in thread-local storage shared by every controller on the
/// thread, zero-initialised; a call whose key fields all match the
/// cache returns the cached result without running the transform.
#[derive(Clone, Copy, Default)]
struct ScaledTimeCache {
    last_scaled_time: f32,
    last_cycle_type: u32,
    last_time: f32,
    last_lo_key_time: f32,
    last_hi_key_time: f32,
}

thread_local! {
    static SCALED_TIME_CACHE: Cell<ScaledTimeCache> =
        Cell::new(ScaledTimeCache {
            last_scaled_time: 0.0,
            last_cycle_type: 0,
            last_time: 0.0,
            last_lo_key_time: 0.0,
            last_hi_key_time: 0.0,
        });
}

/// The emitter controller: drives one emitter modifier from a birth
/// rate (slot 0) and an emitter-active (slot 1) interpolator.
#[derive(Clone, Debug)]
pub struct EmitterController {
    /// Time-controller flags (cycle in bits 1-2, active bit 3,
    /// manager bit 0x20, compute-scaled bit 6, force-update bit 7).
    pub flags: u16,
    pub frequency: f32,
    pub phase: f32,
    pub start_time: f32,
    pub stop_time: f32,
    pub last_time: f32,
    /// Frequency-weighted elapsed time accumulated across
    /// compute_scaled_time calls (canon +0x24).
    pub weight_adjusted_time: f32,
    pub controller_time: f32,
    pub lo_key_time: f32,
    pub hi_key_time: f32,
    /// Slot 0: birth-rate interpolator.
    pub controller_interpolator: Option<Interpolator>,
    /// Slot 1: emitter-active (visibility) interpolator.
    pub visibility_interpolator: Option<Interpolator>,
    pub target_present: bool,
    pub target_modifier_present: bool,
    /// The target emitter's emission span, for the stale-time reset.
    pub target_modifier_span: f32,
    /// The target system's accumulated emitter time offset.
    pub target_time_offset: f32,
    pub scaled_last_time: f32,
    pub is_initialized: bool,
    /// Reused per-interval age array.
    pub birth_rate_keys: FloatArray,
    /// Identity bookkeeping for the manager-controlled fast path: true
    /// once the recorded active interpolator is the rate interpolator.
    pub active_interp_is_rate: bool,
    /// Per-interval particle cap applied by interval emission
    /// (canon default 15).
    pub max_particles_per_interval: u16,
    pub base_link_calls: u32,
    pub base_copy_calls: u32,
    pub base_register_calls: u32,
    pub base_save_calls: u32,
    pub base_destroy_calls: u32,
}

impl Default for EmitterController {
    fn default() -> Self {
        EmitterController {
            flags: 0,
            frequency: 1.0,
            phase: 0.0,
            start_time: 0.0,
            stop_time: 0.0,
            last_time: NEG_TIME,
            weight_adjusted_time: 0.0,
            controller_time: 0.0,
            lo_key_time: NEG_TIME,
            hi_key_time: NEG_TIME,
            controller_interpolator: None,
            visibility_interpolator: None,
            target_present: false,
            target_modifier_present: false,
            target_modifier_span: 0.0,
            target_time_offset: 0.0,
            scaled_last_time: NEG_TIME,
            is_initialized: false,
            birth_rate_keys: FloatArray::new(),
            active_interp_is_rate: false,
            max_particles_per_interval: 15,
            base_link_calls: 0,
            base_copy_calls: 0,
            base_register_calls: 0,
            base_save_calls: 0,
            base_destroy_calls: 0,
        }
    }
}

impl EmitterController {
    pub fn new() -> Self {
        EmitterController::default()
    }

    pub fn create() -> Self {
        EmitterController::new()
    }

    /// Controller init helper: last time to the sentinel, timing reset.
    pub fn init_timing(&mut self) {
        self.last_time = NEG_TIME;
        self.reset_timing();
    }

    pub fn reset_timing(&mut self) {
        self.scaled_last_time = NEG_TIME;
        self.is_initialized = false;
    }

    pub fn manager_controlled(&self) -> bool {
        (self.flags & 0x20) != 0
    }

    fn cycle_type(&self) -> u16 {
        (self.flags >> 1) & 0x3
    }

    /// Computes the scaled controller time for `time` (canon
    /// NiTimeController::ComputeScaledTime, nitimecontroller.cpp):
    /// a stateful accumulator, not a pure function of `time`.
    ///
    /// If the start time still holds the -FLT_MAX sentinel it is set
    /// to `time`. On the first call (last time still sentinel) the
    /// weight-adjusted time restarts at 0 and the elapsed time is
    /// the whole `time`, or 0 when flag bit 0 is set; later calls
    /// use the time since the previous call. The weight-adjusted
    /// time accumulates frequency times elapsed (a single x87 chain
    /// in canon, modelled here in double precision), the scaled time
    /// is that plus the phase, and the last time is stored.
    ///
    /// A thread-local cache keyed on the hi/lo key times, the
    /// pre-transform scaled value and the cycle type returns the
    /// previous result when all four match; on a miss the key fields
    /// are stored before the transform and the result after it.
    ///
    /// The cycle transform runs only when the hi/lo pair is set
    /// (hi != -FLT_MAX and lo != +FLT_MAX): cycle 0 wraps with the
    /// CRT remainder of (scaled - lo) over the span, then adds lo
    /// and adds the span if the result fell below lo; cycle 1
    /// ping-pongs the remainder of the scaled value itself over
    /// twice the span, then adds lo; a zero span yields lo for both.
    /// Other cycle types get no transform. The result is then
    /// clamped into [lo, hi] unconditionally, for every cycle type,
    /// and finally reflected as hi - (scaled - lo) when the reverse
    /// bit (flags >> 4) & 1 is set.
    pub fn compute_scaled_time(&mut self, time: f32) -> f32 {
        if self.start_time == NEG_TIME {
            self.start_time = time;
        }
        let elapsed = if self.last_time == NEG_TIME {
            self.weight_adjusted_time = 0.0;
            if (self.flags & 1) != 0 {
                0.0
            } else {
                time
            }
        } else {
            time - self.last_time
        };
        self.weight_adjusted_time = ((self.frequency as f64 * elapsed as f64)
            + self.weight_adjusted_time as f64) as f32;
        let mut scaled = self.weight_adjusted_time + self.phase;
        self.last_time = time;

        let cycle = self.cycle_type() as u32;
        let mut cache = SCALED_TIME_CACHE.with(|c| c.get());
        if cache.last_hi_key_time == self.hi_key_time
            && cache.last_lo_key_time == self.lo_key_time
            && cache.last_time == scaled
            && cache.last_cycle_type == cycle
        {
            return cache.last_scaled_time;
        }
        cache.last_hi_key_time = self.hi_key_time;
        cache.last_cycle_type = cycle;
        cache.last_lo_key_time = self.lo_key_time;
        cache.last_time = scaled;

        if self.hi_key_time != NEG_TIME && self.lo_key_time != f32::MAX {
            match cycle {
                0 => {
                    let span = self.hi_key_time - self.lo_key_time;
                    if span != 0.0 {
                        let mut folded = ((scaled - self.lo_key_time) as f64 % span as f64) as f32
                            + self.lo_key_time;
                        if folded < self.lo_key_time {
                            folded += span;
                        }
                        scaled = folded;
                    } else {
                        scaled = self.lo_key_time;
                    }
                }
                1 => {
                    let span = self.hi_key_time - self.lo_key_time;
                    if span != 0.0 {
                        let two_span = span + span;
                        let mut folded = (scaled as f64 % two_span as f64) as f32;
                        if folded < 0.0 {
                            folded += two_span;
                        }
                        if folded > span {
                            folded = two_span - folded;
                        }
                        scaled = folded + self.lo_key_time;
                    } else {
                        scaled = self.lo_key_time;
                    }
                }
                _ => {}
            }
        }

        if scaled > self.hi_key_time {
            scaled = self.hi_key_time;
        } else if scaled < self.lo_key_time {
            scaled = self.lo_key_time;
        }

        if ((self.flags >> 4) & 1) != 0 {
            scaled = (self.hi_key_time as f64 - (scaled as f64 - self.lo_key_time as f64))
                as f32;
        }

        cache.last_scaled_time = scaled;
        SCALED_TIME_CACHE.with(|c| c.set(cache));
        scaled
    }

    /// Scaled-time update gate: reports whether the controller is
    /// inactive at `time`, so the caller skips its update. Only an
    /// active controller (flag bit 3) whose time moved since the
    /// last update, or which has a force update pending (flag
    /// bit 7), proceeds: then, when scaled time is computed (flag
    /// bit 6), the scaled time becomes the controller time — unless
    /// it already equals the stored controller time and no force
    /// update is pending, in which case the controller is reported
    /// inactive after all. The force-update bit is cleared on the
    /// proceeding path.
    pub fn update_time_gate(&mut self, time: f32) -> bool {
        if (self.flags & 0x08) != 0 {
            if self.last_time != time || (self.flags & 0x80) != 0 {
                if (self.flags & 0x40) != 0 {
                    let scaled_time = self.compute_scaled_time(time);
                    if self.controller_time == scaled_time && (self.flags & 0x80) == 0 {
                        return true;
                    }
                    self.controller_time = scaled_time;
                }
                self.flags &= !0x80;
                return false;
            }
        }
        true
    }

    /// Active time-range propagation: the base single-interpolator
    /// step forwards the range to the controller interpolator when
    /// present, then the visibility interpolator receives the same
    /// range when present.
    pub fn set_active_time_range(&mut self, start: f32, end: f32) {
        if let Some(interp) = &mut self.controller_interpolator {
            interp.set_active_time_range(start, end);
        }
        if let Some(interp) = &mut self.visibility_interpolator {
            interp.set_active_time_range(start, end);
        }
    }

    /// Destruction: the birth-rate key array's storage is freed,
    /// the visibility interpolator's reference is released when
    /// present, and the base destruction runs last.
    pub fn destroy(&mut self) {
        self.birth_rate_keys = FloatArray::new();
        if self.visibility_interpolator.is_some() {
            self.visibility_interpolator = None;
        }
        self.base_destroy_calls += 1;
    }

    pub fn get_interpolator(&self, index: u16) -> Option<&Interpolator> {
        match index {
            0 => self.controller_interpolator.as_ref(),
            1 => self.visibility_interpolator.as_ref(),
            _ => None,
        }
    }

    pub fn set_interpolator(&mut self, index: u16, interp: Option<Interpolator>) {
        match index {
            0 => self.controller_interpolator = interp,
            1 => self.visibility_interpolator = interp,
            _ => {}
        }
    }

    /// Interval emission: emits the particles whose birth times fall
    /// in the active window, back-dating each particle's age, capped
    /// per interval.
    pub fn emit_particles_in_interval(
        &mut self,
        sink: &mut dyn EmitterSink,
        time: f32,
        cur_time: f32,
        last_time: f32,
        emit_start: f32,
        emit_stop: f32,
        emission_rate: f32,
    ) {
        if emission_rate > 0.0
            && emit_start < emit_stop
            && emit_start < cur_time
            && last_time < emit_stop
        {
            let duration = if cur_time <= emit_stop {
                cur_time - emit_start
            } else {
                emit_stop - emit_start
            };
            let mut start = 0.0f32;
            if emit_start <= last_time {
                start = last_time - emit_start;
            }
            let mut first = (start * emission_rate) as u16;
            let mut count = ((duration * emission_rate) as u16).wrapping_sub(first);
            if count > self.max_particles_per_interval {
                count = self.max_particles_per_interval;
            }
            let inv_birth_rate = 1.0 / emission_rate;
            self.birth_rate_keys.reset_count();
            for _ in 0..count {
                first = first.wrapping_add(1);
                let age = duration - (first as f32) * inv_birth_rate;
                self.birth_rate_keys.push_back(age);
            }
            let ages = self.birth_rate_keys.items.clone();
            sink.update_emitter(time, count as u32, &ages);
        }
    }
}

/// Owned sampling source for the emitter-active (bool) channel.
struct ActiveSource {
    keys: Vec<BoolKey>,
    posed_value: bool,
}

impl ActiveSource {
    fn is_posed(&self) -> bool {
        self.keys.is_empty()
    }

    fn value_at(&self, time: f32) -> bool {
        if self.keys.is_empty() {
            return self.posed_value;
        }
        interpolate_bool_key(time, &self.keys, &mut 0).unwrap_or(self.posed_value)
    }
}

/// Owned sampling source for the birth-rate (float) channel.
struct RateSource {
    keys: Vec<FloatKey>,
    posed_value: f32,
}

impl RateSource {
    fn is_posed(&self) -> bool {
        self.keys.is_empty()
    }

    fn value_at(&self, time: f32) -> f32 {
        if self.keys.is_empty() {
            return self.posed_value;
        }
        FloatInterpolator {
            keys: self.keys.clone(),
            posed_value: self.posed_value,
            key_type: 0,
        }
        .value_at(time)
    }
}

/// Effective active source behind a slot interpolator: a blend
/// resolves to its highest-weight channel's bool interpolator.
fn resolve_active_source(interp: &Interpolator) -> Option<ActiveSource> {
    match interp {
        Interpolator::Bool(b) => Some(ActiveSource {
            keys: b.keys.clone(),
            posed_value: b.posed_value,
        }),
        Interpolator::Blend(blend) => {
            let index = blend.find_highest_weight_index();
            if index == 0xFF {
                return None;
            }
            match blend.entries[index as usize].interpolator.as_deref() {
                Some(Interpolator::Bool(b)) => Some(ActiveSource {
                    keys: b.keys.clone(),
                    posed_value: b.posed_value,
                }),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Effective rate source behind a slot interpolator: a blend resolves
/// to its highest-weight channel's float interpolator.
fn resolve_rate_source(interp: &Interpolator) -> Option<RateSource> {
    match interp {
        Interpolator::Float(f) => Some(RateSource {
            keys: f.keys.clone(),
            posed_value: f.posed_value,
        }),
        Interpolator::Blend(blend) => {
            let index = blend.find_highest_weight_index();
            if index == 0xFF {
                return None;
            }
            match blend.entries[index as usize].interpolator.as_deref() {
                Some(Interpolator::Float(f)) => Some(RateSource {
                    keys: f.keys.clone(),
                    posed_value: f.posed_value,
                }),
                _ => None,
            }
        }
        _ => None,
    }
}

impl EmitterController {
    /// Controller update: resolves blend channels, then emits over
    /// the emitter-active intervals between the scaled last time and
    /// the new controller time, sampling the birth rate at interval
    /// midpoints (or at the new time for the final open interval).
    pub fn update(&mut self, time: &mut f32, sink: &mut dyn EmitterSink) {
        if self.last_time > *time {
            self.scaled_last_time = NEG_TIME;
        }
        if !self.target_present || !self.target_modifier_present {
            return;
        }
        if self.manager_controlled() {
            self.controller_time = NEG_TIME;
        }
        if self.last_time != NEG_TIME
            && (self.flags & 6) == 0
            && *time - self.last_time > self.target_modifier_span
        {
            self.last_time = *time;
        }
        if self.update_time_gate(*time) {
            return;
        }
        if self.visibility_interpolator.is_none() || self.controller_interpolator.is_none() {
            return;
        }
        // Blend time extraction for the manager-controlled path.
        let mut active_blend_time = NEG_TIME;
        if let Some(blend) = self
            .visibility_interpolator
            .as_mut()
            .and_then(|i| i.as_blend_mut())
        {
            blend.update_normalized_weights();
            let index = blend.find_highest_weight_index();
            if index != 0xFF {
                active_blend_time = blend.get_value_for_index(index);
            }
        }
        let active_source = match self
            .visibility_interpolator
            .as_ref()
            .and_then(resolve_active_source)
        {
            Some(s) => s,
            None => return,
        };
        let active_time_set = active_blend_time != NEG_TIME;
        let mut birth_rate_time = NEG_TIME;
        if let Some(blend) = self
            .controller_interpolator
            .as_mut()
            .and_then(|i| i.as_blend_mut())
        {
            blend.update_normalized_weights();
            let index = blend.find_highest_weight_index();
            if index != 0xFF {
                birth_rate_time = blend.get_value_for_index(index);
            }
        }
        let rate_source = match self
            .controller_interpolator
            .as_ref()
            .and_then(resolve_rate_source)
        {
            Some(s) => s,
            None => return,
        };
        let rate_time_set = birth_rate_time != NEG_TIME;
        let mut new_time = self.controller_time;
        if active_time_set || rate_time_set {
            new_time = birth_rate_time;
        }
        if self.manager_controlled() && !self.active_interp_is_rate {
            self.scaled_last_time = new_time;
            self.is_initialized = active_source.value_at(new_time);
            self.active_interp_is_rate = true;
            return;
        }
        self.active_interp_is_rate = true;

        let active_count = active_source.keys.len();
        if active_count == 0 && !active_source.is_posed() {
            return;
        }
        if active_source.is_posed() {
            let active_value = active_source.value_at(0.0);
            if !active_value {
                return;
            }
            let mut old_time = self.scaled_last_time;
            let offset = self.target_time_offset;
            self.scaled_last_time = new_time;
            if rate_source.is_posed() {
                let mut delta_time = new_time - old_time;
                if new_time < old_time {
                    old_time = 0.0;
                    delta_time = new_time;
                }
                let rate_value = rate_source.value_at(0.0);
                self.emit_particles_in_interval(
                    sink,
                    delta_time + offset,
                    new_time,
                    old_time,
                    0.0,
                    new_time,
                    rate_value,
                );
                return;
            }
            let birth_keys = &rate_source.keys;
            let rate_begin = birth_keys[0].time;
            let rate_end = birth_keys[birth_keys.len() - 1].time;
            let mut delta_time = 0.0f32;
            if old_time > new_time {
                let d_delta = rate_end as f64 - old_time as f64;
                let rate_value =
                    rate_source.value_at((d_delta * 0.5 + old_time as f64) as f32);
                delta_time = d_delta as f32;
                self.emit_particles_in_interval(
                    sink,
                    offset + delta_time,
                    rate_end,
                    old_time,
                    rate_begin,
                    rate_end,
                    rate_value,
                );
                old_time = birth_keys[0].time;
            }
            let d_delta = new_time as f64 - old_time as f64;
            let rate_value = rate_source.value_at((d_delta * 0.5 + old_time as f64) as f32);
            self.emit_particles_in_interval(
                sink,
                (offset as f64 + d_delta + delta_time as f64) as f32,
                new_time,
                old_time,
                rate_begin,
                new_time,
                rate_value,
            );
            return;
        }

        // Keyed active channel: walk the active intervals.
        let keys = &active_source.keys;
        let mut last_index: u32 = 0;
        let b_active = interpolate_bool_key(new_time, keys, &mut last_index)
            .unwrap_or(active_source.posed_value);
        if self.scaled_last_time == NEG_TIME {
            self.is_initialized = b_active;
            self.scaled_last_time = new_time;
            return;
        }
        let mut old_time = self.scaled_last_time;
        let mut b_last_active = self.is_initialized;
        self.is_initialized = b_active;
        self.scaled_last_time = new_time;
        let mut stop_loop = false;
        let mut i_loop = 0i64;
        while !stop_loop && i_loop < 20 {
            let is_wrapped = old_time > new_time;
            let mut begin_index: usize;
            if b_last_active {
                let mut bi = active_count as i64;
                while bi > 0 {
                    let key = &keys[(bi - 1) as usize];
                    if key.time <= old_time && !key.value {
                        break;
                    }
                    bi -= 1;
                }
                begin_index = bi as usize;
            } else {
                begin_index = 0;
                while begin_index < active_count {
                    let key = &keys[begin_index];
                    if key.time > old_time
                        && (is_wrapped || key.time <= new_time)
                        && key.value
                    {
                        break;
                    }
                    begin_index += 1;
                }
                if begin_index == active_count {
                    if !is_wrapped {
                        break;
                    }
                    begin_index = 0;
                    while begin_index < active_count {
                        let key = &keys[begin_index];
                        if new_time > key.time && key.value {
                            break;
                        }
                        begin_index += 1;
                    }
                    if begin_index == active_count {
                        break;
                    }
                }
            }
            let mut ui_end = begin_index;
            while ui_end < active_count {
                if !keys[ui_end].value {
                    break;
                }
                ui_end += 1;
            }
            if ui_end == active_count {
                ui_end -= 1;
            }
            let pk_begin = keys[begin_index];
            let pk_end = keys[ui_end];
            let (current_end, interval_start, birth_begin, birth_end, rate_value);
            if is_wrapped {
                if old_time < pk_end.time {
                    current_end = keys[active_count - 1].time;
                    interval_start = old_time;
                    birth_begin = pk_begin.time;
                    birth_end = pk_end.time;
                    let sample_time = birth_begin + 0.5 * (birth_end - birth_begin);
                    rate_value = rate_source.value_at(sample_time);
                } else {
                    current_end = new_time;
                    interval_start = keys[0].time;
                    birth_begin = pk_begin.time;
                    birth_end = if pk_end.time < new_time {
                        pk_end.time
                    } else {
                        new_time
                    };
                    let sample_time = birth_begin + 0.5 * (birth_end - birth_begin);
                    rate_value = rate_source.value_at(sample_time);
                }
            } else if pk_end.time < new_time {
                current_end = pk_end.time;
                interval_start = old_time;
                birth_begin = pk_begin.time;
                birth_end = pk_end.time;
                let sample_time = birth_begin + 0.5 * (birth_end - birth_begin);
                rate_value = rate_source.value_at(sample_time);
            } else {
                current_end = new_time;
                interval_start = old_time;
                birth_begin = pk_begin.time;
                birth_end = pk_end.time;
                rate_value = rate_source.value_at(new_time);
            }
            let mut offset = self.target_time_offset;
            if is_wrapped {
                offset = (self.hi_key_time - self.lo_key_time) + offset;
            }
            self.emit_particles_in_interval(
                sink,
                offset + new_time - old_time,
                current_end,
                interval_start,
                birth_begin,
                birth_end,
                rate_value,
            );
            if pk_end.time < new_time {
                old_time = current_end;
                b_last_active = interpolate_bool_key(old_time, keys, &mut last_index)
                    .unwrap_or(active_source.posed_value);
            } else {
                stop_loop = true;
            }
            i_loop += 1;
        }
    }

    /// Link step: base link first. Old-format streams convert the
    /// legacy data block's key arrays into slot interpolators (float
    /// keys to slot 0, bool keys to slot 1, stealing the arrays);
    /// current streams randomize a zero phase (when not manager or
    /// app-controlled) and resolve the visibility interpolator from
    /// the loaded objects.
    pub fn link_object(
        &mut self,
        stream: &mut LinkStream,
        legacy_data: Option<&mut EmitterCtlrData>,
        rng: &mut dyn CanonRandom,
    ) {
        self.base_link_calls += 1;
        if stream.nif_version < 0x0A01_0068 {
            if let Some(data) = legacy_data {
                let (keys, key_type) = data.take_float_keys();
                let mut float_interp = FloatInterpolator::new(0.0);
                float_interp.set_animation_keys(keys, key_type);
                self.set_interpolator(0, Some(Interpolator::Float(float_interp)));
                let (keys, key_type) = data.take_bool_keys();
                let mut bool_interp = BoolInterpolator::new(false);
                bool_interp.set_animation_keys(keys, key_type);
                self.set_interpolator(1, Some(Interpolator::Bool(bool_interp)));
            }
            return;
        }
        if (self.flags & 0x6) == 0 && self.phase == 0.0 {
            // Random phase over the canon phase range.
            self.phase = (unit_random_f64(rng) * PHASE_RANDOM_RANGE) as f32;
        }
        let loaded = stream.take_loaded_interpolator();
        self.visibility_interpolator = loaded;
    }

    /// Member copy for cloning: base copy, then the visibility
    /// interpolator cloned through the process, then the same
    /// zero-phase randomization the link step performs.
    pub fn copy_member_data(
        &self,
        dest: &mut EmitterController,
        _process: &mut CloneProcess,
        rng: &mut dyn CanonRandom,
    ) {
        dest.base_copy_calls += 1;
        dest.flags = self.flags;
        dest.frequency = self.frequency;
        dest.phase = self.phase;
        dest.start_time = self.start_time;
        dest.stop_time = self.stop_time;
        dest.controller_interpolator = self.controller_interpolator.clone();
        dest.visibility_interpolator = self.visibility_interpolator.clone();
        if (dest.flags & 0x6) == 0 && dest.phase == 0.0 {
            dest.phase = (unit_random_f64(rng) * PHASE_RANDOM_RANGE) as f32;
        }
    }

    pub fn clone_controller(
        &self,
        process: &mut CloneProcess,
        rng: &mut dyn CanonRandom,
    ) -> EmitterController {
        let mut clone = EmitterController::new();
        self.copy_member_data(&mut clone, process, rng);
        clone
    }

    /// Clone processing: base first, then the visibility
    /// interpolator's own clone processing when present.
    pub fn process_clone(&mut self, process: &mut CloneProcess) {
        process.process_clone_calls += 1;
        if let Some(interp) = &mut self.visibility_interpolator {
            interp.process_clone(process);
        }
    }

    /// Streamable registration: base first (failure propagates), then
    /// the visibility interpolator's own registration when present.
    pub fn register_streamables(&mut self, base_ok: bool) -> bool {
        if !base_ok {
            return false;
        }
        self.base_register_calls += 1;
        if let Some(interp) = &mut self.visibility_interpolator {
            interp.register_streamables(&mut self.base_register_calls);
        }
        true
    }

    /// Save body: base save, then the visibility interpolator link.
    pub fn save_binary(&self, sink: &mut SaveSink, visibility_link: Option<u32>) {
        sink.base_save_calls += 1;
        sink.save_link(visibility_link);
    }

    /// Viewer strings: base modifier info, the class name, then the
    /// visibility interpolator's own strings.
    pub fn get_viewer_strings(&self, strings: &mut ViewerStrings, modifier_name: &str) {
        strings.add(modifier_name.to_string());
        strings.add("NiPSysEmitterCtlr".to_string());
        if let Some(interp) = &self.visibility_interpolator {
            interp.append_viewer_strings(strings);
        }
    }

    /// Class name table for the emitter controller class.
    pub fn class_names() -> &'static [&'static str] {
        &["NiPSysEmitterCtlr"]
    }
}

#[cfg(test)]
mod scaled_time_tests {
    use super::*;

    /// A controller in the canon fresh state: start and last times
    /// still at the -FLT_MAX sentinel, the given key range set.
    fn fresh(flags: u16, frequency: f32, phase: f32, lo: f32, hi: f32) -> EmitterController {
        let mut ctl = EmitterController::new();
        ctl.flags = flags;
        ctl.frequency = frequency;
        ctl.phase = phase;
        ctl.start_time = NEG_TIME;
        ctl.lo_key_time = lo;
        ctl.hi_key_time = hi;
        ctl
    }

    /// First call initialises the start-time sentinel, the
    /// weight-adjusted time accumulates frequency times the elapsed
    /// time of each call (so a frequency change applies only to the
    /// time after it), and the state fields track the canon stores.
    /// Cycle type 2: no transform, clamp range [0, 10] never binds.
    #[test]
    fn accumulation_across_calls_with_frequency_change() {
        let mut ctl = fresh(4, 2.0, 0.5, 0.0, 10.0);
        // First call: elapsed is the whole time (flag bit 0 clear).
        assert_eq!(ctl.compute_scaled_time(1.0), 2.5);
        assert_eq!(ctl.start_time, 1.0);
        assert_eq!(ctl.last_time, 1.0);
        assert_eq!(ctl.weight_adjusted_time, 2.0);
        // Second call: elapsed 1, weight 2 + 2*1.
        assert_eq!(ctl.compute_scaled_time(2.0), 4.5);
        assert_eq!(ctl.weight_adjusted_time, 4.0);
        // Frequency change: only the new interval uses it.
        ctl.frequency = 3.0;
        assert_eq!(ctl.compute_scaled_time(3.0), 7.5);
        assert_eq!(ctl.weight_adjusted_time, 7.0);
        // Time moving backwards subtracts from the accumulation.
        assert_eq!(ctl.compute_scaled_time(2.0), 4.5);
        assert_eq!(ctl.weight_adjusted_time, 4.0);
        assert_eq!(ctl.last_time, 2.0);
    }

    /// With flag bit 0 set, the first call's elapsed time is 0: the
    /// scaled time is just the phase, and accumulation starts with
    /// the second call.
    #[test]
    fn first_call_elapsed_zero_when_flag_bit0_set() {
        let mut ctl = fresh(5, 2.0, 1.0, 0.0, 100.0);
        assert_eq!(ctl.compute_scaled_time(5.0), 1.0);
        assert_eq!(ctl.weight_adjusted_time, 0.0);
        assert_eq!(ctl.start_time, 5.0);
        assert_eq!(ctl.compute_scaled_time(6.0), 3.0);
        assert_eq!(ctl.weight_adjusted_time, 2.0);
    }

    /// The thread-local cache: a repeat call whose pre-transform
    /// scaled value, key range and cycle type all match returns the
    /// cached result — even after the reverse bit (not part of the
    /// cache key) is switched on — and the cache is shared between
    /// controller instances on the same thread.
    #[test]
    fn thread_local_cache_reuse_and_sharing() {
        let mut a = fresh(4, 1.0, 0.0, 0.0, 10.0);
        assert_eq!(a.compute_scaled_time(3.0), 3.0);
        // Reverse on: a recomputation would reflect 3 to 7, but the
        // cache key does not include the reverse bit, so the repeat
        // call returns the cached 3.
        a.flags |= 0x10;
        assert_eq!(a.compute_scaled_time(3.0), 3.0);
        // A new scaled value misses and reflects: 10 - (4 - 0).
        assert_eq!(a.compute_scaled_time(4.0), 6.0);
        // The repeat of that call hits the cache again.
        assert_eq!(a.compute_scaled_time(4.0), 6.0);

        // A second controller (reverse off) whose first call lands
        // on the cached key (same range, cycle and scaled value 4)
        // receives the first controller's cached result 6, not its
        // own unreflected value 4.
        let mut b = fresh(4, 1.0, 0.0, 0.0, 10.0);
        assert_eq!(b.compute_scaled_time(4.0), 6.0);
    }

    /// Cycle 0 wraps the accumulated scaled value over [lo, hi]
    /// using the truncated remainder of (scaled - lo), for a
    /// non-zero lo.
    #[test]
    fn cycle_wrap_with_nonzero_lo() {
        let mut ctl = fresh(0, 1.0, 0.0, 2.0, 6.0);
        // scaled 1: remainder(-1, 4) = -1, +2 = 1 < lo, +4 = 5.
        assert_eq!(ctl.compute_scaled_time(1.0), 5.0);
        // scaled 2: remainder(0, 4) = 0, +2 = 2.
        assert_eq!(ctl.compute_scaled_time(2.0), 2.0);
        // scaled 7: remainder(5, 4) = 1, +2 = 3.
        assert_eq!(ctl.compute_scaled_time(7.0), 3.0);
    }

    /// Cycle 1 ping-pongs the accumulated scaled value itself (not
    /// scaled - lo) over twice the span, then adds lo.
    #[test]
    fn cycle_pingpong_folds_the_scaled_value() {
        let mut ctl = fresh(2, 1.0, 0.0, 2.0, 6.0);
        // scaled 7: remainder(7, 8) = 7 > span 4, 8 - 7 = 1, +2 = 3.
        assert_eq!(ctl.compute_scaled_time(7.0), 3.0);
        // scaled 9: remainder(9, 8) = 1 <= 4, +2 = 3.
        assert_eq!(ctl.compute_scaled_time(9.0), 3.0);
        // Negative scaled: remainder(-3, 8) = -3, +8 = 5 > 4,
        // 8 - 5 = 3, +2 = 5.
        let mut neg = fresh(2, 1.0, 0.0, 2.0, 6.0);
        assert_eq!(neg.compute_scaled_time(-3.0), 5.0);
    }

    /// A zero span yields lo for both transform cycle types.
    #[test]
    fn zero_span_yields_lo() {
        let mut wrap = fresh(0, 1.0, 0.0, 4.0, 4.0);
        assert_eq!(wrap.compute_scaled_time(1.0), 4.0);
        let mut pingpong = fresh(2, 1.0, 0.0, 4.0, 4.0);
        assert_eq!(pingpong.compute_scaled_time(1.0), 4.0);
    }

    /// The clamp runs for every cycle type, including cycle 3,
    /// which has no transform.
    #[test]
    fn clamp_is_unconditional_for_all_cycle_types() {
        let mut ctl = fresh(6, 1.0, 0.0, 0.0, 10.0);
        assert_eq!(ctl.compute_scaled_time(25.0), 10.0);
        assert_eq!(ctl.compute_scaled_time(26.0), 10.0);
        let mut neg = fresh(6, 1.0, 0.0, 0.0, 10.0);
        assert_eq!(neg.compute_scaled_time(-5.0), 0.0);
    }

    /// With the key range never set (hi still at the -FLT_MAX
    /// sentinel), the transform is skipped but the unconditional
    /// clamp still applies, forcing the result to hi.
    #[test]
    fn unset_key_range_still_clamps() {
        let mut ctl = fresh(4, 1.0, 0.0, f32::MAX, NEG_TIME);
        assert_eq!(ctl.compute_scaled_time(3.0), NEG_TIME);
        // The port-default range (both key times at -FLT_MAX)
        // behaves the same way.
        let mut defaulted = EmitterController::new();
        defaulted.flags = 4;
        defaulted.start_time = NEG_TIME;
        assert_eq!(defaulted.compute_scaled_time(3.0), NEG_TIME);
    }

    /// The reverse bit reflects the clamped result inside the key
    /// range: hi - (scaled - lo).
    #[test]
    fn reverse_bit_reflects_within_range() {
        let mut ctl = fresh(0x14, 1.0, 0.0, 2.0, 6.0);
        // scaled 3 is inside [2, 6]: 6 - (3 - 2) = 5.
        assert_eq!(ctl.compute_scaled_time(3.0), 5.0);
        // scaled 4: 6 - (4 - 2) = 4.
        assert_eq!(ctl.compute_scaled_time(4.0), 4.0);
    }

    /// A NaN hi or lo key time does not skip the cycle transform:
    /// the span is NaN, the remainder is NaN and the result is NaN,
    /// never the finite pre-transform scaled value.
    #[test]
    fn nan_key_time_still_runs_the_transform() {
        // Cycle 0, hi NaN: remainder of (1 - 0) over a NaN span.
        let mut hi_nan = fresh(0, 1.0, 0.0, 0.0, f32::NAN);
        assert!(hi_nan.compute_scaled_time(1.0).is_nan());
        // Cycle 1, lo NaN: remainder of 2 over twice a NaN span,
        // then the NaN lo is added.
        let mut lo_nan = fresh(2, 1.0, 0.0, f32::NAN, 10.0);
        assert!(lo_nan.compute_scaled_time(2.0).is_nan());
    }

    /// Equal infinite key times give a NaN span (inf - inf), which
    /// is not the zero span: the remainder path runs and yields
    /// NaN, not lo. Only an exactly zero span yields lo.
    #[test]
    fn infinite_equal_key_times_yield_nan_not_lo() {
        let mut wrap = fresh(0, 1.0, 0.0, f32::INFINITY, f32::INFINITY);
        assert!(wrap.compute_scaled_time(1.0).is_nan());
        let mut pingpong = fresh(2, 1.0, 0.0, f32::INFINITY, f32::INFINITY);
        assert!(pingpong.compute_scaled_time(2.0).is_nan());
        let mut neg = fresh(0, 1.0, 0.0, f32::NEG_INFINITY, f32::NEG_INFINITY);
        assert!(neg.compute_scaled_time(3.0).is_nan());
    }

    /// The cycle 0 remainder's dividend is rounded to single
    /// precision before the double-precision remainder: scaled
    /// 8388609 minus lo 0.5 is 8388608.5 in double precision, which
    /// rounds to 8388608 as a float; the remainder over span 4 is
    /// then 0 and the result is lo, 0.5. (Without the rounding the
    /// remainder would be 0.5 and the result 1.0.)
    #[test]
    fn wrap_remainder_uses_single_precision_dividend() {
        let mut ctl = fresh(0, 1.0, 0.0, 0.5, 4.5);
        assert_eq!(ctl.compute_scaled_time(8388609.0), 0.5);
    }
}

/// Transform-data equality shell: base equality, then both sides'
/// transform data must agree in presence and value.
pub fn transform_data_is_equal(
    base_equal: bool,
    a: &Option<[f32; 4]>,
    b: &Option<[f32; 4]>,
) -> bool {
    if !base_equal {
        return false;
    }
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}
