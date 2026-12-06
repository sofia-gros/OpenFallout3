//! Band G: skinned geometry build 0x005b0990.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Mat3 {
    pub m: [f32; 9],
}

#[derive(Clone, Copy, Default)]
pub struct Transform {
    pub rotate: Mat3,
    pub translate: Vec3,
    pub scale: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct PaletteEntry {
    pub a: u8,
    pub b: u8,
    pub index: u16,
}

// ---- 0x005b0990: build skinned geometry ----------------------------------
// Trace: create the geometry (triangle count = index_count / 3), name
// it with the global name seam, create and attach a shader property;
// the provider's first object, when it passes the kind test, is stored
// in the property's node field. Skin data is created from the source's
// bone count, the parameter and the root-parent-to-skin transform; the
// bone array is copied element by element. Palette: with a partition,
// its count is used; otherwise bits of the owner bitfield are walked
// (bit starts at 2 and doubles, 15 slots). Entries are (1, 1, palette or
// selected index). The skin is created; with a partition it is assigned
// directly, otherwise a partition is built (arguments 0x12, 4, 1, 0, 0,
// 0) and on failure both partition and skin are destroyed. Finally the
// geometry takes the source transform (scale through fabs of the double
// value), the world transform, update and refresh seams run, a mark seam
// runs, and the owner stores the geometry and the source id.
pub trait SkinSeams {
    fn create_geometry(&mut self, vertex_count: u16, triangle_count: u16) -> u32;
    fn name_geometry(&mut self, geometry: u32);
    fn create_property(&mut self) -> u32;
    fn attach_property(&mut self, geometry: u32, property: u32);
    fn set_property_float(&mut self, property: u32, value: f32);
    fn provider_first_object(&mut self) -> u32;
    fn object_is_skin_kind(&mut self, object: u32) -> bool;
    fn set_property_node(&mut self, property: u32, node: u32);
    fn bone_count(&mut self) -> i32;
    fn root_parent_to_skin(&mut self) -> Transform;
    fn bones(&mut self) -> Vec<u32>;
    fn root_parent(&mut self) -> u32;
    fn create_skin_data(&mut self, bone_count: i32, param: u32, transform: Transform) -> u32;
    fn create_skin(&mut self, data: u32, root_parent: u32, bones: &[u32], entries: &[PaletteEntry]) -> u32;
    fn create_partition(&mut self) -> u32;
    fn partition_build(&mut self, partition: u32, geometry: u32, data: u32) -> bool;
    fn geometry_model(&mut self, geometry: u32) -> u32;
    fn assign_skin_partition(&mut self, skin: u32, partition: u32);
    fn set_geometry_skin(&mut self, geometry: u32, skin: u32);
    fn destroy(&mut self, object: u32);
    fn source_transform(&mut self) -> Transform;
    fn source_world_transform(&mut self) -> Transform;
    fn set_geometry_transform(&mut self, geometry: u32, local: Transform, world: Transform);
    fn update_geometry(&mut self, geometry: u32);
    fn refresh_geometry(&mut self, geometry: u32);
    fn mark_geometry(&mut self, geometry: u32);
}

pub struct SkinOwner {
    pub bitfield: u32, // +0x60: palette bit source
    pub geometry: u32, // +0x1c
    pub source: u32,   // +0x2c (stored back into +0x20)
    pub stored_source: u32,
}

pub struct PartitionInfo {
    pub id: u32,
    pub count: i32,
}

pub fn build_skinned_geometry<S: SkinSeams>(
    owner: &mut SkinOwner,
    vertex_count: u16,
    index_count: u16,
    partition: Option<PartitionInfo>,
    palette: Option<&[u16]>,
    param: u32,
    seams: &mut S,
) {
    let geometry = seams.create_geometry(vertex_count, index_count / 3);
    seams.name_geometry(geometry);
    let property = seams.create_property();
    seams.attach_property(geometry, property);
    seams.set_property_float(property, 1.0);
    let found = seams.provider_first_object();
    if seams.object_is_skin_kind(found) {
        seams.set_property_node(property, found);
    }
    let bone_count = seams.bone_count();
    let skin_transform = seams.root_parent_to_skin();
    let data = seams.create_skin_data(bone_count, param, skin_transform);
    let bones = seams.bones();
    let palette_count: i32;
    let mut selected = [0u16; 15];
    if let Some(p) = &partition {
        palette_count = p.count;
    } else {
        let mut count = 0i32;
        let mut bit: u32 = 2;
        for i in 0..15u32 {
            if bit & owner.bitfield != 0 {
                selected[count as usize] = i as u16;
                count += 1;
            }
            bit += bit;
        }
        palette_count = count;
    }
    let mut entries: Vec<PaletteEntry> = Vec::new();
    for i in 0..palette_count {
        let index = match palette {
            Some(p) => p[i as usize],
            None => selected[i as usize],
        };
        entries.push(PaletteEntry {
            a: 1,
            b: 1,
            index,
        });
    }
    let root_parent = seams.root_parent();
    let skin = seams.create_skin(data, root_parent, &bones, &entries);
    if let Some(p) = &partition {
        seams.assign_skin_partition(skin, p.id);
        seams.set_geometry_skin(geometry, skin);
    } else {
        let part = seams.create_partition();
        if seams.partition_build(part, geometry, data) {
            seams.assign_skin_partition(skin, part);
            seams.set_geometry_skin(geometry, skin);
        } else {
            seams.destroy(part);
            seams.destroy(skin);
        }
    }
    let local = seams.source_transform();
    let world = seams.source_world_transform();
    let mut local_scaled = local;
    local_scaled.scale = (local.scale as f64).abs() as f32;
    seams.set_geometry_transform(geometry, local_scaled, world);
    seams.update_geometry(geometry);
    seams.refresh_geometry(geometry);
    seams.mark_geometry(geometry);
    owner.geometry = geometry;
    owner.stored_source = owner.source;
}
