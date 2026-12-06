//! Get-or-create table entries, circumcenter with max-height selection,
//! lazy member creation, owner-gated form flags, geometry bounds,
//! dialogue serialization, table iteration and target record saving.

// ---- get-or-create an entry in the per-type slot table ----

#[derive(Clone, Copy)]
pub struct SlotEntry {
    pub field_00: i32,
    pub field_04: i32,
    pub word_08: u16,
    pub word_0a: u16,
}

pub struct SlotType {
    pub field_00: i32,
    pub word_04: u16,
    pub slots: [u16; 3],
    pub flags: u32,
}

pub struct SlotOwner {
    pub fields: [i32; 15],
    pub types: Vec<SlotType>,
    pub field_40: i32,
    pub field_44: i32,
    pub field_48: i32,
    pub entries: Vec<Option<SlotEntry>>,
    pub field_50: i32,
}

impl SlotOwner {
    pub fn get_or_create(
        &mut self,
        a1: u16,
        a2: i32,
        append: &mut dyn FnMut(&mut SlotOwner, SlotEntry) -> u32,
        lookup: &mut dyn FnMut(&mut SlotOwner, u16, i32) -> usize,
    ) -> usize {
        let mut p: Option<usize> = None;
        let t = &self.types[a1 as usize];
        if (t.flags & (1u32 << a2)) == 0 || t.slots[a2 as usize] == 0xffff {
            p = None;
        } else {
            let id = t.slots[a2 as usize] as usize;
            if self.entries[id].is_some() {
                p = Some(id);
            }
        }
        if p.is_none() {
            let tmp = SlotEntry {
                field_00: -1,
                field_04: 0,
                word_08: 0xffff,
                word_0a: 0,
            };
            let idx = append(self, tmp) as u16;
            let t = &mut self.types[a1 as usize];
            t.flags |= 1u32 << a2;
            t.slots[a2 as usize] = idx;
            p = Some(lookup(self, a1, a2));
        }
        let p = p.unwrap();
        let entry = self.entries[p].as_mut().unwrap();
        entry.field_04 = 0;
        entry.word_08 = 0xffff;
        p
    }
}

// ---- circumcenter with the maximum vertex height ----

pub struct NavTriangle {
    pub vertex: [u16; 3],
    pub flags: u16,
    pub edge: [u16; 3],
    pub field_0e: u16,
}

pub struct NavGeometry {
    pub fields: [i32; 10],
    pub verts: Vec<[f32; 3]>,
    pub vertex_count: i32,
    pub vertex_capacity: i32,
    pub tris: Vec<NavTriangle>,
    pub triangle_count: u32,
    pub triangle_capacity: i32,
}

impl NavGeometry {
    pub fn circumcenter_max_z(&self, index: u16) -> [f32; 3] {
        let tri = &self.tris[index as usize];
        let a = self.verts[tri.vertex[0] as usize];
        let b = self.verts[tri.vertex[1] as usize];
        let c = self.verts[tri.vertex[2] as usize];
        let e1x = b[0] - a[0];
        let e1y = b[1] - a[1];
        let e2x = c[0] - a[0];
        let e2y = c[1] - a[1];
        let len1 = e1x * e1x + e1y * e1y;
        let len2 = e2x * e2x + e2y * e2y;
        let mut cross = e2y * e1x - e2x * e1y;
        cross = 0.5 / cross;
        let mut z = c[2];
        if a[2] >= b[2] && a[2] >= c[2] {
            z = a[2];
        } else if b[2] >= c[2] {
            z = b[2];
        }
        [
            a[0] - (e1y * len2 - e2y * len1) * cross,
            a[1] + (e1x * len2 - e2x * len1) * cross,
            z,
        ]
    }

    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        if self.triangle_count == 0 {
            return None;
        }
        let first = self.verts[self.tris[0].vertex[0] as usize];
        let mut maximum = first;
        let mut minimum = first;
        for i in 0..self.triangle_count as usize {
            let t = &self.tris[i];
            for k in 0..3 {
                let v = self.verts[t.vertex[k] as usize];
                if v[0] < minimum[0] {
                    minimum[0] = v[0];
                } else if v[0] > maximum[0] {
                    maximum[0] = v[0];
                }
                if v[1] < minimum[1] {
                    minimum[1] = v[1];
                } else if v[1] > maximum[1] {
                    maximum[1] = v[1];
                }
                if v[2] < minimum[2] {
                    minimum[2] = v[2];
                } else if v[2] > maximum[2] {
                    maximum[2] = v[2];
                }
            }
        }
        Some((minimum, maximum))
    }
}

// ---- lazy member creation for two member kinds ----

pub struct LazyMember {
    pub value_04: f32,
    pub field_08: i32,
    pub field_0c: i32,
    pub byte_10: u8,
    pub byte_11: u8,
    pub value_14: f32,
    pub byte_18: u8,
    pub field_1c: i32,
}

impl LazyMember {
    pub fn new() -> Self {
        Self {
            value_04: 0.0,
            field_08: 0,
            field_0c: 0,
            byte_10: 0,
            byte_11: 0,
            value_14: 0.0,
            byte_18: 0,
            field_1c: 0,
        }
    }
}

pub struct LazyOwner {
    pub pad: [u8; 0x20],
    pub kind: u8,
    pub pad_21: [u8; 7],
    pub member: Option<LazyMember>,
}

impl LazyOwner {
    pub fn set_member_byte(&mut self, value: u8) {
        if self.kind == 0x0f || self.kind == 0x1c {
            if self.member.is_none() {
                self.member = Some(LazyMember::new());
            }
            self.member.as_mut().unwrap().byte_11 = value;
        }
    }
}

// ---- owner-gated form flag with changed-marking ----

pub trait FlagForm {
    fn mark_changed(&mut self, mask: u32);
    fn unmark_changed(&mut self, mask: u32);
}

pub struct GatedForm {
    pub pad_04: [u8; 8],
    pub ref_id: u32,
    pub pad_10: [u8; 12],
    pub flags: u32,
    pub pad_20: [u8; 16],
    pub owner_id: Option<i32>,
}

impl GatedForm {
    pub fn set_owner_flag(
        &mut self,
        id: i32,
        set: bool,
        owner_query: &mut dyn FnMut(i32) -> i32,
        checker: &mut dyn FnMut(u32) -> bool,
        form: &mut dyn FlagForm,
    ) {
        if let Some(owner) = self.owner_id {
            if owner_query(owner) == id {
                let form_id = self.ref_id;
                if set {
                    self.flags |= 0x8000;
                    if !checker(form_id) {
                        form.mark_changed(0x8000_0000);
                    }
                } else {
                    self.flags &= !0x8000;
                    if !checker(form_id) {
                        form.unmark_changed(0x8000_0000);
                    }
                }
            }
        }
    }
}

// ---- dialogue package serialization ----

pub trait DialogueSaveBuffer {
    fn write_bytes(&mut self, bytes: &[u8]);
    fn write_form(&mut self, form: Option<u64>);
}

pub struct DialogueSaveData {
    pub field_04: i32,
    pub topic: Option<u64>,
    pub location: Option<u64>,
    pub byte_10: bool,
    pub byte_11: bool,
    pub byte_12: bool,
    pub field_14: i32,
    pub byte_18: bool,
    pub field_1c: i32,
}

impl DialogueSaveData {
    pub fn save_to(
        &self,
        buffer: &mut dyn DialogueSaveBuffer,
        save_location: &mut dyn FnMut(u64, &mut dyn DialogueSaveBuffer),
    ) {
        buffer.write_bytes(&self.field_04.to_ne_bytes());
        buffer.write_bytes(&(self.byte_10 as u8).to_ne_bytes());
        buffer.write_bytes(&(self.byte_11 as u8).to_ne_bytes());
        buffer.write_bytes(&(self.byte_12 as u8).to_ne_bytes());
        buffer.write_bytes(&self.field_14.to_ne_bytes());
        buffer.write_bytes(&(self.byte_18 as u8).to_ne_bytes());
        buffer.write_bytes(&self.field_1c.to_ne_bytes());
        buffer.write_form(self.topic);
        let has_location = self.location.is_some();
        buffer.write_bytes(&(has_location as u8).to_ne_bytes());
        if has_location {
            save_location(self.location.unwrap(), buffer);
        }
    }
}

// ---- typed table iterator advance ----

pub struct TableNode {
    pub next: Option<usize>,
    pub kind: u16,
    pub asset: Option<u64>,
}

pub struct TypedTable {
    pub count: u32,
    pub nodes: Vec<TableNode>,
    pub entries: Vec<Option<usize>>,
}

impl TypedTable {
    pub fn iterator_next(
        &self,
        iterator: &mut Option<usize>,
        out_kind: &mut u16,
        out_asset: &mut Option<u64>,
        find_index: &mut dyn FnMut(&TypedTable, u16) -> i32,
    ) {
        let node_index = iterator.unwrap();
        let node = &self.nodes[node_index];
        *out_kind = node.kind;
        *out_asset = node.asset;
        if let Some(next) = node.next {
            *iterator = Some(next);
            return;
        }
        let mut index = (find_index(self, node.kind) + 1) as u32;
        if index < self.count {
            while index < self.count {
                if let Some(found) = self.entries[index as usize] {
                    *iterator = Some(found);
                    return;
                }
                index += 1;
            }
        }
        *iterator = None;
    }
}

// ---- target record save with mode-dependent id resolution ----

#[derive(Clone, Copy)]
pub struct TargetSaveRecord {
    pub mode: u8,
    pub id: u32,
    pub data: u32,
    pub weight: f32,
}

pub struct TargetSaveOwner {
    pub mode: u8,
    pub form: Option<(u64, u32)>,
    pub data: u32,
    pub weight: f32,
}

impl TargetSaveOwner {
    pub fn save_to(&self, chunk: u32, swap_enabled: bool, write: &mut dyn FnMut(u32, &TargetSaveRecord)) {
        let mut record = TargetSaveRecord {
            mode: 0,
            id: 0,
            data: 0,
            weight: 0.0,
        };
        record.weight = self.weight;
        let d = self.data;
        record.data = d;
        record.mode = self.mode;
        let mut id = record.id;
        match self.mode {
            0 | 1 => {
                if let Some((_, ref_id)) = self.form {
                    id = ref_id;
                    record.id = id;
                }
            }
            2 => {
                id = self.form.map(|(address, _)| address as u32).unwrap_or(0);
                record.id = id;
            }
            _ => {}
        }
        if swap_enabled {
            record.id = id.swap_bytes();
            record.data = d.swap_bytes();
            record.weight = f32::from_bits(record.weight.to_bits().swap_bytes());
        }
        write(chunk, &record);
    }
}
