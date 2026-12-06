//! Band A: save/load functions 0x005a6b70, 0x005b3ef0, 0x005b4110.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RecordInfo {
    pub form_id: u32,
    pub version: u8,
    pub flags: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BlockReport {
    BadHeaderWithRecord(RecordInfo),
    BadHeaderNoRecord(u8), // current version
    OverrunWithRecord(u32, RecordInfo),
    UnderrunWithRecord(u32, RecordInfo),
    OverrunNoRecord(u32, u8),
    UnderrunNoRecord(u32, u8),
}

/// Byte-stream seam shared shape for the block functions: a cursor over a
/// byte buffer with a mode flag, a current record and a report sink.
pub trait BlockStream {
    fn block_mode(&mut self) -> bool;
    fn read_bytes(&mut self, out: &mut [u8]);
    fn write_bytes(&mut self, data: &[u8]);
    fn position(&mut self) -> u32;
    fn record(&mut self) -> Option<RecordInfo>;
    fn version(&mut self) -> u8;
    fn report(&mut self, report: BlockReport);
    fn patch_u16_at(&mut self, offset: u32, value: u16);
}

pub const BLOCK_TAG: u32 = 0x424c4f4b;

// ---- 0x005a6b70: package block load --------------------------------------
// Trace: in block mode, read a u32 marker; on mismatch report (with the
// current record when present). block_start = stream position; read the
// u16 block size. Then read 12 bytes over the package fields, read one
// flags byte through the separate file reader, create+load the location
// sub-object when flags&1 and the target sub-object when flags&2 (in that
// order), read the u32 flags18 field, and in block mode compare the end
// position against block_start+block_size, reporting over/underrun.
pub trait PackageLoadSeams: BlockStream {
    fn read_file_byte(&mut self) -> u8;
    fn create_location(&mut self);
    fn load_location(&mut self);
    fn create_target(&mut self);
    fn load_target(&mut self);
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct PackageFields {
    pub package_flags: u32,
    pub package_type: u8,
    pub type_flags: u8,
    pub behavior: u16,
    pub schedule: u32,
    pub flags18: u32,
    pub has_location: bool,
    pub has_target: bool,
}

pub fn package_load<S: PackageLoadSeams>(seams: &mut S) -> PackageFields {
    let mut out = PackageFields::default();
    let mut block_size: u16 = 0;
    let mut block_start: u32 = 0;
    if seams.block_mode() {
        let mut marker_bytes = [0u8; 4];
        seams.read_bytes(&mut marker_bytes);
        let marker = u32::from_le_bytes(marker_bytes);
        if marker != BLOCK_TAG {
            match seams.record() {
                Some(rec) => seams.report(BlockReport::BadHeaderWithRecord(rec)),
                None => {
                    let v = seams.version();
                    seams.report(BlockReport::BadHeaderNoRecord(v));
                }
            }
        }
        block_start = seams.position();
        let mut size_bytes = [0u8; 2];
        seams.read_bytes(&mut size_bytes);
        block_size = u16::from_le_bytes(size_bytes);
    }
    let mut raw = [0u8; 12];
    seams.read_bytes(&mut raw);
    out.package_flags = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
    out.package_type = raw[4];
    out.type_flags = raw[5];
    out.behavior = u16::from_le_bytes([raw[6], raw[7]]);
    out.schedule = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]);
    let flags = seams.read_file_byte();
    if flags & 1 != 0 {
        seams.create_location();
        seams.load_location();
        out.has_location = true;
    }
    if flags & 2 != 0 {
        seams.create_target();
        seams.load_target();
        out.has_target = true;
    }
    let mut f18 = [0u8; 4];
    seams.read_bytes(&mut f18);
    out.flags18 = u32::from_le_bytes(f18);
    if seams.block_mode() {
        let end = seams.position();
        let limit = block_start + block_size as u32;
        match seams.record() {
            Some(rec) => {
                if end > limit {
                    seams.report(BlockReport::OverrunWithRecord(end - limit, rec));
                } else if end < limit {
                    seams.report(BlockReport::UnderrunWithRecord(limit - end, rec));
                }
            }
            None => {
                if end > limit {
                    let v = seams.version();
                    seams.report(BlockReport::OverrunNoRecord(end - limit, v));
                } else if end < limit {
                    let v = seams.version();
                    seams.report(BlockReport::UnderrunNoRecord(limit - end, v));
                }
            }
        }
    }
    out
}

// ---- 0x005b3ef0: particle temp-effect save -------------------------------
// Trace: in block mode write the tag and a u16 placeholder (its offset is
// remembered). Run the base save, write the path length byte and the path
// bytes, convert the rotation to a quaternion (seam) and write it (16
// bytes), write the position (12 bytes) and scale (4 bytes), write the
// child count (u16; 0 when the object does not cast to a node), run the
// child-scale routine when the count is nonzero, optionally emit the debug
// record report, and finally patch the placeholder with
// cursor - size_offset (u16 truncation).
pub trait ParticleSaveSeams: BlockStream {
    fn base_save(&mut self);
    fn quaternion_from_rotation(&mut self, rotation: &[f32; 9]) -> [f32; 4];
    fn cast_node(&mut self) -> bool;
    fn child_count(&mut self) -> u16;
    fn apply_child_scale(&mut self, constant: f32);
    fn child_scale_constant(&mut self) -> f32;
    fn debug_enabled(&mut self) -> bool;
    fn debug_report(&mut self, size: u32, rec: RecordInfo);
}

pub struct ParticleSaveData {
    pub rotation: [f32; 9],
    pub position: [f32; 3],
    pub scale: f32,
    pub path: Vec<u8>,
}

pub fn particle_save<S: ParticleSaveSeams>(data: &ParticleSaveData, seams: &mut S) {
    let start = seams.position();
    let mut size_offset: u32 = 0;
    if seams.block_mode() {
        seams.write_bytes(&BLOCK_TAG.to_le_bytes());
        size_offset = seams.position();
        seams.write_bytes(&0u16.to_le_bytes());
    }
    seams.base_save();
    let length = data.path.len() as u8;
    seams.write_bytes(&[length]);
    seams.write_bytes(&data.path);
    let quat = seams.quaternion_from_rotation(&data.rotation);
    for component in quat {
        seams.write_bytes(&component.to_le_bytes());
    }
    for component in data.position {
        seams.write_bytes(&component.to_le_bytes());
    }
    seams.write_bytes(&data.scale.to_le_bytes());
    let mut count: u16 = 0;
    if seams.cast_node() {
        count = seams.child_count();
    }
    seams.write_bytes(&count.to_le_bytes());
    if count != 0 {
        let c = seams.child_scale_constant();
        seams.apply_child_scale(c);
    }
    if seams.debug_enabled() {
        if let Some(rec) = seams.record() {
            let end = seams.position();
            seams.debug_report(end - start, rec);
        }
    }
    if seams.block_mode() {
        let value = (seams.position() - size_offset) as u16;
        seams.patch_u16_at(size_offset, value);
    }
}

// ---- 0x005b4110: particle temp-effect load (returns success) -------------
// Trace: block header handling mirrors 0x005a6b70 (report formats differ
// only in the message string, kept inside the report seam). The base load
// result gates the scene work. Reads: name length byte + name bytes into a
// zeroed 260-byte buffer, transform (0x10 bytes), position (0xc), scale
// (4), flag (2). On success path: load the scene model for the name; if a
// root is found, set the node handle; if the node is present, fetch the
// scene link, adopt its name as the filename, set position/rotation/scale
// on the node, attach it to the cell attachment in an available slot,
// refresh it, update it with time = tick / 1000.0, run the post-update
// routine, and when the flag is nonzero resolve the child object (failure
// clears success). When success is false and the flag is nonzero, skip
// that many stream units (seam). Block tail check as in 0x005a6b70.
pub trait ParticleLoadSeams: BlockStream {
    fn base_load(&mut self) -> bool;
    fn load_scene_root(&mut self, name: &[u8]) -> bool;
    fn set_node_handle(&mut self);
    fn node_present(&mut self) -> bool;
    fn fetch_scene_link(&mut self, name: &[u8]);
    fn link_name(&mut self) -> Vec<u8>;
    fn transform_to_matrix(&mut self, transform: &[u8; 16]) -> [f32; 9];
    fn node_set_position(&mut self, position: [f32; 3]);
    fn node_set_rotation(&mut self, rotation: [f32; 9]);
    fn node_set_scale(&mut self, scale: f32);
    fn attach_to_cell(&mut self);
    fn node_refresh(&mut self);
    fn node_update(&mut self, time: f32);
    fn post_update(&mut self);
    fn resolve_child(&mut self) -> bool;
    fn apply_child_scale(&mut self, constant: f32);
    fn skip_units(&mut self, count: u16);
    fn tick_count(&mut self) -> u32;
}

pub struct ParticleLoadOut {
    pub success: bool,
    pub filename: Vec<u8>,
}

pub fn particle_load<S: ParticleLoadSeams>(seams: &mut S) -> ParticleLoadOut {
    let mut success = true;
    let mut block_size: u16 = 0;
    let mut block_start: u32 = 0;
    let mut filename: Vec<u8> = Vec::new();
    if seams.block_mode() {
        let mut marker_bytes = [0u8; 4];
        seams.read_bytes(&mut marker_bytes);
        if u32::from_le_bytes(marker_bytes) != BLOCK_TAG {
            if let Some(rec) = seams.record() {
                seams.report(BlockReport::BadHeaderWithRecord(rec));
            }
        }
        block_start = seams.position();
        let mut size_bytes = [0u8; 2];
        seams.read_bytes(&mut size_bytes);
        block_size = u16::from_le_bytes(size_bytes);
    }
    success = seams.base_load();
    let mut len_byte = [0u8; 1];
    seams.read_bytes(&mut len_byte);
    let mut name_buffer = [0u8; 0x104];
    let name_len = len_byte[0] as usize;
    seams.read_bytes(&mut name_buffer[..name_len]);
    let name = &name_buffer[..name_len];
    let mut transform = [0u8; 0x10];
    seams.read_bytes(&mut transform);
    let rotation = seams.transform_to_matrix(&transform);
    let mut pos_bytes = [0u8; 0xc];
    seams.read_bytes(&mut pos_bytes);
    let mut position = [0f32; 3];
    for (i, chunk) in pos_bytes.chunks_exact(4).enumerate() {
        position[i] = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    let mut scale_bytes = [0u8; 4];
    seams.read_bytes(&mut scale_bytes);
    let scale = f32::from_le_bytes(scale_bytes);
    let mut flag_bytes = [0u8; 2];
    seams.read_bytes(&mut flag_bytes);
    let flag = u16::from_le_bytes(flag_bytes);
    if success {
        if seams.load_scene_root(name) {
            seams.set_node_handle();
            if seams.node_present() {
                seams.fetch_scene_link(name);
                filename = seams.link_name();
                seams.node_set_position(position);
                seams.node_set_rotation(rotation);
                seams.node_set_scale(scale);
                seams.attach_to_cell();
                seams.node_refresh();
                let time = seams.tick_count() as f32 / 1000.0f32;
                seams.node_update(time);
                seams.post_update();
                if flag != 0 {
                    if seams.resolve_child() {
                        seams.apply_child_scale(-1.0f32);
                    } else {
                        success = false;
                    }
                }
            } else {
                success = false;
            }
        } else {
            success = false;
        }
    }
    if !success && flag != 0 {
        seams.skip_units(flag);
    }
    if seams.block_mode() {
        let end = seams.position();
        let limit = block_start + block_size as u32;
        match seams.record() {
            Some(rec) => {
                if end > limit {
                    seams.report(BlockReport::OverrunWithRecord(end - limit, rec));
                } else if end < limit {
                    seams.report(BlockReport::UnderrunWithRecord(limit - end, rec));
                }
            }
            None => {
                if end > limit {
                    let v = seams.version();
                    seams.report(BlockReport::OverrunNoRecord(end - limit, v));
                } else if end < limit {
                    let v = seams.version();
                    seams.report(BlockReport::UnderrunNoRecord(limit - end, v));
                }
            }
        }
    }
    ParticleLoadOut { success, filename }
}
