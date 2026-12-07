//! Global bitmask writes, constant tables, lazy creation, map clearing,
//! sorted list insertion, record resets, find-and-remove, singletons,
//! gated processing, part fetching and constructor chains.

// ---- write a bitmask entry into the global table ----

pub struct MaskOwner {
    pub fields: [u32; 27],
    pub value: u32,
    pub zero: f32,
}

impl MaskOwner {
    pub fn write_mask(&mut self, index: i32, value: u32, table: &mut [u64]) {
        self.zero = 0.0;
        let copy = value;
        self.value = copy;
        let mut index = index;
        if index < 0x23 {
            index = 0x27;
        }
        table[index as usize] = ((1u64) << (copy & 0x7f)) | 0x22757;
    }
}

// ---- constant lookup by index ----

pub fn constant_at(index: i32, globals: &[f32; 12]) -> f32 {
    match index {
        0 => globals[0],
        1 => globals[1],
        2 => globals[2],
        3 => globals[3],
        4 => globals[4],
        5 => globals[5],
        6 => globals[6],
        7 => globals[7],
        8 => globals[8],
        9 => globals[9],
        24 => globals[10],
        25 => globals[11],
        _ => 0.0,
    }
}

// ---- lazy input creation gated on the state field ----

pub struct LazyInput {
    pub table: u64,
    pub text: String,
    pub length: u16,
}

impl LazyInput {
    pub fn length(&self) -> usize {
        if self.length == 0xffff {
            self.text.len()
        } else {
            self.length as usize
        }
    }
}

pub struct LazyOwner {
    pub fields: [i32; 2],
    pub state: i32,
    pub fields2: [i32; 2],
    pub input: Option<usize>,
}

impl LazyOwner {
    pub fn ensure_input(
        &mut self,
        inputs: &[LazyInput],
        input: Option<usize>,
        create: &mut dyn FnMut(usize) -> u64,
        register: &mut dyn FnMut(u64),
        fallback: &mut dyn FnMut(i32),
    ) {
        if self.state == 0 {
            if let Some(index) = input {
                if inputs[index].length() != 0 {
                    let created = create(index);
                    register(created);
                    self.input = input;
                } else {
                    fallback(0);
                }
            } else {
                fallback(0);
            }
        }
    }
}

// ---- clear a map, releasing each key payload first ----

pub struct ReleaseMapEntry {
    pub payload: u64,
}

pub struct ReleaseMap {
    pub field_00: i32,
    pub count: u32,
    pub buckets: Vec<Option<usize>>,
    pub entries: Vec<ReleaseMapEntry>,
}

impl ReleaseMap {
    pub fn first(&self) -> Option<usize> {
        for i in 0..self.count as usize {
            if let Some(entry) = self.buckets[i] {
                return Some(entry);
            }
        }
        None
    }
}

pub struct ReleaseMapOwner {
    pub fields: [i32; 6],
    pub map: ReleaseMap,
}

impl ReleaseMapOwner {
    pub fn clear_map(
        &mut self,
        iterate: &mut dyn FnMut(&ReleaseMap, &mut Option<usize>) -> Option<usize>,
        release: &mut dyn FnMut(u64),
        clear: &mut dyn FnMut(&mut ReleaseMap),
    ) {
        let mut cursor = self.map.first();
        while cursor.is_some() {
            let key = iterate(&self.map, &mut cursor);
            if let Some(entry) = key {
                release(self.map.entries[entry].payload);
            }
        }
        clear(&mut self.map);
    }
}

// ---- sorted insertion into a node list ----

pub struct InsertNode {
    pub item: Option<u64>,
    pub next: Option<usize>,
}

pub struct InsertList {
    pub nodes: Vec<InsertNode>,
    pub head: Option<usize>,
}

impl InsertList {
    fn is_empty(&self) -> bool {
        match self.head {
            None => true,
            Some(index) => self.nodes[index].next.is_none() && self.nodes[index].item.is_none(),
        }
    }
}

pub fn sorted_insert(
    item: Option<u64>,
    list: &mut InsertList,
    arg: i32,
    before: &mut dyn FnMut(u64, u64, i32) -> bool,
    insert_at: &mut dyn FnMut(&mut InsertList, usize, u64),
    append_at: &mut dyn FnMut(&mut InsertList, usize, u64),
) {
    let p = match item {
        None => return,
        Some(v) => v,
    };
    if list.is_empty() {
        let head = list.head.unwrap_or(0);
        insert_at(list, head, p);
        return;
    }
    let mut node = list.head;
    while let Some(index) = node {
        if list.nodes[index].next.is_none() && list.nodes[index].item.is_none() {
            break;
        }
        if list.nodes[index].item == Some(p) {
            return;
        }
        if before(list.nodes[index].item.unwrap_or(0), p, arg) {
            insert_at(list, index, p);
            return;
        }
        if list.nodes[index].next.is_none() {
            append_at(list, index, p);
            return;
        }
        node = list.nodes[index].next;
    }
}

// ---- record reset to defaults ----

pub struct ResetRecord {
    pub field_00: u32,
    pub kind: u8,
    pub byte_05: u8,
    pub byte_06: u8,
    pub byte_07: u8,
    pub fields: [u32; 6],
    pub id: u16,
    pub enabled: u8,
    pub flags: [u8; 4],
    pub byte_27: u8,
    pub text: String,
    pub field_2c: u32,
    pub field_30: u32,
    pub field_34: u32,
    pub value_38: u32,
    pub value_3c: u32,
    pub value_40: u32,
    pub value_44: u32,
    pub value_48: u32,
    pub value_4c: u32,
}

impl ResetRecord {
    pub fn reset(&mut self, set_text: &mut dyn FnMut(&mut String)) {
        self.flags = [0; 4];
        self.value_4c = 0;
        self.enabled = 0;
        self.id = 0xffff;
        self.kind = 0x46;
        self.value_38 = 0;
        self.value_48 = 0;
        set_text(&mut self.text);
        self.value_3c = 0;
        self.value_40 = 0;
        self.value_44 = 1;
    }
}

// ---- find a node by key and optionally remove it ----

pub struct FindNode {
    pub key: u32,
    pub value: Option<u64>,
    pub alive: bool,
}

pub struct FindOwner {
    pub field_00: i32,
    pub nodes: Vec<FindNode>,
}

impl FindOwner {
    pub fn find_and_maybe_remove(
        &mut self,
        key: u32,
        remove: Option<u64>,
        consume: &mut dyn FnMut(&mut FindNode, u64),
        remove_node: &mut dyn FnMut(&mut FindOwner, usize),
    ) -> Option<usize> {
        let entry = self.nodes.iter().position(|n| n.alive && n.key == key);
        if let Some(index) = entry {
            if let Some(remove) = remove {
                if self.nodes[index].value.is_some() {
                    consume(&mut self.nodes[index], remove);
                }
                if self.nodes[index].value.is_none() {
                    remove_node(self, index);
                }
            }
            return Some(index);
        }
        None
    }
}

// ---- lazy singleton access ----

pub fn get_singleton(
    slot: &mut Option<u64>,
    construct: &mut dyn FnMut() -> u64,
) -> u64 {
    if slot.is_none() {
        *slot = Some(construct());
    }
    slot.unwrap()
}

// ---- condition evaluation with two node probes ----

pub struct EvalEntry {
    pub fields_a: [i32; 2],
    pub flags08: u32,
    pub fields_b: [i32; 5],
    pub bytes: [u8; 5],
    pub flags25: i8,
}

impl EvalEntry {
    fn stop_flag(&self, bit: u32) -> bool {
        (self.flags25 >> bit) & 1 != 0
    }
    pub fn evaluate(
        &self,
        result: &mut bool,
        other: Option<u64>,
        actor: u64,
        object: u64,
        probe_other: &mut dyn FnMut(u64, u64, &mut bool, i32) -> bool,
        probe_self: &mut dyn FnMut(u64, u64, &mut bool, i32) -> bool,
    ) -> bool {
        if (self.flags08 >> 5) & 1 != 0 {
            return false;
        }
        if self.stop_flag(2) && self.bytes[2] != 0 {
            return false;
        }
        let mut r = false;
        if other.is_none() || probe_other(actor, object, result, 0) {
            r = probe_self(actor, object, result, 0);
        }
        r
    }
}

// ---- insert into a growable word array ----

pub struct WordArray {
    pub flags: u32,
    pub data: Vec<u32>,
    pub capacity: u32,
    pub size: u32,
    pub count: u32,
    pub growth: u32,
}

impl WordArray {
    pub fn insert(
        &mut self,
        index: u32,
        value: u32,
        init: &mut dyn FnMut(&mut WordArray),
        grow: &mut dyn FnMut(&mut WordArray, u32),
        set_at: &mut dyn FnMut(&mut WordArray, u32, u32),
    ) {
        init(self);
        if index > self.size {
            if index >= self.capacity {
                let target = index + self.growth;
                grow(self, target);
            }
            set_at(self, index, value);
            return;
        }
        let new_size = self.size + 1;
        if self.capacity < new_size {
            let target = new_size + self.growth;
            grow(self, target);
        }
        let from = index as usize;
        let to = from + 1;
        let len = (self.size - index) as usize;
        self.data.copy_within(from..from + len, to);
        self.size += 1;
        self.count = self.size;
        self.data[index as usize] = value;
    }
}

// ---- gated processing from the root of a parent chain ----

pub struct GateNode {
    pub fields: [i32; 3],
    pub parent: Option<usize>,
    pub fields2: [i32; 3],
    pub field_1c: u32,
}

pub struct GateOwner {
    pub fields: [i32; 29],
    pub word: u32,
    pub threshold: f32,
}

impl GateOwner {
    pub fn process_gated(
        &self,
        nodes: &[GateNode],
        input: usize,
        other_value: f32,
        process: &mut dyn FnMut(usize),
    ) {
        let mut root = input;
        while let Some(parent) = nodes[root].parent {
            root = parent;
        }
        let flags = nodes[root].field_1c;
        let high = (self.word >> 16) as u16;
        if ((self.word ^ flags) & 0x7f) != 0 || (flags >> 16) as u16 == high {
            if self.threshold <= other_value {
                process(input);
            }
        }
    }
}

// ---- fetch an object's part through a flag-dependent source ----

pub struct PartData {
    pub fields: [u32; 9],
    pub flags: u32,
    pub handle: u64,
}

pub struct PartInput {
    pub fields: [u32; 15],
    pub data: Option<usize>,
}

pub fn fetch_part(
    input: Option<&PartInput>,
    datas: &[PartData],
    global_object: Option<(u64, Option<u64>)>,
    resolve_handle: &mut dyn FnMut(u64) -> Option<(u64, Option<u64>)>,
) -> u64 {
    let mut result = 0u64;
    if let Some(input) = input {
        if let Some(data_index) = input.data {
            let data = &datas[data_index];
            let object = if data.flags & 1 != 0 {
                resolve_handle(data.handle)
            } else {
                global_object
            };
            if let Some((_, part)) = object {
                if let Some(part) = part {
                    result = part - 8;
                }
            }
        }
    }
    result
}

// ---- explicit destroy: free the text, then drain the list ----

pub struct TextOwner {
    pub text: Option<u64>,
    pub length: u32,
    pub field_08: i32,
    pub nodes: Vec<crate::wv_b26::m02::ValueNode>,
    pub first: Option<usize>,
    pub last: Option<usize>,
    pub count: u32,
}

impl TextOwner {
    pub fn destroy(
        &mut self,
        free: &mut dyn FnMut(u64),
        destroy_node: &mut dyn FnMut(usize),
    ) {
        self.length = 0;
        if let Some(text) = self.text {
            free(text);
        }
        self.text = None;
        while self.count != 0 {
            let index = self.first.unwrap();
            let next = self.nodes[index].next;
            self.first = next;
            if let Some(first) = self.first {
                self.nodes[first].previous = None;
            } else {
                self.last = None;
            }
            let value = self.nodes[index].value;
            destroy_node(index);
            self.count -= 1;
            if let Some(value) = value {
                free(value);
            }
        }
    }
}

// ---- listener construction chain ----

pub struct ListenerRecord {
    pub table: u64,
    pub field_04: i32,
    pub enabled: bool,
    pub field_0c: i32,
    pub field_10: i32,
    pub flag_14: bool,
    pub map_table: u64,
    pub map_count: u32,
    pub map_buckets: Option<u64>,
    pub map_field_0c: u32,
}

pub fn construct_listener(
    tables: (u64, u64, u64),
    allocate: &mut dyn FnMut(u32) -> u64,
    zero_fill: &mut dyn FnMut(u64, u32),
) -> ListenerRecord {
    let mut record = ListenerRecord {
        table: 0,
        field_04: 0,
        enabled: false,
        field_0c: 0,
        field_10: 0,
        flag_14: false,
        map_table: 0,
        map_count: 0,
        map_buckets: None,
        map_field_0c: 0,
    };
    record.field_0c = 0;
    record.field_10 = 0;
    record.field_04 = 0;
    record.enabled = true;
    record.table = tables.0;
    record.map_table = tables.1;
    record.map_count = 37;
    record.map_field_0c = 0;
    record.map_buckets = Some(allocate(148));
    zero_fill(record.map_buckets.unwrap(), 37 * 4);
    record.map_table = tables.2;
    record.flag_14 = true;
    record
}
