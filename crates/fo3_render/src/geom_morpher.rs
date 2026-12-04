//! Geometry morph controller layer: morph-target weight evaluation,
//! interpolator management, geometry bound maintenance, and the color
//! interpolator key accessors.
//!
//! This module is the port counterpart of the original game's geometry
//! morpher controller translation unit. All control flow, conditions,
//! constants, and call order follow the original function bodies.

use glam::Vec3;

/// Animation key interpolation types, in the original enumeration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AnimationKeyType {
    NoInterp = 0,
    LinearKey = 1,
    BezierKey = 2,
    TcbKey = 3,
    EulerKey = 4,
    StepKey = 5,
}

/// Animation key content kinds, in the original enumeration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AnimationKeyContent {
    FloatKey = 0,
    PosKey = 1,
    RotKey = 2,
    ColorKey = 3,
    TextKey = 4,
    BoolKey = 5,
}

/// Four-component color used by the color interpolators.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RgbaColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl RgbaColor {
    /// The shared default color value the color interpolators compare
    /// against when deciding whether a keyless color is constant.
    pub const DEFAULT_VALUE: RgbaColor = RgbaColor {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };

    /// Component-wise inequality test (the original color comparison).
    pub fn not_equal(&self, other: &RgbaColor) -> bool {
        self.r != other.r || self.g != other.g || self.b != other.b || self.a != other.a
    }
}

/// Key array header held by a color interpolator.
#[derive(Clone, Debug)]
pub struct ColorKeyData {
    pub num_keys: u32,
    pub request_type: AnimationKeyType,
    pub key_data_size: u8,
}

/// Color interpolator: a constant color value plus an optional key array.
#[derive(Clone, Debug, Default)]
pub struct ColorInterpolator {
    pub color_value: RgbaColor,
    pub color_data: Option<ColorKeyData>,
    pub last_key_index: u32,
}

impl ColorInterpolator {
    /// The key content of a color interpolator is always the color kind.
    pub fn get_color_key_content(&self, _channel: u16) -> AnimationKeyContent {
        AnimationKeyContent::ColorKey
    }

    /// Number of color keys; zero when there is no key array.
    pub fn get_color_key_count(&self, _channel: u16) -> u32 {
        match &self.color_data {
            None => 0,
            Some(data) => data.num_keys,
        }
    }

    /// Interpolation type of the key array; no-interp when there is none.
    pub fn get_color_key_type(&self, _channel: u16) -> AnimationKeyType {
        match &self.color_data {
            None => AnimationKeyType::NoInterp,
            Some(data) => data.request_type,
        }
    }

    /// Byte size of one key; zero when there is no key array.
    pub fn get_color_key_size(&self, _channel: u16) -> u8 {
        match &self.color_data {
            None => 0,
            Some(data) => data.key_data_size,
        }
    }

    /// A color interpolator with a key array is never constant; without
    /// one it is constant exactly when its value equals the shared
    /// default color value.
    pub fn is_color_constant(&self, _channel: u16) -> bool {
        if self.color_data.is_some() {
            return false;
        }
        !self.color_value.not_equal(&RgbaColor::DEFAULT_VALUE)
    }
}

/// One morph target: delta vertices plus the data the controller reads.
#[derive(Clone, Debug, Default)]
pub struct MorphTarget {
    pub name: String,
    pub morph_weight: f32,
    pub vertex_positions: Vec<Vec3>,
}

/// Morph data block: the target list shared by a geometry and its
/// morpher controller.
#[derive(Clone, Debug, Default)]
pub struct MorphData {
    pub num_targets: u32,
    pub num_verts_per_target: u32,
    pub targets: Vec<MorphTarget>,
    pub targets_are_relative: bool,
    /// Reference count, maintained with the original add/release steps.
    pub ref_count: u32,
}

impl MorphData {
    pub fn get_target(&self, index: u32) -> Option<&MorphTarget> {
        if index < self.num_targets {
            self.targets.get(index as usize)
        } else {
            None
        }
    }

    /// Equality of two morph data blocks, as used by the controller
    /// equality test: same target count and same per-target data.
    pub fn is_equal(&self, other: &MorphData) -> bool {
        self.num_targets == other.num_targets
            && self.num_verts_per_target == other.num_verts_per_target
            && self.targets_are_relative == other.targets_are_relative
            && self
                .targets
                .iter()
                .zip(other.targets.iter())
                .all(|(a, b)| {
                    a.name == b.name
                        && a.morph_weight == b.morph_weight
                        && a.vertex_positions == b.vertex_positions
                })
    }
}

/// The operations the morpher controller needs from an interpolator.
/// Implemented by the concrete interpolator types of the animation layer.
pub trait WeightInterpolator {
    /// Evaluates the interpolator at the given time, writing the result
    /// into `weight`. Returns false when the evaluation does not apply,
    /// in which case the caller leaves the stored weight untouched.
    fn update(&mut self, time: f32, target_visible: bool, weight: &mut f32) -> bool;
    /// The key time range (low, high) covered by this interpolator.
    fn key_time_range(&self) -> (f32, f32);
    /// Interpolator equality, used by the controller equality test.
    fn is_equal(&self, other: &dyn WeightInterpolator) -> bool;
    /// Whether this interpolator's type chain contains the pose
    /// interpolator type.
    fn is_pose_type(&self) -> bool;
    /// Sets the single float value (pose interpolator entry point).
    fn set_float_value(&mut self, value: f32);
    /// Receives a forwarded argument (the per-item pass of the
    /// controller's apply-to-all operation).
    fn apply_argument(&mut self, argument: f32);
    /// The constant float value of this interpolator, when it has one.
    fn float_value(&self) -> Option<f32> {
        None
    }
    /// Clones the interpolator for a cloning process.
    fn clone_interpolator(&self) -> Box<dyn WeightInterpolator>;
}

/// A constant float interpolator: the kind created for a morph weight
/// when a target has no keyed interpolator of its own.
pub struct FloatInterpolator {
    pub value: f32,
    pub ref_count: u32,
}

impl FloatInterpolator {
    pub fn new(value: f32) -> Self {
        FloatInterpolator {
            value,
            ref_count: 1,
        }
    }
}

impl WeightInterpolator for FloatInterpolator {
    fn update(&mut self, _time: f32, _target_visible: bool, weight: &mut f32) -> bool {
        *weight = self.value;
        true
    }

    fn key_time_range(&self) -> (f32, f32) {
        (f32::MAX, -f32::MAX)
    }

    fn is_equal(&self, other: &dyn WeightInterpolator) -> bool {
        other
            .float_value()
            .map(|other_value| other_value == self.value)
            .unwrap_or(false)
    }

    fn is_pose_type(&self) -> bool {
        false
    }

    fn set_float_value(&mut self, value: f32) {
        self.value = value;
    }

    fn apply_argument(&mut self, _argument: f32) {}

    fn float_value(&self) -> Option<f32> {
        Some(self.value)
    }

    fn clone_interpolator(&self) -> Box<dyn WeightInterpolator> {
        Box::new(FloatInterpolator::new(self.value))
    }
}

/// One interpolator slot of the morpher controller: the interpolator
/// (reference counted in the original) and its current weight.
pub struct MorphInterpolatorItem {
    pub interpolator: Option<Box<dyn WeightInterpolator>>,
    pub weight: f32,
}

impl Default for MorphInterpolatorItem {
    fn default() -> Self {
        MorphInterpolatorItem {
            interpolator: None,
            weight: 0.0,
        }
    }
}

/// Axis-aligned origin sphere bound of a geometry.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GeometryBound {
    pub center: Vec3,
    pub radius: f32,
}

impl GeometryBound {
    /// Computes the bounding sphere of a vertex array: the centre is
    /// the midpoint of the per-component minimum/maximum corners of
    /// the vertices, and the radius is the largest distance from that
    /// centre to any vertex. An empty array leaves the centre at the
    /// origin with radius zero.
    pub fn compute_bounding_sphere(&mut self, vertex_count: u32, vertices: &[Vec3]) {
        if vertex_count == 0 || vertices.is_empty() {
            self.center = Vec3::ZERO;
            self.radius = 0.0;
            return;
        }
        let count = (vertex_count as usize).min(vertices.len());
        let mut min_corner = vertices[0];
        let mut max_corner = vertices[0];
        for vertex in &vertices[1..count] {
            min_corner = min_corner.min(*vertex);
            max_corner = max_corner.max(*vertex);
        }
        let center = (min_corner + max_corner) * 0.5;
        let mut radius_squared = 0.0f32;
        for vertex in &vertices[..count] {
            let distance_squared = (*vertex - center).length_squared();
            if distance_squared > radius_squared {
                radius_squared = distance_squared;
            }
        }
        self.center = center;
        self.radius = radius_squared.sqrt();
    }

    /// Grows this bound so it also contains the other bound.
    pub fn merge(&mut self, other: &GeometryBound) {
        let delta = other.center - self.center;
        let distance = delta.length();
        if distance + other.radius <= self.radius {
            return;
        }
        if distance + self.radius <= other.radius {
            self.center = other.center;
            self.radius = other.radius;
            return;
        }
        if distance == 0.0 {
            self.radius = self.radius.max(other.radius);
            return;
        }
        let new_radius = (distance + self.radius + other.radius) * 0.5;
        let shift = (new_radius - self.radius) / distance;
        self.center += delta * shift;
        self.radius = new_radius;
    }
}

/// The geometry data block of a morph target geometry: vertex streams
/// the morphed vertex array is built from.
#[derive(Clone, Debug, Default)]
pub struct MorphGeometryData {
    pub vertex_count: u16,
    pub flags: u16,
    pub cached_vertices: Option<Vec<Vec3>>,
    pub stream_a: Vec<Vec3>,
    pub stream_b: Vec<Vec3>,
    pub stream_c: Vec<Vec3>,
    pub bound: GeometryBound,
    pub dirty_flags: u32,
    /// Set when the geometry data requests a full rebuild pass.
    pub rebuild_requested: bool,
    /// Number of rebuild passes run on this data.
    pub rebuild_calls: u32,
}

impl MorphGeometryData {
    /// Builds a vertex array from the geometry streams. The two flag
    /// arguments are the original build flags (bit 0 and bits 12..15 of
    /// the geometry data flags).
    pub fn build_vertices(
        &self,
        vertex_count: u16,
        dest: &mut [Vec3],
        _flag_bit0: u32,
        _flag_high_nibble: u32,
    ) {
        let count = (vertex_count as usize).min(dest.len());
        for i in 0..count {
            let mut vertex = Vec3::ZERO;
            if let Some(source) = self.stream_a.get(i) {
                vertex += *source;
            }
            if let Some(source) = self.stream_b.get(i) {
                vertex += *source;
            }
            if let Some(source) = self.stream_c.get(i) {
                vertex += *source;
            }
            dest[i] = vertex;
        }
    }

    pub fn set_dirty_flags(&mut self, flags: u32) {
        self.dirty_flags |= flags;
    }
}

/// The geometry the morpher controller is attached to.
#[derive(Clone, Debug, Default)]
pub struct MorphGeometry {
    pub is_av_object: bool,
    pub visible: bool,
    /// Info flag read by the morph update path (must equal 1 for the
    /// scene-object attach step to run).
    pub info_flag: i32,
    pub model_data: MorphGeometryData,
}

/// Weight below which a morph target contributes nothing, and its
/// negative counterpart: a target is blended when its weight is at
/// least the positive epsilon or at most the negative epsilon.
pub const MORPH_WEIGHT_EPSILON: f32 = 0.001;
pub const MORPH_WEIGHT_NEGATIVE_EPSILON: f32 = -0.001;

/// The forced morph time used by the morph update request when its
/// flag word selects the fixed-time path: the negative float maximum,
/// the constant the original loads from its data section for this
/// store.
pub const MORPH_SETTER_FORCED_TIME: f32 = -f32::MAX;

/// Runtime type information node: a name and a base node, forming the
/// chain the derived-from test walks.
#[derive(Clone, Copy, Debug)]
pub struct RttiNode {
    pub name: &'static str,
    pub base: Option<&'static RttiNode>,
}

pub static GEOM_MORPHER_RTTI: RttiNode = RttiNode {
    name: "NiGeomMorpherController",
    base: None,
};

/// The shared class object of the morpher controller: the original
/// returns the address of this single global.
pub struct MorpherClassObject {
    pub rtti: &'static RttiNode,
}

pub static MORPHER_CLASS_OBJECT: MorpherClassObject = MorpherClassObject {
    rtti: &GEOM_MORPHER_RTTI,
};

/// Returns the shared morpher controller class object.
pub fn morpher_class_object() -> &'static MorpherClassObject {
    &MORPHER_CLASS_OBJECT
}

/// The stream operations the controller serialization functions use.
pub trait ControllerStream {
    /// The NIF version of the stream being read.
    fn nif_version(&self) -> u32;
    /// Takes the next loaded object as morph data (link resolution).
    fn take_loaded_morph_data(&mut self) -> Option<MorphData>;
    /// Takes the next loaded object as an interpolator.
    fn take_loaded_interpolator(&mut self) -> Option<Box<dyn WeightInterpolator>>;
    /// Reads the next link id.
    fn read_link_id(&mut self) -> u32;
    /// Saves a link to an object, by its stream id.
    fn save_link(&mut self, object_id: u32);
    /// Saves the object flags word.
    fn save_object_flags(&mut self, flags: u32);
    /// Saves one raw float.
    fn save_float(&mut self, value: f32);
    /// Saves one raw unsigned count.
    fn save_count(&mut self, value: u32);
    /// Saves one boolean as a byte.
    fn save_bool_byte(&mut self, value: bool);
}

/// In-memory stream used by the save/load paths: loaded objects are
/// queued in load order and saved entries are recorded in save order.
#[derive(Default)]
pub struct RecordedStream {
    pub version: u32,
    pub loaded_morph_data: Vec<Option<MorphData>>,
    pub loaded_interpolators: Vec<Option<Box<dyn WeightInterpolator>>>,
    pub link_ids: Vec<u32>,
    pub saved_links: Vec<u32>,
    pub saved_flags: Vec<u32>,
    pub saved_floats: Vec<f32>,
    pub saved_counts: Vec<u32>,
    pub saved_bool_bytes: Vec<bool>,
    pub base_link_calls: u32,
    pub base_save_calls: u32,
}

impl ControllerStream for RecordedStream {
    fn nif_version(&self) -> u32 {
        self.version
    }

    fn take_loaded_morph_data(&mut self) -> Option<MorphData> {
        if self.loaded_morph_data.is_empty() {
            None
        } else {
            self.loaded_morph_data.remove(0)
        }
    }

    fn take_loaded_interpolator(&mut self) -> Option<Box<dyn WeightInterpolator>> {
        if self.loaded_interpolators.is_empty() {
            None
        } else {
            self.loaded_interpolators.remove(0)
        }
    }

    fn read_link_id(&mut self) -> u32 {
        if self.link_ids.is_empty() {
            0
        } else {
            self.link_ids.remove(0)
        }
    }

    fn save_link(&mut self, object_id: u32) {
        self.saved_links.push(object_id);
    }

    fn save_object_flags(&mut self, flags: u32) {
        self.saved_flags.push(flags);
    }

    fn save_float(&mut self, value: f32) {
        self.saved_floats.push(value);
    }

    fn save_count(&mut self, value: u32) {
        self.saved_counts.push(value);
    }

    fn save_bool_byte(&mut self, value: bool) {
        self.saved_bool_bytes.push(value);
    }
}

/// The geometry morpher controller: drives a geometry's morph targets
/// by evaluating one interpolator per target into per-target weights
/// and blending the target delta vertices.
pub struct GeomMorpherController {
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
    /// The controller's scaled time, computed by the time controller
    /// update before the morph weights are evaluated.
    pub scaled_time: f32,
    pub target: Option<MorphGeometry>,
    // Morpher controller fields.
    pub morph_data: Option<MorphData>,
    pub interpolator_items: Vec<MorphInterpolatorItem>,
    pub update_enabled: bool,
    pub update_normals: bool,
    pub needs_update: bool,
    pub update_bounds: bool,
    /// Region-data mode: the base vertices already hold the region
    /// result, so the blend does not zero them first and target zero
    /// contributes weight zero.
    pub has_region_data: bool,
    pub manager_controlled: bool,
    /// Set when the controller time has been advanced after a target
    /// change (the advance step of the set-target path).
    pub controller_time_advanced: bool,
    /// Stream ids of the morph data and interpolators, in item order,
    /// used by the save path.
    pub morph_data_stream_id: u32,
    pub interpolator_stream_ids: Vec<u32>,
}

impl Default for GeomMorpherController {
    fn default() -> Self {
        GeomMorpherController {
            object_flags: 0,
            frequency: 1.0,
            phase: 0.0,
            lo_key_time: 0.0,
            hi_key_time: 0.0,
            start_time: 0.0,
            last_time: 0.0,
            weight_adjusted_last_time: 0.0,
            controller_time: 0.0,
            scaled_time: 0.0,
            target: None,
            morph_data: None,
            interpolator_items: Vec::new(),
            update_enabled: false,
            update_normals: false,
            needs_update: false,
            update_bounds: false,
            has_region_data: false,
            manager_controlled: false,
            controller_time_advanced: false,
            morph_data_stream_id: 0,
            interpolator_stream_ids: Vec::new(),
        }
    }
}

/// Global switch consulted by the member-data copy: when set, both the
/// source and the copy are marked as needing an update.
pub static mut MORPH_COPY_MARKS_NEEDS_UPDATE: bool = false;

impl GeomMorpherController {
    /// Creates an empty morpher controller (no morph data).
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of morph targets; zero when there is no morph data.
    pub fn get_num_targets(&self) -> u32 {
        match &self.morph_data {
            None => 0,
            Some(data) => data.num_targets,
        }
    }

    /// Target count as an unsigned short, as the original reports it.
    pub fn get_target_count(&self) -> u16 {
        match &self.morph_data {
            None => 0,
            Some(data) => data.num_targets as u16,
        }
    }

    /// Finds a target by its fixed-string name handle: the first target
    /// whose name compares equal, or the invalid index.
    pub fn get_target_index_by_name(&self, name: &str) -> u16 {
        for us in 0..self.get_num_targets() {
            if let Some(data) = &self.morph_data {
                if let Some(target) = data.get_target(us) {
                    if target.name == name {
                        return us as u16;
                    }
                }
            }
        }
        u16::MAX
    }

    /// Finds a target by a C string name, case-insensitively; a null
    /// name (here: `None`) yields the invalid index at once.
    pub fn get_target_index_by_c_name(&self, name: Option<&str>) -> u16 {
        let name = match name {
            None => return u16::MAX,
            Some(name) => name,
        };
        for us in 0..self.get_num_targets() {
            if let Some(data) = &self.morph_data {
                if let Some(target) = data.get_target(us) {
                    if target.name.eq_ignore_ascii_case(name) {
                        return us as u16;
                    }
                }
            }
        }
        u16::MAX
    }

    /// Returns the name of the morph target at the given index.
    pub fn get_morph_target_name(&self, index: u16) -> Option<&str> {
        let data = self.morph_data.as_ref()?;
        data.get_target(index as u32).map(|target| target.name.as_str())
    }

    /// Returns the interpolator stored in the item at the given index.
    pub fn get_interpolator(&self, index: u16) -> Option<&dyn WeightInterpolator> {
        self.interpolator_items
            .get(index as usize)
            .and_then(|item| item.interpolator.as_deref())
    }

    /// Stores an interpolator in the item at the given index, replacing
    /// the one already there.
    pub fn set_interpolator(
        &mut self,
        interpolator: Option<Box<dyn WeightInterpolator>>,
        index: u16,
    ) {
        if let Some(item) = self.interpolator_items.get_mut(index as usize) {
            item.interpolator = interpolator;
        }
    }

    /// Creates a float interpolator holding the current weight of the
    /// target at the given index (0.0 when there are no items).
    pub fn create_morph_weight_interpolator(&self, index: u16) -> Box<dyn WeightInterpolator> {
        let mut value = 0.0f32;
        if !self.interpolator_items.is_empty() {
            if let Some(item) = self.interpolator_items.get(index as usize) {
                value = item.weight;
            }
        }
        Box::new(FloatInterpolator::new(value))
    }

    /// Reads the weight stored in the item at the given index.
    fn stored_weight(&self, index: usize) -> f32 {
        match self.interpolator_items.get(index) {
            Some(item) => item.weight,
            None => 0.0,
        }
    }

    /// Evaluates every target's interpolator at the controller's scaled
    /// time and blends the morph target deltas into the target
    /// geometry's vertex array.
    ///
    /// Per target: when the morph data is relative and this is target
    /// zero, the fraction is forced to 1.0 (or 0.0 in region-data mode)
    /// without consulting the interpolator; otherwise the interpolator
    /// is evaluated and a failed evaluation skips the target, leaving
    /// its stored weight unchanged. Unless region-data mode is active
    /// the output vertices are zeroed before blending. A target is
    /// blended when its weight is at least +0.001 or at most -0.001.
    /// When anything was blended and the target geometry is visible,
    /// its geometry data is marked dirty with flag 1.
    pub fn update_morph_weights(&mut self, _time: f32) {
        let target_visible = self.target.as_ref().map(|t| t.visible).unwrap_or(false);
        let vertex_count = self
            .target
            .as_ref()
            .map(|t| t.model_data.vertex_count)
            .unwrap_or(0) as usize;
        let num_targets = match &self.morph_data {
            None => 0,
            Some(data) => data.num_targets as usize,
        };
        let targets_are_relative = self
            .morph_data
            .as_ref()
            .map(|data| data.targets_are_relative)
            .unwrap_or(false);

        // The morphed vertices come from the geometry's vertex
        // accessor (cached array, or a freshly built one).
        let mut vertices = self
            .get_morph_vertices()
            .unwrap_or_else(|| vec![Vec3::ZERO; vertex_count]);

        for index in 0..num_targets {
            let mut fraction = self.stored_weight(index);
            if index == 0 && targets_are_relative {
                if self.has_region_data {
                    fraction = 0.0;
                } else {
                    fraction = 1.0;
                }
            } else {
                let evaluated = match self.interpolator_items.get_mut(index) {
                    Some(item) => match &mut item.interpolator {
                        None => false,
                        Some(interpolator) => {
                            interpolator.update(self.scaled_time, target_visible, &mut fraction)
                        }
                    },
                    None => false,
                };
                if !evaluated {
                    continue;
                }
            }
            if let Some(item) = self.interpolator_items.get_mut(index) {
                item.weight = fraction;
            }
        }

        if !self.has_region_data {
            for vertex in vertices.iter_mut() {
                *vertex = Vec3::ZERO;
            }
        }

        let mut any_blended = false;
        for index in 0..num_targets {
            if !self.interpolator_items.is_empty() {
                let fraction = self.stored_weight(index);
                if fraction >= MORPH_WEIGHT_EPSILON || fraction <= MORPH_WEIGHT_NEGATIVE_EPSILON {
                    if let Some(data) = &self.morph_data {
                        if let Some(target) = data.targets.get(index) {
                            add_scaled_points(
                                &mut vertices,
                                fraction,
                                &target.vertex_positions,
                                vertex_count,
                            );
                            any_blended = true;
                        }
                    }
                }
            }
        }

        if let Some(target) = &mut self.target {
            target.model_data.cached_vertices = Some(vertices);
            if any_blended && target.visible {
                target.model_data.set_dirty_flags(1);
            }
        }
    }

    /// Recomputes the controller's key time range from its
    /// interpolators. Manager-controlled controllers keep their range.
    pub fn update_key_time_range(&mut self) {
        if (self.object_flags >> 5) & 1 == 0 {
            let num_targets = self.get_num_targets();
            self.lo_key_time = f32::MAX;
            self.hi_key_time = -f32::MAX;
            let mut index = 0u32;
            if index < num_targets {
                loop {
                    if let Some(interpolator) = self.get_interpolator(index as u16) {
                        let mut upper = -f32::MAX;
                        let mut lower = f32::MAX;
                        let (range_low, range_high) = interpolator.key_time_range();
                        lower = range_low;
                        upper = range_high;
                        if lower < self.lo_key_time {
                            self.lo_key_time = lower;
                        }
                        if upper > self.hi_key_time {
                            self.hi_key_time = upper;
                        }
                    }
                    index += 1;
                    if index >= num_targets {
                        break;
                    }
                }
            }
        }
    }

    /// Marks the target geometry's data dirty when this controller has
    /// a target and a pending update: sets dirty flag 1, and when the
    /// controller's first flag bit is set and the geometry data requests
    /// a rebuild, runs the rebuild notification; then clears the
    /// pending flag.
    pub fn mark_geometry_dirty(&mut self) {
        if self.target.is_some() && self.needs_update {
            if let Some(target) = &mut self.target {
                target.model_data.set_dirty_flags(1);
                if (self.object_flags & 1) != 0 && target.model_data.rebuild_requested {
                    target.model_data.rebuild_calls += 1;
                }
            }
            self.needs_update = false;
        }
    }

    /// Recomputes the target geometry's bound from the morph targets:
    /// the union of the per-target bounding spheres, or the zero bound
    /// when there are no targets.
    pub fn update_geometry_bound(&mut self) {
        let (count, vertex_count, targets) = match &self.morph_data {
            None => (0, 0, Vec::new()),
            Some(data) => (
                data.targets.len() as u32,
                data.num_verts_per_target,
                data.targets.clone(),
            ),
        };
        let mut morph_bound = GeometryBound::default();
        if count != 0 {
            if let Some(first) = targets.first() {
                morph_bound.compute_bounding_sphere(vertex_count, &first.vertex_positions);
            }
            for i in 1..count as usize {
                let mut target_bound = GeometryBound::default();
                if let Some(target) = targets.get(i) {
                    target_bound.compute_bounding_sphere(vertex_count, &target.vertex_positions);
                }
                morph_bound.merge(&target_bound);
            }
        } else {
            morph_bound.center = Vec3::ZERO;
            morph_bound.radius = 0.0;
        }
        let radius_value = morph_bound.radius;
        if let Some(target) = &mut self.target {
            target.model_data.bound.center = morph_bound.center;
            target.model_data.bound.radius = radius_value;
        }
    }

    /// Forwards an argument to every interpolator item, after running
    /// the base-class pass with the same argument: each non-empty
    /// item receives the argument through its apply entry point.
    pub fn apply_to_all_interpolators(
        &mut self,
        argument: f32,
        base_pass: &mut dyn FnMut(&mut Self, f32),
    ) {
        base_pass(self, argument);
        let count = self.get_target_count();
        for i in 0..count {
            if let Some(item) = self.interpolator_items.get_mut(i as usize) {
                if let Some(interpolator) = &mut item.interpolator {
                    interpolator.apply_argument(argument);
                }
            }
        }
    }

    /// Reads the morph data entry value at the given index and sets
    /// it on the given interpolator when the interpolator's type
    /// chain passes through the pose interpolator type. The value is
    /// 0.0 when the controller has no interpolator items.
    pub fn apply_entry_value_to_interpolator(
        &self,
        interpolator: &mut dyn WeightInterpolator,
        index: u16,
    ) {
        let mut value = 0.0f32;
        if !self.interpolator_items.is_empty() {
            value = self.stored_weight(index as usize);
        }
        if interpolator.is_pose_type() {
            interpolator.set_float_value(value);
        }
    }

    /// Whether the target's type chain passes through the morpher
    /// controller type: walks the target geometry's RTTI chain looking
    /// for the morpher controller node.
    pub fn target_is_morpher_derived(&self, target_rtti: Option<&'static RttiNode>) -> bool {
        if let Some(_target) = &self.target {
            let mut node = target_rtti;
            while let Some(current) = node {
                if std::ptr::eq(current, &GEOM_MORPHER_RTTI) {
                    return true;
                }
                node = current.base;
            }
        }
        false
    }

    /// Returns the target geometry's morphed vertex array: the cached
    /// array when present, otherwise a newly built array filled from
    /// the geometry data streams.
    pub fn get_morph_vertices(&mut self) -> Option<Vec<Vec3>> {
        let target = self.target.as_ref()?;
        if let Some(cached) = &target.model_data.cached_vertices {
            return Some(cached.clone());
        }
        let vertex_count = target.model_data.vertex_count;
        let mut new_vertices = vec![Vec3::ZERO; vertex_count as usize];
        target.model_data.build_vertices(
            vertex_count,
            &mut new_vertices,
            target.model_data.flags as u32 & 1,
            target.model_data.flags as u32 & 0xf000,
        );
        Some(new_vertices)
    }

    /// Advances the controller time after a target change.
    pub fn advance_controller_time(&mut self) {
        self.controller_time_advanced = true;
    }

    /// Attaches a new target: only scene-graph objects are accepted.
    /// When the target is accepted and an interpolator is present, the
    /// controller time is advanced and the controller becomes manager
    /// controlled; a rejected target detaches the controller.
    pub fn set_target(&mut self, target: Option<MorphGeometry>) {
        let accepted = target
            .as_ref()
            .map(|target| target.is_av_object)
            .unwrap_or(false);
        if accepted {
            self.target = target;
            if !self.interpolator_items.is_empty()
                && self.interpolator_items.iter().any(|item| item.interpolator.is_some())
            {
                self.advance_controller_time();
                self.manager_controlled = true;
            }
        } else {
            self.target = None;
        }
    }

    /// Sets the morph data and rebuilds the interpolator item array;
    /// when `can_update` is set the geometry update pass runs as well.
    pub fn set_morph_data(&mut self, morph_data: Option<MorphData>, can_update: bool) {
        self.morph_data = morph_data;
        self.rebuild_interpolator_items();
        if can_update {
            self.update_geometry_bound();
        }
    }

    /// Rebuilds the interpolator items for the current morph data.
    fn rebuild_interpolator_items(&mut self) {
        let count = self.get_num_targets() as usize;
        self.interpolator_items = Vec::new();
        for _ in 0..count {
            self.interpolator_items.push(MorphInterpolatorItem::default());
        }
        self.interpolator_stream_ids = vec![0; count];
    }

    /// Removes every interpolator from the item array.
    pub fn clear_interpolator_array(&mut self) {
        for item in self.interpolator_items.iter_mut() {
            item.interpolator = None;
        }
    }

    /// Controller equality: base equality, equal morph data, and per
    /// item matching interpolator presence, interpolator equality, and
    /// weight.
    pub fn is_equal(
        &self,
        other: &GeomMorpherController,
        base_equal: &dyn Fn(&GeomMorpherController, &GeomMorpherController) -> bool,
    ) -> bool {
        if !base_equal(self, other) {
            return false;
        }
        match (&self.morph_data, &other.morph_data) {
            (Some(mine), Some(theirs)) => {
                if !mine.is_equal(theirs) {
                    return false;
                }
            }
            (None, None) => {}
            _ => return false,
        }
        for i in 0..self.get_num_targets() as usize {
            let mine = self.interpolator_items.get(i);
            let theirs = other.interpolator_items.get(i);
            let (my_interp, other_interp) = (
                mine.and_then(|item| item.interpolator.as_deref()),
                theirs.and_then(|item| item.interpolator.as_deref()),
            );
            match (my_interp, other_interp) {
                (Some(a), Some(b)) => {
                    if !a.is_equal(b) {
                        return false;
                    }
                }
                (None, None) => {}
                _ => return false,
            }
            let my_weight = mine.map(|item| item.weight).unwrap_or(0.0);
            let other_weight = theirs.map(|item| item.weight).unwrap_or(0.0);
            if other_weight != my_weight {
                return false;
            }
        }
        true
    }

    /// Copies this controller's member data into a clone: first the
    /// base time-controller copy (frequency, phase, key-time range,
    /// start/last times, and the target remapped through the cloning
    /// process's clone map — a target with no matching clone becomes
    /// no target), then the object flags, the morph data, and the
    /// per-target cloned interpolators and weights. When the global
    /// copy switch is set, both controllers are marked as needing an
    /// update. `target_clone_lookup` reports the cloned target the
    /// cloning process holds for a source target, or nothing when the
    /// map has no matching clone.
    pub fn copy_member_data(
        &mut self,
        dest: &mut GeomMorpherController,
        target_clone_lookup: &dyn Fn(&MorphGeometry) -> Option<MorphGeometry>,
    ) {
        dest.frequency = self.frequency;
        dest.phase = self.phase;
        dest.lo_key_time = self.lo_key_time;
        dest.hi_key_time = self.hi_key_time;
        dest.start_time = self.start_time;
        dest.last_time = self.last_time;
        dest.weight_adjusted_last_time = self.weight_adjusted_last_time;
        if let Some(target) = &self.target {
            dest.target = target_clone_lookup(target);
        }
        dest.object_flags = self.object_flags;
        if self.morph_data.is_some() {
            let can_update = dest.target.is_some();
            dest.set_morph_data(self.morph_data.clone(), can_update);
        }
        // SAFETY: single-threaded port of a global flag read.
        if unsafe { MORPH_COPY_MARKS_NEEDS_UPDATE } {
            self.needs_update = true;
            dest.needs_update = true;
        }
        let mut weights = Vec::new();
        let mut clones: Vec<Option<Box<dyn WeightInterpolator>>> = Vec::new();
        for us in 0..self.get_num_targets() as usize {
            let item = self.interpolator_items.get(us);
            weights.push(item.map(|item| item.weight).unwrap_or(0.0));
            clones.push(
                item.and_then(|item| item.interpolator.as_ref())
                    .map(|interpolator| interpolator.clone_interpolator()),
            );
        }
        for (us, clone) in clones.into_iter().enumerate() {
            if clone.is_some() {
                dest.set_interpolator(clone, us as u16);
            }
            if let Some(dest_item) = dest.interpolator_items.get_mut(us) {
                dest_item.weight = weights[us];
            }
        }
    }

    /// Creates a clone of this controller through the cloning process:
    /// a fresh controller with the member data copied into it. This
    /// entry point carries no cloning process, so no target clone is
    /// registered and the clone keeps no target.
    pub fn create_clone(&mut self) -> GeomMorpherController {
        let mut clone = GeomMorpherController::new();
        self.copy_member_data(&mut clone, &|_| None);
        clone
    }

    /// Saves the controller to a stream: base data first, then the
    /// object flags, the morph data link, the needs-update byte, the
    /// target count, and per target the interpolator link and weight.
    pub fn save_to_stream(
        &self,
        stream: &mut dyn ControllerStream,
        base_save: &mut dyn FnMut(&mut dyn ControllerStream),
    ) {
        base_save(stream);
        stream.save_object_flags(self.object_flags as u32);
        stream.save_link(self.morph_data_stream_id);
        stream.save_bool_byte(self.needs_update);
        let count = self.get_num_targets();
        stream.save_count(count);
        for i in 0..count as usize {
            let link = self.interpolator_stream_ids.get(i).copied().unwrap_or(0);
            stream.save_link(link);
            let weight = self
                .interpolator_items
                .get(i)
                .map(|item| item.weight)
                .unwrap_or(0.0);
            stream.save_float(weight);
        }
    }

    /// Links the controller against a loaded stream: reads the morph
    /// data, then restores interpolators and times according to the
    /// stream's NIF version, following the original version ladder.
    pub fn link_object(
        &mut self,
        stream: &mut dyn ControllerStream,
        base_link: &mut dyn FnMut(&mut Self, &mut dyn ControllerStream),
    ) {
        base_link(self, stream);
        self.morph_data = stream.take_loaded_morph_data();
        self.rebuild_interpolator_items();
        let version = stream.nif_version();

        if version < 0x14010003 {
            self.clear_interpolator_array();
            let count = self.get_num_targets();
            for index in 0..count {
                let weight = self
                    .morph_data
                    .as_ref()
                    .and_then(|data| data.get_target(index))
                    .map(|target| target.morph_weight)
                    .unwrap_or(0.0);
                if let Some(item) = self.interpolator_items.get_mut(index as usize) {
                    item.weight = weight;
                }
            }
        }

        if version < 0x0A010068 && self.morph_data.is_some() {
            let count = self.get_num_targets();
            for index in 0..count {
                let name = self
                    .morph_data
                    .as_ref()
                    .and_then(|data| data.get_target(index))
                    .map(|target| target.name.clone());
                if let Some(name) = name {
                    let _ = name;
                    let interpolator = self.create_morph_weight_interpolator(index as u16);
                    self.set_interpolator(Some(interpolator), index as u16);
                }
            }
        } else if version < 0x14010003 {
            let item_count = stream.read_link_id();
            if item_count != 0 {
                for index in 0..item_count {
                    let interpolator = stream.take_loaded_interpolator();
                    if let Some(interpolator) = interpolator {
                        self.set_interpolator(Some(interpolator), index as u16);
                    }
                }
            }
        }

        if self.morph_data.is_some() && version <= 0x0401000C {
            let lo = self.lo_key_time;
            let hi = self.hi_key_time;
            self.set_key_times(lo, hi);
        }
    }

    /// Sets the key time range (the virtual the link path calls for
    /// very old stream versions).
    pub fn set_key_times(&mut self, lo: f32, hi: f32) {
        self.lo_key_time = lo;
        self.hi_key_time = hi;
    }

    /// Loads the controller from a stream: runs the base load, then
    /// loads the morph data and every interpolator item that the
    /// stream carries. Returns false when the base load fails.
    pub fn load_from_stream(
        &mut self,
        stream: &mut dyn ControllerStream,
        base_load: &mut dyn FnMut(&mut Self, &mut dyn ControllerStream) -> bool,
        load_one: &mut dyn FnMut(&mut dyn ControllerStream),
    ) -> bool {
        if !base_load(self, stream) {
            return false;
        }
        if self.morph_data.is_some() {
            load_one(stream);
        }
        let mut index = 0u16;
        while index < self.get_target_count() {
            if self
                .interpolator_items
                .get(index as usize)
                .map(|item| item.interpolator.is_some())
                .unwrap_or(false)
            {
                load_one(stream);
            }
            index += 1;
        }
        true
    }

    /// Destroys the controller's owned data: releases the morph data
    /// and destroys the interpolator items back to front. Returns
    /// whether the caller asked for the storage itself to be freed
    /// (the deleting-destructor flag).
    pub fn destroy(&mut self, delete_storage: bool) -> bool {
        self.morph_data = None;
        while let Some(mut item) = self.interpolator_items.pop() {
            item.interpolator = None;
        }
        delete_storage
    }
}

/// Adds `fraction * delta` into the output vertices, in order.
pub fn add_scaled_points(
    out: &mut [Vec3],
    fraction: f32,
    delta: &[Vec3],
    count: usize,
) {
    let n = count.min(out.len()).min(delta.len());
    for i in 0..n {
        out[i] += delta[i] * fraction;
    }
}

/// Applies two float arguments to every entry of an item list: entries
/// are fetched one by one and non-empty entries receive the pair.
pub fn apply_to_all_items<T>(
    entries: &[Option<T>],
    count: usize,
    apply: &mut dyn FnMut(&T, f32, f32),
    value1: f32,
    value2: f32,
) {
    for i in 0..count {
        if let Some(Some(item)) = entries.get(i) {
            apply(item, value1, value2);
        }
    }
}

/// A two-field record zero-initialized by its constructor: an integer
/// and a float, both set to zero, returning the record itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZeroInitializedPair {
    pub int_value: i32,
    pub float_value: f32,
}

impl ZeroInitializedPair {
    pub fn new() -> Self {
        ZeroInitializedPair {
            int_value: 0,
            float_value: 0.0,
        }
    }
}

/// A single integer field read back by address: the accessor returns
/// a reference to the field at offset 4 of its record.
#[derive(Clone, Copy, Debug, Default)]
pub struct OffsetFieldRecord {
    pub first: i32,
    pub second: i32,
}

impl OffsetFieldRecord {
    pub fn second_field_mut(&mut self) -> &mut i32 {
        &mut self.second
    }
}

/// Five-point quadrature tables, read from the original binary: the
/// sample points within the interval and their weights. The integral
/// of the sample length over an interval is approximated by sampling
/// at these points.
pub const QUADRATURE_POINTS: [f32; 5] = [f32::from_bits(0x3D4024C8), f32::from_bits(0x3E6C4DC0), f32::from_bits(0x3F000000), f32::from_bits(0x3F44EC90), f32::from_bits(0x3F73FDB3)];
pub const QUADRATURE_WEIGHTS: [f32; 5] = [f32::from_bits(0x3DF29CF6), f32::from_bits(0x3E750ED1), f32::from_bits(0x3E91A2B4), f32::from_bits(0x3E750ED1), f32::from_bits(0x3DF29CF6)];

/// Integrates a sampled length over an interval: samples the length
/// at the five quadrature points scaled by the interval, weights and
/// sums them, and multiplies by the interval length.
pub fn integrate_sampled_length(
    sample_length: &dyn Fn(i32, i32, f32) -> f32,
    first: i32,
    second: i32,
    interval: f32,
) -> f32 {
    let mut weighted_sum = 0.0f32;
    for i in 0..5 {
        let sample_time = QUADRATURE_POINTS[i] * interval;
        weighted_sum += sample_length(first, second, sample_time) * QUADRATURE_WEIGHTS[i];
    }
    weighted_sum * interval
}

/// A morph update request: carries a pending morph evaluation for a
/// geometry owner and applies it when the conditions line up.
pub struct MorphUpdateRequest {
    /// Flag word: bits 5..7 hold the mode tested by the apply path.
    pub flag_word: u16,
    pub morph_time: f32,
    pub owner: Option<MorphGeometry>,
    pub has_data: bool,
    pub apply_pending: bool,
    pub suppressed: bool,
}

impl Default for MorphUpdateRequest {
    fn default() -> Self {
        MorphUpdateRequest {
            flag_word: 0,
            morph_time: 0.0,
            owner: None,
            has_data: false,
            apply_pending: false,
            suppressed: false,
        }
    }
}

/// The argument block passed to a morph update request.
#[derive(Clone, Copy, Debug, Default)]
pub struct MorphSetterArgument {
    pub value: f32,
    pub rejected: bool,
    pub acknowledged: bool,
}

impl MorphUpdateRequest {
    /// Applies a setter argument, following the original decision
    /// chain: no data, no work; a rejected argument is acknowledged at
    /// once; the fixed-time flag forces the pending flag and the
    /// forced time; otherwise the value is validated and a failed
    /// validation (or the suppression flag) raises the pending flag.
    /// With an owner and the pending flag set, the morph weights are
    /// updated at the stored time, and when the global update switch
    /// and the owner's info flag allow it, a scene object is created,
    /// attached, and possibly released again.
    pub fn apply_setter_argument(
        &mut self,
        argument: &mut MorphSetterArgument,
        validate_value: &dyn Fn(f32) -> bool,
        update_weights: &mut dyn FnMut(f32),
        scene_update_enabled: bool,
        scene_update_available: bool,
        create_scene_object: &mut dyn FnMut() -> Option<SceneAttachObject>,
    ) {
        if !self.has_data {
            return;
        }
        if argument.rejected {
            argument.acknowledged = true;
            return;
        }
        let mode_bits = (self.flag_word >> 5) & 0x7;
        if (mode_bits & 1) != 0 {
            self.apply_pending = true;
            self.morph_time = MORPH_SETTER_FORCED_TIME;
        } else {
            self.morph_time = argument.value;
            let ok = validate_value(argument.value);
            if !ok || self.suppressed {
                self.apply_pending = true;
            }
        }
        if self.owner.is_none() {
            return;
        }
        if !self.apply_pending {
            return;
        }
        update_weights(self.morph_time);
        if !scene_update_enabled {
            return;
        }
        if !scene_update_available {
            return;
        }
        let owner_info_flag = self
            .owner
            .as_ref()
            .map(|owner| owner.info_flag)
            .unwrap_or(0);
        if owner_info_flag != 1 {
            return;
        }
        if let Some(mut object) = create_scene_object() {
            object.attach(self);
            if !object.check_registered(2) {
                object.release();
            }
        }
    }
}

/// A scene object created by the morph update path: it can attach to
/// a request, test its registration, and release itself.
pub struct SceneAttachObject {
    pub attached: bool,
    pub registered: bool,
    pub released: bool,
}

impl SceneAttachObject {
    pub fn attach(&mut self, _request: &mut MorphUpdateRequest) {
        self.attached = true;
    }

    pub fn check_registered(&self, _kind: i32) -> bool {
        self.registered
    }

    pub fn release(&mut self) {
        self.released = true;
    }
}
