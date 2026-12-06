//! Entry list loading, block writer fixups, tree description strings,
//! use-weapon comparison, model construction, global prune pass,
//! proximity checks and segment edge crossing tests.

// ---- load an owner: header fields, then a list of entries ----

pub trait EntryReader {
    fn read_bytes(&mut self, out: &mut [u8]);
    fn read_count(&mut self) -> u32;
}

pub struct LoadEntry {
    pub first: Option<u64>,
    pub second: Option<u64>,
    pub index: i32,
    pub position: [f32; 3],
    pub weight: f32,
    pub flag_1c: bool,
    pub flag_1d: bool,
    pub flag_1e: bool,
    pub flag_1f: bool,
    pub other: i32,
}

impl LoadEntry {
    pub fn new(default_position: [f32; 3]) -> Self {
        Self {
            first: None,
            second: None,
            index: -100,
            position: default_position,
            weight: -3.402823466e+38_f32,
            flag_1c: false,
            flag_1d: false,
            flag_1e: false,
            flag_1f: true,
            other: -100,
        }
    }
}

pub struct LoadNode {
    pub data: Option<usize>,
    pub next: Option<Box<LoadNode>>,
}

impl LoadNode {
    pub fn add(&mut self, item: usize) {
        if self.data.is_some() {
            let node = Box::new(LoadNode {
                data: self.data,
                next: self.next.take(),
            });
            self.next = Some(node);
        }
        self.data = Some(item);
    }
}

pub struct LoadOwner {
    pub field_00: i32,
    pub list: Option<LoadNode>,
    pub entries: Vec<LoadEntry>,
    pub position: [f32; 3],
    pub value: i32,
}

impl LoadOwner {
    pub fn load_from(
        &mut self,
        reader: &mut dyn EntryReader,
        default_position: [f32; 3],
        load_self: &mut dyn FnMut(&mut LoadOwner, &mut dyn EntryReader),
        load_entry: &mut dyn FnMut(&mut LoadEntry, &mut dyn EntryReader),
    ) {
        let mut buf = [0u8; 12];
        reader.read_bytes(&mut buf);
        for i in 0..3 {
            self.position[i] = f32::from_ne_bytes(buf[i * 4..i * 4 + 4].try_into().unwrap());
        }
        reader.read_bytes(&mut self.value.to_ne_bytes());
        load_self(self, reader);
        let count = reader.read_count();
        if count != 0 {
            let mut list = LoadNode {
                data: None,
                next: None,
            };
            for _ in 0..count {
                let mut entry = LoadEntry::new(default_position);
                load_entry(&mut entry, reader);
                let index = self.entries.len();
                self.entries.push(entry);
                list.add(index);
            }
            self.list = Some(list);
        }
    }
}

// ---- block writer with a size fixup and a debug record ----

pub struct DebugRecord {
    pub id: u32,
    pub kind: u8,
    pub data: [u8; 4],
}

impl DebugRecord {
    pub fn data_value(&self) -> u32 {
        u32::from_ne_bytes(self.data)
    }
}

pub struct BlockWriter {
    pub fields: [i32; 9],
    pub buffer: Vec<u8>,
    pub cursor: usize,
    pub tail: [i32; 28],
    pub record: Option<DebugRecord>,
    pub active: bool,
    pub debug: bool,
}

impl BlockWriter {
    fn write_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            if self.cursor < self.buffer.len() {
                self.buffer[self.cursor] = b;
            } else {
                self.buffer.push(b);
            }
            self.cursor += 1;
        }
    }
    pub fn write_block(
        &mut self,
        lookup_name: &mut dyn FnMut(u32) -> String,
        log: &mut dyn FnMut(usize, u32, &str, u32, u32),
    ) {
        let mut size = 0u16;
        let mut fixup: Option<usize> = None;
        let start = self.cursor;
        if self.active {
            let tag = 0x4b4f_4c42u32;
            self.write_bytes(&tag.to_ne_bytes());
            fixup = Some(self.cursor);
            self.write_bytes(&size.to_ne_bytes());
        }
        if self.debug {
            let record = self.record.as_ref().map(|r| (r.id, r.data_value()));
            let end = self.cursor;
            if let Some((id, data)) = record {
                let name = lookup_name(id);
                log(end - start, id, &name, data, 0x783);
            }
        }
        if self.active {
            let at = fixup.unwrap();
            size = (self.cursor - at) as u16;
            let bytes = size.to_ne_bytes();
            self.buffer[at] = bytes[0];
            self.buffer[at + 1] = bytes[1];
        }
    }
}

// ---- tree node description strings ----

pub struct StringArray {
    pub items: Vec<String>,
    pub max_size: u16,
    pub size: u16,
    pub element_size: u16,
    pub grow_by: u16,
}

impl StringArray {
    pub fn add(&mut self, element: String, resize: &mut dyn FnMut(&mut StringArray, u32)) {
        let n = self.size;
        if n >= self.max_size {
            resize(self, n as u32 + self.grow_by as u32);
        }
        self.items.push(element);
        self.size += 1;
    }
}

pub struct TreeModel {
    pub field_00: i32,
    pub field_04: i32,
    pub kind: i32,
    pub pad: [i32; 13],
    pub seed: i32,
}

pub struct TreeNode {
    pub pad: [u8; 0xe4],
    pub model: Option<TreeModel>,
}

impl TreeNode {
    pub fn describe(
        &self,
        strings: &mut StringArray,
        base_describe: &mut dyn FnMut(&TreeNode, &mut StringArray),
        intern: &mut dyn FnMut() -> String,
        format_kind: &mut dyn FnMut(i32) -> String,
        format_seed: &mut dyn FnMut(i32) -> String,
        format_none: &mut dyn FnMut() -> String,
        resize: &mut dyn FnMut(&mut StringArray, u32),
    ) {
        base_describe(self, strings);
        let s = intern();
        strings.add(s, resize);
        match &self.model {
            Some(model) => {
                let s = format_kind(model.kind);
                strings.add(s, resize);
                let s = format_seed(model.seed);
                strings.add(s, resize);
            }
            None => {
                let s = format_none();
                strings.add(s, resize);
            }
        }
    }
}

// ---- use-weapon package data comparison ----

pub trait WeaponTargetCompare {
    fn differs(&mut self, other: Option<&mut Self>) -> bool;
}

pub struct UseWeaponCompare<T: WeaponTargetCompare> {
    pub is_use_weapon: bool,
    pub choice: Option<crate::wv_b11::m10::FullVariant>,
    pub target: Option<T>,
    pub byte_0c: u8,
    pub byte_0d: u8,
    pub byte_0e: u8,
    pub byte_0f: u8,
    pub byte_10: u8,
    pub byte_11: u8,
    pub value_12: i16,
    pub value_14: i16,
    pub value_16: i16,
    pub float_18: f32,
    pub float_1c: f32,
    pub field_20: i32,
}

impl<T: WeaponTargetCompare> UseWeaponCompare<T> {
    pub fn differs_from(&mut self, other: Option<&mut UseWeaponCompare<T>>) -> bool {
        let other = match other {
            Some(o) if o.is_use_weapon => o,
            _ => return true,
        };
        if self.field_20 != other.field_20 {
            return true;
        }
        if let Some(choice) = &self.choice {
            if choice.differs_from(other.choice.as_ref()) != 0 {
                return true;
            }
        } else if other.choice.is_some() {
            return true;
        }
        if let Some(target) = &mut self.target {
            if target.differs(other.target.as_mut()) {
                return true;
            }
        } else if other.target.is_some() {
            return true;
        }
        if self.byte_0c != other.byte_0c {
            return true;
        }
        if self.byte_0d != other.byte_0d {
            return true;
        }
        if self.byte_0e != other.byte_0e {
            return true;
        }
        if self.byte_0f != other.byte_0f {
            return true;
        }
        if self.byte_10 != other.byte_10 {
            return true;
        }
        if self.byte_11 != other.byte_11 {
            return true;
        }
        if self.value_12 != other.value_12 {
            return true;
        }
        if self.value_14 != other.value_14 {
            return true;
        }
        if self.value_16 != other.value_16 {
            return true;
        }
        let d = (self.float_18 - other.float_18).abs();
        if d > 0.01 {
            return true;
        }
        let e = (self.float_1c - other.float_1c).abs();
        if e > 0.01 {
            return true;
        }
        false
    }
}

// ---- model instance construction from a direction ----

pub struct ModelInstance {
    pub value_08: f32,
    pub value_0c: u32,
    pub value_10: f32,
    pub flag_14: bool,
    pub model: Option<u64>,
    pub path: Option<String>,
    pub notify: bool,
    pub field_21: bool,
    pub rotation_args: (f32, f32, f32),
    pub applied: Option<(u64, [f32; 3], u32, u32, f32, bool)>,
}

pub fn construct_model(
    first: u32,
    second: f32,
    name: Option<String>,
    setup: u64,
    translation: [f32; 3],
    direction: [f32; 3],
    update_a: u32,
    update_b: u32,
    scale: f32,
    shared: bool,
    flag: bool,
) -> ModelInstance {
    let mut instance = ModelInstance {
        value_08: second,
        value_0c: first,
        value_10: 0.0,
        flag_14: false,
        model: None,
        path: None,
        notify: false,
        field_21: false,
        rotation_args: (0.0, 0.0, 0.0),
        applied: None,
    };
    instance.model = None;
    instance.path = name;
    instance.notify = flag;
    instance.field_21 = false;
    let vector = direction;
    let flat_x = vector[0];
    let flat_y = vector[1];
    let length = (flat_x * flat_x + flat_y * flat_y + 0.0f32 * 0.0).sqrt();
    let pitch = vector[2].atan2(length);
    instance.rotation_args = (vector[0].atan2(vector[1]), 0.0, -pitch);
    instance.applied = Some((setup, translation, update_a, update_b, scale, shared));
    instance
}

// ---- global prune pass over the registered link list ----

pub struct PruneItem {
    pub fields: [i32; 5],
    pub id: i32,
    pub count: u16,
    pub alive: bool,
}

pub struct PruneLink {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

pub struct PruneGlobals {
    pub links: Vec<PruneLink>,
    pub items: Vec<PruneItem>,
}

fn update_or_prune(
    globals: &mut PruneGlobals,
    item: Option<usize>,
    argument: i32,
    update: &mut dyn FnMut(&mut PruneItem, i32),
    reset_item: &mut dyn FnMut(&mut PruneItem),
) -> bool {
    let index = match item {
        None => return true,
        Some(i) => i,
    };
    if globals.items[index].count > 0 {
        update(&mut globals.items[index], argument);
        return false;
    }
    globals.items[index].id = -1;
    reset_item(&mut globals.items[index]);
    globals.items[index].alive = false;
    true
}

pub fn prune_pass(
    globals: &mut PruneGlobals,
    head: usize,
    argument: i32,
    update: &mut dyn FnMut(&mut PruneItem, i32),
    reset_item: &mut dyn FnMut(&mut PruneItem),
    splice: &mut dyn FnMut(&mut PruneGlobals, usize, usize),
    destroy_link: &mut dyn FnMut(&mut PruneGlobals, usize),
) {
    let mut current = Some(head);
    let mut previous: Option<usize> = None;
    while let Some(cur) = current {
        if globals.links[cur].next.is_none() && globals.links[cur].item.is_none() {
            return;
        }
        let item = globals.links[cur].item;
        if update_or_prune(globals, item, argument, update, reset_item) {
            match previous {
                Some(prev) => {
                    splice(globals, prev, cur);
                    current = globals.links[prev].next;
                }
                None => {
                    let next = globals.links[cur].next;
                    match next {
                        Some(n) => {
                            globals.links[cur].next = globals.links[n].next;
                            globals.links[cur].item = globals.links[n].item;
                            globals.links[n].next = None;
                            destroy_link(globals, n);
                        }
                        None => {
                            globals.links[cur].item = None;
                        }
                    }
                    current = Some(cur);
                }
            }
        } else {
            previous = Some(cur);
            current = globals.links[cur].next;
        }
    }
}

// ---- proximity check between two references ----

pub struct ProximityOps<'a> {
    pub resolve: &'a mut dyn FnMut(u64) -> Option<u64>,
    pub target_location: &'a mut dyn FnMut(u64) -> i32,
    pub target_cell: &'a mut dyn FnMut(u64) -> Option<(u64, u32)>,
    pub source_location: &'a mut dyn FnMut(u64) -> i32,
    pub source_cell: &'a mut dyn FnMut(u64) -> Option<u64>,
    pub compatible: &'a mut dyn FnMut(Option<u64>, Option<u64>, i32, i32) -> bool,
    pub handler: Option<&'a mut dyn FnMut(u64, u64, &mut bool) -> bool>,
    pub radius_of: &'a mut dyn FnMut(u64) -> i32,
    pub alt_ref: &'a mut dyn FnMut(u64) -> Option<u64>,
    pub alt_radius: &'a mut dyn FnMut(u64) -> i32,
    pub target_position: &'a mut dyn FnMut(u64) -> [f32; 3],
    pub source_position: &'a mut dyn FnMut(u64) -> [f32; 3],
    pub default_radius: i32,
}

pub struct ProximityOwner {
    pub fields: [i32; 11],
    pub has_handler: bool,
}

impl ProximityOwner {
    pub fn is_close(&self, source: Option<u64>, extra: i32, ops: &mut ProximityOps) -> bool {
        let source = match source {
            None => return false,
            Some(s) => s,
        };
        let target = match (ops.resolve)(source) {
            None => return false,
            Some(t) => t,
        };
        let target = match (ops.resolve)(source) {
            None => return false,
            Some(t) => t,
        };
        let target_location = (ops.target_location)(target);
        let mut interior = (ops.target_cell)(target);
        if let Some((_, flags)) = interior {
            if flags & 1 == 0 {
                interior = None;
            }
        }
        let source_location = (ops.source_location)(source);
        let source_interior = (ops.source_cell)(source);
        if !(ops.compatible)(source_interior, interior.map(|(c, _)| c), source_location, target_location) {
            return false;
        }
        let mut handled = false;
        if self.has_handler {
            if let Some(handler) = ops.handler.as_deref_mut() {
                if handler(source, target, &mut handled) {
                    return handled;
                }
            }
        }
        let mut radius = (ops.radius_of)(source);
        if radius == 0 && self.has_handler {
            if let Some(reference) = (ops.alt_ref)(source) {
                radius = (ops.alt_radius)(reference);
            }
        }
        if radius == 0 || radius < 0 {
            radius = ops.default_radius;
        }
        let origin = (ops.target_position)(target);
        let pos = (ops.source_position)(source);
        let offset_x = pos[0] - origin[0];
        let offset_y = pos[1] - origin[1];
        let sq = offset_x * offset_x + offset_y * offset_y;
        let distance = sq.sqrt();
        let mut result = false;
        if (distance as i32) <= radius + extra {
            result = true;
        }
        result
    }
}

// ---- segment crossing test over a triangle's edges ----

pub struct CrossMesh {
    pub fields: [i32; 11],
    pub vertices: Vec<[f32; 3]>,
    pub field_30: i32,
    pub field_34: i32,
    pub field_38: i32,
    pub triangles: Vec<([u16; 3], u16, i32, i32)>,
}

impl CrossMesh {
    pub fn crossing_edge(
        &self,
        triangle: u16,
        ignore_edge: i32,
        start: &[f32; 3],
        end: &[f32; 3],
    ) -> i32 {
        let tri = &self.triangles[triangle as usize];
        let edge_verts = [
            self.vertices[tri.0[0] as usize],
            self.vertices[tri.0[1] as usize],
            self.vertices[tri.0[2] as usize],
        ];
        for i in 0..3i32 {
            if i == ignore_edge {
                continue;
            }
            let mut j = i + 1;
            if j == 3 {
                j = 0;
            }
            let ev_i = &edge_verts[i as usize];
            let ev_j = &edge_verts[j as usize];
            let fa1 = (ev_i[0] - end[0]) * (ev_j[1] - end[1])
                - (ev_i[1] - end[1]) * (ev_j[0] - end[0]);
            let fa2 = (ev_i[0] - start[0]) * (ev_j[1] - start[1])
                - (ev_i[1] - start[1]) * (ev_j[0] - start[0]);
            let fa3 = (start[0] - ev_i[0]) * (end[1] - ev_i[1])
                - (start[1] - ev_i[1]) * (end[0] - ev_i[0]);
            let fa4 = (start[0] - ev_j[0]) * (end[1] - ev_j[1])
                - (start[1] - ev_j[1]) * (end[0] - ev_j[0]);
            if fa1 * fa2 <= 0.0 && fa3 * fa4 <= 0.0 {
                if fa1 == 0.0 {
                    continue;
                }
                if fa4 == 0.0 {
                    continue;
                }
                return i;
            }
        }
        -1
    }
}
