//! Weapon package serialization, triangle/line intersection scan,
//! packet saving with swap-back, dialogue comparison and loading,
//! surface height tests, typed pointer collection and naming.

use crate::wv_b11::m12::DialogueSaveBuffer;

// ---- worker weapon package serialization ----

pub struct WorkerWeapon {
    pub field_00: u32,
    pub use_target: Option<u64>,
    pub target_location: Option<u64>,
    pub flag1: bool,
    pub flag2: bool,
    pub flag3: bool,
    pub flag4: bool,
    pub flag5: bool,
    pub flag6: bool,
    pub value1: u16,
    pub value2: u16,
    pub value3: u16,
    pub float1: f32,
    pub float2: f32,
    pub weapon: Option<u64>,
}

impl WorkerWeapon {
    pub fn save_to(
        &self,
        buffer: &mut dyn DialogueSaveBuffer,
        save_target: &mut dyn FnMut(u64, &mut dyn DialogueSaveBuffer),
        save_location: &mut dyn FnMut(u64, &mut dyn DialogueSaveBuffer),
    ) {
        buffer.write_bytes(&(self.flag1 as u8).to_ne_bytes());
        buffer.write_bytes(&(self.flag2 as u8).to_ne_bytes());
        buffer.write_bytes(&(self.flag3 as u8).to_ne_bytes());
        buffer.write_bytes(&(self.flag4 as u8).to_ne_bytes());
        buffer.write_bytes(&(self.flag5 as u8).to_ne_bytes());
        buffer.write_bytes(&(self.flag6 as u8).to_ne_bytes());
        buffer.write_bytes(&self.value1.to_ne_bytes());
        buffer.write_bytes(&self.value2.to_ne_bytes());
        buffer.write_bytes(&self.value3.to_ne_bytes());
        buffer.write_bytes(&self.float1.to_ne_bytes());
        buffer.write_bytes(&self.float2.to_ne_bytes());
        buffer.write_form(self.weapon);
        let p = self.use_target.is_some();
        buffer.write_bytes(&(p as u8).to_ne_bytes());
        if p {
            save_target(self.use_target.unwrap(), buffer);
        }
        let has_location = self.target_location.is_some();
        buffer.write_bytes(&(has_location as u8).to_ne_bytes());
        if has_location {
            save_location(self.target_location.unwrap(), buffer);
        }
    }
}

// ---- triangle edge versus line intersection scan ----

pub struct LineHit {
    pub status: u32,
    pub edge: i32,
    pub point: [i32; 3],
}

pub struct LineMesh {
    pub fields: [u32; 11],
    pub vertices: Vec<[f32; 3]>,
    pub field_30: u32,
    pub field_34: u32,
    pub field_38: u32,
    pub triangles: Vec<u16>,
}

impl LineMesh {
    pub fn intersect_line(
        &self,
        index: u16,
        ignore_edge: i32,
        line_a: &[f32; 3],
        line_b: &[f32; 3],
        segment_test: &mut dyn FnMut(&[f32; 3], &[f32; 3], &[f32; 3], &[f32; 3], &mut [i32; 3]) -> bool,
    ) -> LineHit {
        let t = index as usize * 8;
        let points = [
            self.vertices[self.triangles[t] as usize],
            self.vertices[self.triangles[t + 1] as usize],
            self.vertices[self.triangles[t + 2] as usize],
        ];
        let mut result = LineHit {
            status: 0,
            edge: -1,
            point: [0; 3],
        };
        for i in 0..3i32 {
            if i == ignore_edge {
                continue;
            }
            let mut next = i + 1;
            if next == 3 {
                next = 0;
            }
            let first = &points[i as usize];
            let second = &points[next as usize];
            if first[0] != second[0] || first[1] != second[1] || first[2] != second[2] {
                if segment_test(first, second, line_a, line_b, &mut result.point) {
                    result.status = 3;
                    result.edge = i;
                    return result;
                }
            }
        }
        result.status = 0;
        result.edge = -1;
        result
    }
}

// ---- packet save: build, optional swap, write, swap back, sub-record ----

#[derive(Clone, Copy)]
pub struct SavePacket {
    pub a: f32,
    pub id: u32,
    pub pair: u32,
    pub b: f32,
    pub extra: u32,
    pub word: u32,
}

fn swap_u32(v: &mut u32) {
    *v = v.swap_bytes();
}

fn swap_f32(v: &mut f32) {
    *v = f32::from_bits(v.to_bits().swap_bytes());
}

pub struct PacketOwner {
    pub field_00: i32,
    pub value_04: f32,
    pub form_id: Option<u32>,
    pub sub: Option<u64>,
    pub byte_10: u8,
    pub byte_11: u8,
    pub word_12: u16,
    pub value_14: f32,
    pub byte_18: u8,
    pub byte_19: u8,
    pub word_1a: u16,
    pub field_1c: u32,
}

impl PacketOwner {
    pub fn save_packet(
        &self,
        swap_enabled: bool,
        write: &mut dyn FnMut(u32, &SavePacket),
        save_sub: &mut dyn FnMut(u64, u32),
    ) {
        let mut p = SavePacket {
            a: 0.0,
            id: 0,
            pair: 0,
            b: 0.0,
            extra: 0,
            word: 0,
        };
        p.a = self.value_04;
        p.pair = (p.pair & !0xff) | self.byte_10 as u32;
        p.pair = (p.pair & !0xff00) | ((self.byte_11 as u32) << 8);
        p.b = self.value_14;
        p.extra = (p.extra & !0xff) | self.byte_18 as u32;
        p.word = self.field_1c;
        if let Some(id) = self.form_id {
            p.id = id;
        }
        if swap_enabled {
            swap_f32(&mut p.a);
            swap_u32(&mut p.id);
            swap_u32(&mut p.word);
            swap_f32(&mut p.b);
        }
        write(0x4444_4b50, &p);
        if swap_enabled {
            swap_f32(&mut p.a);
            swap_u32(&mut p.id);
            swap_u32(&mut p.word);
            swap_f32(&mut p.b);
        }
        if let Some(sub) = self.sub {
            save_sub(sub, 0x3244_4c50);
        }
    }
}

// ---- dialogue package comparison ----

pub trait LocationCompare {
    fn differs(&mut self, other: Option<&mut Self>) -> bool;
}

pub struct DialogueCompare<L: LocationCompare> {
    pub is_dialogue: bool,
    pub first_float: f32,
    pub topic: Option<u64>,
    pub target_location: Option<L>,
    pub first_flag: u8,
    pub following_flag: u8,
    pub float_value: f32,
    pub third_flag: u8,
    pub trailing: i32,
}

impl<L: LocationCompare> DialogueCompare<L> {
    pub fn differs_from(&mut self, other: Option<&mut DialogueCompare<L>>) -> bool {
        let other = match other {
            Some(o) if o.is_dialogue => o,
            _ => return true,
        };
        if self.first_float != other.first_float {
            return true;
        }
        if self.float_value != other.float_value {
            return true;
        }
        if self.first_flag != other.first_flag {
            return true;
        }
        if self.topic != other.topic {
            return true;
        }
        if let Some(location) = &mut self.target_location {
            if location.differs(other.target_location.as_mut()) {
                return true;
            }
        } else if other.target_location.is_some() {
            return true;
        }
        if self.following_flag != other.following_flag {
            return true;
        }
        if self.third_flag != other.third_flag {
            return true;
        }
        if self.trailing != other.trailing {
            return true;
        }
        false
    }
}

// ---- surface height test inside a triangle ----

pub struct SurfaceMesh {
    pub fields: [u32; 11],
    pub vertices: Vec<[f32; 3]>,
    pub field_30: u32,
    pub field_34: u32,
    pub field_38: u32,
    pub triangles: Vec<[u16; 8]>,
}

impl SurfaceMesh {
    pub fn height_within(
        &self,
        triangle: u16,
        point: &[f32; 3],
        above: f32,
        below: f32,
        height: &mut f32,
    ) -> bool {
        let t = &self.triangles[triangle as usize];
        let a = &self.vertices[t[0] as usize];
        let b = &self.vertices[t[1] as usize];
        let c = &self.vertices[t[2] as usize];
        let determinant = (c[1] - a[1]) * (b[0] - a[0]) - (b[1] - a[1]) * (c[0] - a[0]);
        if determinant == 0.0 {
            return false;
        }
        let bx = b[0] - point[0];
        let cx = c[0] - point[0];
        let by = b[1] - point[1];
        let cy = c[1] - point[1];
        let inverse = 1.0 / determinant;
        let wa = (bx * cy - by * cx) * inverse;
        if wa < 0.0 {
            return false;
        }
        let ax = a[0] - point[0];
        let ay = a[1] - point[1];
        let wb = (cx * ay - cy * ax) * inverse;
        if wb < 0.0 {
            return false;
        }
        let wc = (ax * by - ay * bx) * inverse;
        if wc < 0.0 {
            return false;
        }
        let z = wb * b[2] + a[2] * wa + c[2] * wc;
        *height = z;
        let delta = point[2] - z;
        if delta > above {
            return false;
        }
        if delta < -below {
            return false;
        }
        true
    }
}

// ---- collect entry indices by kind into a growable pointer array ----

pub struct TypedEntry {
    pub pad: [u8; 0x24],
    pub kind: i16,
    pub pad_26: [u8; 2],
}

pub struct PointerArray {
    pub buffer: Vec<usize>,
    pub size: u32,
    pub capacity: u32,
}

impl PointerArray {
    pub fn add(
        &mut self,
        item: usize,
        allocate: &mut dyn FnMut(&mut PointerArray, u32),
        realloc: &mut dyn FnMut(&mut PointerArray, u32, u32),
    ) {
        if self.size == self.capacity {
            if self.capacity == 0 {
                allocate(self, 4);
                self.capacity = 4;
            } else {
                let new_capacity = if self.capacity > 0x400 {
                    self.capacity + 0x400
                } else {
                    self.capacity * 2
                };
                realloc(self, new_capacity, self.size);
                self.capacity = new_capacity;
            }
        }
        self.buffer[self.size as usize] = item;
        self.size += 1;
    }
}

pub struct CollectOwner {
    pub pad: [u8; 0xf8],
    pub entries: Vec<TypedEntry>,
    pub count: u32,
}

impl CollectOwner {
    pub fn collect_by_kind(
        &self,
        kind: i16,
        out: &mut PointerArray,
        allocate: &mut dyn FnMut(&mut PointerArray, u32),
        realloc: &mut dyn FnMut(&mut PointerArray, u32, u32),
    ) -> bool {
        for i in 0..self.count as usize {
            if self.entries[i].kind == kind {
                out.add(i, allocate, realloc);
            }
        }
        out.size != 0
    }
}

// ---- dialogue package loading ----

pub trait LoadBuffer {
    fn read_bytes(&mut self, out: &mut [u8]);
    fn read_form_id(&mut self) -> u32;
}

pub struct DialogueLoadData {
    pub field_00: i32,
    pub field_04: i32,
    pub topic: Option<u64>,
    pub target_location: Option<u64>,
    pub byte_10: u8,
    pub byte_11: u8,
    pub byte_12: u8,
    pub field_14: u32,
    pub byte_18: u8,
    pub field_1c: u32,
}

impl DialogueLoadData {
    pub fn load_from(
        &mut self,
        buffer: &mut dyn LoadBuffer,
        resolve_topic: &mut dyn FnMut(&mut dyn LoadBuffer) -> Option<u64>,
        create_location: &mut dyn FnMut() -> u64,
        load_location: &mut dyn FnMut(u64, &mut dyn LoadBuffer),
    ) {
        buffer.read_bytes(&mut self.field_04.to_ne_bytes());
        buffer.read_bytes(&mut self.byte_10.to_ne_bytes());
        buffer.read_bytes(&mut self.byte_11.to_ne_bytes());
        buffer.read_bytes(&mut self.byte_12.to_ne_bytes());
        buffer.read_bytes(&mut self.field_14.to_ne_bytes());
        buffer.read_bytes(&mut self.byte_18.to_ne_bytes());
        buffer.read_bytes(&mut self.field_1c.to_ne_bytes());
        self.topic = resolve_topic(buffer);
        let mut flag = [0u8; 1];
        buffer.read_bytes(&mut flag);
        let has_location = flag[0] != 0;
        if has_location {
            let location = create_location();
            load_location(location, buffer);
            self.target_location = Some(location);
        }
    }
}

// ---- navmesh description string ----

pub struct NavMeshName {
    pub pad_00: [u8; 12],
    pub navmesh_id: u32,
    pub pad_10: [u8; 48],
    pub triangle_count: i32,
}

impl NavMeshName {
    pub fn describe(
        &self,
        get_cell_name: &mut dyn FnMut() -> Option<String>,
    ) -> String {
        let name = match get_cell_name() {
            Some(n) => n,
            None => String::new(),
        };
        format!(
            "NavMesh ({:08X}) with {} Triangles in Cell {}",
            self.navmesh_id, self.triangle_count, name
        )
    }
}
