//! Package full copy, decal clip test, weapon data copy, list conversion,
//! position record insertion, element array copy, owner reset and item
//! matrix processing.

// ---- package copy from a form of the same kind ----

#[derive(Clone, Copy)]
pub struct PackagePair {
    pub first: u32,
    pub second: u32,
}

pub struct PackageHolder {
    pub fields: [u32; 4],
    pub has_data: bool,
}

pub struct PackageCopy {
    pub is_package: bool,
    pub field_10: u32,
    pub field_14: u32,
    pub value_18: u32,
    pub value_1c: u32,
    pub kind: i8,
    pub byte_21: u8,
    pub value_22: u16,
    pub value_24: u16,
    pub field_26: u16,
    pub data: Option<u64>,
    pub location: Option<u64>,
    pub target: Option<u64>,
    pub value_34: Option<u64>,
    pub pair38: PackagePair,
    pub pair40: PackagePair,
    pub value_48: u32,
    pub holder4c: PackageHolder,
    pub holder5c: PackageHolder,
    pub holder6c: PackageHolder,
}

pub struct PackageCopyOps<'a> {
    pub base_copy: &'a mut dyn FnMut(&mut PackageCopy, &PackageCopy),
    pub copy_location: &'a mut dyn FnMut(&mut PackageCopy, Option<u64>),
    pub copy_target: &'a mut dyn FnMut(&mut PackageCopy, Option<u64>),
    pub copy_pair: &'a mut dyn FnMut(&mut PackagePair, &PackagePair),
    pub copy_value34: &'a mut dyn FnMut(&mut PackageCopy, Option<u64>),
    pub set_kind: &'a mut dyn FnMut(&mut PackageCopy, i8),
    pub copy_data: &'a mut dyn FnMut(u64, Option<u64>),
    pub copy_holder: &'a mut dyn FnMut(&mut PackageHolder, &PackageHolder),
}

impl PackageCopy {
    pub fn copy_from_form(&mut self, source: Option<&PackageCopy>, ops: &mut PackageCopyOps) {
        let source = match source {
            Some(s) if s.is_package => s,
            _ => return,
        };
        (ops.base_copy)(self, source);
        (ops.copy_location)(self, source.location);
        (ops.copy_target)(self, source.target);
        let pair = source.pair38;
        (ops.copy_pair)(&mut self.pair38, &pair);
        self.value_1c = source.value_1c;
        self.value_22 = source.value_22;
        let pair = source.pair40;
        (ops.copy_pair)(&mut self.pair40, &pair);
        (ops.copy_value34)(self, source.value_34);
        self.value_48 = source.value_48;
        (ops.set_kind)(self, source.kind);
        self.value_24 = source.value_24;
        if let Some(data) = self.data {
            (ops.copy_data)(data, source.data);
        }
        let h = PackageHolder {
            fields: source.holder4c.fields,
            has_data: source.holder4c.has_data,
        };
        (ops.copy_holder)(&mut self.holder4c, &h);
        let h = PackageHolder {
            fields: source.holder5c.fields,
            has_data: source.holder5c.has_data,
        };
        (ops.copy_holder)(&mut self.holder5c, &h);
        let h = PackageHolder {
            fields: source.holder6c.fields,
            has_data: source.holder6c.has_data,
        };
        (ops.copy_holder)(&mut self.holder6c, &h);
        self.value_18 = source.value_18;
    }
}

// ---- decal triangle clip test ----

pub fn decal_visible(
    triangle: i32,
    base: i32,
    strip: bool,
    indices: &[u16],
    vertices: &[[f32; 3]],
    remap: Option<&[u16]>,
) -> bool {
    let mut flags = 0i32;
    let mut result = false;
    for i in 0..3i32 {
        let mut inside = 0i32;
        let mut vertex: u16;
        if strip {
            vertex = (indices[(triangle + i) as usize] as i32 + base) as u16;
        } else {
            vertex = (indices[(triangle * 3 + i) as usize] as i32 + base) as u16;
        }
        if let Some(remap) = remap {
            vertex = remap[vertex as usize];
        }
        let v = &vertices[vertex as usize];
        if v[0] < 0.0 {
            flags |= 1;
        } else if v[0] > 1.0 {
            flags |= 2;
        } else {
            inside += 1;
        }
        if v[1] < 0.0 {
            flags |= 4;
        } else if v[1] > 1.0 {
            flags |= 8;
        } else {
            inside += 1;
        }
        if v[2] > 0.10000000149011612_f32 {
            flags |= 16;
            inside += 1;
        }
        if inside == 3 {
            return true;
        }
    }
    if ((flags & 3) == 3 || (flags & 12) == 12) && (flags & 16) != 0 {
        result = true;
    }
    result
}

// ---- weapon data copy through a cast seam ----

#[derive(Clone)]
pub struct WeaponTargetData {
    pub fields: [u32; 4],
}

#[derive(Clone)]
pub struct WeaponLocationData {
    pub kind: u32,
    pub field_04: i32,
    pub field_08: i32,
}

pub struct WeaponCopyData {
    pub target: Option<WeaponTargetData>,
    pub location: Option<WeaponLocationData>,
    pub flags: [bool; 6],
    pub values: [u16; 3],
    pub floats: [f32; 2],
    pub weapon: Option<u64>,
}

impl WeaponCopyData {
    pub fn copy_from_other(
        &mut self,
        source: Option<u64>,
        cast: &mut dyn FnMut(u64) -> Option<WeaponCopyData>,
        copy_target: &mut dyn FnMut(&mut WeaponTargetData, &WeaponTargetData),
        copy_location: &mut dyn FnMut(&mut WeaponLocationData, &WeaponLocationData, bool),
    ) {
        let other = match source {
            Some(s) => match cast(s) {
                Some(o) => o,
                None => return,
            },
            None => return,
        };
        self.target = None;
        if let Some(other_target) = &other.target {
            let mut fresh = WeaponTargetData { fields: [0; 4] };
            copy_target(&mut fresh, other_target);
            self.target = Some(fresh);
        }
        self.weapon = other.weapon;
        self.location = None;
        if let Some(other_location) = &other.location {
            let mut fresh = WeaponLocationData {
                kind: 0,
                field_04: 0,
                field_08: 0,
            };
            copy_location(&mut fresh, other_location, false);
            self.location = Some(fresh);
        }
        self.flags = other.flags;
        self.values = other.values;
        self.floats = other.floats;
    }
}

// ---- convert a void pointer list into an object list ----

pub struct SourceNode {
    pub item: Option<u64>,
    pub next: Option<usize>,
}

pub struct ConvertNode {
    pub item: Option<u64>,
    pub next: Option<Box<ConvertNode>>,
}

pub struct ConvertList {
    pub head: ConvertNode,
    pub cursor_depth: usize,
}

impl ConvertList {
    pub fn new() -> Self {
        Self {
            head: ConvertNode {
                item: None,
                next: None,
            },
            cursor_depth: 0,
        }
    }
    fn node_at(&mut self, depth: usize) -> &mut ConvertNode {
        let mut node = &mut self.head;
        for _ in 0..depth {
            node = node.next.as_deref_mut().unwrap();
        }
        node
    }
    fn append_from_cursor(&mut self, obj: u64, allocate: &mut dyn FnMut() -> Option<ConvertNode>) {
        let mut depth = self.cursor_depth;
        loop {
            let has_next = self.node_at(depth).next.is_some();
            if !has_next {
                break;
            }
            depth += 1;
        }
        let tail = self.node_at(depth);
        if tail.item.is_some() {
            if let Some(mut new_node) = allocate() {
                new_node.item = Some(obj);
                new_node.next = None;
                tail.next = Some(Box::new(new_node));
            }
        } else {
            tail.item = Some(obj);
        }
    }
    pub fn convert_from(
        &mut self,
        source: &[SourceNode],
        source_head: Option<usize>,
        flag: i32,
        clear: &mut dyn FnMut(&mut ConvertList),
        create_object: &mut dyn FnMut(Option<u64>, i32) -> u64,
        allocate: &mut dyn FnMut() -> Option<ConvertNode>,
    ) {
        clear(self);
        self.cursor_depth = 0;
        let mut node = source_head;
        while let Some(index) = node {
            let source_node = &source[index];
            if source_node.next.is_none() && source_node.item.is_none() {
                break;
            }
            let obj = create_object(source_node.item, flag);
            self.append_from_cursor(obj, allocate);
            if self.node_at(self.cursor_depth).next.is_some() {
                self.cursor_depth += 1;
            }
            node = source_node.next;
        }
    }
}

// ---- insert a position record and flag its entry ----

#[derive(Clone, Copy)]
pub struct PositionRecord {
    pub position: [f32; 3],
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub first: f32,
    pub second: f32,
    pub flags: u32,
    pub index: u16,
    pub field_26: u16,
}

impl PositionRecord {
    pub fn new(position: [f32; 3], index: u16, a: f32, b: f32) -> Self {
        Self {
            position,
            field_0c: 0,
            field_10: 0,
            field_14: 0,
            first: a,
            second: b,
            flags: 0,
            index,
            field_26: 0,
        }
    }
    pub fn default_record() -> Self {
        Self {
            position: [0.0; 3],
            field_0c: 0,
            field_10: 0,
            field_14: 0,
            first: 0.0,
            second: 0.0,
            flags: 0,
            index: 0xffff,
            field_26: 0,
        }
    }
}

pub struct PositionEntry {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub flags: u32,
}

pub struct PositionOwner {
    pub fields: [i32; 15],
    pub entries: Vec<PositionEntry>,
    pub tail: [i32; 45],
    pub records: Vec<PositionRecord>,
}

impl PositionOwner {
    pub fn add_record(
        &mut self,
        position: [f32; 3],
        index: u16,
        a: f32,
        b: f32,
        grow: &mut dyn FnMut(&mut Vec<PositionRecord>) -> usize,
    ) {
        let record = PositionRecord::new(position, index, a, b);
        self.entries[record.index as usize].flags |= 0x8000_0000;
        let slot = grow(&mut self.records);
        self.records[slot] = PositionRecord::default_record();
        self.records[slot] = record;
    }
}

// ---- element array copy into a destination array ----

#[derive(Clone, Copy)]
pub struct ElemValue {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
}

pub struct ElemArray {
    pub data: Vec<ElemValue>,
    pub count: u32,
    pub capacity: u32,
}

impl ElemArray {
    pub fn set_size(
        &mut self,
        size: u32,
        free_buffer: bool,
        allocate: &mut dyn FnMut(&mut ElemArray, u32),
        release: &mut dyn FnMut(&mut ElemArray),
        realloc: &mut dyn FnMut(&mut ElemArray, u32, u32),
    ) {
        if size == 0 {
            if !self.data.is_empty() || self.capacity != 0 {
                if free_buffer {
                    release(self);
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
            } else {
                realloc(self, size, self.count);
                self.capacity = size;
            }
            self.count = size;
        } else if size < self.count {
            self.count = size;
            if free_buffer && size <= self.capacity / 4 {
                realloc(self, size, size);
                self.capacity = size;
            }
        } else {
            self.count = size;
        }
    }

    pub fn copy_to(
        &self,
        destination: &mut ElemArray,
        allocate: &mut dyn FnMut(&mut ElemArray, u32),
        release: &mut dyn FnMut(&mut ElemArray),
        realloc: &mut dyn FnMut(&mut ElemArray, u32, u32),
    ) {
        destination.set_size(self.count, true, allocate, release, realloc);
        for i in 0..self.count as usize {
            destination.data[i] = self.data[i];
        }
    }
}

// ---- owner reset: clear arrays in order, then the manager hook ----

pub struct ResetArray {
    pub data: Option<Vec<u64>>,
    pub size: u32,
    pub capacity: u32,
}

impl ResetArray {
    pub fn clear(&mut self, release: &mut dyn FnMut(&mut ResetArray)) {
        if self.data.is_some() {
            release(self);
            self.data = None;
            self.capacity = 0;
            self.size = 0;
        }
    }
    pub fn clear_objects(
        &mut self,
        destroy: &mut dyn FnMut(&mut ResetArray),
        release: &mut dyn FnMut(&mut ResetArray),
    ) {
        if self.data.is_some() {
            destroy(self);
            release(self);
            self.data = None;
            self.capacity = 0;
            self.size = 0;
        }
    }
}

pub struct BigResetOwner {
    pub fields_a: [u32; 10],
    pub a28: ResetArray,
    pub a38: ResetArray,
    pub a48: ResetArray,
    pub a58: ResetArray,
    pub field_68: u32,
    pub field_6c: u32,
    pub field_70: u32,
    pub field_74: u32,
    pub a78: ResetArray,
    pub tail: [u32; 6],
    pub extra_reset: u32,
    pub ad0: ResetArray,
    pub fields_b: [u32; 13],
    pub key: Option<u64>,
    pub field_104: u32,
}

impl BigResetOwner {
    pub fn reset_all(
        &mut self,
        release: &mut dyn FnMut(&mut ResetArray),
        destroy: &mut dyn FnMut(&mut ResetArray),
        extra: &mut dyn FnMut(&mut BigResetOwner),
        manager_reset: &mut dyn FnMut(Option<u64>),
    ) {
        self.a28.clear(release);
        self.a38.clear(release);
        self.a48.clear(release);
        extra(self);
        self.a78.clear(release);
        self.ad0.clear_objects(destroy, release);
        self.a58.clear(release);
        if self.field_104 != 0 {
            let id = self.key;
            manager_reset(id);
        }
    }
}

// ---- process collected items: query or zero, then rotate ----

pub type Mat3 = [f32; 9];

pub struct ProcessItem {
    pub fields: [i32; 7],
    pub has_data: bool,
    pub mid: [i32; 6],
    pub result: Mat3,
}

pub struct ProcessList {
    pub items: Vec<Option<ProcessItem>>,
    pub capacity: u16,
    pub count: u16,
    pub end: u16,
    pub grow: u16,
}

pub fn process_items(
    arg: i32,
    angle_constant: f32,
    collect: &mut dyn FnMut(i32, &mut ProcessList, &mut i32),
    query: &mut dyn FnMut(&ProcessItem, &mut Mat3) -> bool,
    sin_cos: &mut dyn FnMut(f32) -> (f32, f32),
    multiply: &mut dyn FnMut(&Mat3, &Mat3) -> Mat3,
) {
    let mut list = ProcessList {
        items: Vec::new(),
        capacity: 10,
        count: 0,
        end: 0,
        grow: 1,
    };
    let mut out = 0i32;
    collect(arg, &mut list, &mut out);
    for i in 0..list.count as usize {
        if let Some(item) = &mut list.items[i] {
            if item.has_data {
                let mut original: Mat3 = [0.0; 9];
                if !query(item, &mut original) {
                    original = [0.0; 9];
                }
                let a = angle_constant;
                let (s, c) = sin_cos(a);
                let rotation: Mat3 = [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c];
                item.result = multiply(&original, &rotation);
            }
        }
    }
}
