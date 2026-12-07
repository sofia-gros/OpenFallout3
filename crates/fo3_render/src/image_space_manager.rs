//! # Image-space manager: modifier accumulation and effect parameters
//!
//! Faithful port of the image-space manager's game-visible parameter
//! logic: the compiled-in parameter defaults, the base-block selection,
//! the per-frame modifier accumulation (tint / fade colours are
//! alpha-premultiplied, max-alpha tracked and added; blur radii are
//! max-accumulated or added; weather variants accumulate separately),
//! the weather blend that folds the two modifier blocks into the blended
//! block, and the final normalisation that writes the blended colours
//! back and pushes radial-blur / depth-of-field / depth-radial-blur /
//! motion-blur parameters into their effect parameter blocks.
//!
//! Renderer substrate (shader pass setup, render targets, screen
//! geometry objects) is the modernization layer and lives in the wgpu
//! post chain; the values computed here are what that chain consumes.

/// One RGBA colour: red, green, blue, alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RgbaColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl RgbaColor {
    pub const ZERO: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
}

/// A 2D point / vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point2 {
    pub x: f32,
    pub y: f32,
}

/// A 3D point / vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3 {
    pub fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

/// A 3D position plus a radius in the fourth component.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub radius: f32,
}

/// The 152-byte image-space modifier parameter block: five float sets
/// plus one shader-constant word.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModifierParameterData {
    pub first: [f32; 15],
    pub second: [f32; 3],
    pub third: [f32; 3],
    pub fourth: [f32; 4],
    pub color_and_alpha: [f32; 12],
    pub shader_constant_data: u32,
}

impl Default for ModifierParameterData {
    fn default() -> Self {
        Self {
            first: [0.0; 15],
            second: [0.0; 3],
            third: [0.0; 3],
            fourth: [0.0; 4],
            color_and_alpha: [0.0; 12],
            shader_constant_data: 0,
        }
    }
}

impl ModifierParameterData {
    /// Flat word access in block order: first (0..15), second (15..18),
    /// third (18..21), fourth (21..25), color_and_alpha (25..37).
    pub fn word(&self, index: usize) -> f32 {
        match index {
            0..=14 => self.first[index],
            15..=17 => self.second[index - 15],
            18..=20 => self.third[index - 18],
            21..=24 => self.fourth[index - 21],
            25..=36 => self.color_and_alpha[index - 25],
            _ => 0.0,
        }
    }

    pub fn set_word(&mut self, index: usize, value: f32) {
        match index {
            0..=14 => self.first[index] = value,
            15..=17 => self.second[index - 15] = value,
            18..=20 => self.third[index - 18] = value,
            21..=24 => self.fourth[index - 21] = value,
            25..=36 => self.color_and_alpha[index - 25] = value,
            _ => {}
        }
    }

    /// Writes the compiled-in default values into this block. The first
    /// set's fifteenth word is never written by the original code and
    /// keeps whatever value the block already held.
    pub fn write_compiled_in_defaults(&mut self) {
        self.first[0] = 0.5;
        self.first[1] = 7.0;
        self.first[3] = 1.0;
        self.first[4] = 1.0;
        self.first[5] = 1.0;
        self.first[6] = 2.25;
        self.first[7] = 0.225;
        self.first[8] = 1.0;
        self.first[9] = 0.0;
        self.first[10] = 0.0;
        self.first[11] = 1.5;
        self.first[12] = 1.5;
        self.first[13] = 1.0;
        self.first[2] = 1.0;
        self.second[0] = 0.03;
        self.second[2] = 0.2;
        self.second[1] = 0.7;
        self.third[0] = 0.5;
        self.third[1] = 0.5;
        self.third[2] = 0.02;
        self.fourth[3] = 2.5;
        self.fourth[0] = 0.21;
        self.fourth[1] = 0.5;
        self.fourth[2] = 0.78;
        self.color_and_alpha[3] = 1.0;
        self.color_and_alpha[2] = 1.0;
        self.color_and_alpha[0] = 1.0;
        self.color_and_alpha[4] = 1.0;
        self.color_and_alpha[5] = 1.0;
        self.color_and_alpha[6] = 1.0;
        self.color_and_alpha[8] = 1.0;
        self.color_and_alpha[9] = 1.0;
        self.color_and_alpha[10] = 1.0;
        self.color_and_alpha[1] = 0.5;
        self.color_and_alpha[7] = 0.0;
        self.color_and_alpha[11] = 0.0;
    }

    /// The compiled-in default block (fifteenth first-set word unwritten,
    /// hence zero in a fresh block).
    pub fn compiled_in_defaults() -> Self {
        let mut block = Self::default();
        block.write_compiled_in_defaults();
        block
    }
}

/// Byte-swaps every word of a fixed header layout: fifteen leading
/// words, two groups of three, a group of twelve, and one final word.
/// The four words between the second group of three and the group of
/// twelve are not swapped.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwappableHeader {
    pub fields: [u32; 15],
    pub group_a: [u32; 3],
    pub group_b: [u32; 3],
    pub unswapped_middle: [u32; 4],
    pub group_c: [u32; 12],
    pub last: u32,
}

impl SwappableHeader {
    pub fn swap_endian(&mut self) {
        for i in 0..15 {
            self.fields[i] = self.fields[i].swap_bytes();
        }
        for j in 0..3 {
            self.group_a[j] = self.group_a[j].swap_bytes();
        }
        for j in 0..3 {
            self.group_b[j] = self.group_b[j].swap_bytes();
        }
        for j in 0..12 {
            self.group_c[j] = self.group_c[j].swap_bytes();
        }
        self.last = self.last.swap_bytes();
    }
}

/// A growable bool array that also tracks how many entries are set.
#[derive(Clone, Debug, Default)]
pub struct BoolArray {
    pub entries: Vec<bool>,
    pub set_count: u16,
}

impl BoolArray {
    /// Sets one entry, growing the logical size when the index is past
    /// the current size, and keeps the set-entry count exact.
    pub fn set_at(&mut self, index: usize, value: bool) {
        if index >= self.entries.len() {
            self.entries.resize(index + 1, false);
            if value {
                self.set_count += 1;
            }
        } else if value {
            if !self.entries[index] {
                self.set_count += 1;
            }
        } else if self.entries[index] {
            self.set_count -= 1;
        }
        self.entries[index] = value;
    }

    pub fn clear(&mut self) {
        for entry in &mut self.entries {
            *entry = false;
        }
        self.entries.clear();
        self.set_count = 0;
    }
}

/// Depth-of-field mode values.
pub const DEPTH_OF_FIELD_MODE_FRONT_BACK: u32 = 0;
pub const DEPTH_OF_FIELD_MODE_FRONT: u32 = 1;
pub const DEPTH_OF_FIELD_MODE_BACK: u32 = 2;
pub const DEPTH_OF_FIELD_MODE_NONE: u32 = 3;

/// Effect slot indices in the manager's effect list.
pub mod effect_slot {
    pub const REFRACTION: usize = 0;
    pub const BLOOM: usize = 1;
    pub const HDR: usize = 2;
    pub const CINEMATIC: usize = 3;
    pub const DEPTH_OF_FIELD: usize = 4;
    pub const DEPTH_RADIAL_BLUR: usize = 5;
    pub const RADIAL_BLUR: usize = 6;
    pub const FULLSCREEN_BLUR: usize = 7;
    pub const GET_HIT: usize = 8;
    pub const SUNBEAMS: usize = 9;
    pub const INTERFACE: usize = 10;
    pub const VATS_SCAN: usize = 11;
    pub const MOTION_BLUR: usize = 12;
    /// End (exclusive) of the end-of-frame effect range.
    pub const END_OF_FRAME_END: usize = 13;
    pub const VOLUMETRIC_FOG: usize = 13;
    pub const MAP: usize = 14;
    pub const MENU_BACKGROUND: usize = 15;
    /// End (exclusive) of the top-level effect range.
    pub const TOP_LEVEL_END: usize = 34;
    /// Total number of effect slots.
    pub const COUNT: usize = 116;
    /// The "no effect" sentinel.
    pub const NONE: i32 = -1;
}

/// One image-space effect's observable state for the manager: whether it
/// is present, whether it reports active, and whether setup/shutdown
/// were requested. The rendering work itself is the modernization layer.
#[derive(Clone, Copy, Debug, Default)]
pub struct EffectSlotState {
    pub present: bool,
    pub active: bool,
    pub setup_requested: bool,
    pub shutdown_requested: bool,
    pub destroy_requested: bool,
}

/// Radial-blur parameter block held by the radial-blur effect.
#[derive(Clone, Copy, Debug, Default)]
pub struct RadialBlurEffectParams {
    pub active_flag: bool,
    pub strength: f32,
    pub ramp_up: f32,
    pub start: f32,
    pub ramp_down: f32,
    pub down_start: f32,
    pub center: Point2,
}

impl RadialBlurEffectParams {
    pub fn set_params(
        &mut self,
        strength: f32,
        ramp_up: f32,
        start: f32,
        ramp_down: f32,
        down_start: f32,
        center: Point2,
    ) {
        self.strength = strength;
        self.ramp_up = ramp_up;
        self.start = start;
        self.ramp_down = ramp_down;
        self.down_start = down_start;
        self.center = center;
    }
}

/// Depth-of-field parameter block held by the depth-of-field effect.
#[derive(Clone, Debug)]
pub struct DepthOfFieldEffectParams {
    pub changed_flag: bool,
    pub active: bool,
    pub distance: f32,
    pub range_radius: f32,
    pub strength: f32,
    pub mode: u32,
    pub mask_constant: f32,
    /// Four mode-channel flags selected by the object/default variants.
    pub mode_channels: BoolArray,
}

impl Default for DepthOfFieldEffectParams {
    fn default() -> Self {
        Self {
            changed_flag: false,
            active: false,
            distance: 0.0,
            range_radius: 0.0,
            strength: 0.0,
            mode: 0,
            mask_constant: 0.0,
            mode_channels: BoolArray::default(),
        }
    }
}

impl DepthOfFieldEffectParams {
    pub fn set_strength(&mut self, strength: f32) {
        self.active = true;
        self.strength = strength;
    }

    pub fn set_distance(&mut self, distance: f32) {
        self.active = true;
        self.distance = distance;
    }

    pub fn set_range(&mut self, range: f32) {
        self.range_radius = range;
        self.active = true;
    }

    pub fn set_mode(&mut self, mode: u32) {
        if mode != self.mode {
            self.active = true;
            self.mode = mode;
        }
    }

    /// Selects the default mode channels: true, true, true, false.
    pub fn select_default_mode_channels(&mut self) {
        self.mode_channels.set_at(0, true);
        self.mode_channels.set_at(1, true);
        self.mode_channels.set_at(2, true);
        self.mode_channels.set_at(3, false);
    }

    /// Selects the object mode channels: true, true, false, true.
    pub fn select_object_mode_channels(&mut self) {
        self.mode_channels.set_at(0, true);
        self.mode_channels.set_at(1, true);
        self.mode_channels.set_at(2, false);
        self.mode_channels.set_at(3, true);
    }
}

/// Depth radial-blur parameter block held by its effect.
#[derive(Clone, Copy, Debug)]
pub struct DepthRadialBlurEffectParams {
    pub changed_flag: bool,
    pub active: bool,
    pub mode: i32,
    pub strength: f32,
    pub mode_weight_a: f32,
    pub mode_weight_b: f32,
    pub near: f32,
    pub far: f32,
    pub distance: f32,
    pub secondary_strength: f32,
    pub ramp_up: f32,
    pub start: f32,
    pub range_radius: f32,
}

impl Default for DepthRadialBlurEffectParams {
    fn default() -> Self {
        Self {
            changed_flag: false,
            active: false,
            mode: 0,
            strength: 0.0,
            mode_weight_a: 0.0,
            mode_weight_b: 0.0,
            near: 0.0,
            far: 0.0,
            distance: 0.0,
            secondary_strength: 0.0,
            ramp_up: 0.0,
            start: 0.0,
            range_radius: 0.0,
        }
    }
}

impl DepthRadialBlurEffectParams {
    pub fn set_strength(&mut self, strength: f32) {
        self.active = true;
        self.strength = strength;
    }

    pub fn set_distance(&mut self, distance: f32) {
        let mut radius = self.range_radius;
        if self.range_radius < distance {
            radius = distance;
        }
        self.distance = distance;
        self.active = true;
        self.near = distance - radius;
        self.far = distance + radius;
    }

    pub fn set_range(&mut self, range: f32) {
        self.active = true;
        self.range_radius = range;
        self.near = self.distance - range;
        self.far = self.distance + range;
    }

    pub fn set_params(&mut self, strength: f32, ramp_up: f32, start: f32) {
        self.secondary_strength = strength;
        self.ramp_up = ramp_up;
        self.start = start;
    }

    /// Applies a radial-blur mode: only on a change, marks the block
    /// changed, stores the mode, and derives the two mode weights
    /// (first weight for modes 1 and 0, second for modes 2 and 0).
    pub fn apply_mode(&mut self, mode: i32) {
        if mode != self.mode {
            self.changed_flag = true;
            self.mode = mode;
            self.mode_weight_a = if mode == 1 || mode == 0 { 1.0 } else { 0.0 };
            self.mode_weight_b = if mode == 2 || mode == 0 { 1.0 } else { 0.0 };
        }
    }
}

/// A single-strength parameter block (motion blur).
#[derive(Clone, Copy, Debug, Default)]
pub struct StrengthEffectParams {
    pub active: bool,
    pub strength: f32,
}

impl StrengthEffectParams {
    pub fn set_strength(&mut self, strength: f32) {
        self.active = true;
        self.strength = strength;
    }
}

/// One cached entry: five owned references plus one owned data buffer,
/// all released together when the cache is cleared.
#[derive(Clone, Debug, Default)]
pub struct CachedEntry {
    pub object_a: Option<u64>,
    pub data: Vec<u8>,
    pub object_b: Option<u64>,
    pub object_c: Option<u64>,
    pub object_d: Option<u64>,
    pub object_e: Option<u64>,
}

/// The cached-entry map cleared on shutdown: clearing first clears the
/// companion cache, then releases every entry's references and data in
/// insertion order, and only then removes all entries (and only when
/// the map is non-empty).
#[derive(Clone, Debug, Default)]
pub struct CachedEntryMap {
    pub entries: Vec<(String, Option<CachedEntry>)>,
    /// Set when the companion cache has been cleared.
    pub companion_cache_cleared: bool,
}

impl CachedEntryMap {
    pub fn clear_cached_entries(&mut self) {
        self.companion_cache_cleared = true;
        if !self.entries.is_empty() {
            for (_, entry) in &mut self.entries {
                if let Some(entry) = entry {
                    entry.object_a = None;
                    entry.data = Vec::new();
                    entry.object_b = None;
                    entry.object_d = None;
                    entry.object_c = None;
                    entry.object_e = None;
                }
            }
            self.entries.clear();
        }
    }
}

/// A priority request pair (two integer values carried with a request).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PriorityPair {
    pub first: i32,
    pub second: i32,
}

/// A request that is only replaced when a strictly higher priority
/// arrives; on replacement every field is stored.
#[derive(Clone, Copy, Debug, Default)]
pub struct PriorityRequest {
    pub priority: f32,
    pub param_c: f32,
    pub param_d: f32,
    pub pair: PriorityPair,
    pub param_a: f32,
    pub request_type: i32,
    pub param_b: f32,
}

impl PriorityRequest {
    pub fn set_if_higher_priority(
        &mut self,
        priority: f32,
        request_type: i32,
        param_a: f32,
        param_b: f32,
        param_c: f32,
        param_d: f32,
        pair: PriorityPair,
    ) {
        if priority > self.priority {
            self.priority = priority;
            self.param_c = param_c;
            self.param_d = param_d;
            self.pair = pair;
            self.param_a = param_a;
            self.request_type = request_type;
            self.param_b = param_b;
        }
    }
}

/// File-scope values shared with other subsystems: the published
/// double-vision strengths, the depth-of-field channel pair, the
/// "enabled" flag, and the four values exported by the pass-apply step.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageSpaceGlobals {
    pub weather_double_vision_strength: f32,
    pub double_vision_strength: f32,
    pub depth_channel_pair: [i32; 2],
    pub feature_enabled: bool,
    pub exported_value_a: f32,
    pub exported_value_b: f32,
    pub exported_first: f32,
    pub exported_second: f32,
    pub exported_third: f32,
    pub exported_fourth: f32,
}

impl ImageSpaceGlobals {
    /// Stores the two depth-channel values.
    pub fn set_depth_channel_pair(&mut self, values: &[i32; 2]) {
        self.depth_channel_pair[0] = values[0];
        self.depth_channel_pair[1] = values[1];
    }

    pub fn set_feature_enabled(&mut self, value: bool) {
        self.feature_enabled = value;
    }
}

/// The camera data the projection helpers read: a row-major 4x4 view
/// matrix and the viewport bounds.
#[derive(Clone, Copy, Debug)]
pub struct ProjectionCamera {
    pub matrix: [[f32; 4]; 4],
    pub viewport_left: f32,
    pub viewport_right: f32,
    pub viewport_top: f32,
    pub viewport_bottom: f32,
}

impl Default for ProjectionCamera {
    fn default() -> Self {
        Self {
            matrix: [[0.0; 4]; 4],
            viewport_left: 0.0,
            viewport_right: 0.0,
            viewport_top: 0.0,
            viewport_bottom: 0.0,
        }
    }
}

/// Projects a world point (with radius) to a normalised screen
/// position, and computes the on-screen radius: the point is offset
/// along z by its radius, re-projected, and half the distance between
/// the two projected points (in the flipped-y space) is the radius,
/// capped at 0.5. When the point is outside the clip range and behind
/// the camera, the radius falls back to 0.3. The screen position is
/// mapped through the viewport, y-flipped, clamped to 0..1, and when
/// the point is behind the camera its x is snapped to 0 or 1.
pub fn project_point_to_screen(
    camera: &ProjectionCamera,
    point: &Point4,
    screen_position: &mut Point2,
    radius: &mut f32,
) -> Point2 {
    let matrix = camera.matrix;
    let mut position = Point3 { x: point.x, y: point.y, z: point.z };
    let mut behind_camera = false;
    let mut w = position.x * matrix[3][0]
        + position.y * matrix[3][1]
        + position.z * matrix[3][2]
        + matrix[3][3];
    if w < 0.0 {
        behind_camera = true;
    }
    w = w.abs();
    let inverse_w = 1.0 / w;
    let mut x = position.x * matrix[0][0]
        + position.y * matrix[0][1]
        + position.z * matrix[0][2]
        + matrix[0][3];
    x *= inverse_w;
    let mut y = position.x * matrix[1][0]
        + position.y * matrix[1][1]
        + position.z * matrix[1][2]
        + matrix[1][3];
    y *= inverse_w;
    if (x >= -1.0 && x <= 1.0 && y >= -1.0 && y <= 1.0) || !behind_camera {
        position.z += point.radius;
        let new_w = position.x * matrix[3][0]
            + position.y * matrix[3][1]
            + position.z * matrix[3][2]
            + matrix[3][3];
        let initial = Point2 { x, y: 1.0 - y };
        let mut next_x = position.x * matrix[0][0]
            + position.y * matrix[0][1]
            + position.z * matrix[0][2]
            + matrix[0][3];
        next_x /= new_w;
        let mut next_y = position.x * matrix[1][0]
            + position.y * matrix[1][1]
            + position.z * matrix[1][2]
            + matrix[1][3];
        next_y /= new_w;
        let next = Point2 { x: next_x, y: 1.0 - next_y };
        let difference = Point2 { x: initial.x - next.x, y: initial.y - next.y };
        let mut size = difference.x.hypot(difference.y);
        size *= 0.5;
        *radius = size;
        if *radius > 0.5 {
            *radius = 0.5;
        }
    } else {
        *radius = 0.3;
    }
    position.x = (camera.viewport_right - camera.viewport_left) * 0.5 * x;
    let mut result = Point2::default();
    result.x = position.x + (camera.viewport_right + camera.viewport_left) * 0.5;
    position.x = (camera.viewport_top - camera.viewport_bottom) * 0.5 * y;
    result.y = position.x + (camera.viewport_top + camera.viewport_bottom) * 0.5;
    result.y = 1.0 - result.y;
    if result.x > 1.0 {
        result.x = 1.0;
    } else if result.x < 0.0 {
        result.x = 0.0;
    }
    if result.y > 1.0 {
        result.y = 1.0;
    } else if result.y < 0.0 {
        result.y = 0.0;
    }
    if behind_camera {
        if result.x <= 0.0 {
            result.x = 0.0;
        } else if result.x > 0.0 {
            result.x = 1.0;
        }
    }
    *screen_position = result;
    result
}

/// Computes the distance from the camera position to a point and stores
/// it in both elements of the output pair.
pub fn camera_distance_pair(camera_position: Point3, point: &Point3, out: &mut [f32; 2]) {
    let delta = Point3 {
        x: point.x - camera_position.x,
        y: point.y - camera_position.y,
        z: point.z - camera_position.z,
    };
    let length = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
    out[0] = length;
    out[1] = length;
}

/// An effect shader object: two interface identifiers plus a texture
/// array whose size is fixed at construction (5, 2 or 4 entries
/// depending on the shader kind).
#[derive(Clone, Copy, Debug)]
pub struct EffectShaderObject {
    pub primary_interface: u32,
    pub secondary_interface: u32,
    pub texture_array_size: usize,
    /// The byte at offset 4 read by the small accessor.
    pub flag_byte: u8,
}

impl EffectShaderObject {
    pub fn new_five_texture(primary_interface: u32, secondary_interface: u32) -> Self {
        Self { primary_interface, secondary_interface, texture_array_size: 5, flag_byte: 0 }
    }

    pub fn new_two_texture(primary_interface: u32, secondary_interface: u32) -> Self {
        Self { primary_interface, secondary_interface, texture_array_size: 2, flag_byte: 0 }
    }

    pub fn new_four_texture(primary_interface: u32, secondary_interface: u32) -> Self {
        Self { primary_interface, secondary_interface, texture_array_size: 4, flag_byte: 0 }
    }

    pub fn flag_byte(&self) -> u8 {
        self.flag_byte
    }
}

/// A render-state group: the last value written for each state index.
#[derive(Clone, Debug, Default)]
pub struct RenderStateGroup {
    pub states: Vec<(u32, u32, bool)>,
}

impl RenderStateGroup {
    pub fn set_render_state(&mut self, state: u32, value: u32, flag: bool) {
        self.states.push((state, value, flag));
    }
}

/// A shader pass holder whose render-state group is created on demand.
#[derive(Clone, Debug, Default)]
pub struct ShaderPass {
    pub render_state_group: Option<RenderStateGroup>,
}

/// Applies the four fixed render states of the scan pass, creating the
/// pass's render-state group on first use (checked before each write):
/// state 0x34 = 1, state 0x38 = 7, state 0x39 = 0x80, state 0x37 = 1,
/// each with the flag set.
pub fn apply_scan_render_states(pass: &mut ShaderPass, current_group: &dyn Fn() -> RenderStateGroup) {
    if pass.render_state_group.is_none() {
        pass.render_state_group = Some(current_group());
    }
    pass.render_state_group.as_mut().unwrap().set_render_state(0x34, 1, true);
    if pass.render_state_group.is_none() {
        pass.render_state_group = Some(current_group());
    }
    pass.render_state_group.as_mut().unwrap().set_render_state(0x38, 7, true);
    if pass.render_state_group.is_none() {
        pass.render_state_group = Some(current_group());
    }
    pass.render_state_group.as_mut().unwrap().set_render_state(0x39, 0x80, true);
    if pass.render_state_group.is_none() {
        pass.render_state_group = Some(current_group());
    }
    pass.render_state_group.as_mut().unwrap().set_render_state(0x37, 1, true);
}

/// A host object whose slot table (slots at byte offsets 0x88..0x1d0,
/// step 4) holds effect sub-objects that are shut down by walking the
/// table and invoking each present entry's shutdown callback (the entry
/// is addressed 0x6c bytes before its slot pointer).
#[derive(Clone, Debug, Default)]
pub struct EffectHost {
    /// One flag per table slot: whether shutdown was invoked for it.
    pub shutdown_invoked: Vec<bool>,
}

impl EffectHost {
    /// Walks the raw slot table; `slots` maps byte offset -> present.
    pub fn shutdown_table_entries(&mut self, slots: &[bool]) {
        self.shutdown_invoked = vec![false; slots.len()];
        let mut offset = 0x88usize;
        let mut index = 0usize;
        while offset < 0x1d0 {
            if index < slots.len() && slots[index] {
                self.shutdown_invoked[index] = true;
            }
            offset += 4;
            index += 1;
        }
    }
}

/// Menu-background rectangle (u/v bounds).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenRect {
    pub minimum_u: f32,
    pub maximum_u: f32,
    pub minimum_v: f32,
    pub maximum_v: f32,
}

/// A partial-screen geometry request: the rectangle dimensions derived
/// from a width/height pair (width doubled, height doubled and negated)
/// plus the texture coordinates, and the fixed geometry name. Creating
/// the geometry object itself is the modernization layer.
#[derive(Clone, Debug, PartialEq)]
pub struct PartialScreenGeometry {
    pub rectangle_width: f32,
    pub rectangle_height: f32,
    pub texture_width: f32,
    pub texture_height: f32,
    pub name: String,
}

pub fn build_partial_screen_geometry(width: f32, height: f32) -> PartialScreenGeometry {
    PartialScreenGeometry {
        rectangle_width: width * 2.0,
        rectangle_height: height * -2.0,
        texture_width: width,
        texture_height: height,
        name: "Interface Effect Partial Screen Trishape".to_string(),
    }
}

/// The image-space manager's game-visible state.
#[derive(Clone, Debug)]
pub struct ImageSpaceManager {
    pub blended_parameter_data: ModifierParameterData,
    pub current_parameter_source: Option<ModifierParameterData>,
    pub previous_parameter_source: Option<ModifierParameterData>,
    pub modifier_parameter_data: [ModifierParameterData; 2],
    pub effects: Vec<Option<EffectSlotState>>,
    pub end_of_frame_effects_enabled: bool,
    pub has_end_of_frame_effects: bool,
    pub end_of_frame_effect_count: i32,
    pub end_of_frame_effect: i32,
    pub partial_render_color: RgbaColor,
    pub partial_render_blend: f32,
    pub modifier_color: RgbaColor,
    pub accumulated_color: RgbaColor,
    pub weather_fade_color: RgbaColor,
    pub fade_color_alpha: f32,
    pub double_vision_strength: f32,
    pub weather_blur_radius: f32,
    pub weather_double_vision_strength: f32,
    pub additional_value: f32,
    pub radial_blur_strength: f32,
    pub radial_blur_ramp_up: f32,
    pub radial_blur_start: f32,
    pub radial_blur_ramp_down: f32,
    pub radial_blur_down_start: f32,
    pub weather_radial_blur_strength: f32,
    pub weather_radial_blur_ramp_up: f32,
    pub weather_radial_blur_start: f32,
    pub weather_radial_blur_ramp_down: f32,
    pub weather_radial_blur_down_start: f32,
    pub radial_blur_center: Point2,
    pub weather_radial_blur_center: Point2,
    pub depth_of_field_strength: f32,
    pub depth_of_field_mask_constant: f32,
    pub depth_of_field_distance: f32,
    pub depth_of_field_range: f32,
    pub depth_of_field_effect_strength: f32,
    pub depth_of_field_effect_distance: f32,
    pub depth_of_field_effect_range: f32,
    pub depth_of_field_mask_value: f32,
    pub depth_of_field_mode: u32,
    pub depth_of_field_target_mode: u32,
    pub depth_of_field_uses_object: bool,
    pub menu_background_blend_enabled: bool,
    pub blur_radius: f32,
    pub radial_blur_transition: f32,
    pub radial_blur_start_value: f32,
    pub radial_blur_distance: f32,
    pub radial_blur_range: f32,
    pub radial_blur_origin: Point2,
    pub radial_blur_mode: i32,
    pub menu_background_blend_value: f32,
    pub menu_background_blend_target: f32,
    pub menu_background_tint: RgbaColor,
    pub menu_background_rect: ScreenRect,
    pub current_rendered_texture: Option<u64>,
    pub menu_background_texture: Option<u64>,
    pub radial_blur_effect: RadialBlurEffectParams,
    pub depth_of_field_effect: DepthOfFieldEffectParams,
    pub depth_radial_blur_effect: DepthRadialBlurEffectParams,
    pub motion_blur_effect: StrengthEffectParams,
    /// The distance-effect request sink (priority request).
    pub distance_request: PriorityRequest,
}

impl Default for ImageSpaceManager {
    fn default() -> Self {
        Self {
            blended_parameter_data: ModifierParameterData::default(),
            current_parameter_source: None,
            previous_parameter_source: None,
            modifier_parameter_data: [ModifierParameterData::default(); 2],
            effects: vec![None; effect_slot::COUNT],
            end_of_frame_effects_enabled: false,
            has_end_of_frame_effects: false,
            end_of_frame_effect_count: 0,
            end_of_frame_effect: effect_slot::NONE,
            partial_render_color: RgbaColor::ZERO,
            partial_render_blend: 0.0,
            modifier_color: RgbaColor::ZERO,
            accumulated_color: RgbaColor::ZERO,
            weather_fade_color: RgbaColor::ZERO,
            fade_color_alpha: 0.0,
            double_vision_strength: 0.0,
            weather_blur_radius: 0.0,
            weather_double_vision_strength: 0.0,
            additional_value: 0.0,
            radial_blur_strength: 0.0,
            radial_blur_ramp_up: 0.0,
            radial_blur_start: 0.0,
            radial_blur_ramp_down: 0.0,
            radial_blur_down_start: 0.0,
            weather_radial_blur_strength: 0.0,
            weather_radial_blur_ramp_up: 0.0,
            weather_radial_blur_start: 0.0,
            weather_radial_blur_ramp_down: 0.0,
            weather_radial_blur_down_start: 0.0,
            radial_blur_center: Point2::default(),
            weather_radial_blur_center: Point2::default(),
            depth_of_field_strength: 0.0,
            depth_of_field_mask_constant: 0.0,
            depth_of_field_distance: 0.0,
            depth_of_field_range: 0.0,
            depth_of_field_effect_strength: 0.0,
            depth_of_field_effect_distance: 0.0,
            depth_of_field_effect_range: 0.0,
            depth_of_field_mask_value: 0.0,
            depth_of_field_mode: DEPTH_OF_FIELD_MODE_NONE,
            depth_of_field_target_mode: DEPTH_OF_FIELD_MODE_NONE,
            depth_of_field_uses_object: false,
            menu_background_blend_enabled: false,
            blur_radius: 0.0,
            radial_blur_transition: 0.0,
            radial_blur_start_value: 0.0,
            radial_blur_distance: 0.0,
            radial_blur_range: 0.0,
            radial_blur_origin: Point2::default(),
            radial_blur_mode: 0,
            menu_background_blend_value: 0.0,
            menu_background_blend_target: 0.0,
            menu_background_tint: RgbaColor::ZERO,
            menu_background_rect: ScreenRect::default(),
            current_rendered_texture: None,
            menu_background_texture: None,
            radial_blur_effect: RadialBlurEffectParams::default(),
            depth_of_field_effect: DepthOfFieldEffectParams::default(),
            depth_radial_blur_effect: DepthRadialBlurEffectParams::default(),
            motion_blur_effect: StrengthEffectParams::default(),
            distance_request: PriorityRequest::default(),
        }
    }
}

impl ImageSpaceManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Copies the base parameter block into the blended block: the
    /// previous (second) source wins when present, else the current
    /// (first) source, else the compiled-in defaults; both published
    /// double-vision globals are zeroed on every call.
    pub fn load_base_parameter_block(&mut self, globals: &mut ImageSpaceGlobals) {
        if let Some(source) = self.previous_parameter_source {
            self.blended_parameter_data = source;
            globals.weather_double_vision_strength = 0.0;
            globals.double_vision_strength = 0.0;
            return;
        }
        if let Some(source) = self.current_parameter_source {
            self.blended_parameter_data = source;
            globals.weather_double_vision_strength = 0.0;
            globals.double_vision_strength = 0.0;
            return;
        }
        self.blended_parameter_data = ModifierParameterData::compiled_in_defaults();
        globals.weather_double_vision_strength = 0.0;
        globals.double_vision_strength = 0.0;
    }

    /// Resets the two modifier blocks to the identity/zero pair used by
    /// modifier accumulation: block 0 gets multiplier 1.0 and block 1
    /// gets additive 0.0 for the first set (15 words), the second set
    /// (3 words) and the colour set (12 words); the third and fourth
    /// sets and the shader-constant word are left untouched.
    pub fn reset_modifier_pair(&mut self) {
        for i in 0..15 {
            self.modifier_parameter_data[0].first[i] = 1.0;
            self.modifier_parameter_data[1].first[i] = 0.0;
        }
        self.modifier_parameter_data[0].second = [1.0; 3];
        self.modifier_parameter_data[1].second = [0.0; 3];
        self.modifier_parameter_data[0].color_and_alpha = [1.0; 12];
        self.modifier_parameter_data[1].color_and_alpha = [0.0; 12];
    }

    /// Begins a modifier accumulation pass: seeds the tint accumulator
    /// from the blended block's colour set (alpha = colour[7], rgb =
    /// colour[4..6] premultiplied by that alpha), then zeroes every
    /// other accumulator and both modifier blocks.
    pub fn begin_param_modifiers(&mut self) {
        let alpha = self.blended_parameter_data.color_and_alpha[7];
        self.partial_render_blend = alpha;
        self.modifier_color.r = self.blended_parameter_data.color_and_alpha[4] * alpha;
        self.modifier_color.g = self.blended_parameter_data.color_and_alpha[5] * alpha;
        self.modifier_color.b = self.blended_parameter_data.color_and_alpha[6] * alpha;
        self.modifier_color.a = self.blended_parameter_data.color_and_alpha[7];
        self.partial_render_color = RgbaColor::ZERO;
        self.fade_color_alpha = 0.0;
        self.accumulated_color = RgbaColor::ZERO;
        self.weather_fade_color = RgbaColor::ZERO;
        self.double_vision_strength = 0.0;
        self.weather_double_vision_strength = 0.0;
        self.radial_blur_strength = 0.0;
        self.radial_blur_ramp_up = 0.0;
        self.radial_blur_start = 0.0;
        self.radial_blur_ramp_down = 0.0;
        self.radial_blur_down_start = 0.0;
        self.radial_blur_center = Point2::default();
        self.depth_of_field_strength = 0.0;
        self.depth_of_field_mask_constant = 0.0;
        self.depth_of_field_distance = 0.0;
        self.depth_of_field_range = 0.0;
        self.depth_of_field_mode = DEPTH_OF_FIELD_MODE_NONE;
        self.depth_of_field_uses_object = false;
        self.blur_radius = 0.0;
        self.menu_background_blend_value = 0.0;
        self.weather_blur_radius = 0.0;
        self.additional_value = 0.0;
        self.weather_radial_blur_strength = 0.0;
        self.weather_radial_blur_ramp_up = 0.0;
        self.weather_radial_blur_start = 0.0;
        self.weather_radial_blur_ramp_down = 0.0;
        self.weather_radial_blur_down_start = 0.0;
        self.weather_radial_blur_center = Point2::default();
        self.depth_of_field_effect_strength = 0.0;
        self.depth_of_field_effect_distance = 0.0;
        self.depth_of_field_effect_range = 0.0;
        self.depth_of_field_mask_value = 0.0;
        self.depth_of_field_target_mode = DEPTH_OF_FIELD_MODE_NONE;
        self.menu_background_blend_enabled = false;
        self.menu_background_blend_target = 0.0;
        self.modifier_parameter_data = [ModifierParameterData::default(); 2];
    }

    /// Applies a tint modifier: tracks the maximum alpha, premultiplies
    /// the colour by its alpha in place, and adds it into the tint
    /// accumulator.
    pub fn apply_tint_color_param_modifier(&mut self, color: &mut RgbaColor) {
        if color.a > self.partial_render_blend {
            self.partial_render_blend = color.a;
        }
        let r = color.r * color.a;
        color.r = r;
        color.g = color.g * color.a;
        color.b = color.b * color.a;
        self.modifier_color.r += r;
        self.modifier_color.g += color.g;
        self.modifier_color.b += color.b;
        self.modifier_color.a += color.a;
    }

    /// Weather tint variant: adds the colour component-wise into the
    /// weather tint accumulator (no premultiplication).
    pub fn apply_tint_color_param_modifier_weather(&mut self, color: &RgbaColor) {
        self.partial_render_color.r += color.r;
        self.partial_render_color.g += color.g;
        self.partial_render_color.b += color.b;
        self.partial_render_color.a += color.a;
    }

    /// Applies a fade modifier: tracks the maximum alpha, premultiplies
    /// the colour by its alpha in place, and adds it into the fade
    /// accumulator.
    pub fn apply_fade_color_param_modifier(&mut self, color: &mut RgbaColor) {
        if color.a > self.fade_color_alpha {
            self.fade_color_alpha = color.a;
        }
        let r = color.r * color.a;
        color.r = r;
        color.g = color.g * color.a;
        color.b = color.b * color.a;
        self.accumulated_color.r += r;
        self.accumulated_color.g += color.g;
        self.accumulated_color.b += color.b;
        self.accumulated_color.a += color.a;
    }

    /// Weather fade variant: adds the colour component-wise into the
    /// weather fade accumulator.
    pub fn apply_fade_color_param_modifier_weather(&mut self, color: &RgbaColor) {
        self.weather_fade_color.r += color.r;
        self.weather_fade_color.g += color.g;
        self.weather_fade_color.b += color.b;
        self.weather_fade_color.a += color.a;
    }

    /// Raises the highest blur radius (stored in the double-vision
    /// strength field) to the given value when it is larger.
    pub fn raise_highest_blur_radius(&mut self, blur_radius: f32) {
        if blur_radius > self.double_vision_strength {
            self.double_vision_strength = blur_radius;
        }
    }

    /// Adds a weather blur radius into the weather blur accumulator.
    pub fn add_weather_blur_radius(&mut self, blur_radius: f32) {
        self.weather_blur_radius += blur_radius;
    }

    /// Raises the menu-background blend value to the given blur radius
    /// when it is larger.
    pub fn raise_blur_radius(&mut self, blur_radius: f32) {
        if blur_radius > self.menu_background_blend_value {
            self.menu_background_blend_value = blur_radius;
        }
    }

    /// Adds a blur radius into the menu-background blend target.
    pub fn add_blur_radius(&mut self, blur_radius: f32) {
        self.menu_background_blend_target += blur_radius;
    }

    /// Raises the weather double-vision strength to the given value
    /// when it is larger.
    pub fn raise_weather_double_vision(&mut self, double_vision: f32) {
        if double_vision > self.weather_double_vision_strength {
            self.weather_double_vision_strength = double_vision;
        }
    }

    /// Adds a double-vision amount into the additional value field.
    pub fn add_double_vision(&mut self, double_vision: f32) {
        self.additional_value += double_vision;
    }

    /// Sets the radial-blur parameters only when the strength exceeds
    /// the stored strength; then all six values are stored together.
    pub fn set_radial_blur_parameters(
        &mut self,
        strength: f32,
        ramp_up: f32,
        start: f32,
        ramp_down: f32,
        down_start: f32,
        center: Point2,
    ) {
        if strength > self.radial_blur_strength {
            self.radial_blur_strength = strength;
            self.radial_blur_ramp_up = ramp_up;
            self.radial_blur_start = start;
            self.radial_blur_ramp_down = ramp_down;
            self.radial_blur_down_start = down_start;
            self.radial_blur_center = center;
        }
    }

    /// Weather radial-blur variant: adds every value into the weather
    /// accumulators, including the centre.
    pub fn apply_radial_blur_param_modifier_weather(
        &mut self,
        strength: f32,
        ramp_up: f32,
        start: f32,
        ramp_down: f32,
        down_start: f32,
        center: Point2,
    ) {
        self.weather_radial_blur_strength += strength;
        self.weather_radial_blur_ramp_up += ramp_up;
        self.weather_radial_blur_start += start;
        self.weather_radial_blur_ramp_down += ramp_down;
        self.weather_radial_blur_down_start += down_start;
        self.weather_radial_blur_center.x += center.x;
        self.weather_radial_blur_center.y += center.y;
    }

    /// Sets the depth-of-field parameters only when the strength
    /// exceeds the stored strength. Modes above 2 select the object
    /// variant and are reduced by 3; the mask-constant, distance and
    /// range arguments are stored crossed: mask constant receives the
    /// distance argument, distance receives the range argument, and
    /// range receives the mask-constant argument.
    pub fn set_depth_of_field_parameters(
        &mut self,
        strength: f32,
        mode: u32,
        mask_const: f32,
        distance: f32,
        range: f32,
    ) {
        if strength > self.depth_of_field_strength {
            self.depth_of_field_strength = strength;
            self.depth_of_field_uses_object = false;
            let mut mode = mode;
            if mode > 2 {
                self.depth_of_field_uses_object = true;
                mode -= 3;
            }
            self.depth_of_field_mode = mode;
            self.depth_of_field_mask_constant = distance;
            self.depth_of_field_distance = range;
            self.depth_of_field_range = mask_const;
        }
    }

    /// Weather depth-of-field variant: disables the menu-background
    /// blend, adds strength/distance/range/mask into the effect
    /// accumulators, and stores the target mode unreduced.
    pub fn apply_depth_of_field_param_modifier_weather(
        &mut self,
        strength: f32,
        mode: u32,
        mask_const: f32,
        distance: f32,
        range: f32,
    ) {
        self.menu_background_blend_enabled = false;
        self.depth_of_field_effect_strength += strength;
        self.depth_of_field_target_mode = mode;
        self.depth_of_field_effect_distance += distance;
        self.depth_of_field_effect_range += range;
        self.depth_of_field_mask_value += mask_const;
    }

    /// Applies one parameter operation to a single word of the blended
    /// parameter block, selected by mode: the block sits at offset
    /// 0x14 in the manager, and the mode selects a set by its start
    /// offset — mode 0 selects the second set (manager offset 0x50),
    /// mode 1 the first set (offset 0x14), mode 3 the colour set
    /// (offset 0x78). Other modes select nothing (the original code
    /// leaves the pointer null). The original wraps the computation in
    /// a saved/restored allocation-context value set to 0x27; that
    /// context is substrate and is not modelled here. The two
    /// operations fold in order: first multiply by values[0], then add
    /// values[1]; the result is blended toward the folded value by the
    /// weight: word = word - (word - folded) * weight.
    pub fn apply_parameter_operation(
        block: &mut ModifierParameterData,
        mode: i32,
        index: usize,
        values: &[f32; 2],
        weight: f32,
    ) {
        let word_index = match mode {
            0 => 15 + index,
            1 => index,
            3 => 25 + index,
            _ => return,
        };
        let mut value = block.word(word_index);
        let mut folded = 0.0f32;
        let mut t = folded;
        for i in 0..2 {
            let a = values[i];
            t = folded;
            match i {
                0 => t = a * value,
                1 => t = a + value,
                _ => {}
            }
            value = t;
        }
        let _ = folded;
        let current = block.word(word_index);
        block.set_word(word_index, current - (current - t) * weight);
    }

    /// Folds the weather modifier blocks into the blended block and
    /// raises the weather-side maxima: for each word of the first (15),
    /// second (3) and colour (12) sets, the blended word is folded
    /// through the two modifier blocks (multiply by block 0's word,
    /// then add block 1's word) and written back. Then the weather tint
    /// and fade alphas are published, and the weather blur / double
    /// vision / radial-blur / depth-of-field / motion-blur values raise
    /// their main counterparts when larger.
    pub fn blend_weather_into_parameters(&mut self) {
        for i in 0..15 {
            let values = [
                self.modifier_parameter_data[0].first[i],
                self.modifier_parameter_data[1].first[i],
            ];
            let mut val = self.blended_parameter_data.first[i];
            for j in 0..2 {
                let elem = values[j];
                let mut result = 0.0f32;
                match j {
                    0 => result = elem * val,
                    1 => result = elem + val,
                    _ => {}
                }
                val = result;
            }
            let diff = self.blended_parameter_data.first[i] - val;
            self.blended_parameter_data.first[i] -= diff;
        }
        for i in 0..3 {
            let values = [
                self.modifier_parameter_data[0].second[i],
                self.modifier_parameter_data[1].second[i],
            ];
            let mut val = self.blended_parameter_data.second[i];
            for j in 0..2 {
                let elem = values[j];
                let mut result = 0.0f32;
                match j {
                    0 => result = elem * val,
                    1 => result = elem + val,
                    _ => {}
                }
                val = result;
            }
            let diff = self.blended_parameter_data.second[i] - val;
            self.blended_parameter_data.second[i] -= diff;
        }
        for i in 0..12 {
            let values = [
                self.modifier_parameter_data[0].color_and_alpha[i],
                self.modifier_parameter_data[1].color_and_alpha[i],
            ];
            let mut val = self.blended_parameter_data.color_and_alpha[i];
            for j in 0..2 {
                let elem = values[j];
                let mut result = 0.0f32;
                match j {
                    0 => result = elem * val,
                    1 => result = elem + val,
                    _ => {}
                }
                val = result;
            }
            let diff = self.blended_parameter_data.color_and_alpha[i] - val;
            self.blended_parameter_data.color_and_alpha[i] -= diff;
        }

        self.partial_render_blend = self.partial_render_color.a;
        self.fade_color_alpha = self.weather_fade_color.a;

        let blur_strength = self.weather_blur_radius;
        if blur_strength > self.double_vision_strength {
            self.double_vision_strength = blur_strength;
        }
        let weather_double = self.additional_value;
        if weather_double > self.weather_double_vision_strength {
            self.weather_double_vision_strength = weather_double;
        }
        let weather_radial_strength = self.weather_radial_blur_strength;
        if weather_radial_strength > self.radial_blur_strength {
            self.radial_blur_strength = weather_radial_strength;
            self.radial_blur_ramp_up = self.weather_radial_blur_ramp_up;
            self.radial_blur_start = self.weather_radial_blur_start;
            self.radial_blur_ramp_down = self.weather_radial_blur_ramp_down;
            self.radial_blur_down_start = self.weather_radial_blur_down_start;
            self.radial_blur_center = self.weather_radial_blur_center;
        }
        let dof_strength = self.depth_of_field_effect_strength;
        let dof_distance = self.depth_of_field_effect_distance;
        let dof_range = self.depth_of_field_effect_range;
        let mut dof_mode = self.depth_of_field_target_mode;
        if dof_strength > self.depth_of_field_strength {
            self.depth_of_field_strength = dof_strength;
            self.depth_of_field_uses_object = false;
            if dof_mode > 2 {
                self.depth_of_field_uses_object = true;
                dof_mode -= 3;
            }
            self.depth_of_field_mode = dof_mode;
            self.depth_of_field_mask_constant = dof_distance;
            self.depth_of_field_distance = dof_range;
            self.depth_of_field_range = 0.0;
        }
        let motion_strength = self.menu_background_blend_target;
        if motion_strength > self.menu_background_blend_value {
            self.menu_background_blend_value = motion_strength;
        }
    }

    /// Blends two effect data sets by `blend` and pushes the results
    /// into the manager, in the original order. A missing data set is
    /// replaced by the shared default data set. The scale is the
    /// interpolation of the two scale endpoints by `blend`. First the
    /// 21 parameter bands: each band's two values are interpolated and
    /// folded into the blended parameter block through the parameter
    /// operation with the scale as its weight — bands 0..=13 go to the
    /// first set, bands 14..=16 to the second set, bands 17..=20 to
    /// the colour set. Then the tint colour and the fade colour are
    /// interpolated, their alphas multiplied by the scale and clamped
    /// to [0, 1], and passed to the tint and fade modifiers. The
    /// interpolated blur radius is multiplied by the scale, clamped
    /// to [0, 7] and raised into the highest blur radius; the
    /// interpolated weather double-vision value is multiplied by the
    /// scale and raised. The radial-blur centre starts at (0.5, 0.5)
    /// per side: when a data set takes its centre from its source and
    /// the source is present, the source is prepared and provides the
    /// centre (for the second data set the original prepares the
    /// FIRST source again, reproduced as written); when the flag is
    /// clear the data set's stored centre is used. The interpolated
    /// centre goes to the radial-blur setter with the interpolated
    /// strength multiplied by the scale and the other four values
    /// unscaled. The depth-of-field point starts at (0, 0) per side
    /// with the same source pattern (here the second branch prepares
    /// the second source), else it is the data set's origin point; the
    /// interpolated point goes to the depth-of-field setter as the
    /// distance and range arguments with the interpolated strength
    /// multiplied by the scale, a zero mask constant, and the mode
    /// taken from the first data set's object flag when `blend` is
    /// below 0.5, else the second's. Finally the interpolated
    /// menu blur radius is raised unscaled.
    pub fn blend_effect_data(
        &mut self,
        blend: f32,
        data_a: Option<&ImageSpaceBlendData>,
        data_b: Option<&ImageSpaceBlendData>,
        scale_a: f32,
        scale_b: f32,
        mut source_a: Option<&mut ImageSpaceEffectSource>,
        mut source_b: Option<&mut ImageSpaceEffectSource>,
    ) {
        let default_data = ImageSpaceBlendData::default();
        let data_a = data_a.unwrap_or(&default_data);
        let data_b = data_b.unwrap_or(&default_data);
        let scale = scale_a + (scale_b - scale_a) * blend;
        let lerp = |a: f32, b: f32| a + (b - a) * blend;

        for band in 0..21 {
            let mut values = [0.0f32; 2];
            for (j, value) in values.iter_mut().enumerate() {
                *value = lerp(data_a.band_values[band][j], data_b.band_values[band][j]);
            }
            if band <= 13 {
                Self::apply_parameter_operation(
                    &mut self.blended_parameter_data,
                    1,
                    band,
                    &values,
                    scale,
                );
            }
            if (14..=16).contains(&band) {
                Self::apply_parameter_operation(
                    &mut self.blended_parameter_data,
                    0,
                    band - 14,
                    &values,
                    scale,
                );
            }
            if band >= 17 {
                Self::apply_parameter_operation(
                    &mut self.blended_parameter_data,
                    3,
                    band - 17,
                    &values,
                    scale,
                );
            }
        }

        let blend_color = |a: RgbaColor, b: RgbaColor| -> RgbaColor {
            let mut color = RgbaColor {
                r: lerp(a.r, b.r),
                g: lerp(a.g, b.g),
                b: lerp(a.b, b.b),
                a: lerp(a.a, b.a),
            };
            color.a *= scale;
            if color.a > 1.0 {
                color.a = 1.0;
            } else if color.a < 0.0 {
                color.a = 0.0;
            }
            color
        };
        let mut tint = blend_color(data_a.tint_color, data_b.tint_color);
        self.apply_tint_color_param_modifier(&mut tint);
        let mut fade = blend_color(data_a.fade_color, data_b.fade_color);
        self.apply_fade_color_param_modifier(&mut fade);

        let radial_strength = lerp(data_a.radial_blur_strength, data_b.radial_blur_strength);
        let radial_ramp_up = lerp(data_a.radial_blur_ramp_up, data_b.radial_blur_ramp_up);
        let radial_start = lerp(data_a.radial_blur_start, data_b.radial_blur_start);
        let radial_ramp_down = lerp(data_a.radial_blur_ramp_down, data_b.radial_blur_ramp_down);
        let radial_down_start = lerp(data_a.radial_blur_down_start, data_b.radial_blur_down_start);
        let depth_strength = lerp(
            data_a.depth_of_field_strength,
            data_b.depth_of_field_strength,
        );

        let mut blur_radius = lerp(data_a.blur_radius, data_b.blur_radius);
        blur_radius *= scale;
        if blur_radius > 7.0 {
            blur_radius = 7.0;
        } else if blur_radius < 0.0 {
            blur_radius = 0.0;
        }
        self.raise_highest_blur_radius(blur_radius);
        self.raise_weather_double_vision(
            lerp(data_a.weather_double_vision, data_b.weather_double_vision) * scale,
        );

        let mut center_a = Point2 { x: 0.5, y: 0.5 };
        let mut center_b = Point2 { x: 0.5, y: 0.5 };
        if data_a.use_source_radial_blur_center {
            if let Some(source) = source_a.as_deref_mut() {
                source.prepare();
                center_a = source.radial_blur_center;
            }
        }
        if data_b.use_source_radial_blur_center {
            if let Some(source) = source_b.as_deref_mut() {
                if let Some(first) = source_a.as_deref_mut() {
                    first.prepare();
                }
                center_b = source.radial_blur_center;
            }
        }
        if !data_a.use_source_radial_blur_center {
            center_a = data_a.radial_blur_center;
        }
        if !data_b.use_source_radial_blur_center {
            center_b = data_b.radial_blur_center;
        }
        let center = Point2 {
            x: lerp(center_a.x, center_b.x),
            y: lerp(center_a.y, center_b.y),
        };
        self.set_radial_blur_parameters(
            radial_strength * scale,
            radial_ramp_up,
            radial_start,
            radial_ramp_down,
            radial_down_start,
            center,
        );

        let mut point_a = Point2::default();
        let mut point_b = Point2::default();
        if data_a.use_source_depth_of_field_origin {
            if let Some(source) = source_a.as_deref_mut() {
                source.prepare();
                point_a = source.depth_of_field_origin;
            }
        }
        if data_b.use_source_depth_of_field_origin {
            if let Some(source) = source_b.as_deref_mut() {
                source.prepare();
                point_b = source.depth_of_field_origin;
            }
        }
        if !data_a.use_source_depth_of_field_origin {
            point_a = data_a.depth_of_field_origin;
        }
        if !data_b.use_source_depth_of_field_origin {
            point_b = data_b.depth_of_field_origin;
        }
        let point = Point2 {
            x: lerp(point_a.x, point_b.x),
            y: lerp(point_a.y, point_b.y),
        };
        let uses_object = if blend < 0.5 {
            data_a.depth_of_field_uses_object
        } else {
            data_b.depth_of_field_uses_object
        };
        self.set_depth_of_field_parameters(
            depth_strength * scale,
            uses_object as u32,
            0.0,
            point.x,
            point.y,
        );

        self.raise_blur_radius(lerp(data_a.menu_blur_radius, data_b.menu_blur_radius));
    }

    /// Finalises the accumulated modifiers: normalises the tint and
    /// fade accumulators by their alpha (when positive), restores the
    /// alpha from the tracked maxima, writes both colours into the
    /// blended block's colour set (words 4..7 and 8..11), publishes the
    /// double-vision globals, and pushes the radial-blur,
    /// depth-of-field, depth-radial-blur and motion-blur parameters
    /// into their effect blocks.
    pub fn finalize_param_modifiers(&mut self, globals: &mut ImageSpaceGlobals) {
        if self.modifier_color.a > 0.0 {
            let a = self.modifier_color.a;
            self.modifier_color.r /= a;
            self.modifier_color.g /= a;
            self.modifier_color.b /= a;
            self.modifier_color.a /= a;
        }
        let tint = self.partial_render_blend;
        self.modifier_color.a = tint;
        self.blended_parameter_data.color_and_alpha[4] = self.modifier_color.r;
        self.blended_parameter_data.color_and_alpha[5] = self.modifier_color.g;
        self.blended_parameter_data.color_and_alpha[6] = self.modifier_color.b;
        self.blended_parameter_data.color_and_alpha[7] = tint;

        if self.accumulated_color.a > 0.0 {
            let a = self.accumulated_color.a;
            self.accumulated_color.r /= a;
            self.accumulated_color.g /= a;
            self.accumulated_color.b /= a;
            self.accumulated_color.a /= a;
        }
        let fade = self.fade_color_alpha;
        self.accumulated_color.a = fade;
        self.blended_parameter_data.color_and_alpha[8] = self.accumulated_color.r;
        self.blended_parameter_data.color_and_alpha[9] = self.accumulated_color.g;
        self.blended_parameter_data.color_and_alpha[10] = self.accumulated_color.b;
        self.blended_parameter_data.color_and_alpha[11] = fade;

        globals.weather_double_vision_strength = self.weather_double_vision_strength;
        globals.double_vision_strength = self.double_vision_strength;

        self.radial_blur_effect.set_params(
            self.radial_blur_strength,
            self.radial_blur_ramp_up,
            self.radial_blur_start,
            self.radial_blur_ramp_down,
            self.radial_blur_down_start,
            self.radial_blur_center,
        );

        self.depth_of_field_effect.set_strength(self.depth_of_field_strength);
        self.depth_of_field_effect.set_distance(self.depth_of_field_mask_constant);
        self.depth_of_field_effect.set_range(self.depth_of_field_distance);
        self.depth_of_field_effect.mask_constant = self.depth_of_field_range;
        self.depth_of_field_effect.set_mode(self.depth_of_field_mode);
        if self.depth_of_field_uses_object {
            self.depth_of_field_effect.select_object_mode_channels();
        } else {
            self.depth_of_field_effect.select_default_mode_channels();
        }

        self.depth_radial_blur_effect.set_strength(self.blur_radius);
        self.depth_radial_blur_effect.set_distance(self.radial_blur_distance);
        self.depth_radial_blur_effect.set_range(self.radial_blur_range);
        self.depth_radial_blur_effect.apply_mode(self.radial_blur_mode);
        self.depth_radial_blur_effect.set_params(
            self.blur_radius,
            self.radial_blur_transition,
            self.radial_blur_start_value,
        );

        self.motion_blur_effect.set_strength(self.menu_background_blend_value);
    }

    /// Calls setup on every present effect in the top-level range.
    pub fn setup_effects(&mut self) {
        for i in 0..effect_slot::TOP_LEVEL_END {
            if let Some(slot) = &mut self.effects[i] {
                slot.setup_requested = true;
            }
        }
    }

    /// Whether the effect at the given slot is present and active.
    pub fn is_effect_active(&self, index: usize) -> bool {
        match self.effects.get(index) {
            Some(Some(slot)) => slot.active,
            _ => false,
        }
    }

    /// Shuts down and destroys every present effect in the full effect
    /// range, clears all slots, and empties the effect list.
    pub fn shutdown_all_effects(&mut self) {
        for i in 0..effect_slot::COUNT {
            if let Some(slot) = &mut self.effects[i] {
                slot.shutdown_requested = true;
                slot.destroy_requested = true;
                self.effects[i] = None;
            }
        }
        for slot in &mut self.effects {
            *slot = None;
        }
        self.effects.clear();
    }

    /// Prepares the end-of-frame effect summary: resets the last-effect
    /// index and count, then (only when end-of-frame effects exist)
    /// counts the active effects in the end-of-frame range and records
    /// the last active one's index.
    pub fn prepare_end_of_frame_effects(&mut self) {
        self.end_of_frame_effect = effect_slot::NONE;
        self.end_of_frame_effect_count = 0;
        if self.has_end_of_frame_effects {
            for i in 0..effect_slot::END_OF_FRAME_END {
                let slot = match self.effects.get(i) {
                    Some(slot) => slot,
                    None => continue,
                };
                let slot = match slot {
                    Some(slot) => slot,
                    None => continue,
                };
                if !slot.active {
                    continue;
                }
                self.end_of_frame_effect_count += 1;
                self.end_of_frame_effect = i as i32;
            }
        }
    }

    /// One-time initialisation: when not already enabled, marks the
    /// manager enabled, sets up the effects, seeds the menu-background
    /// tint (0, 0, 0, 0.3) and rectangle (u 0..1, v 1..0), and clears
    /// the current rendered texture. Creating the shaders, textures and
    /// the menu-background rendered texture is the modernization layer;
    /// the created texture handle is supplied by the caller.
    pub fn initialize_once(&mut self, menu_background_texture: Option<u64>) {
        if !self.end_of_frame_effects_enabled {
            self.end_of_frame_effects_enabled = true;
            self.setup_effects();
            let mut tint = RgbaColor::ZERO;
            tint.b = 0.0;
            tint.g = tint.b;
            tint.r = tint.g;
            tint.a = 0.3;
            self.menu_background_tint = tint;
            self.menu_background_rect.minimum_u = 0.0;
            self.menu_background_rect.maximum_u = 1.0;
            self.menu_background_rect.minimum_v = 1.0;
            self.menu_background_rect.maximum_v = 0.0;
            self.current_rendered_texture = None;
            self.menu_background_texture = menu_background_texture;
        }
    }

    /// Computes the distance from the camera position to a world
    /// position, projects the position to the screen (the projection
    /// writes the screen position over the position copy and the radius
    /// over the distance slot), and submits a priority request with the
    /// distance as both range bounds, the third parameter as the third
    /// request parameter, the radius plus the fourth parameter as the
    /// fourth, and the projected screen pair (as raw float bits) as the
    /// request pair. `radius_component` is the fourth float read from
    /// the position's memory by the projection.
    pub fn submit_distance_effect_request(
        &mut self,
        camera: &ProjectionCamera,
        camera_position: Point3,
        strength: f32,
        request_type: i32,
        third_param: f32,
        fourth_param: f32,
        position: &Point3,
        radius_component: f32,
    ) {
        let delta = Point3 {
            x: position.x - camera_position.x,
            y: position.y - camera_position.y,
            z: position.z - camera_position.z,
        };
        let distance = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
        let point = Point4 { x: position.x, y: position.y, z: position.z, radius: radius_component };
        let mut screen = Point2::default();
        let mut radius_slot = distance;
        project_point_to_screen(camera, &point, &mut screen, &mut radius_slot);
        let adjusted = radius_slot + fourth_param;
        self.distance_request.set_if_higher_priority(
            strength,
            request_type,
            distance,
            distance,
            third_param,
            adjusted,
            PriorityPair {
                first: screen.x.to_bits() as i32,
                second: screen.y.to_bits() as i32,
            },
        );
    }

    /// Distance effect entry: computes the distance from the reference
    /// position to the target position and forwards it to the
    /// depth-of-field parameter setter as both the distance and range
    /// arguments, with the duration as the mask-constant argument.
    pub fn set_distance_effect(
        &mut self,
        reference_position: Point3,
        strength: f32,
        mode: i32,
        duration: f32,
        position: &Point3,
    ) {
        let sample = *position;
        let delta = Point3 {
            x: sample.x - reference_position.x,
            y: sample.y - reference_position.y,
            z: sample.z - reference_position.z,
        };
        let distance = delta.length();
        self.set_depth_of_field_parameters(strength, mode as u32, duration, distance, distance);
    }
}

/// Projects a point and applies the radial-blur request derived from
/// it: the projected radius replaces the last argument's value, and the
/// radial-blur parameters are set with the start and down-start
/// arguments each raised by that radius, centred on the projected
/// screen position.
pub fn apply_projected_radial_blur(
    manager: &mut ImageSpaceManager,
    camera: &ProjectionCamera,
    point: &Point4,
    strength: f32,
    ramp_up: f32,
    start: f32,
    ramp_down: f32,
    down_start: f32,
) {
    let mut screen = Point2::default();
    let mut radius = 0.0f32;
    project_point_to_screen(camera, point, &mut screen, &mut radius);
    manager.set_radial_blur_parameters(
        strength,
        ramp_up,
        radius + start,
        ramp_down,
        radius + down_start,
        screen,
    );
}

/// The pass-apply export step: pushes the manager's pass values through
/// the (here modelled) pass table and exports four manager floats to
/// the globals. When the flag is false, the first exported value comes
/// from the manager field and the second is forced to 1.0; when true,
/// the second exported value comes from the field and the first keeps
/// its previous value. The remaining exports always follow.
#[derive(Clone, Copy, Debug, Default)]
pub struct PassExportSource {
    /// The field exported to the first or second global by the flag.
    pub shared_field: f32,
    pub value_at_40: f32,
    pub value_at_48: f32,
    pub value_at_44: f32,
    pub value_at_1c: f32,
}

pub fn export_pass_values(source: &PassExportSource, flag: bool, globals: &mut ImageSpaceGlobals) {
    if !flag {
        globals.exported_first = source.shared_field;
        globals.exported_second = 1.0;
    } else {
        globals.exported_second = source.shared_field;
    }
    globals.exported_third = source.value_at_40;
    globals.exported_fourth = source.value_at_48;
    globals.exported_value_a = source.value_at_44;
    globals.exported_value_b = source.value_at_1c;
}

/// One interpolatable image-space effect data set: the values the
/// blend step ([`ImageSpaceManager::blend_effect_data`]) interpolates
/// between two sets and pushes into the manager. Each field stands
/// for the data set's interpolator for that value, evaluated at the
/// blend step's fixed evaluation point — the way interpolators are
/// modelled throughout this module.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageSpaceBlendData {
    /// The 21 parameter bands, two values each.
    pub band_values: [[f32; 2]; 21],
    /// The tint colour.
    pub tint_color: RgbaColor,
    /// The fade colour.
    pub fade_color: RgbaColor,
    /// The fullscreen blur radius value: scaled by the blend scale
    /// and clamped to [0, 7] before it is raised into the manager.
    pub blur_radius: f32,
    /// The weather double-vision strength value: scaled by the blend
    /// scale before it is raised into the manager.
    pub weather_double_vision: f32,
    /// The radial-blur strength value (scaled by the blend scale).
    pub radial_blur_strength: f32,
    /// The radial-blur ramp-up value.
    pub radial_blur_ramp_up: f32,
    /// The radial-blur start value.
    pub radial_blur_start: f32,
    /// The radial-blur ramp-down value.
    pub radial_blur_ramp_down: f32,
    /// The radial-blur down-start value.
    pub radial_blur_down_start: f32,
    /// The radial-blur centre used when the centre does not come from
    /// the data set's source.
    pub radial_blur_center: Point2,
    /// Whether the radial-blur centre comes from the data set's
    /// source.
    pub use_source_radial_blur_center: bool,
    /// The depth-of-field strength value (scaled by the blend scale).
    pub depth_of_field_strength: f32,
    /// The depth-of-field origin point used when the point does not
    /// come from the data set's source.
    pub depth_of_field_origin: Point2,
    /// Whether the depth-of-field origin comes from the data set's
    /// source.
    pub use_source_depth_of_field_origin: bool,
    /// The depth-of-field object-mode flag of this data set.
    pub depth_of_field_uses_object: bool,
    /// The menu-background blur radius value: raised into the manager
    /// unscaled.
    pub menu_blur_radius: f32,
}

impl Default for ImageSpaceBlendData {
    fn default() -> Self {
        Self {
            band_values: [[0.0; 2]; 21],
            tint_color: RgbaColor::ZERO,
            fade_color: RgbaColor::ZERO,
            blur_radius: 0.0,
            weather_double_vision: 0.0,
            radial_blur_strength: 0.0,
            radial_blur_ramp_up: 0.0,
            radial_blur_start: 0.0,
            radial_blur_ramp_down: 0.0,
            radial_blur_down_start: 0.0,
            radial_blur_center: Point2::default(),
            use_source_radial_blur_center: false,
            depth_of_field_strength: 0.0,
            depth_of_field_origin: Point2::default(),
            use_source_depth_of_field_origin: false,
            depth_of_field_uses_object: false,
            menu_blur_radius: 0.0,
        }
    }
}

/// A source an image-space effect data set is attached to. The blend
/// step prepares a source before reading from it, and the source
/// provides the radial-blur centre and the depth-of-field origin
/// point the blend step asks it for. In the original code those
/// queries run against the context the source selects (its own
/// context when it has one, else the shared default context); the
/// queries themselves are modelled here as the points the source
/// provides.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImageSpaceEffectSource {
    /// Set once the source has been prepared.
    pub prepared: bool,
    /// The radial-blur centre (screen UV) this source provides.
    pub radial_blur_center: Point2,
    /// The depth-of-field origin point this source provides.
    pub depth_of_field_origin: Point2,
}

impl ImageSpaceEffectSource {
    /// Prepares the source for its values to be read.
    pub fn prepare(&mut self) {
        self.prepared = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_in_defaults_match() {
        let block = ModifierParameterData::compiled_in_defaults();
        assert_eq!(block.first, [0.5, 7.0, 1.0, 1.0, 1.0, 1.0, 2.25, 0.225, 1.0, 0.0, 0.0, 1.5, 1.5, 1.0, 0.0]);
        assert_eq!(block.second, [0.03, 0.7, 0.2]);
        assert_eq!(block.third, [0.5, 0.5, 0.02]);
        assert_eq!(block.fourth, [0.21, 0.5, 0.78, 2.5]);
        assert_eq!(
            block.color_and_alpha,
            [1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0]
        );
    }

    #[test]
    fn tint_modifier_premultiplies_and_accumulates() {
        let mut manager = ImageSpaceManager::new();
        manager.begin_param_modifiers();
        let mut color = RgbaColor { r: 1.0, g: 0.5, b: 0.25, a: 0.5 };
        manager.apply_tint_color_param_modifier(&mut color);
        assert_eq!(color, RgbaColor { r: 0.5, g: 0.25, b: 0.125, a: 0.5 });
        assert_eq!(manager.modifier_color, RgbaColor { r: 0.5, g: 0.25, b: 0.125, a: 0.5 });
        assert_eq!(manager.partial_render_blend, 0.5);
        // A later smaller alpha does not lower the tracked maximum.
        let mut weak = RgbaColor { r: 1.0, g: 1.0, b: 1.0, a: 0.25 };
        manager.apply_tint_color_param_modifier(&mut weak);
        assert_eq!(manager.partial_render_blend, 0.5);
        assert_eq!(manager.modifier_color.a, 0.75);
    }

    #[test]
    fn blur_radii_max_and_add() {
        let mut manager = ImageSpaceManager::new();
        manager.raise_highest_blur_radius(2.0);
        manager.raise_highest_blur_radius(1.0);
        assert_eq!(manager.double_vision_strength, 2.0);
        manager.add_weather_blur_radius(0.5);
        manager.add_weather_blur_radius(0.25);
        assert_eq!(manager.weather_blur_radius, 0.75);
        manager.raise_blur_radius(3.0);
        manager.raise_blur_radius(1.0);
        assert_eq!(manager.menu_background_blend_value, 3.0);
        manager.add_blur_radius(0.5);
        manager.add_blur_radius(0.5);
        assert_eq!(manager.menu_background_blend_target, 1.0);
    }

    #[test]
    fn radial_blur_only_when_stronger() {
        let mut manager = ImageSpaceManager::new();
        manager.set_radial_blur_parameters(1.0, 2.0, 3.0, 4.0, 5.0, Point2 { x: 0.5, y: 0.5 });
        manager.set_radial_blur_parameters(0.5, 9.0, 9.0, 9.0, 9.0, Point2 { x: 0.0, y: 0.0 });
        assert_eq!(manager.radial_blur_strength, 1.0);
        assert_eq!(manager.radial_blur_ramp_up, 2.0);
        assert_eq!(manager.radial_blur_center, Point2 { x: 0.5, y: 0.5 });
    }

    #[test]
    fn depth_of_field_crossed_storage() {
        let mut manager = ImageSpaceManager::new();
        manager.set_depth_of_field_parameters(1.0, 4, 10.0, 20.0, 30.0);
        assert!(manager.depth_of_field_uses_object);
        assert_eq!(manager.depth_of_field_mode, 1);
        assert_eq!(manager.depth_of_field_mask_constant, 20.0);
        assert_eq!(manager.depth_of_field_distance, 30.0);
        assert_eq!(manager.depth_of_field_range, 10.0);
    }

    #[test]
    fn parameter_operation_folds_and_blends() {
        let mut block = ModifierParameterData::default();
        block.first[2] = 4.0;
        ImageSpaceManager::apply_parameter_operation(&mut block, 1, 2, &[0.5, 1.0], 0.5);
        // folded = 1.0 + 0.5 * 4.0 = 3.0; word = 4.0 - (4.0 - 3.0) * 0.5
        assert_eq!(block.first[2], 3.5);
        block.second[0] = 2.0;
        ImageSpaceManager::apply_parameter_operation(&mut block, 0, 0, &[2.0, 0.0], 1.0);
        assert_eq!(block.second[0], 4.0);
    }

    #[test]
    fn weather_blend_folds_modifier_blocks() {
        let mut manager = ImageSpaceManager::new();
        manager.blended_parameter_data = ModifierParameterData::compiled_in_defaults();
        manager.begin_param_modifiers();
        manager.reset_modifier_pair();
        manager.blend_weather_into_parameters();
        // Identity pair leaves the blended block unchanged.
        assert_eq!(manager.blended_parameter_data.first[0], 0.5);
        assert_eq!(manager.blended_parameter_data.color_and_alpha[1], 0.5);
    }

    #[test]
    fn finalize_normalises_by_alpha() {
        let mut manager = ImageSpaceManager::new();
        manager.begin_param_modifiers();
        let mut color = RgbaColor { r: 1.0, g: 1.0, b: 1.0, a: 0.5 };
        manager.apply_tint_color_param_modifier(&mut color);
        let mut globals = ImageSpaceGlobals::default();
        manager.finalize_param_modifiers(&mut globals);
        assert_eq!(manager.blended_parameter_data.color_and_alpha[4], 1.0);
        assert_eq!(manager.blended_parameter_data.color_and_alpha[7], 0.5);
    }

    #[test]
    fn header_swap_endian() {
        let mut header = SwappableHeader::default();
        header.fields[0] = 0x0102_0304;
        header.last = 0xaabb_ccdd;
        header.swap_endian();
        assert_eq!(header.fields[0], 0x0403_0201);
        assert_eq!(header.last, 0xddcc_bbaa);
    }

    #[test]
    fn bool_array_set_at_counts() {
        let mut array = BoolArray::default();
        array.set_at(0, true);
        array.set_at(1, true);
        array.set_at(2, false);
        array.set_at(3, true);
        assert_eq!(array.set_count, 3);
        array.set_at(0, false);
        assert_eq!(array.set_count, 2);
    }

    #[test]
    fn priority_request_only_higher() {
        let mut request = PriorityRequest::default();
        request.set_if_higher_priority(1.0, 2, 3.0, 4.0, 5.0, 6.0, PriorityPair { first: 7, second: 8 });
        request.set_if_higher_priority(0.5, 9, 9.0, 9.0, 9.0, 9.0, PriorityPair::default());
        assert_eq!(request.priority, 1.0);
        assert_eq!(request.request_type, 2);
        assert_eq!(request.param_a, 3.0);
        assert_eq!(request.param_c, 5.0);
    }

    #[test]
    fn projection_identity_camera() {
        let mut camera = ProjectionCamera::default();
        camera.matrix = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        camera.viewport_left = 0.0;
        camera.viewport_right = 1.0;
        camera.viewport_top = 1.0;
        camera.viewport_bottom = 0.0;
        let point = Point4 { x: 0.0, y: 0.0, z: 0.0, radius: 0.0 };
        let mut screen = Point2::default();
        let mut radius = 0.0;
        project_point_to_screen(&camera, &point, &mut screen, &mut radius);
        assert_eq!(screen, Point2 { x: 0.5, y: 0.5 });
        assert_eq!(radius, 0.0);
    }

    #[test]
    fn blend_effect_data_accumulates_highest_blur() {
        let mut manager = ImageSpaceManager::new();
        manager.begin_param_modifiers();
        let mut a = ImageSpaceBlendData::default();
        a.blur_radius = 2.0;
        let mut b = ImageSpaceBlendData::default();
        b.blur_radius = 6.0;
        manager.blend_effect_data(0.5, Some(&a), Some(&b), 1.0, 1.0, None, None);
        // Interpolated 4.0, scale 1.0, inside [0, 7]: raised.
        assert_eq!(manager.double_vision_strength, 4.0);
        // A later blend with a smaller radius must not lower the
        // accumulated maximum.
        let mut small = ImageSpaceBlendData::default();
        small.blur_radius = 1.0;
        manager.blend_effect_data(0.0, Some(&small), Some(&small), 1.0, 1.0, None, None);
        assert_eq!(manager.double_vision_strength, 4.0);
        // The scaled radius is clamped to 7.
        let mut big = ImageSpaceBlendData::default();
        big.blur_radius = 20.0;
        manager.blend_effect_data(0.0, Some(&big), Some(&big), 1.0, 1.0, None, None);
        assert_eq!(manager.double_vision_strength, 7.0);
    }

    #[test]
    fn blend_effect_data_bands_and_colors() {
        let mut manager = ImageSpaceManager::new();
        manager.begin_param_modifiers();
        manager.blended_parameter_data.first[0] = 2.0;
        let mut a = ImageSpaceBlendData::default();
        a.band_values[0] = [2.0, 1.0];
        a.tint_color = RgbaColor { r: 1.0, g: 0.0, b: 0.0, a: 0.5 };
        let mut b = ImageSpaceBlendData::default();
        b.band_values[0] = [2.0, 1.0];
        b.tint_color = RgbaColor { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
        manager.blend_effect_data(0.5, Some(&a), Some(&b), 1.0, 1.0, None, None);
        // Band 0 folds [2, 1] into word 2.0: folded = 1 + 2 * 2 = 5,
        // word = 2 - (2 - 5) * 1 = 5.
        assert_eq!(manager.blended_parameter_data.first[0], 5.0);
        // Interpolated tint (0.5, 0, 0.5, 0.75), alpha under the clamp;
        // the tint modifier premultiplies and accumulates.
        assert_eq!(manager.partial_render_blend, 0.75);
        assert_eq!(
            manager.modifier_color,
            RgbaColor { r: 0.375, g: 0.0, b: 0.375, a: 0.75 }
        );
    }

    #[test]
    fn blend_effect_data_sources_and_menu_blur() {
        let mut manager = ImageSpaceManager::new();
        manager.begin_param_modifiers();
        let mut a = ImageSpaceBlendData::default();
        a.use_source_radial_blur_center = true;
        a.radial_blur_strength = 1.0;
        a.depth_of_field_strength = 2.0;
        a.use_source_depth_of_field_origin = true;
        a.depth_of_field_uses_object = true;
        a.menu_blur_radius = 3.0;
        let mut source = ImageSpaceEffectSource {
            prepared: false,
            radial_blur_center: Point2 { x: 0.25, y: 0.75 },
            depth_of_field_origin: Point2 { x: 10.0, y: 20.0 },
        };
        manager.blend_effect_data(
            0.25,
            Some(&a),
            None,
            1.0,
            1.0,
            Some(&mut source),
            None,
        );
        assert!(source.prepared);
        // Blend 0.25 of the way from A's centre to the default data
        // set's stored centre (0, 0).
        assert_eq!(manager.radial_blur_center, Point2 { x: 0.1875, y: 0.5625 });
        // Blend below 0.5 takes the first data set's object flag as
        // the mode (1); the origin defaults to A's stored point
        // interpolated toward (0, 0), stored crossed by the setter.
        assert_eq!(manager.depth_of_field_mode, 1);
        assert_eq!(manager.depth_of_field_mask_constant, 7.5);
        assert_eq!(manager.depth_of_field_distance, 15.0);
        assert_eq!(manager.depth_of_field_range, 0.0);
        // The menu blur radius is raised unscaled: the interpolated
        // value 3.0 toward the default set's 0.0 at blend 0.25.
        assert_eq!(manager.menu_background_blend_value, 2.25);
    }

    #[test]
    fn blend_effect_data_missing_sets_use_default() {
        let mut manager = ImageSpaceManager::new();
        manager.begin_param_modifiers();
        manager.blend_effect_data(0.5, None, None, 1.0, 1.0, None, None);
        assert_eq!(manager.double_vision_strength, 0.0);
        assert_eq!(manager.menu_background_blend_value, 0.0);
    }
}
