//! # Runtime geometry data
//!
//! Runtime vertex-data container: vertex / normal / color / texture
//! coordinate arrays, bounding sphere, data flags (normal-binormal-tangent
//! method in the high nibble, texture-set count in bit 0), dirty and
//! consistency flags, optional packed additional geometry data, and the
//! stream save / link / register operations over those arrays.
//!
//! The additional-geometry-data object owns indexed per-stream values and
//! answers slot-occupancy queries; a stream-binding view resolves the
//! (pointer, count, stride) triples the renderer asks for.

use crate::NiBound;
use glam::Vec3;
use std::sync::atomic::{AtomicU16, Ordering};

/// Normal-binormal-tangent method mask inside the data flags.
pub const NBT_METHOD_MASK: u16 = 0xf000;
/// Method value: no binormal/tangent generation.
pub const NBT_METHOD_NONE: u16 = 0;
/// Texture-set count mask inside the data flags.
pub const TEXTURE_SET_MASK: u16 = 1;
/// Consistency mask inside the dirty flags.
pub const CONSISTENCY_MASK: u16 = 28672;
/// Consistency value: mutable data.
pub const CONSISTENCY_MUTABLE: u16 = 0;
/// Consistency value: static data.
pub const CONSISTENCY_STATIC: u16 = 16384;
/// Consistency value: volatile data.
pub const CONSISTENCY_VOLATILE: u16 = 32768;

/// Global counter handing out the per-object id stored in the geometry
/// flags slot of every value-constructed geometry data object.
static NEXT_GEOMETRY_DATA_ID: AtomicU16 = AtomicU16::new(0);

/// In-memory stand-in for the binary stream object the streaming
/// operations run against: it records written bytes in order, carries the
/// file version and object group, the base-class register result, the
/// object produced by the link phase, and whether extra data was attached.
#[derive(Default)]
pub struct NiBinaryStream {
    /// Bytes written so far, in write order.
    pub written: Vec<u8>,
    /// Read cursor over `written` (unused by the save path).
    pub position: usize,
    /// NIF file version reported to version-gated operations.
    pub nif_version: u32,
    /// Object group id written at the head of a saved object.
    pub object_group: u32,
    /// Result the base-class register call reports.
    pub base_register_result: bool,
    /// Additional geometry data produced by the link phase, if any.
    pub loaded_additional: Option<Box<AdditionalGeometryData>>,
    /// Link-id count most recently set by a load operation.
    pub link_id_count: u32,
    /// Set once additional geometry data was attached as extra data.
    pub extra_data_attached: bool,
}

impl NiBinaryStream {
    /// Creates an empty stream for the given file version.
    pub fn new(nif_version: u32) -> Self {
        NiBinaryStream {
            nif_version,
            base_register_result: true,
            ..Default::default()
        }
    }

    /// The stream's file version.
    pub fn file_version(&self) -> u32 {
        self.nif_version
    }

    /// Takes the object produced by the link phase, if any.
    pub fn take_loaded_additional(&mut self) -> Option<Box<AdditionalGeometryData>> {
        self.loaded_additional.take()
    }

    /// Serializes one unsigned byte.
    pub fn serialize_u8(&mut self, value: u8) {
        self.written.push(value);
    }

    /// Serializes one boolean as a single byte.
    pub fn serialize_bool(&mut self, value: bool) {
        self.written.push(value as u8);
    }

    /// Serializes one unsigned short, little-endian.
    pub fn serialize_u16(&mut self, value: u16) {
        self.written.extend_from_slice(&value.to_le_bytes());
    }

    /// Serializes one unsigned int, little-endian.
    pub fn serialize_u32(&mut self, value: u32) {
        self.written.extend_from_slice(&value.to_le_bytes());
    }

    /// Serializes a run of floats, little-endian.
    pub fn serialize_f32_array(&mut self, values: &[f32]) {
        for value in values {
            self.written.extend_from_slice(&value.to_le_bytes());
        }
    }

    /// Serializes raw bytes unchanged.
    pub fn serialize_bytes(&mut self, bytes: &[u8]) {
        self.written.extend_from_slice(bytes);
    }

    /// Attaches additional geometry data as stream extra data.
    pub fn add_extra_data(&mut self, additional: &Option<Box<AdditionalGeometryData>>) {
        if additional.is_some() {
            self.extra_data_attached = true;
        }
    }
}

/// Viewer-strings sink: the ordered name/value lines a debug viewer shows
/// for an object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewerStrings {
    /// Formatted lines, in append order.
    pub entries: Vec<String>,
}

impl ViewerStrings {
    /// Appends one formatted line.
    pub fn append(&mut self, line: String) {
        self.entries.push(line);
    }
}

/// One indexed value owned by additional geometry data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndexedValue {
    /// (first, second) argument pairs of every release notification.
    pub release_calls: Vec<(u32, u32)>,
    /// Byte size reported by the size query.
    pub byte_size: u32,
}

/// Additional geometry data: the packed companion object holding extra
/// per-vertex streams for a geometry data object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdditionalGeometryData {
    /// Whether the data is in packed form.
    pub packed: bool,
    /// Vertex count the companion data describes.
    pub vertex_count: u16,
    /// Result its streamable registration reports.
    pub register_result: bool,
    /// Signature compared by the equality query.
    pub stream_signature: u64,
    /// Indexed per-stream values, some slots possibly empty.
    pub indexed_values: Vec<Option<IndexedValue>>,
    /// Number of indexed values released so far.
    pub released_value_count: u32,
    /// Override object consulted first by the slot query.
    pub override_data: Option<Box<AdditionalGeometryData>>,
    /// Whether slot 0 holds a stream.
    pub has_slot0: bool,
    /// Whether slot 3 holds a stream.
    pub has_slot3: bool,
    /// Whether slot 4 holds a stream.
    pub has_slot4: bool,
    /// Whether the leveled stream chain exists.
    pub has_leveled: bool,
    /// Level gating the leveled slots 5..=12.
    pub level: u32,
    /// High bits gating slots 13 and 14 (with slot 3).
    pub high_bits: u32,
}

impl AdditionalGeometryData {
    /// Whether the data is packed.
    pub fn is_packed(&self) -> bool {
        self.packed
    }

    /// Registers this object's streamables; reports the stored result.
    pub fn register_streamables(&self) -> bool {
        self.register_result
    }

    /// Equality against another additional geometry data object.
    pub fn is_equal(&self, other: &AdditionalGeometryData) -> bool {
        self.stream_signature == other.stream_signature
    }

    /// Releases the indexed value at `index`: bounds-checked, an occupied
    /// slot receives a (0, 0) release notification and the released-value
    /// count increments.
    pub fn release_indexed_value(&mut self, index: u32) {
        if (index as usize) < self.indexed_values.len() {
            if let Some(value) = &mut self.indexed_values[index as usize] {
                value.release_calls.push((0, 0));
                self.released_value_count += 1;
            }
        }
    }

    /// Reports the byte size of the indexed value at `index` (0 when the
    /// slot is empty or out of range).
    pub fn query_indexed_size(&self, index: u32) -> u32 {
        match self.indexed_values.get(index as usize) {
            Some(Some(value)) => value.byte_size,
            _ => 0,
        }
    }

    /// Slot-occupancy query: an override object answers first; then the
    /// plain stream slots 0, 3 and 4; the leveled slots 5..=12 need the
    /// leveled chain and a level of at least (slot - 4); slots 13 and 14
    /// need slot 3 plus nonzero high bits.
    pub fn has_slot(&self, slot: i32) -> bool {
        if let Some(override_data) = &self.override_data {
            if override_data.has_slot(slot) {
                return true;
            }
        }
        match slot {
            0 => self.has_slot0,
            3 => self.has_slot3,
            4 => self.has_slot4,
            5 => self.has_leveled && self.level >= 1,
            6 => self.has_leveled && self.level >= 2,
            7 => self.has_leveled && self.level >= 3,
            8 => self.has_leveled && self.level >= 4,
            9 => self.has_leveled && self.level >= 5,
            10 => self.has_leveled && self.level >= 6,
            11 => self.has_leveled && self.level >= 7,
            12 => self.has_leveled && self.level >= 8,
            13 | 14 => self.has_slot3 && self.high_bits != 0,
            _ => false,
        }
    }
}

/// One data-stream entry behind a stream-binding view.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DataStreamEntry {
    /// Whether the entry is valid.
    pub valid: bool,
    /// Entry flags (mode bits in bit 0, presence bit 1, marker bit 5).
    pub flags: u32,
    /// Data pointer the query returns.
    pub data_ptr: u32,
    /// Element count the query returns.
    pub count: u32,
    /// Stride the query returns.
    pub stride: u32,
}

impl DataStreamEntry {
    /// Runs the entry query for `mode`, returning (pointer, count, stride).
    pub fn query(&self, _mode: u32) -> (u32, u32, u32) {
        (self.data_ptr, self.count, self.stride)
    }
}

/// Result of a bounds resolution: data pointer and element count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamBinding {
    /// Resolved data pointer.
    pub data_ptr: u32,
    /// Resolved element count.
    pub count: u32,
    /// Trailing flag byte, always zero.
    pub flag: u8,
}

/// Result of a stream-out resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamOut {
    /// Resolved data pointer.
    pub data: u32,
    /// Resolved stride.
    pub stride: u32,
    /// Marker flag propagated from entry flag bit 5.
    pub flag: bool,
}

/// Result of a key/mode resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyAndMode {
    /// Resolved key.
    pub key: u32,
    /// Resolved count.
    pub count: u32,
    /// Trailing flag byte, always zero.
    pub flag: u8,
}

/// Stream-binding view over one optional data-stream entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStreamView {
    /// Whether stream-out resolution is enabled.
    pub enabled: bool,
    /// Whether the entry chain is present at all.
    pub present: bool,
    /// The entry object, if any.
    pub entry: Option<DataStreamEntry>,
    /// Fallback data pointer used when the entry yields none.
    pub fallback_ptr: u32,
    /// Default data pointer for stream-out resolution.
    pub default_data: u32,
    /// This view's own key, used when the entry yields none.
    pub own_key: u32,
}

impl DataStreamView {
    /// Resolves the bounds binding: with a valid entry the query mode is
    /// (entry flag bit 0) * 2 | 1; a zero pointer falls back to the view's
    /// fallback pointer with a count of 0xc. Nothing is written when the
    /// chain is absent.
    pub fn get_bounds(&self) -> Option<StreamBinding> {
        if !self.present {
            return None;
        }
        let mut resolved_ptr = 0;
        let mut resolved_count = 0;
        if let Some(entry) = &self.entry {
            if entry.valid {
                let mode = (entry.flags & 1) * 2 | 1;
                let (ptr, count, _stride) = entry.query(mode);
                resolved_ptr = ptr;
                resolved_count = count;
            }
        }
        let (data_ptr, count) = if resolved_ptr == 0 {
            (self.fallback_ptr, 0xc)
        } else {
            (resolved_ptr, resolved_count)
        };
        Some(StreamBinding {
            data_ptr,
            count,
            flag: 0,
        })
    }

    /// Resolves a stream-out triple: gated on the enabled flag; a valid
    /// entry must carry flag bit 1, is queried with mode 4 when its flag
    /// bit 0 is set and mode 2 otherwise, and propagates flag bit 5; a
    /// zero data pointer falls back to the default with stride 0x10.
    pub fn resolve_stream_out(&self) -> Option<StreamOut> {
        if !self.enabled {
            return None;
        }
        let mut flag = false;
        let mut stride = 0;
        let mut data = 0;
        if let Some(entry) = &self.entry {
            if entry.valid {
                let entry_flags = entry.flags;
                if entry_flags & 2 == 0 {
                    return None;
                }
                let mode = if entry_flags & 1 != 0 { 4 } else { 2 };
                let (entry_data, _count, entry_stride) = entry.query(mode);
                data = entry_data;
                stride = entry_stride;
                if entry_flags & 0x20 != 0 {
                    flag = true;
                }
            }
        }
        if data == 0 {
            data = self.default_data;
            stride = 0x10;
        }
        Some(StreamOut { data, stride, flag })
    }

    /// Resolves key and mode: the entry key's bit 0 picks mode 4 over 2,
    /// its bit 1 is added to the mode; a zero result pointer falls back
    /// to this view's own key with a count of 8.
    pub fn get_key_and_mode(&self, _arg: u32) -> Option<KeyAndMode> {
        if !self.present {
            return None;
        }
        let mut result_ptr = 0;
        let mut result_count = 0;
        if let Some(entry) = &self.entry {
            if entry.valid {
                let key = entry.flags;
                let bit1 = (key >> 1) & 1;
                let mode = if key & 1 != 0 { 4 } else { 2 };
                let (ptr, count, _stride) = entry.query(mode + bit1);
                result_ptr = ptr;
                result_count = count;
            }
        }
        let (key, count) = if result_ptr == 0 {
            (self.own_key, 8)
        } else {
            (result_ptr, result_count)
        };
        Some(KeyAndMode { key, count, flag: 0 })
    }
}

/// Lexicographic float comparison: -1, 0 or 1 on the first difference.
fn compare_floats(a: &[f32], b: &[f32], count: usize) -> i32 {
    for i in 0..count {
        if a[i] < b[i] {
            return -1;
        }
        if a[i] > b[i] {
            return 1;
        }
    }
    0
}

/// Computes a bounding sphere over `points`: the center is the midpoint
/// of the axis-aligned bounds and the radius is the largest distance
/// from that center; an empty input yields a zero sphere.
pub fn compute_bounding_sphere(points: &[Vec3]) -> NiBound {
    if points.is_empty() {
        return NiBound {
            center: Vec3::ZERO,
            radius: 0.0,
        };
    }
    let mut min_corner = points[0];
    let mut max_corner = points[0];
    for point in &points[1..] {
        min_corner = min_corner.min(*point);
        max_corner = max_corner.max(*point);
    }
    let center = (min_corner + max_corner) * 0.5;
    let mut max_dist_sq = 0.0f32;
    for point in points {
        let squared = (*point - center).length_squared();
        if squared > max_dist_sq {
            max_dist_sq = squared;
        }
    }
    NiBound {
        center,
        radius: max_dist_sq.sqrt(),
    }
}

/// Writes a texture-coordinate array to the stream backing store as a
/// flat float array (two floats per element).
pub fn write_texture_coord_array(stream: &mut NiBinaryStream, values: &[[f32; 2]]) {
    let mut flat = Vec::with_capacity(values.len() * 2);
    for value in values {
        flat.push(value[0]);
        flat.push(value[1]);
    }
    stream.serialize_f32_array(&flat);
}

/// Writes a point array through the stream's binary-write callback: the
/// byte size is the element count doubled three times (count * 8 for
/// two-float elements) with a component size of 4.
pub fn write_point_array(stream: &mut NiBinaryStream, values: &[[f32; 2]]) {
    let mut byte_size = values.len() as u32;
    for _ in 0..3 {
        byte_size += byte_size;
    }
    let mut flat = Vec::with_capacity(values.len() * 2);
    for value in values {
        flat.push(value[0]);
        flat.push(value[1]);
    }
    let float_count = (byte_size / 4) as usize;
    stream.serialize_f32_array(&flat[..float_count.min(flat.len())]);
}

/// Runtime geometry data: the vertex arrays and their bookkeeping.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NiGeometryData {
    /// Number of vertices.
    pub vertex_count: u16,
    /// Geometry flags slot; value construction stores the object id here.
    pub geometry_flags: u16,
    /// Data flags: NBT method in the high nibble, texture sets in bit 0.
    pub data_flags: u16,
    /// Dirty flags, with the consistency bits under the consistency mask.
    pub dirty_flags: u16,
    /// Bounding sphere.
    pub bound: NiBound,
    /// Vertex positions, when present.
    pub vertices: Option<Vec<Vec3>>,
    /// Normals, when present (vertex count or three times that by method).
    pub normals: Option<Vec<Vec3>>,
    /// Vertex colors (RGBA float quads), when present.
    pub colors: Option<Vec<[f32; 4]>>,
    /// Texture coordinates, when present.
    pub texture_coords: Option<Vec<[f32; 2]>>,
    /// Additional geometry data, when present.
    pub additional: Option<Box<AdditionalGeometryData>>,
    /// Whether renderer data is attached.
    pub has_renderer_data: bool,
    /// Keep flags byte.
    pub keep_flags: u8,
    /// Compress flags byte.
    pub compress_flags: u8,
    /// Whether the data is dynamic (streaming state).
    pub is_dynamic: bool,
    /// Whether the bound is dirty (streaming state).
    pub bound_dirty: bool,
    /// Whether the vertices are dirty (gates array writes on save).
    pub vertices_dirty: bool,
}

impl NiGeometryData {
    /// The runtime type name.
    pub fn rtti_name() -> &'static str {
        "NiGeometryData"
    }

    /// Default construction: every array empty, the vertices-dirty flag
    /// set, and the consistency bits of the dirty flags cleared when no
    /// unpacked additional data is attached.
    pub fn new() -> Self {
        let mut data = NiGeometryData {
            vertices_dirty: true,
            ..Default::default()
        };
        if data.additional.is_none() || !data.additional.as_ref().unwrap().is_packed() {
            data.dirty_flags &= 0x8fff;
        }
        data
    }

    /// Value construction from adopted arrays: composes the data flags
    /// from the texture-set count and the NBT method under mask 0x0ffe,
    /// computes the bounding sphere when vertices exist, takes the next
    /// global object id, sets the vertices-dirty flag, and clears the
    /// consistency bits of the dirty flags when no unpacked additional
    /// data is attached.
    pub fn from_arrays(
        vertex_count: u16,
        vertices: Option<Vec<Vec3>>,
        normals: Option<Vec<Vec3>>,
        colors: Option<Vec<[f32; 4]>>,
        texture_coords: Option<Vec<[f32; 2]>>,
        texture_set_count: u16,
        nbt_method: u16,
    ) -> Self {
        let mut data = NiGeometryData {
            vertex_count,
            vertices,
            normals,
            colors,
            texture_coords,
            vertices_dirty: true,
            ..Default::default()
        };
        data.data_flags = (data.data_flags & 0x0ffe) | (texture_set_count & 1) | nbt_method;
        if vertex_count > 0 {
            if let Some(vertices) = &data.vertices {
                data.bound = compute_bounding_sphere(vertices);
            }
        }
        data.geometry_flags = NEXT_GEOMETRY_DATA_ID.fetch_add(1, Ordering::SeqCst);
        if data.additional.is_none() || !data.additional.as_ref().unwrap().is_packed() {
            data.dirty_flags &= 0x8fff;
        }
        data
    }

    /// The vertex count.
    pub fn get_vertex_count(&self) -> u16 {
        self.vertex_count
    }

    /// The vertex count used for bound computation.
    pub fn get_actual_vertex_count(&self) -> u16 {
        self.vertex_count
    }

    /// The current normal-binormal-tangent method (data flags high nibble).
    pub fn get_nbt_method(&self) -> u16 {
        self.data_flags & NBT_METHOD_MASK
    }

    /// Sets the NBT method bits, keeping the low twelve data-flag bits.
    pub fn set_nbt_method_bits(&mut self, method: u16) {
        self.data_flags = (self.data_flags & 0xfff) | method;
    }

    /// Ensures the normal array exists: allocated with one entry per
    /// vertex, or three per vertex when an NBT method is set; optionally
    /// zero-filled over that range.
    pub fn ensure_normals(&mut self, zero: bool) {
        let multiplier: usize = if self.data_flags & 0xf000 != 0 { 3 } else { 1 };
        let count = self.vertex_count as usize * multiplier;
        if self.normals.is_none() {
            self.normals = Some(vec![Vec3::ZERO; count]);
        }
        if zero {
            if let Some(normals) = &mut self.normals {
                for normal in normals.iter_mut().take(count) {
                    *normal = Vec3::ZERO;
                }
            }
        }
    }

    /// Switches the NBT method, reallocating the normal array to the new
    /// multiplier: the first vertex-count entries are copied and, when
    /// expanding, the slot at the vertex count is zeroed.
    pub fn set_normal_binormal_tangent_method(&mut self, method: u32) {
        if self.get_nbt_method() as u32 == method {
            return;
        }
        self.set_nbt_method_bits(method as u16);
        let normals = match &self.normals {
            None => return,
            Some(normals) => normals,
        };
        let multiplier: usize = if method != 0 { 3 } else { 1 };
        let count = self.vertex_count as usize;
        let mut new_normals = vec![Vec3::ZERO; count * multiplier];
        for i in 0..count {
            new_normals[i] = normals[i];
        }
        if method != 0 {
            new_normals[count] = Vec3::ZERO;
        }
        self.normals = Some(new_normals);
    }

    /// Creates the data in place from adopted arrays: stores the arrays,
    /// computes the bounding sphere over the actual vertex count when
    /// vertices exist, then composes the data flags under mask 0x0ffe.
    pub fn create(
        &mut self,
        vertex_count: u16,
        vertices: Option<Vec<Vec3>>,
        normals: Option<Vec<Vec3>>,
        colors: Option<Vec<[f32; 4]>>,
        texture_coords: Option<Vec<[f32; 2]>>,
        texture_set_count: u16,
        nbt_method: u16,
    ) {
        self.vertex_count = vertex_count;
        self.vertices = vertices;
        self.normals = normals;
        let actual_count = self.get_actual_vertex_count();
        if actual_count != 0 && self.vertices.is_some() {
            let vertices = self.vertices.as_ref().unwrap();
            let count = (actual_count as usize).min(vertices.len());
            self.bound = compute_bounding_sphere(&vertices[..count]);
        }
        self.colors = colors;
        self.texture_coords = texture_coords;
        self.data_flags = (self.data_flags & 0x0ffe) | (texture_set_count & 1) | nbt_method;
    }

    /// Creates the data in place, shell variant: raw field stores and the
    /// same flag composition, without computing the bounding sphere.
    pub fn create_raw(
        &mut self,
        vertex_count: u16,
        vertices: Option<Vec<Vec3>>,
        normals: Option<Vec<Vec3>>,
        colors: Option<Vec<[f32; 4]>>,
        texture_coords: Option<Vec<[f32; 2]>>,
        texture_set_count: u16,
        nbt_method: u16,
    ) {
        self.vertex_count = vertex_count;
        self.vertices = vertices;
        self.normals = normals;
        self.colors = colors;
        self.texture_coords = texture_coords;
        self.data_flags = (self.data_flags & 0x0ffe) | (texture_set_count & 1) | nbt_method;
    }

    /// Flag-gated vertex comparison used by the index sort: bit 0 compares
    /// positions (three floats, inline), bit 1 normals, bit 2 colors and
    /// bit 3 texture coordinates per texture set, each returning the first
    /// difference; identical vertices return 0.
    pub fn compare_vertices(&self, vertex_a: u16, vertex_b: u16, flags: u32) -> i32 {
        if flags & 1 != 0 {
            if let Some(vertices) = &self.vertices {
                let a = vertices[vertex_a as usize].to_array();
                let b = vertices[vertex_b as usize].to_array();
                for i in 0..3 {
                    if a[i] < b[i] {
                        return -1;
                    }
                    if a[i] > b[i] {
                        return 1;
                    }
                }
            }
        }
        if let Some(normals) = &self.normals {
            if flags & 2 != 0 {
                let a = normals[vertex_a as usize].to_array();
                let b = normals[vertex_b as usize].to_array();
                let result = compare_floats(&a, &b, 3);
                if result != 0 {
                    return result;
                }
            }
        }
        if let Some(colors) = &self.colors {
            if flags & 4 != 0 {
                let a = colors[vertex_a as usize];
                let b = colors[vertex_b as usize];
                let result = compare_floats(&a, &b, 4);
                if result != 0 {
                    return result;
                }
            }
        }
        if let Some(texture_coords) = &self.texture_coords {
            if flags & 8 != 0 {
                let texture_sets = self.data_flags & 1;
                let stride = self.vertex_count as usize;
                let mut base_index = 0usize;
                for _ in 0..texture_sets {
                    let a = texture_coords[vertex_a as usize + base_index];
                    let b = texture_coords[vertex_b as usize + base_index];
                    let result = compare_floats(&a, &b, 2);
                    if result != 0 {
                        return result;
                    }
                    base_index += stride;
                }
            }
        }
        0
    }

    /// Median-of-three pivot selection over an index array: returns the
    /// index value holding the median under `compare_vertices`.
    pub fn median_of_three(&self, indices: &[u16], key: u32, lo: i32, hi: i32) -> u32 {
        let mid = (lo + hi) >> 1;
        if self.compare_vertices(indices[lo as usize], indices[mid as usize], key) < 0 {
            if self.compare_vertices(indices[mid as usize], indices[hi as usize], key) < 0 {
                return indices[mid as usize] as u32;
            }
            if self.compare_vertices(indices[lo as usize], indices[hi as usize], key) < 0 {
                return indices[hi as usize] as u32;
            }
            return indices[lo as usize] as u32;
        }
        if self.compare_vertices(indices[lo as usize], indices[hi as usize], key) < 0 {
            return indices[lo as usize] as u32;
        }
        if self.compare_vertices(indices[mid as usize], indices[hi as usize], key) < 0 {
            return indices[hi as usize] as u32;
        }
        indices[mid as usize] as u32
    }

    /// Quicksort over vertex indices driven by `compare_vertices`, using
    /// the median-of-three pivot; the tail partition is handled by looping
    /// instead of recursing.
    pub fn sort_indices(&self, indices: &mut [u16], key: u32, mut lo: i32, mut hi: i32) {
        if hi <= lo {
            return;
        }
        loop {
            let mut j = hi + 1;
            let mut i = lo - 1;
            let pivot = self.median_of_three(indices, key, lo, hi) as u16;
            loop {
                loop {
                    j -= 1;
                    if self.compare_vertices(pivot, indices[j as usize], key) >= 0 {
                        break;
                    }
                }
                loop {
                    i += 1;
                    if self.compare_vertices(indices[i as usize], pivot, key) >= 0 {
                        break;
                    }
                }
                if i >= j {
                    break;
                }
                indices.swap(i as usize, j as usize);
            }
            if j == hi {
                hi = j - 1;
            } else {
                self.sort_indices(indices, key, lo, j);
                lo = j + 1;
            }
            if hi <= lo {
                return;
            }
        }
    }

    /// Builds forward and inverse index mappings: the forward array starts
    /// as the identity permutation, is sorted by the vertex comparison
    /// under `key`, and the inverse maps each sorted position back.
    pub fn build_index_mappings(&self, key: u32) -> (Vec<u16>, Vec<u16>) {
        let count = self.vertex_count as usize;
        let mut forward: Vec<u16> = (0..count as u16).collect();
        self.sort_indices(&mut forward, key, 0, count as i32 - 1);
        let mut inverse = vec![0u16; count];
        for j in 0..count {
            inverse[forward[j] as usize] = j as u16;
        }
        (forward, inverse)
    }

    /// Registers streamables: the base class first, then the additional
    /// geometry data when present; any failure fails the whole call.
    pub fn register_streamables(&self, stream: &NiBinaryStream) -> bool {
        if !stream.base_register_result {
            return false;
        }
        if let Some(additional) = &self.additional {
            if !additional.register_streamables() {
                return false;
            }
        }
        true
    }

    /// Byte size of the object: base size plus vertices at 12 bytes
    /// (counted only when the vertex array is present), normals at 12
    /// or 36 bytes by NBT method, colors at 16 bytes per vertex, and
    /// texture coordinates at 8 bytes per vertex per set.
    pub fn get_size_in_bytes(&self) -> u32 {
        let mut total = 0;
        if self.vertices.is_some() {
            total = self.vertex_count as u32 * 3;
            total += total;
            total += total;
        }
        if self.normals.is_some() {
            let normal_multiplier: u32 = if self.data_flags & 0xf000 != 0 { 3 } else { 1 };
            total += normal_multiplier * self.vertex_count as u32 * 3 * 4;
        }
        if self.colors.is_some() {
            total += (self.vertex_count as u32) << 4;
        }
        if self.texture_coords.is_some() {
            total += (self.data_flags & TEXTURE_SET_MASK) as u32 * self.vertex_count as u32 * 8;
        }
        base_object_size() + total
    }

    /// Copies the bounding sphere out (center, then radius).
    pub fn get_bound(&self, out: &mut NiBound) {
        let radius = self.bound.radius;
        out.center = self.bound.center;
        out.radius = radius;
    }

    /// Sets the consistency bits of the dirty flags; a packed additional
    /// geometry data object makes the call a no-op.
    pub fn set_data_consistency(&mut self, consistency: u16) {
        if let Some(additional) = &self.additional {
            if additional.is_packed() {
                return;
            }
        }
        self.dirty_flags = (self.dirty_flags & !CONSISTENCY_MASK) | consistency;
    }

    /// ORs dirty bits (masked to 0xfff) into the dirty flags; a packed
    /// additional geometry data object makes the call a no-op.
    pub fn set_dirty_flags(&mut self, dirty_flags: u32) {
        if let Some(additional) = &self.additional {
            if additional.is_packed() {
                return;
            }
        }
        self.dirty_flags |= (dirty_flags & 0xfff) as u16;
    }

    /// Streamability transition: dynamic data is not streamable; packed
    /// additional data is released (on write) or size-queried (on read),
    /// after which the bound-dirty flag takes the write flag and the data
    /// becomes dynamic.
    pub fn is_geometry_data_streamable(&mut self, write: bool) -> bool {
        if self.is_dynamic {
            return false;
        }
        let packed = match &self.additional {
            Some(additional) => additional.is_packed(),
            None => false,
        };
        if packed {
            if write {
                if let Some(additional) = &mut self.additional {
                    additional.release_indexed_value(0);
                }
            } else if let Some(additional) = &self.additional {
                let _size = additional.query_indexed_size(0);
            }
        }
        self.bound_dirty = write;
        self.is_dynamic = true;
        true
    }

    /// Flushes a pending unpack: while dynamic, a packed additional data
    /// object is released unless the bound is dirty; the dynamic flag is
    /// cleared either way.
    pub fn flush_pending_unpack(&mut self) {
        if self.is_dynamic {
            let should_release = match &self.additional {
                Some(additional) => additional.is_packed() && !self.bound_dirty,
                None => false,
            };
            if should_release {
                if let Some(additional) = &mut self.additional {
                    additional.release_indexed_value(0);
                }
            }
            self.is_dynamic = false;
        }
    }

    /// Link phase: after the base link, files at version 0x0a030007 or
    /// newer supply the additional geometry data object.
    pub fn link_object(&mut self, stream: &mut NiBinaryStream) {
        if stream.file_version() >= 0x0a030007 {
            self.additional = stream.take_loaded_additional();
        }
    }

    /// Deep equality: vertex count, keep and compress flags, array
    /// presence, per-element vertex / normal / color / texture values
    /// (normals counted once or three times by NBT method, texture values
    /// counted by texture sets), the bound, and the additional data.
    pub fn is_equal(&self, other: &NiGeometryData) -> bool {
        if self.vertex_count != other.vertex_count {
            return false;
        }
        if (self.vertices.is_some() && other.vertices.is_none())
            || (self.vertices.is_none() && other.vertices.is_some())
        {
            return false;
        }
        if self.keep_flags != other.keep_flags {
            return false;
        }
        if self.compress_flags != other.compress_flags {
            return false;
        }
        if let (Some(mine), Some(theirs)) = (&self.vertices, &other.vertices) {
            for i in 0..self.vertex_count as usize {
                if mine[i] != theirs[i] {
                    return false;
                }
            }
        }
        if (self.normals.is_some() && other.normals.is_none())
            || (self.normals.is_none() && other.normals.is_some())
        {
            return false;
        }
        if let (Some(mine), Some(theirs)) = (&self.normals, &other.normals) {
            if (self.data_flags & NBT_METHOD_MASK) != (other.data_flags & NBT_METHOD_MASK) {
                return false;
            }
            let count = if (self.data_flags & NBT_METHOD_MASK) == NBT_METHOD_NONE {
                self.vertex_count as usize
            } else {
                3 * self.vertex_count as usize
            };
            for i in 0..count {
                if mine[i] != theirs[i] {
                    return false;
                }
            }
        }
        if self.bound != other.bound {
            return false;
        }
        // The color presence guard also consults the texture array of the
        // other object; that is the original behaviour and is kept as is.
        if (self.colors.is_some() && other.colors.is_none())
            || (self.texture_coords.is_none() && other.texture_coords.is_some())
        {
            return false;
        }
        if let (Some(mine), Some(theirs)) = (&self.colors, &other.colors) {
            for i in 0..self.vertex_count as usize {
                if mine[i] != theirs[i] {
                    return false;
                }
            }
        }
        if (self.texture_coords.is_some() && other.texture_coords.is_none())
            || (self.texture_coords.is_none() && other.texture_coords.is_some())
        {
            return false;
        }
        if let (Some(mine), Some(theirs)) = (&self.texture_coords, &other.texture_coords) {
            if (self.data_flags & TEXTURE_SET_MASK) != (other.data_flags & TEXTURE_SET_MASK) {
                return false;
            }
            let count = (self.data_flags & TEXTURE_SET_MASK) as usize * self.vertex_count as usize;
            for i in 0..count {
                if mine[i] != theirs[i] {
                    return false;
                }
            }
        }
        if (self.additional.is_some() && other.additional.is_none())
            || (self.additional.is_none() && other.additional.is_some())
        {
            return false;
        }
        if let (Some(mine), Some(theirs)) = (&self.additional, &other.additional) {
            if !mine.is_equal(theirs) {
                return false;
            }
        }
        true
    }

    /// Saves the object: object group, vertex count, keep and compress
    /// flags, then each array gated on presence and the vertices-dirty
    /// flag; the texture-set mask is cleared from the saved data flags
    /// when no texture array exists; the bound follows; the dirty flags
    /// are written masked to 0x7000 and the additional data is attached
    /// as extra data.
    pub fn save_binary(&mut self, stream: &mut NiBinaryStream) {
        let object_group = stream.object_group;
        stream.serialize_u32(object_group);
        stream.serialize_u16(self.vertex_count);
        stream.serialize_u8(self.keep_flags);
        stream.serialize_u8(self.compress_flags);
        let has_vertex_data = self.vertices.is_some();
        stream.serialize_bool(has_vertex_data);
        if has_vertex_data && self.vertices_dirty {
            let vertices = self.vertices.as_ref().unwrap();
            let mut flat = Vec::with_capacity(vertices.len() * 3);
            for vertex in vertices {
                flat.extend_from_slice(&vertex.to_array());
            }
            stream.serialize_f32_array(&flat);
        }
        if self.texture_coords.is_none() {
            self.data_flags &= !TEXTURE_SET_MASK;
        }
        stream.serialize_u16(self.data_flags);
        let mut normal_elements = self.vertex_count as u32;
        if self.data_flags & NBT_METHOD_MASK != 0 {
            normal_elements = self.vertex_count as u32 * 3;
        }
        let has_normal_data = self.normals.is_some();
        stream.serialize_bool(has_normal_data);
        if has_normal_data && self.vertices_dirty {
            let normals = self.normals.as_ref().unwrap();
            let mut flat = Vec::with_capacity(normal_elements as usize * 3);
            for normal in normals.iter().take(normal_elements as usize) {
                flat.extend_from_slice(&normal.to_array());
            }
            stream.serialize_f32_array(&flat);
        }
        // Bound save: center, then radius.
        let center = self.bound.center.to_array();
        stream.serialize_f32_array(&[center[0], center[1], center[2], self.bound.radius]);
        let has_color_data = self.colors.is_some();
        stream.serialize_bool(has_color_data);
        if has_color_data && self.vertices_dirty {
            let colors = self.colors.as_ref().unwrap();
            let mut flat = Vec::with_capacity(colors.len() * 4);
            for color in colors {
                flat.extend_from_slice(color);
            }
            stream.serialize_f32_array(&flat);
        }
        let texture_count =
            self.vertex_count as u32 * (self.data_flags & TEXTURE_SET_MASK) as u32;
        if texture_count != 0 && self.texture_coords.is_some() && self.vertices_dirty {
            let texture_coords = self.texture_coords.as_ref().unwrap();
            let values = &texture_coords[..texture_count as usize];
            write_point_array(stream, values);
        }
        stream.serialize_u16(self.dirty_flags & 0x7000);
        stream.add_extra_data(&self.additional);
    }

    /// Viewer strings: the class header, then the fields in registration
    /// order — vertex count, vertex / normal pointers, the NBT method,
    /// the bound, the color pointer, the texture-set count, the texture
    /// pointer, the dirty flags, the keep and compress flags, and finally
    /// the additional data (its own field array, or a null entry).
    pub fn get_viewer_strings(&self, strings: &mut ViewerStrings) {
        strings.append(Self::rtti_name().to_string());
        strings.append(format!("m_usVertices: {}", self.vertex_count));
        strings.append(format!(
            "m_pkVertex: {}",
            if self.vertices.is_some() { "set" } else { "null" }
        ));
        strings.append(format!(
            "m_pkNormal: {}",
            if self.normals.is_some() { "set" } else { "null" }
        ));
        strings.append(format!(
            "NormalBinormalTangent: {}",
            self.data_flags & 0xf000
        ));
        strings.append(format!(
            "m_kBound: center ({}, {}, {}) radius {}",
            self.bound.center.x, self.bound.center.y, self.bound.center.z, self.bound.radius
        ));
        strings.append(format!(
            "m_pkColor: {}",
            if self.colors.is_some() { "set" } else { "null" }
        ));
        strings.append(format!(
            "Num Texture Sets: {}",
            self.data_flags & 1
        ));
        strings.append(format!(
            "m_pkTexture: {}",
            if self.texture_coords.is_some() {
                "set"
            } else {
                "null"
            }
        ));
        strings.append(format!("m_usDirtyFlags: {}", self.dirty_flags));
        strings.append(format!("m_ucKeepFlags: {}", self.keep_flags));
        strings.append(format!("m_ucCompressFlags: {}", self.compress_flags));
        if let Some(additional) = &self.additional {
            strings.append(format!(
                "m_spAdditionalGeomData: vertex count {}",
                additional.vertex_count
            ));
        } else {
            strings.append("m_spAdditionalGeomData: 0".to_string());
        }
    }
}

/// Base object size used by the byte-size computation; the base
/// implementation reports zero.
pub fn base_object_size() -> u32 {
    0
}
