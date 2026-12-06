//! Selection scans, priority maxima, script record saving, package data
//! location replacement, triangle edge tests, wildcard key comparison
//! and hash map insertion.

// ---- select record indices whose flags pass both tests ----

pub struct SelectRecord {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub flags: u32,
}

pub struct SelectArray {
    pub data: Vec<u16>,
    pub count: u32,
}

impl SelectArray {
    pub fn clear(&mut self) {
        if !self.data.is_empty() {
            self.count = 0;
        }
    }
}

pub struct SelectOwner {
    pub fields: [u32; 15],
    pub records: Vec<SelectRecord>,
    pub count: u32,
    pub tail: [u32; 13],
    pub selected: SelectArray,
}

impl SelectOwner {
    pub fn select_flagged(&mut self, grow: &mut dyn FnMut(&mut SelectArray) -> u32) {
        self.selected.clear();
        let size = self.count;
        for i in 0..size {
            let index = i as u16;
            let flags = self.records[index as usize].flags;
            if ((flags >> 5) as u8) & 1 == 0 && (flags & 0x0fbe_0000) > 0 {
                let slot = grow(&mut self.selected);
                self.selected.data[slot as usize] = index;
            }
        }
    }
}

// ---- maximum triangle priority over primary and secondary lists ----

pub struct PriorityTriangle {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub flags: u32,
}

impl PriorityTriangle {
    pub fn priority(&self) -> u16 {
        ((self.flags >> 13) & 7) as u16
    }
}

pub struct SecondaryIndex {
    pub index: u16,
    pub field_02: u16,
    pub field_04: u32,
    pub field_08: u32,
}

pub struct MeshPartition {
    pub fields: [u32; 9],
    pub primary: Vec<u16>,
    pub primary_count: u32,
    pub field_2c: u32,
    pub field_30: u32,
    pub secondary: Vec<SecondaryIndex>,
    pub secondary_count: u32,
}

pub struct PriorityMesh {
    pub fields: [u32; 15],
    pub triangles: Vec<PriorityTriangle>,
}

impl PriorityMesh {
    pub fn max_priority(&self, partition: &MeshPartition) -> u32 {
        let mut result = 0u32;
        for i in 0..partition.primary_count as usize {
            let priority = self.triangles[partition.primary[i] as usize].priority() as u32;
            if result <= priority {
                result = priority;
            }
        }
        for i in 0..partition.secondary_count as usize {
            let priority = self.triangles[partition.secondary[i].index as usize].priority() as u32;
            if result <= priority {
                result = priority;
            }
        }
        result
    }
}

// ---- script record save: resolve form parameters, optional byte swap ----

#[derive(Clone, Copy)]
pub struct ScriptValue {
    pub form_id: Option<u32>,
    pub value: u32,
}

#[derive(Clone, Copy)]
pub struct ScriptOpcode {
    pub opcode: u16,
    pub field_02: u16,
}

#[derive(Clone)]
pub struct ScriptRecord {
    pub flags: u32,
    pub first: ScriptValue,
    pub operation: ScriptOpcode,
    pub parameters: [ScriptValue; 3],
    pub last: ScriptValue,
}

impl ScriptRecord {
    pub fn save_record(
        &self,
        param_count: &mut dyn FnMut(&ScriptOpcode) -> i32,
        param_is_form: &mut dyn FnMut(&ScriptOpcode, i32) -> bool,
        swap_enabled: bool,
        write_block: &mut dyn FnMut(u32, &ScriptRecord),
    ) {
        let mut copy = self.clone();
        let count = param_count(&copy.operation);
        for i in 0..count {
            if param_is_form(&copy.operation, i) && copy.parameters[i as usize].form_id.is_some() {
                copy.parameters[i as usize].value = copy.parameters[i as usize].form_id.unwrap();
            }
        }
        if copy.flags & 4 != 0 && copy.first.form_id.is_some() {
            copy.first.value = copy.first.form_id.unwrap();
        }
        if copy.last.form_id.is_some() {
            copy.last.value = copy.last.form_id.unwrap();
        }
        if swap_enabled {
            copy.first.value = copy.first.value.swap_bytes();
            copy.parameters[2].value = copy.parameters[2].value.swap_bytes();
            copy.last.value = copy.last.value.swap_bytes();
            copy.operation.opcode = copy.operation.opcode.swap_bytes();
            copy.parameters[0].value = copy.parameters[0].value.swap_bytes();
            copy.parameters[1].value = copy.parameters[1].value.swap_bytes();
        }
        write_block(0x4144_5443, &copy);
    }
}

// ---- package location replacement shared shape ----

#[derive(Clone)]
pub struct PackageLocationData {
    pub kind: u8,
    pub field_04: i32,
    pub field_08: i32,
}

pub fn replace_location(
    own: &mut Option<PackageLocationData>,
    source: &Option<PackageLocationData>,
    copy: &mut dyn FnMut(&mut PackageLocationData, &PackageLocationData, bool),
) {
    *own = None;
    if let Some(source_loc) = source {
        let mut fresh = PackageLocationData {
            kind: 0,
            field_04: 0,
            field_08: 0,
        };
        copy(&mut fresh, source_loc, false);
        *own = Some(fresh);
    }
}

// ---- use-item package data: replace location only ----

pub struct UseItemPackageData {
    pub is_use_item: bool,
    pub location: Option<PackageLocationData>,
}

impl UseItemPackageData {
    pub fn copy_from_data(
        &mut self,
        data: Option<&UseItemPackageData>,
        copy: &mut dyn FnMut(&mut PackageLocationData, &PackageLocationData, bool),
    ) {
        let src = match data {
            Some(d) if d.is_use_item => d,
            _ => return,
        };
        replace_location(&mut self.location, &src.location, copy);
    }
}

// ---- dialogue package data: scalar copies around the location replace ----

pub struct DialoguePackageData {
    pub is_dialogue: bool,
    pub value_04: f32,
    pub field_08: i32,
    pub location: Option<PackageLocationData>,
    pub byte_10: u8,
    pub byte_11: u8,
    pub value_14: f32,
    pub byte_18: u8,
    pub field_1c: i32,
}

impl DialoguePackageData {
    pub fn copy_from_data(
        &mut self,
        data: Option<&DialoguePackageData>,
        copy: &mut dyn FnMut(&mut PackageLocationData, &PackageLocationData, bool),
    ) {
        let src = match data {
            Some(d) if d.is_dialogue => d,
            _ => return,
        };
        self.value_04 = src.value_04;
        self.value_14 = src.value_14;
        self.byte_10 = src.byte_10;
        replace_location(&mut self.location, &src.location, copy);
        self.field_08 = src.field_08;
        self.byte_11 = src.byte_11;
        self.byte_18 = src.byte_18;
        self.field_1c = src.field_1c;
    }
}

// ---- triangle edge test over projected points ----

pub struct EdgeTri {
    pub verts: [u16; 3],
    pub field_06: u16,
    pub field_08: i32,
    pub field_0c: i32,
}

pub struct EdgeMesh {
    pub fields: [i32; 11],
    pub verts: Vec<[f32; 3]>,
    pub field_30: i32,
    pub field_34: i32,
    pub field_38: i32,
    pub tris: Vec<EdgeTri>,
}

impl EdgeMesh {
    pub fn find_failing_edge(
        &self,
        index: u16,
        skip: i32,
        a3: i32,
        a4: i32,
        a5: i32,
        edge_test: &mut dyn FnMut(&[f32; 2], &[f32; 2], i32, i32, i32) -> bool,
    ) -> i32 {
        let mut pts = [[0.0f32; 2]; 3];
        for k in 0..3 {
            let v = self.verts[self.tris[index as usize].verts[k] as usize];
            pts[k] = [v[0], v[1]];
        }
        for i in 0..3i32 {
            if i != skip {
                let mut j = i + 1;
                if j == 3 {
                    j = 0;
                }
                if edge_test(&pts[i as usize], &pts[j as usize], a3, a4, a5) {
                    return i;
                }
            }
        }
        -1
    }
}

// ---- wildcard key comparison (-1 matches -1, order f38,f3a,f39,f3b) ----

pub struct WildcardKey {
    pub b0: i8,
    pub b1: i8,
    pub b2: i8,
    pub b3: i8,
}

pub struct WildcardOwner {
    pub pad: [u8; 0x38],
    pub f38: i8,
    pub f39: i8,
    pub f3a: i8,
    pub f3b: i8,
}

fn compare_byte(a: i8, other: i8) -> Option<i32> {
    if (a == -1 && other == -1) || a == other {
        None
    } else if a == -1 || (other != -1 && a >= other) {
        Some(1)
    } else {
        Some(-1)
    }
}

impl WildcardOwner {
    pub fn compare_key(&self, other: &WildcardKey) -> i32 {
        if let Some(r) = compare_byte(self.f38, other.b0) {
            return r;
        }
        if let Some(r) = compare_byte(self.f3a, other.b2) {
            return r;
        }
        if let Some(r) = compare_byte(self.f39, other.b1) {
            return r;
        }
        if let Some(r) = compare_byte(self.f3b, other.b3) {
            return r;
        }
        0
    }
}

// ---- short-key hash map insertion ----

pub struct ShortMapItem {
    pub next: Option<Box<ShortMapItem>>,
    pub key: u16,
    pub value: Option<u64>,
}

pub struct ShortHashMap {
    pub hash_size: u32,
    pub table: Vec<Option<ShortMapItem>>,
    pub count: u32,
}

impl ShortHashMap {
    pub fn set_value(
        &mut self,
        key: u16,
        value: Option<u64>,
        hash_index: &mut dyn FnMut(&ShortHashMap, u16) -> u32,
        keys_equal: &mut dyn FnMut(u16, u16) -> bool,
    ) {
        let index = hash_index(self, key) as usize;
        let mut current = self.table[index].as_mut();
        while let Some(item) = current {
            if keys_equal(key, item.key) {
                item.value = value;
                return;
            }
            current = item.next.as_deref_mut();
        }
        let item = ShortMapItem {
            next: self.table[index].take().map(Box::new),
            key,
            value,
        };
        self.table[index] = Some(item);
        self.count += 1;
    }
}
