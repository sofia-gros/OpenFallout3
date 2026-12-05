//! Canon runtime for the mesh emitter: per-geometry particle sampling
//! (vertices, edges, faces), the skinned sampling paths (skin vertex
//! accumulation, partition sampling, precomputed-sample sampling), and
//! the emitter's stream/clone/viewer shells.
//!
//! Behaviour is implemented element-for-element from the canon bodies
//! of the mesh emitter unit: emission type selects the sampling path
//! (1/3 face-based, 2/4 edge-based, otherwise vertex-based), velocity
//! type selects how the sampled normal/direction becomes the particle
//! velocity, and every sampled point passes through the emitter
//! transform before use.

use glam::Vec3;

use super::particle_system::{
    unit_random, unit_random_f64, CanonRandom, CloneProcess, LinkStream, SaveSink, Transform,
    ViewerStrings,
};

/// Unit-interval random from the C runtime source: (float)rand() /
/// 32767.0.
pub fn crt_unit_random<R: CanonRandom>(rng: &mut R) -> f32 {
    unit_random(rng)
}

/// Fast inverse square root (the canon bit hack with one Newton
/// iteration), returning number * rsqrt(number) i.e. sqrt(number)
/// approximated the canon way.
pub fn inverse_sqrt(number: f32) -> f32 {
    let mut y = number;
    let half_x = number * 0.5;
    let mut i = y.to_bits() as i32;
    i = 0x5f37_59df - (i >> 1);
    y = f32::from_bits(i as u32);
    y = y * (1.5 - (half_x * y * y));
    number * y
}

/// Static-init shell: a single tail jump to the base registration
/// entry. The emitter (`this`) and the one stack argument are
/// forwarded unchanged, and whatever the base entry returns is
/// returned as-is. There is no local state and nothing is counted.
pub fn init_mesh_emitter_class(
    emitter: &MeshEmitter,
    argument: u32,
    base_entry: fn(&MeshEmitter, u32) -> u32,
) -> u32 {
    base_entry(emitter, argument)
}

/// RTTI accessor for this address: the object it returns is the
/// key-based interpolator's, so the name table is that class and
/// its base chain (key-based interpolator, interpolator, object).
pub fn mesh_emitter_class_names() -> &'static [&'static str] {
    &["NiKeyBasedInterpolator", "NiInterpolator", "NiObject"]
}

/// RTTI accessor for this address: the object it returns is the
/// colour interpolator's, so the name table is that class and its
/// base chain (colour interpolator, key-based interpolator,
/// interpolator, object).
pub fn volume_emitter_class_names() -> &'static [&'static str] {
    &[
        "NiColorInterpolator",
        "NiKeyBasedInterpolator",
        "NiInterpolator",
        "NiObject",
    ]
}

// ---------------------------------------------------------------------------
// Geometry / skin data model
// ---------------------------------------------------------------------------

/// Model data for one emitter geometry.
#[derive(Clone, Debug, Default)]
pub struct MeshGeometryData {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<[u16; 3]>,
    /// True when the geometry answers the triangle-geometry test.
    pub is_triangle_based: bool,
    /// True when the geometry's type chain contains the line type.
    pub is_line_based: bool,
    pub has_model_data: bool,
    pub is_ready: bool,
    /// Extra-data presence flag consulted by the skinned vertex path.
    pub extra_has_data: bool,
    pub world: Transform,
    /// Skinned emitter data (bone binds + per-vertex influences).
    pub skinned_data: Option<SkinnedEmitterData>,
    /// Stream flags object; when present, registration sets bits 0x33.
    pub stream_flags: Option<u32>,
}

impl MeshGeometryData {
    /// Geometry-data equality: vertex, normal and triangle arrays.
    pub fn is_equal(&self, other: &MeshGeometryData) -> bool {
        self.vertices == other.vertices
            && self.normals == other.normals
            && self.triangles == other.triangles
    }

    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    pub fn triangle_indices(&self, index: usize) -> Option<(u16, u16, u16)> {
        self.triangles
            .get(index)
            .map(|t| (t[0], t[1], t[2]))
    }
}

/// Per-vertex skinning tables (the view the skin-vertex accumulation
/// reads): a sample-vertex -> model-vertex map, bone index table with
/// an optional remap, and 4 weights per vertex.
#[derive(Clone, Debug, Default)]
pub struct SkinWeightsView {
    pub vertex_map: Vec<usize>,
    pub bone_index_table: Vec<u16>,
    pub bone_remap: Option<Vec<u16>>,
    pub weights: Vec<f32>,
    /// Bone influences looped per vertex (also the remap stride).
    pub bones_per_vertex: usize,
}

/// Skinned emitter data: skin-root bind transform, per-bone bind
/// transforms, and the vertex influence tables.
#[derive(Clone, Debug, Default)]
pub struct SkinnedEmitterData {
    pub root_bind: Transform,
    pub bone_binds: Vec<Transform>,
    pub weights_view: SkinWeightsView,
    pub bone_count: u32,
}

/// A skin partition: a triangle index list (strip or triangle form)
/// plus the bone palette the partition skins with.
#[derive(Clone, Debug, Default)]
pub struct SkinPartition {
    pub tri_list: Vec<u16>,
    pub triangle_count: u16,
    pub strip_count: u16,
    pub bone_palette: Vec<u16>,
    pub weights_view: SkinWeightsView,
}

/// A partition set built for a skin instance.
#[derive(Clone, Debug, Default)]
pub struct SkinPartitionSet {
    pub partitions: Vec<SkinPartition>,
}

/// One skin record for the random-record skinned path.
#[derive(Clone, Debug, Default)]
pub struct SkinRecord {
    pub vertex_count: u16,
    pub weights_view: SkinWeightsView,
}

/// Skin instance state: bone world transforms, partition, records.
#[derive(Clone, Debug, Default)]
pub struct SkinInstanceData {
    pub root_world: Transform,
    pub bone_worlds: Vec<Transform>,
    pub partition: Option<SkinPartitionSet>,
    pub records: Vec<SkinRecord>,
    /// Precomputed particle samples group (types 1/3 skinned path).
    pub particle_group: Option<MeshParticleGroup>,
}

/// One precomputed particle sample: an index list of skinned triangle
/// vertices, in packed or separate-channel form.
#[derive(Clone, Debug, Default)]
pub struct MeshParticleSample {
    pub signed_particle_count: i32,
    pub separate_channels: bool,
    pub particle_indices: Vec<u16>,
    pub weights_view: SkinWeightsView,
}

impl MeshParticleSample {
    pub fn particle_count(&self) -> i32 {
        self.signed_particle_count
    }
}

/// A group of precomputed particle samples.
#[derive(Clone, Debug, Default)]
pub struct MeshParticleGroup {
    pub samples: Vec<MeshParticleSample>,
}

impl MeshParticleGroup {
    pub fn group_count(&self) -> u16 {
        self.samples.len() as u16
    }
}

/// One emitter geometry slot: geometry plus its skin instance.
#[derive(Clone, Debug, Default)]
pub struct EmitterGeometrySlot {
    pub geometry: MeshGeometryData,
    pub skin_instance: Option<SkinInstanceData>,
}

/// Reference-counted slot value with the canon release semantics:
/// decrement, delete-this at zero, vtable reset, global count
/// decrement, and the flag-bit memory release.
#[derive(Clone, Debug, Default)]
pub struct RefCountedSlot {
    pub ref_count: i32,
    pub deleted: bool,
    /// Set once a release has reset the slot's vtable word to the
    /// released-slot vtable.
    pub vtable_reset: bool,
    /// Set when a release's flag bit 0 also released the slot's own
    /// memory.
    pub memory_released: bool,
}

impl RefCountedSlot {
    /// Releases one reference: the pointee is deleted when its count
    /// reaches zero, the slot's vtable word is reset, and the global
    /// count is decremented; flag bit 0 additionally releases the
    /// slot's own memory. Returns the slot itself, which the canon
    /// release always returns (never null).
    pub fn release(&mut self, global_count: &mut i32, flags: u8) -> &mut Self {
        if !self.deleted {
            self.ref_count -= 1;
            if self.ref_count == 0 {
                self.deleted = true;
            }
        }
        self.vtable_reset = true;
        *global_count -= 1;
        if (flags & 1) != 0 {
            self.memory_released = true;
        }
        self
    }
}

// ---------------------------------------------------------------------------
// Skin vertex accumulation
// ---------------------------------------------------------------------------

/// Skins one vertex: for each bone influence, the combined transform
/// (skin-root bind * inverse root world * bone world * bone bind) is
/// applied to the model position (scaled rotation + translation) and
/// to the model normal (rotation only), accumulated by weight. The
/// position accumulator is returned raw; the normal accumulator is
/// unitized. A missing normal falls back to (1, 0, 0).
pub fn skin_vertex(
    model: &MeshGeometryData,
    skin_instance: &SkinInstanceData,
    data: &SkinnedEmitterData,
    view: &SkinWeightsView,
    vertex: usize,
) -> (Vec3, Vec3) {
    let root_inverse = skin_instance.root_world.inverse();
    let ptr = data.root_bind.compose(&root_inverse);
    let mut acc_pos = Vec3::ZERO;
    let mut acc_normal = Vec3::ZERO;
    let model_vertex = view.vertex_map[vertex];
    let p_form = model.vertices[model_vertex];
    let cnt = if !model.normals.is_empty() {
        model.normals[model_vertex]
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let count = view.bones_per_vertex;
    if count > 0 {
        for r in 0..count {
            let bind_dir = if let Some(remap) = &view.bone_remap {
                view.bone_index_table[remap[count * vertex + r] as usize]
            } else {
                view.bone_index_table[r]
            } as usize;
            let bone_world = &skin_instance.bone_worlds[bind_dir];
            let bone_bind = &data.bone_binds[bind_dir];
            let a = ptr.compose(bone_world).compose(bone_bind);
            let weight = view.weights[vertex * 4 + r];
            // Scaled rotation matrix (row-major application below).
            let m = [
                a.rotation.col(0).x * a.scale,
                a.rotation.col(1).x * a.scale,
                a.rotation.col(2).x * a.scale,
                a.rotation.col(0).y * a.scale,
                a.rotation.col(1).y * a.scale,
                a.rotation.col(2).y * a.scale,
                a.rotation.col(0).z * a.scale,
                a.rotation.col(1).z * a.scale,
                a.rotation.col(2).z * a.scale,
            ];
            let acc_b = Vec3::new(
                m[0] * p_form.x + m[1] * p_form.y + m[2] * p_form.z + a.translation.x,
                m[3] * p_form.x + m[4] * p_form.y + m[5] * p_form.z + a.translation.y,
                m[6] * p_form.x + m[7] * p_form.y + m[8] * p_form.z + a.translation.z,
            );
            let rotated_normal = Vec3::new(
                a.rotation.col(0).x * cnt.x
                    + a.rotation.col(1).x * cnt.y
                    + a.rotation.col(2).x * cnt.z,
                cnt.x * a.rotation.col(0).y
                    + a.rotation.col(1).y * cnt.y
                    + a.rotation.col(2).y * cnt.z,
                a.rotation.col(0).z * cnt.x
                    + a.rotation.col(1).z * cnt.y
                    + a.rotation.col(2).z * cnt.z,
            );
            acc_pos += acc_b * weight;
            acc_normal += rotated_normal * weight;
        }
    }
    let mut normal_out = acc_normal;
    super::particle_system::unitize(&mut normal_out);
    (acc_pos, normal_out)
}

// ---------------------------------------------------------------------------
// Mesh emitter
// ---------------------------------------------------------------------------

/// The mesh emitter: geometry slots, emission/velocity types, axis.
#[derive(Clone, Debug, Default)]
pub struct MeshEmitter {
    /// Volume-emitter base: the single emitter object slot.
    pub emitter_object: Option<usize>,
    pub slots: Vec<EmitterGeometrySlot>,
    /// The geometry count stored beside the geometry array: the
    /// bound clone-items loops over. It is its own value, separate
    /// from the array, so the count and the array length can
    /// differ exactly as the stored count and the array can.
    pub geometry_count: u16,
    /// Parallel skin-data wrappers built at registration time.
    pub skin_wrappers: Vec<SkinDataWrapper>,
    pub initial_velocity_type: u32,
    pub emission_type: u32,
    pub emission_axis: Vec3,
    pub speed: f32,
    pub speed_variation: f32,
    /// The emitter object's world transform.
    pub world: Transform,
    pub base_link_calls: u32,
    pub base_clone_calls: u32,
    pub base_save_calls: u32,
    pub base_viewer_calls: u32,
    pub base_destroy_calls: u32,
}

/// Skin-data wrapper created per registered skinned geometry.
#[derive(Clone, Debug, Default)]
pub struct SkinDataWrapper {
    pub reserved_bones: usize,
}

impl MeshEmitter {
    pub fn new() -> Self {
        MeshEmitter::default()
    }

    /// Factory construction: a new emitter whose emission axis
    /// starts as the unit x axis.
    pub fn create() -> Self {
        let mut emitter = MeshEmitter::new();
        emitter.emission_axis = Vec3::X;
        emitter
    }

    /// Volume-emitter setter: stores the emitter object.
    pub fn set_emitter_object(&mut self, object: Option<usize>) {
        self.emitter_object = object;
    }

    /// Emitter transform: moves a sampled position/velocity from
    /// geometry space into emitter-object space and applies the
    /// velocity mode (0 normals: rotate; 1 random direction; 2 the
    /// emission axis), with magnitude speed + variation*(rand - 0.5).
    pub fn compute_emitter_particle_transform<R: CanonRandom>(
        &self,
        geometry: Option<&MeshGeometryData>,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
    ) {
        let geometry = match geometry {
            Some(g) => g,
            None => return,
        };
        let inverse_world = self.world.inverse();
        let transform = inverse_world.compose(&geometry.world);
        *position = transform.transform_point(*position);
        match self.initial_velocity_type {
            0 => {
                *velocity = transform.rotate_vector(*velocity);
            }
            1 => {
                let mut v = Vec3::new(
                    (rng.next_int() as f64 * 2.0 / 32767.0 - 1.0) as f32,
                    (rng.next_int() as f64 * 2.0 / 32767.0 - 1.0) as f32,
                    (rng.next_int() as f64 * 2.0 / 32767.0 - 1.0) as f32,
                );
                super::particle_system::unitize(&mut v);
                let random = unit_random(rng);
                let magnitude = self.speed + self.speed_variation * (random - 0.5);
                *velocity = v * magnitude;
            }
            2 => {
                let mut v = transform.rotate_vector(self.emission_axis);
                let random = unit_random(rng);
                let magnitude = self.speed + self.speed_variation * (random - 0.5);
                super::particle_system::unitize(&mut v);
                *velocity = v * magnitude;
            }
            _ => {}
        }
    }

    /// Vertex sampling (default emission): a uniformly random vertex;
    /// with velocity type 0 the velocity becomes the vertex normal
    /// scaled to the incoming speed.
    pub fn pick_random_vertex<R: CanonRandom>(
        &self,
        geometry: &MeshGeometryData,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
    ) -> bool {
        let count = geometry.vertex_count();
        if count == 0 || geometry.vertices.is_empty() {
            return false;
        }
        let mut index = rng.next_int();
        index %= count as i32;
        let index = index as usize;
        *position = geometry.vertices[index];
        if self.initial_velocity_type == 0 && !geometry.normals.is_empty() {
            let normal = geometry.normals[index];
            let length = velocity.length();
            *velocity = normal * length;
        }
        self.compute_emitter_particle_transform(Some(geometry), position, velocity, rng);
        true
    }

    /// Edge sampling (emission types 2/4): picks a triangle (with up
    /// to 6 degenerate retries) or a line segment, takes the edge
    /// midpoint, and for emission type 4 a random point on the edge.
    pub fn pick_emitter_particle<R: CanonRandom>(
        &self,
        geometry: &MeshGeometryData,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
    ) -> bool {
        if geometry.is_triangle_based {
            let triangle_count = geometry.triangle_count();
            if triangle_count == 0 {
                return false;
            }
            let mut triangle_index = (rng.next_int() as u32 % triangle_count as u32) as usize;
            let (mut vertex0, mut vertex1, mut vertex2);
            let mut attempts = 0;
            loop {
                let t = geometry
                    .triangle_indices(triangle_index)
                    .unwrap_or((0, 0, 0));
                vertex0 = t.0;
                vertex1 = t.1;
                vertex2 = t.2;
                if vertex0 != vertex1 && vertex0 != vertex2 && vertex1 != vertex2 {
                    break;
                }
                triangle_index += 1;
                if triangle_index >= triangle_count {
                    triangle_index = 0;
                }
                attempts += 1;
                if attempts >= 6 {
                    break;
                }
            }
            match rng.next_int() % 3 {
                1 => {
                    vertex0 = vertex1;
                    vertex1 = vertex2;
                }
                2 => {
                    vertex1 = vertex2;
                }
                _ => {}
            }
            return self.finish_edge_sample(
                geometry, vertex0, vertex1, position, velocity, rng,
            );
        }
        if geometry.is_line_based {
            let vertex_count = geometry.vertex_count();
            if vertex_count < 2 {
                return false;
            }
            let ratio = unit_random(rng);
            let seg = ((vertex_count - 1) as f32 * ratio) as usize;
            let vertex0 = seg as u16;
            let vertex1 = (seg + 1) as u16;
            return self.finish_edge_sample(
                geometry, vertex0, vertex1, position, velocity, rng,
            );
        }
        false
    }

    fn finish_edge_sample<R: CanonRandom>(
        &self,
        geometry: &MeshGeometryData,
        vertex0: u16,
        vertex1: u16,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
    ) -> bool {
        if geometry.vertices.is_empty() {
            return false;
        }
        let v0 = geometry.vertices[vertex0 as usize];
        let v1 = geometry.vertices[vertex1 as usize];
        *position = (v0 + v1) * 0.5;
        if self.initial_velocity_type == 0 && !geometry.normals.is_empty() {
            let n0 = geometry.normals[vertex0 as usize];
            let n1 = geometry.normals[vertex1 as usize];
            let mut normal = (n0 + n1) * 0.5;
            super::particle_system::unitize(&mut normal);
            let magnitude = velocity.length();
            *velocity = normal * magnitude;
        }
        if self.emission_type == 4 {
            let ratio = unit_random(rng);
            *position = v0 + (v1 - v0) * ratio;
        }
        self.compute_emitter_particle_transform(Some(geometry), position, velocity, rng);
        true
    }

    /// Face sampling (emission types 1/3): triangle centroid, centroid
    /// normal for velocity type 0, and for emission type 3 a
    /// square-root-distributed point on the face. Non-triangle
    /// geometry delegates line types to the edge sampler.
    pub fn emit_from_mesh<R: CanonRandom>(
        &self,
        geometry: &MeshGeometryData,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
    ) -> bool {
        if geometry.is_triangle_based {
            let triangle_count = geometry.triangle_count();
            if triangle_count == 0 {
                return false;
            }
            let mut triangle_index = (rng.next_int() as u32 % triangle_count as u32) as usize;
            if triangle_index == triangle_count {
                triangle_index = triangle_count - 1;
            }
            let (mut vertex0, mut vertex1, mut vertex2);
            let mut attempts = 0;
            loop {
                let t = geometry
                    .triangle_indices(triangle_index)
                    .unwrap_or((0, 0, 0));
                vertex0 = t.0;
                vertex1 = t.1;
                vertex2 = t.2;
                if vertex0 != vertex1 && vertex0 != vertex2 && vertex1 != vertex2 {
                    break;
                }
                triangle_index += 1;
                if triangle_index >= triangle_count {
                    triangle_index = 0;
                }
                attempts += 1;
                if attempts >= 6 {
                    break;
                }
            }
            if geometry.vertices.is_empty() {
                return false;
            }
            let v0 = geometry.vertices[vertex0 as usize];
            let v1 = geometry.vertices[vertex1 as usize];
            let v2 = geometry.vertices[vertex2 as usize];
            const ONE_THIRD: f32 = 1.0 / 3.0;
            *position = (v0 + v1 + v2) * ONE_THIRD;
            if self.initial_velocity_type == 0 && !geometry.normals.is_empty() {
                let n0 = geometry.normals[vertex0 as usize];
                let n1 = geometry.normals[vertex1 as usize];
                let n2 = geometry.normals[vertex2 as usize];
                let mut normal = (n0 + n1 + n2) * ONE_THIRD;
                super::particle_system::unitize(&mut normal);
                let magnitude = velocity.length();
                *velocity = normal * magnitude;
            }
            if self.emission_type == 3 {
                let edge_a = v1 - v0;
                let edge_b = v2 - v0;
                let scale_a = inverse_sqrt(unit_random(rng));
                let scale_b = unit_random(rng);
                *position = edge_a + (scale_a * (edge_b * scale_b - edge_a) + v0);
            }
            self.compute_emitter_particle_transform(Some(geometry), position, velocity, rng);
            return true;
        }
        if geometry.is_line_based {
            return self.pick_emitter_particle(geometry, position, velocity, rng);
        }
        false
    }
}

impl MeshEmitter {
    /// Skinned vertex sampling (default emission with skin data):
    /// a random skin record, a random vertex in it, skinned; with
    /// velocity type 0 and geometry extra data, the velocity takes
    /// the skinned normal's direction at the incoming speed.
    pub fn get_random_emitter_particle<R: CanonRandom>(
        &self,
        slot: &EmitterGeometrySlot,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
    ) -> bool {
        let geometry = &slot.geometry;
        if !geometry.is_ready {
            return false;
        }
        let skin = match &slot.skin_instance {
            Some(s) => s,
            None => return false,
        };
        let count = skin.records.len();
        if count == 0 {
            return false;
        }
        let random_record = unit_random(rng);
        let mut record_index = (random_record * count as f32) as i32;
        if record_index >= count as i32 - 1 {
            record_index = count as i32 - 1;
        }
        let record = &skin.records[record_index as usize];
        let random_vertex = unit_random(rng);
        let data = match &geometry.skinned_data {
            Some(d) => d,
            None => return false,
        };
        let vertex = ((record.vertex_count as i32 - 1) as f32 * random_vertex) as usize;
        let (local_position, local_velocity) =
            skin_vertex(geometry, skin, data, &record.weights_view, vertex);
        *position = local_position;
        if self.initial_velocity_type == 0 && geometry.extra_has_data {
            let length = velocity.length();
            *velocity = super::particle_system::scaled_to_length(local_velocity, length);
        }
        self.compute_emitter_particle_transform(Some(geometry), position, velocity, rng);
        true
    }

    /// Skinned edge sampling (emission types 2/4 with skin data):
    /// a random partition and triangle, two skinned vertices averaged;
    /// falls back to the random-record path when the chosen
    /// partition has no triangles.
    pub fn partition_sample<R: CanonRandom>(
        &self,
        slot: &EmitterGeometrySlot,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
    ) -> bool {
        let geometry = &slot.geometry;
        if !geometry.has_model_data {
            return false;
        }
        let skin = match &slot.skin_instance {
            Some(s) => s,
            None => return false,
        };
        let partition_set = match &skin.partition {
            Some(p) => p,
            None => return false,
        };
        let num_partitions = partition_set.partitions.len();
        if num_partitions == 0 {
            return false;
        }
        let rand = unit_random_f64(rng) as f32;
        let mut partition_index = (rand * num_partitions as f32) as usize;
        let max_partition = num_partitions - 1;
        if partition_index >= max_partition {
            partition_index = max_partition;
        }
        let partition = &partition_set.partitions[partition_index];
        if partition.triangle_count == 0 {
            return self.get_random_emitter_particle(slot, position, velocity, rng);
        }
        let mut triangle = (partition.triangle_count as f32 * crt_unit_random(rng)) as u32;
        let max_triangle = partition.triangle_count as u32 - 1;
        if triangle >= max_triangle {
            triangle = max_triangle;
        }
        let triangle = triangle as usize;
        let (mut v0, mut v1, v2);
        if partition.strip_count > 0 {
            v0 = partition.tri_list[triangle];
            v1 = partition.tri_list[triangle + 1];
            let third = partition.tri_list[triangle + 2];
            v2 = third;
        } else {
            v0 = partition.tri_list[3 * triangle];
            v1 = partition.tri_list[3 * triangle + 1];
            v2 = partition.tri_list[3 * triangle + 2];
        }
        match rng.next_int() % 3 {
            1 => {
                v0 = v1;
                v1 = v2;
            }
            2 => {
                v1 = v2;
            }
            _ => {}
        }
        let data = match &geometry.skinned_data {
            Some(d) => d,
            None => return false,
        };
        let (pos0, norm0) =
            skin_vertex(geometry, skin, data, &partition.weights_view, v0 as usize);
        let (pos1, norm1) =
            skin_vertex(geometry, skin, data, &partition.weights_view, v1 as usize);
        *position = (pos0 + pos1) / 2.0;
        if self.initial_velocity_type == 0 {
            let mut normal = (norm0 + norm1) / 2.0;
            super::particle_system::unitize(&mut normal);
            let speed = velocity.length();
            *velocity = super::particle_system::scaled_to_length(normal, speed);
        }
        if self.emission_type == 4 {
            *position = (pos1 - pos0) * crt_unit_random(rng) + pos0;
        }
        self.compute_emitter_particle_transform(Some(geometry), position, velocity, rng);
        true
    }

    /// Skinned face sampling (emission types 1/3 with skin data):
    /// a random precomputed sample group and triangle within it,
    /// three skinned vertices averaged; face-surface placement for
    /// emission type 3. Empty samples fall back to the random-record
    /// path.
    pub fn mesh_reconstruction_sample<R: CanonRandom>(
        &self,
        slot: &EmitterGeometrySlot,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
    ) -> bool {
        let geometry = &slot.geometry;
        if !geometry.has_model_data {
            return false;
        }
        let skin = match &slot.skin_instance {
            Some(s) => s,
            None => return false,
        };
        let group = match &skin.particle_group {
            Some(g) => g,
            None => return false,
        };
        let group_count = group.group_count();
        if group_count == 0 {
            return false;
        }
        let mut group_index =
            (unit_random_f64(rng) * group_count as f64) as i32;
        if group_index >= group_count as i32 - 1 {
            group_index = group_count as i32 - 1;
        }
        let sample = &group.samples[group_index as usize];
        if sample.signed_particle_count == 0 {
            return self.get_random_emitter_particle(slot, position, velocity, rng);
        }
        let particle_count = sample.particle_count();
        let mut particle_index = (crt_unit_random(rng) * particle_count as f32) as i32;
        if particle_index >= particle_count - 1 {
            particle_index = particle_count - 1;
        }
        let particle_index = particle_index as usize;
        let data = match &geometry.skinned_data {
            Some(d) => d,
            None => return false,
        };
        let (first, second, third) = if sample.separate_channels {
            (
                sample.particle_indices[particle_index] as usize,
                sample.particle_indices[particle_index + 1] as usize,
                sample.particle_indices[particle_index + 2] as usize,
            )
        } else {
            (
                sample.particle_indices[particle_index * 3] as usize,
                sample.particle_indices[particle_index * 3 + 1] as usize,
                sample.particle_indices[particle_index * 3 + 2] as usize,
            )
        };
        let (p0, v0) = skin_vertex(geometry, skin, data, &sample.weights_view, first);
        let (p1, v1) = skin_vertex(geometry, skin, data, &sample.weights_view, second);
        let (p2, v2) = skin_vertex(geometry, skin, data, &sample.weights_view, third);
        const ONE_THIRD: f32 = 1.0 / 3.0;
        let accumulator = (p0 + p1) + p2;
        *position = accumulator * ONE_THIRD;
        if self.initial_velocity_type == 0 {
            let normal_accumulator = (v0 + v1) + v2;
            let mut averaged = normal_accumulator * ONE_THIRD;
            super::particle_system::unitize(&mut averaged);
            let magnitude = velocity.length();
            *velocity = super::particle_system::scaled_to_length(averaged, magnitude);
        }
        if self.emission_type == 3 {
            let edge0 = p1 - p0;
            let edge1 = p2 - p0;
            let parameter = inverse_sqrt(crt_unit_random(rng));
            // Canon reuses the velocity slots as scratch vectors here:
            // first = v1 + edge1 * rand, then (first - edge0) scaled by
            // the rsqrt parameter around v0, offset by p0 and edge0.
            let first_result = v1 + edge1 * crt_unit_random(rng);
            let adjusted = first_result - edge0;
            let second_result = v0 + adjusted * parameter;
            let placed = second_result + p0;
            *position = placed + edge0;
        }
        self.compute_emitter_particle_transform(Some(geometry), position, velocity, rng);
        true
    }

    /// Ensures the geometry's skin instance has a partition: builds
    /// one from the skin data (at least 4 bones per partition) when
    /// missing. The partition construction itself is supplied by
    /// the skinning layer through `build_partition`, which receives
    /// the full construction argument set: the geometry, the skin
    /// data, the bones per partition, then 4, 0 and three false
    /// flags.
    pub fn ensure_skin_partition(
        slot: &mut EmitterGeometrySlot,
        build_partition: &dyn Fn(&MeshGeometryData, &SkinnedEmitterData, u32, u32, u32, bool, bool, bool) -> Option<SkinPartitionSet>,
    ) -> bool {
        let geometry = &slot.geometry;
        if !geometry.has_model_data {
            return false;
        }
        let skin = match &mut slot.skin_instance {
            Some(s) => s,
            None => return false,
        };
        if skin.partition.is_none() {
            let data = match &geometry.skinned_data {
                Some(d) => d,
                None => return false,
            };
            let mut bones_per_partition = data.bone_count;
            if bones_per_partition < 4 {
                bones_per_partition = 4;
            }
            let partition = build_partition(geometry, data, bones_per_partition, 4, 0, false, false, false);
            match partition {
                Some(p) => {
                    skin.partition = Some(p);
                    return true;
                }
                None => return false,
            }
        }
        false
    }

    /// The per-particle entry point: picks a geometry emitter by
    /// unit-random index, ensures its skin partition when it has
    /// skinned data but no partition yet, then dispatches on emission
    /// type (1/3 face, 2/4 edge, otherwise vertex), using the skinned
    /// variants when skinned data is present.
    pub fn update_emitter_sample<R: CanonRandom>(
        &mut self,
        position: &mut Vec3,
        velocity: &mut Vec3,
        rng: &mut R,
        build_partition: &dyn Fn(&MeshGeometryData, &SkinnedEmitterData, u32, u32, u32, bool, bool, bool) -> Option<SkinPartitionSet>,
    ) -> bool {
        let count = self.slots.len();
        if count == 0 {
            return false;
        }
        let mut index = (unit_random_f64(rng) * count as f64) as usize;
        if index == count {
            index = count - 1;
        }
        if index >= count {
            return false;
        }
        // Ensure the skin partition first (needs &mut access).
        let needs_partition = {
            let slot = &self.slots[index];
            slot.geometry.skinned_data.is_some()
                && matches!(&slot.skin_instance, Some(s) if s.partition.is_none())
        };
        if needs_partition {
            let mut slot = std::mem::take(&mut self.slots[index]);
            Self::ensure_skin_partition(&mut slot, build_partition);
            self.slots[index] = slot;
        }
        let slot = &self.slots[index];
        let geometry = &slot.geometry;
        let has_skin_data = geometry.skinned_data.is_some();
        match self.emission_type {
            1 | 3 => {
                if has_skin_data {
                    self.mesh_reconstruction_sample(slot, position, velocity, rng)
                } else {
                    self.emit_from_mesh(geometry, position, velocity, rng)
                }
            }
            2 | 4 => {
                if has_skin_data {
                    self.partition_sample(slot, position, velocity, rng)
                } else {
                    self.pick_emitter_particle(geometry, position, velocity, rng)
                }
            }
            _ => {
                if has_skin_data {
                    self.get_random_emitter_particle(slot, position, velocity, rng)
                } else {
                    self.pick_random_vertex(geometry, position, velocity, rng)
                }
            }
        }
    }

    /// Registers one geometry: appends it to the geometry array,
    /// and when it carries skin data, builds the parallel skin
    /// wrapper (reserved to the skin's bone count); a present
    /// stream-flags object gains bits 0x33, set last, after both
    /// array registrations.
    pub fn set_skin_geom(&mut self, mut geometry: MeshGeometryData) {
        let skin_data = geometry.skinned_data.take();
        if let Some(data) = &skin_data {
            self.skin_wrappers.push(SkinDataWrapper {
                reserved_bones: data.bone_count as usize,
            });
        }
        geometry.skinned_data = skin_data;
        self.slots.push(EmitterGeometrySlot {
            geometry,
            skin_instance: None,
        });
        self.geometry_count += 1;
        if let Some(slot) = self.slots.last_mut() {
            if let Some(flags) = &mut slot.geometry.stream_flags {
                *flags |= 0x33;
            }
        }
    }

    /// Link step: base link, then the geometry count as a link id;
    /// each loaded geometry is registered in order.
    pub fn link_object(&mut self, stream: &mut LinkStream, geometries: Vec<MeshGeometryData>) {
        self.base_link_calls += 1;
        let size = stream.get_link_id();
        if size != 0 {
            self.slots.reserve(size as usize);
            for geometry in geometries.into_iter().take(size as usize) {
                self.set_skin_geom(geometry);
            }
        }
    }

    /// Equivalence: base equality (which includes the emitter-object
    /// presence match below), equal geometry counts, per-geometry
    /// sub-object equality, equal velocity/emission types, and the
    /// emission axis (the canon axis compare is inverted, so equality
    /// is its negation). Geometry slots hold their geometry by value,
    /// so per-item presence is structural: both sides are present.
    pub fn is_equal(&self, other: &MeshEmitter, base_equal: bool) -> bool {
        if !base_equal {
            return false;
        }
        if self.emitter_object.is_some() != other.emitter_object.is_some() {
            return false;
        }
        if self.slots.len() != other.slots.len() {
            return false;
        }
        for (a, b) in self.slots.iter().zip(other.slots.iter()) {
            if !a.geometry.is_equal(&b.geometry) {
                return false;
            }
        }
        if self.initial_velocity_type != other.initial_velocity_type {
            return false;
        }
        if self.emission_type != other.emission_type {
            return false;
        }
        self.emission_axis == other.emission_axis
    }

    /// Destruction shell: the skin-wrapper array is released
    /// first, then the geometry array, then the base destruction
    /// runs (the conditional self-delete is ownership in the port).
    pub fn destroy(&mut self) {
        self.skin_wrappers.clear();
        self.slots.clear();
        self.geometry_count = 0;
        self.base_destroy_calls += 1;
    }

    /// Clone: a fresh emitter with the base members copied, arrays
    /// sized to the source counts, and velocity type, emission type
    /// and axis carried over.
    pub fn clone_emitter(&self) -> MeshEmitter {
        let mut clone = MeshEmitter::new();
        clone.base_clone_calls += 1;
        clone.emitter_object = self.emitter_object;
        clone.slots = self.slots.clone();
        clone.geometry_count = self.geometry_count;
        clone.skin_wrappers = self.skin_wrappers.clone();
        clone.initial_velocity_type = self.initial_velocity_type;
        clone.emission_type = self.emission_type;
        clone.emission_axis = self.emission_axis;
        clone.speed = self.speed;
        clone.speed_variation = self.speed_variation;
        clone.world = self.world;
        clone
    }

    /// Clone-items: the base clone-items call runs first and
    /// unconditionally, recorded on the clone process before any
    /// lookup. The output emitter is this emitter's own clone as
    /// recorded in the clone process's object map; canon looks it
    /// up once before the loop and never tests that lookup's
    /// success — the looked-up value is the registration target
    /// regardless (the map does not change during the loop, so
    /// consulting it at each registration yields that same value).
    /// When the map holds no clone of this emitter the output
    /// stays absent and is dereferenced at the first registration
    /// below: the unwrap panics exactly where the canon code
    /// dereferences the absent output, and with no present item
    /// the absent output is never used.
    /// The loop bound is the stored geometry count, re-read on
    /// every iteration and independent of the geometry array.
    /// Each array entry is named by the parallel geometry-id
    /// entry: a None entry is a null array entry and is skipped
    /// with no lookup and no registration. For a present
    /// entry, when the clone map holds a clone of its geometry,
    /// the mapped clone object itself is registered on the
    /// output; otherwise the original geometry is registered.
    pub fn clone_items(
        &self,
        process: &mut CloneProcess,
        self_id: u32,
        geometry_ids: &[Option<u32>],
    ) {
        process.base_clone_items_calls += 1;
        // The clone of this emitter is looked up before the loop
        // and the lookup's success is not tested; the looked-up
        // value is the registration target regardless.
        let _ = process.lookup_emitter_clone(self_id);
        let mut index: usize = 0;
        while index < usize::from(self.geometry_count) {
            let item_id = geometry_ids.get(index).copied().flatten();
            if let Some(item_id) = item_id {
                if let Some(slot) = self.slots.get(index) {
                    let geometry = match process.lookup_geometry_clone(item_id) {
                        Some(clone) => clone.clone(),
                        None => slot.geometry.clone(),
                    };
                    let output = process
                        .lookup_emitter_clone_mut(self_id)
                        .expect("clone-items registers on the clone of this emitter");
                    output.set_skin_geom(geometry);
                }
            }
            index += 1;
        }
    }

    /// Viewer strings: base strings, the emitter name header, one
    /// entry per emitter object, the emission and velocity type
    /// names, and the emission axis components.
    pub fn get_viewer_strings(
        &self,
        strings: &mut ViewerStrings,
        emitter_name: &str,
        object_names: &[Option<String>],
    ) {
        self.base_viewer_strings(strings);
        strings.add(emitter_name.to_string());
        for name in object_names.iter().take(self.slots.len()) {
            if let Some(name) = name {
                strings.add(super::particle_system::viewer_string_text(
                    "Emitter Object",
                    name,
                ));
            }
        }
        let emission = match self.emission_type {
            0 => "NI_EMIT_FROM_VERTICES",
            1 => "NI_EMIT_FROM_FACE_CENTER",
            2 => "NI_EMIT_FROM_EDGE_CENTER",
            3 => "NI_EMIT_FROM_FACE_SURFACE",
            4 => "NI_EMIT_FROM_EDGE_SURFACE",
            _ => "UNKNOWN!!!",
        };
        if self.emission_type > 4 {
            strings.add_axis(super::particle_system::viewer_string_text(
                "m_eEmissionType",
                emission,
            ));
        } else {
            strings.add(super::particle_system::viewer_string_text(
                "m_eEmissionType",
                emission,
            ));
        }
        let velocity = match self.initial_velocity_type {
            0 => "NI_VELOCITY_USE_NORMALS",
            1 => "NI_VELOCITY_USE_RANDOM",
            2 => "NI_VELOCITY_USE_DIRECTION",
            _ => "UNKNOWN!!!",
        };
        strings.add(super::particle_system::viewer_string_text(
            "m_eInitVelocityType",
            velocity,
        ));
        strings.add_axis(super::particle_system::viewer_string_float(
            "m_kEmissionAxis.x",
            self.emission_axis.x,
        ));
        strings.add_axis(super::particle_system::viewer_string_float(
            "m_kEmissionAxis.y",
            self.emission_axis.y,
        ));
        strings.add_axis(super::particle_system::viewer_string_float(
            "m_kEmissionAxis.z",
            self.emission_axis.z,
        ));
    }

    fn base_viewer_strings(&self, strings: &mut ViewerStrings) {
        strings.add("NiPSysVolumeEmitter".to_string());
    }
}

/// Save body for the emitter-object list form: base save, the object
/// count, one link id per object, then the two float values and the
/// tint colour.
pub fn save_binary_emitter_objects(
    sink: &mut SaveSink,
    objects: &[u32],
    value0: f32,
    value1: f32,
    tint: [f32; 4],
) {
    sink.base_save_calls += 1;
    sink.write_u16(objects.len() as u16);
    for object in objects {
        sink.save_link(Some(*object));
    }
    sink.write_f32(value0);
    sink.write_f32(value1);
    sink.write_color4(tint);
}

/// Load body for the mesh emitter form: base (volume emitter) load,
/// stream-state reset, then the velocity type, emission type, and
/// emission axis read in order.
pub fn load_binary_mesh_emitter(
    bytes: &[u8],
    cursor: &mut usize,
    base_load_calls: &mut u32,
    reset_state_calls: &mut u32,
) -> Option<(u32, u32, Vec3)> {
    *base_load_calls += 1;
    *reset_state_calls += 1;
    let read_u32 = |bytes: &[u8], cursor: &mut usize| -> Option<u32> {
        let b = bytes.get(*cursor..*cursor + 4)?;
        *cursor += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let read_f32 = |bytes: &[u8], cursor: &mut usize| -> Option<f32> {
        let b = bytes.get(*cursor..*cursor + 4)?;
        *cursor += 4;
        Some(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let velocity_type = read_u32(bytes, cursor)?;
    let emission_type = read_u32(bytes, cursor)?;
    let axis = Vec3::new(
        read_f32(bytes, cursor)?,
        read_f32(bytes, cursor)?,
        read_f32(bytes, cursor)?,
    );
    Some((velocity_type, emission_type, axis))
}
