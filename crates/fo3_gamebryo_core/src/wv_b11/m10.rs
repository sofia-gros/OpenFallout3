//! Variant full comparison, condition-data load, packed constructor,
//! array resize policy, key search and circumcenter computation.

// ---- variant full comparison: kind, gated values, then two fields ----

pub struct FullVariant {
    pub kind: u8,
    pub field_04: i32,
    pub field_08: i32,
    pub value: f32,
}

impl FullVariant {
    fn gated(&self, kind: u8) -> i32 {
        if self.kind == kind {
            self.field_04
        } else {
            0
        }
    }
    pub fn differs_from(&self, other: Option<&Self>) -> u8 {
        let other = match other {
            None => return 1,
            Some(o) => o,
        };
        if self.kind != other.kind {
            return 1;
        }
        if self.gated(0) != other.gated(0) {
            return 1;
        }
        if self.gated(1) != other.gated(1) {
            return 1;
        }
        if self.gated(2) != other.gated(2) {
            return 1;
        }
        if self.field_08 != other.field_08 {
            return 1;
        }
        if self.value != other.value {
            return 1;
        }
        0
    }
}

// ---- condition data load: magic-gated read, optional swap, flag folds ----

pub trait CondFile {
    fn record_type(&mut self) -> i32;
    fn read_into(&mut self, out: &mut [u8]);
    fn swap_bytes(&self) -> bool;
}

pub struct CondData {
    pub flags: u8,
    pub byte_01: u8,
    pub word_02: u16,
    pub value: u32,
    pub function: u16,
    pub word_0a: u16,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub reference: Option<u64>,
}

impl CondData {
    pub fn load_from(&mut self, file: Option<&mut dyn CondFile>, swap: &mut dyn FnMut(&mut CondData)) {
        if let Some(file) = file {
            if file.record_type() == 0x4144_5443 {
                let mut buf = [0u8; 0x1c];
                buf[0] = self.flags;
                buf[1] = self.byte_01;
                buf[2..4].copy_from_slice(&self.word_02.to_ne_bytes());
                buf[4..8].copy_from_slice(&self.value.to_ne_bytes());
                buf[8..10].copy_from_slice(&self.function.to_ne_bytes());
                buf[10..12].copy_from_slice(&self.word_0a.to_ne_bytes());
                buf[12..16].copy_from_slice(&self.field_0c.to_ne_bytes());
                buf[16..20].copy_from_slice(&self.field_10.to_ne_bytes());
                buf[20..24].copy_from_slice(&self.field_14.to_ne_bytes());
                file.read_into(&mut buf);
                self.flags = buf[0];
                self.byte_01 = buf[1];
                self.word_02 = u16::from_ne_bytes(buf[2..4].try_into().unwrap());
                self.value = u32::from_ne_bytes(buf[4..8].try_into().unwrap());
                self.function = u16::from_ne_bytes(buf[8..10].try_into().unwrap());
                self.word_0a = u16::from_ne_bytes(buf[10..12].try_into().unwrap());
                self.field_0c = i32::from_ne_bytes(buf[12..16].try_into().unwrap());
                self.field_10 = i32::from_ne_bytes(buf[16..20].try_into().unwrap());
                self.field_14 = i32::from_ne_bytes(buf[20..24].try_into().unwrap());
                if file.swap_bytes() {
                    swap(self);
                }
            }
        }
        if self.flags & 2 != 0 {
            self.field_14 = 1;
            self.flags &= !2;
        }
        if self.flags & 8 != 0 {
            self.field_14 = 2;
            self.flags &= !8;
        }
    }
}

// ---- packed constructor from three integers and two floats ----

pub struct PackedCtor {
    pub field_04: u32,
    pub field_08: u32,
    pub byte_0c: u8,
    pub byte_0d: u8,
    pub byte_0e: u8,
    pub byte_0f: u8,
    pub byte_10: u8,
    pub byte_11: u8,
    pub half_12: u16,
    pub half_14: u16,
    pub half_16: u16,
    pub value_18: f32,
    pub value_1c: f32,
    pub field_20: u32,
}

impl PackedCtor {
    pub fn new(a2: u32, a3: u32, a4: u32, a5: f32, a6: f32, a7: u32) -> Self {
        let mut record = Self {
            field_04: 0,
            field_08: 0,
            byte_0c: 0,
            byte_0d: 0,
            byte_0e: 0,
            byte_0f: 0,
            byte_10: 0,
            byte_11: 0,
            half_12: 0,
            half_14: 0,
            half_16: 0,
            value_18: 0.0,
            value_1c: 0.0,
            field_20: 0,
        };
        record.value_18 = a5;
        record.field_04 = 0;
        record.field_08 = 0;
        record.value_1c = a6;
        record.field_20 = a7;
        record.byte_0c = a2 as u8;
        record.byte_0d = (a2 >> 8) as u8;
        record.byte_0e = (a2 >> 16) as u8;
        record.byte_0f = (a2 >> 24) as u8;
        record.byte_10 = a3 as u8;
        record.byte_11 = (a3 >> 8) as u8;
        record.half_12 = (a3 >> 16) as u16;
        record.half_14 = a4 as u16;
        record.half_16 = (a4 >> 16) as u16;
        record
    }
}

// ---- array resize policy with allocate/grow seams ----

pub struct ResizeArray {
    pub data: Vec<u16>,
    pub count: u32,
    pub capacity: u32,
}

impl ResizeArray {
    pub fn set_size(
        &mut self,
        size: u32,
        shrink: bool,
        allocate: &mut dyn FnMut(&mut ResizeArray, u32),
        grow: &mut dyn FnMut(&mut ResizeArray, u32, u32),
        free: &mut dyn FnMut(&mut ResizeArray),
    ) {
        if size == 0 {
            if !self.data.is_empty() || self.capacity != 0 {
                if shrink {
                    free(self);
                    self.data = Vec::new();
                    self.capacity = 0;
                }
                self.count = 0;
            }
            return;
        }
        if size > self.capacity {
            if self.capacity == 0 {
                allocate(self, size);
                self.capacity = size;
                self.count = size;
                return;
            }
            grow(self, size, self.count);
            self.capacity = size;
            self.count = size;
            return;
        }
        if size < self.count {
            self.count = size;
            if shrink && size <= (self.capacity >> 2) {
                grow(self, size, size);
                self.capacity = size;
            }
            return;
        }
        self.count = size;
    }
}

// ---- linear key search over the entry pointer array ----

pub struct SearchEntry {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub key: Option<u64>,
}

pub struct SearchOwner {
    pub fields: [u32; 52],
    pub entries: Vec<SearchEntry>,
    pub count: u32,
}

impl SearchOwner {
    pub fn find_key(&self, key: &Option<u64>) -> i32 {
        for i in 0..self.count as usize {
            if self.entries[i].key == *key {
                return i as i32;
            }
        }
        -1
    }
}

// ---- circumcenter of a triangle (z forced to zero) ----

pub fn circumcenter(
    verts: &[[f32; 3]],
    tris: &[[u16; 6]],
    index: u16,
    out: &mut [f32; 3],
) {
    let tri = &tris[index as usize];
    let p0 = verts[tri[0] as usize];
    let p1 = verts[tri[1] as usize];
    let p2 = verts[tri[2] as usize];
    let bx = p1[0] - p0[0];
    let by = p1[1] - p0[1];
    let cx = p2[0] - p0[0];
    let cy = p2[1] - p0[1];
    let b2 = bx * bx + by * by;
    let c2 = cx * cx + cy * cy;
    let cross = bx * cy - by * cx;
    let scale = 0.5 / cross;
    out[0] = p0[0] - (c2 * by - b2 * cy) * scale;
    out[1] = p0[1] + (bx * c2 - cx * b2) * scale;
    out[2] = 0.0;
}

// ---- holder copy: scalar fields, then create-or-destroy the data ----

pub trait HolderData {
    fn init(&mut self);
    fn copy_from(&mut self, other: &Self);
    fn destroy(&mut self, free: bool);
}

pub struct DataHolder<T: HolderData> {
    pub field_00: i32,
    pub data: Option<T>,
    pub field_08: i32,
    pub field_0c: i32,
}

impl<T: HolderData> DataHolder<T> {
    pub fn copy_from_holder(&mut self, other: &DataHolder<T>, create: &mut dyn FnMut() -> T) {
        self.field_00 = other.field_00;
        let a = other.field_08;
        self.field_08 = a;
        let c = other.field_0c;
        self.field_0c = c;
        if let Some(other_data) = &other.data {
            if self.data.is_none() {
                let mut fresh = create();
                fresh.init();
                self.data = Some(fresh);
            }
            self.data.as_mut().unwrap().copy_from(other_data);
        } else {
            if let Some(mut data) = self.data.take() {
                data.destroy(true);
            }
            self.data = None;
        }
    }
}

// ---- flag propagation to the target after the base call ----

pub struct FlagTarget {
    pub field_00: i32,
    pub field_04: i32,
    pub flags: u32,
}

pub struct FlagPropagateOwner {
    pub fields: [i32; 65],
    pub target: Option<FlagTarget>,
    pub flags: u32,
}

impl FlagPropagateOwner {
    pub fn is_set(&self) -> bool {
        (self.flags >> 11) & 1 != 0
    }
    pub fn propagate(&mut self, argument: u64, base_call: &mut dyn FnMut(&mut FlagPropagateOwner, u64)) {
        base_call(self, argument);
        let is_set = self.is_set();
        if let Some(object) = &mut self.target {
            if is_set {
                object.flags |= 16;
            } else {
                object.flags &= !16u32;
            }
        }
    }
}
