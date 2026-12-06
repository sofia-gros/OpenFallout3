// Worldspace record load. Canon address in comments: 0x00505020. File is a seam trait; dispatch exact.

pub trait WorldFile {
    fn record_type(&mut self) -> u8;
    fn offset_mode(&mut self) -> bool;
    fn offset(&mut self) -> u32;
    fn next_chunk(&mut self) -> u32; // 0 ends loop
    fn chunk_size(&mut self) -> u32;
    fn read_u32(&mut self) -> u32;
    fn read_u16(&mut self) -> u16;
    fn read_bytes(&mut self, n: usize) -> Vec<u8>;
    fn endian_required(&mut self) -> bool;
    fn advance(&mut self) -> bool;
    fn seam_call(&mut self, name: &str);
}

#[derive(Default)]
pub struct World {
    pub editor_id: Vec<u8>,
    pub flags4c: u8,
    pub encounter_zone: u32,
    pub climate: u32,
    pub image_space: u32,
    pub water_noise: u32,
    pub water_type: u32,
    pub water_height: f32,
    pub parent: u32,
    pub field4e: u16,
    pub default_land_height: f32,
    pub default_water_height: f32,
    pub map_data: Vec<u8>,
    pub map_offset: Vec<u8>,
    pub music: u32,
    pub canopy_path: Vec<u8>,
    pub water_noise_path: Vec<u8>,
    pub first_point: (f32, f32),
    pub end_point: (f32, f32),
    pub offsets: Vec<u32>,
    pub offset_minimum: (f32, f32),
    pub offset_maximum: (f32, f32),
    pub offset_record_offset: u32,
    pub impact_created: bool,
    pub cell_map_size: Option<u32>,
    pub calls: Vec<String>,
}

fn swap32(v: u32) -> u32 { v.swap_bytes() }
fn read_point(f: &mut dyn WorldFile) -> (f32, f32) {
    let b = f.read_bytes(8);
    let mut x = f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let mut y = f32::from_le_bytes([b[4], b[5], b[6], b[7]]);
    if f.endian_required() {
        x = f32::from_bits(x.to_bits().swap_bytes());
        y = f32::from_bits(y.to_bits().swap_bytes());
    }
    (x, y)
}

// 0x00505020
pub fn load_worldspace(
    w: &mut World,
    f: &mut dyn WorldFile,
    cell_map_count: u32,
    small_world: bool,
    large_map_flag: bool, // seam callee at 0x004543f0
) -> bool {
    if f.record_type() != 0x41 {
        return false;
    }
    if f.offset_mode() {
        w.offset_record_offset = f.offset();
    }
    f.seam_call("init_a");
    f.seam_call("init_b0");
    loop {
        let chunk = f.next_chunk();
        if chunk == 0 {
            break;
        }
        match chunk {
            0x44494445 => {
                w.editor_id = f.read_bytes(0x200);
                w.calls.push("set_editor_id".into());
            }
            0x444e424f => f.seam_call("load_bounds"),
            0x4e4f4349 => f.seam_call("load_icon"),
            0x4c4c5546 => f.seam_call("load_full"),
            0x41544144 => {
                if f.chunk_size() == 4 {
                    let flags = f.read_u32();
                    w.flags4c = flags as u8;
                } else {
                    let b = f.read_bytes(1);
                    w.flags4c = b[0];
                }
            }
            0x5453464f => {
                let size = f.chunk_size();
                if size != 0 {
                    let count = (size >> 2) as usize;
                    let b = f.read_bytes(count * 4);
                    let mut v: Vec<u32> = (0..count)
                        .map(|i| u32::from_le_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]]))
                        .collect();
                    if f.endian_required() {
                        for x in v.iter_mut() {
                            *x = swap32(*x);
                        }
                    }
                    w.offsets = v;
                }
            }
            0x4e5a4558 => w.encounter_zone = f.read_u32(),
            0x4d414e43 => w.climate = f.read_u32(),
            0x4d414e49 => w.image_space = f.read_u32(),
            0x324d414e => w.water_noise = f.read_u32(),
            0x334d414e => w.water_type = f.read_u32(),
            0x344d414e => {
                let bits = f.read_u32();
                w.water_height = f32::from_bits(bits);
            }
            0x4d414e57 => {
                w.parent = f.read_u32();
                w.field4e = 0xffff;
            }
            0x4d414e50 => w.field4e = f.read_u16(),
            0x4d414e44 => {
                let (x, y) = read_point(f);
                w.default_land_height = x;
                w.default_water_height = y;
            }
            0x4d414e4d => {
                w.map_data = f.read_bytes(16);
                if f.endian_required() {
                    f.seam_call("map_data_swap");
                }
            }
            0x4d414e4f => {
                w.map_offset = f.read_bytes(12);
                if f.endian_required() {
                    f.seam_call("map_offset_swap");
                }
            }
            0x4d414e53 => {
                let _ = f.read_u32();
            }
            0x4d414e5a => w.music = f.read_u32(),
            0x46504d49 | 0x53504d49 => {
                if !w.impact_created {
                    w.impact_created = true;
                    w.calls.push("create_impact".into());
                }
                f.seam_call("impact_load");
            }
            0x4d414e4e => {
                let size = f.chunk_size() as usize;
                if size != 0 {
                    w.canopy_path = f.read_bytes(size);
                }
            }
            0x4d414e58 => {
                let size = f.chunk_size() as usize;
                if size != 0 {
                    w.water_noise_path = f.read_bytes(size);
                }
            }
            0x304d414e => {
                let v = read_point(f);
                w.first_point = (component_min(w.first_point.0, v.0), component_min(w.first_point.1, v.1));
                if f.offset_mode() {
                    w.offset_minimum = v;
                }
            }
            0x394d414e => {
                let v = read_point(f);
                w.end_point = (component_max(w.end_point.0, v.0), component_max(w.end_point.1, v.1));
                if f.offset_mode() {
                    w.offset_maximum = v;
                }
            }
            _ => {}
        }
        if !f.advance() {
            break;
        }
    }
    if cell_map_count == 0 && !small_world {
        w.cell_map_size = Some(if large_map_flag { 7001 } else { 701 });
    }
    true
}
// seam callees at 0x0090d870 / 0x00401e20 (min/max semantics held for verification)
fn component_min(a: f32, b: f32) -> f32 { if a < b { a } else { b } }
fn component_max(a: f32, b: f32) -> f32 { if a > b { a } else { b } }

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake {
        ty: u8,
        chunks: std::collections::VecDeque<u32>,
        sizes: std::collections::VecDeque<u32>,
        u32s: std::collections::VecDeque<u32>,
        bytes: std::collections::VecDeque<Vec<u8>>,
    }
    impl WorldFile for Fake {
        fn record_type(&mut self) -> u8 { self.ty }
        fn offset_mode(&mut self) -> bool { false }
        fn offset(&mut self) -> u32 { 0 }
        fn next_chunk(&mut self) -> u32 { self.chunks.pop_front().unwrap_or(0) }
        fn chunk_size(&mut self) -> u32 { self.sizes.pop_front().unwrap_or(0) }
        fn read_u32(&mut self) -> u32 { self.u32s.pop_front().unwrap_or(0) }
        fn read_u16(&mut self) -> u16 { 0 }
        fn read_bytes(&mut self, _n: usize) -> Vec<u8> { self.bytes.pop_front().unwrap_or_default() }
        fn endian_required(&mut self) -> bool { false }
        fn advance(&mut self) -> bool { true }
        fn seam_call(&mut self, _n: &str) {}
    }
    #[test]
    fn dispatch() {
        let mut fake = Fake { ty: 0x42, chunks: Default::default(), sizes: Default::default(), u32s: Default::default(), bytes: Default::default() };
        let mut w = World::default();
        assert!(!load_worldspace(&mut w, &mut fake, 0, false, false));
        let mut fake = Fake {
            ty: 0x41,
            chunks: vec![0x4e5a4558, 0x344d414e, 0x4d414e57, 0].into(),
            sizes: Default::default(),
            u32s: vec![77, 2.5f32.to_bits(), 9].into(),
            bytes: Default::default(),
        };
        let mut w = World::default();
        assert!(load_worldspace(&mut w, &mut fake, 0, false, false));
        assert_eq!(w.encounter_zone, 77);
        assert_eq!(w.water_height, 2.5);
        assert_eq!(w.parent, 9);
        assert_eq!(w.field4e, 0xffff);
        assert_eq!(w.cell_map_size, Some(701));
    }
}
