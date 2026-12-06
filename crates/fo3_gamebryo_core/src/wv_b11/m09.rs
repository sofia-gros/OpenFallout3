//! Registration constructors, mask toggles, collection slot replace,
//! node append chains, resource forwarding, list node removal, size
//! computations and presence-byte loads.

// ---- registration constructor: take the next id, push onto the list ----

pub struct RegisteredRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub position: [f32; 3],
    pub id: u32,
    pub field_18: i32,
}

pub struct RegistrationNode {
    pub item: usize,
    pub next: Option<usize>,
}

pub struct RegistrationGlobals {
    pub records: Vec<RegisteredRecord>,
    pub nodes: Vec<RegistrationNode>,
    pub current: Option<usize>,
    pub pending_head: Option<usize>,
    pub next_id: u32,
    pub global_position: [f32; 3],
}

pub fn construct_registered(globals: &mut RegistrationGlobals) -> usize {
    let record = RegisteredRecord {
        field_00: 0,
        field_04: 0,
        position: globals.global_position,
        id: globals.next_id,
        field_18: 0,
    };
    globals.next_id += 1;
    let index = globals.records.len();
    globals.records.push(record);
    if let Some(current) = globals.current {
        let node_index = globals.nodes.len();
        globals.nodes.push(RegistrationNode {
            item: current,
            next: globals.pending_head,
        });
        globals.pending_head = Some(node_index);
    }
    globals.current = Some(index);
    index
}

// ---- mask toggle gated on the manager check ----

pub trait MaskOwner {
    fn set_mask(&mut self, mask: u32);
    fn clear_mask(&mut self, mask: u32);
}

pub struct MaskToggleOwner {
    pub field_04: u32,
    pub field_08: u32,
    pub object: Option<u64>,
    pub field_10: u32,
    pub field_14: u32,
    pub field_18: u32,
    pub flags: u32,
}

impl MaskToggleOwner {
    pub fn apply_toggle(
        &mut self,
        enabled: bool,
        owner: &mut dyn MaskOwner,
        manager_accepts: &mut dyn FnMut(u64) -> bool,
    ) {
        let target = self.object.unwrap_or(0);
        if enabled {
            self.flags |= 0x10000;
            if !manager_accepts(target) {
                owner.set_mask(0x4000_0000);
            }
        } else {
            self.flags &= !0x10000;
            if !manager_accepts(target) {
                owner.clear_mask(0x4000_0000);
            }
        }
    }
}

// ---- map iterator advance over (item, id) keys ----

#[derive(Clone, Copy)]
pub struct PairKey {
    pub field_00: i32,
    pub id: i16,
}

pub struct PairNode {
    pub next: Option<Box<PairNode>>,
    pub key: PairKey,
    pub value: i32,
}

pub struct PairTable {
    pub count: u32,
    pub entries: Vec<Option<PairNode>>,
}

pub fn pair_iterator_next<'a>(
    table: &'a PairTable,
    head: &mut Option<&'a PairNode>,
    out_key: &mut PairKey,
    out_value: &mut i32,
    lookup: &mut dyn FnMut(&PairTable, PairKey) -> usize,
) {
    let node = head.unwrap();
    out_key.field_00 = node.key.field_00;
    out_key.id = node.key.id;
    *out_value = node.value;
    if let Some(next) = node.next.as_deref() {
        *head = Some(next);
        return;
    }
    let mut i = lookup(table, node.key) + 1;
    while i < table.count as usize {
        if let Some(entry) = table.entries[i].as_ref() {
            *head = Some(entry);
            return;
        }
        i += 1;
    }
    *head = None;
}

// ---- collection slot replace at index 5 ----

pub trait SlotCollection {
    fn get_slot(&mut self, index: u32) -> Option<u64>;
    fn remove_slot(&mut self, index: u32);
    fn set_slot(&mut self, value: u64);
}

pub struct SlotOwner {
    pub fields: [i32; 60],
    pub collection: Option<Box<dyn SlotCollection>>,
}

impl SlotOwner {
    pub fn replace_slot(&mut self, value: Option<u64>) -> bool {
        let collection = match self.collection.as_mut() {
            None => return false,
            Some(c) => c,
        };
        let value = match value {
            None => return false,
            Some(v) => v,
        };
        let old = collection.get_slot(5);
        if let Some(old) = old {
            if old == value {
                return false;
            }
            collection.remove_slot(5);
        }
        collection.set_slot(value);
        true
    }
}

// ---- append all items of a source chain into this chain ----

pub struct AppendNode {
    pub item: Option<u64>,
    pub next: Option<Box<AppendNode>>,
}

impl AppendNode {
    pub fn last(&mut self) -> &mut AppendNode {
        let mut tail = self;
        while tail.next.is_some() {
            tail = tail.next.as_deref_mut().unwrap();
        }
        tail
    }
    pub fn append_item(&mut self, value: u64, allocate: &mut dyn FnMut() -> AppendNode) {
        let tail = self.last();
        if tail.item.is_some() {
            let mut node = allocate();
            node.item = Some(value);
            node.next = None;
            tail.next = Some(Box::new(node));
        } else {
            tail.item = Some(value);
        }
    }
    pub fn copy_chain_from(&mut self, source: &AppendNode, allocate: &mut dyn FnMut() -> AppendNode) {
        let mut current = Some(source);
        let has_content = match current {
            Some(node) => node.next.is_some() || node.item.is_some(),
            None => false,
        };
        if has_content {
            while let Some(node) = current {
                if let Some(item) = node.item {
                    self.append_item(item, allocate);
                }
                current = node.next.as_deref();
            }
        }
    }
}

// ---- resource forwarding through a refcounted handle ----

pub trait ResourceOwner {
    fn receive(&mut self, resource: u64);
}

pub fn forward_resource(
    first: u64,
    second: u64,
    owner: &mut dyn ResourceOwner,
    fourth: u64,
    fifth: u64,
    query: &mut dyn FnMut(u64, u64, &mut Option<u64>, u64, u64) -> bool,
    wrap: &mut dyn FnMut(u64) -> u64,
) -> bool {
    let mut resource = None;
    if query(first, second, &mut resource, fourth, fifth) {
        owner.receive(wrap(resource.unwrap_or(0)));
        return true;
    }
    false
}

// ---- remove the iterator node from a doubly linked list ----

pub struct LinkedNode {
    pub next: Option<usize>,
    pub previous: Option<usize>,
    pub value: Option<u64>,
}

pub struct LinkedList {
    pub nodes: Vec<Option<LinkedNode>>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub count: u32,
}

impl LinkedList {
    fn take_node(&mut self, index: usize) -> LinkedNode {
        self.nodes[index].take().unwrap()
    }
    fn remove_head(&mut self, free_node: &mut dyn FnMut(LinkedNode)) -> Option<u64> {
        let index = self.head.unwrap();
        let node = self.take_node(index);
        self.head = node.next;
        if let Some(head) = self.head {
            self.nodes[head].as_mut().unwrap().previous = None;
        } else {
            self.tail = None;
        }
        let value = node.value;
        free_node(node);
        self.count -= 1;
        value
    }
    fn remove_tail(&mut self, free_node: &mut dyn FnMut(LinkedNode)) -> Option<u64> {
        let index = self.tail.unwrap();
        let node = self.take_node(index);
        self.tail = node.previous;
        if let Some(tail) = self.tail {
            self.nodes[tail].as_mut().unwrap().next = None;
        } else {
            self.head = None;
        }
        let value = node.value;
        free_node(node);
        self.count -= 1;
        value
    }
    pub fn remove_at_iterator(
        &mut self,
        iterator: &mut Option<usize>,
        free_node: &mut dyn FnMut(LinkedNode),
    ) -> Option<u64> {
        let index = iterator.unwrap();
        if Some(index) == self.head {
            *iterator = self.nodes[index].as_ref().unwrap().next;
            return self.remove_head(free_node);
        }
        if Some(index) == self.tail {
            *iterator = None;
            return self.remove_tail(free_node);
        }
        let previous = self.nodes[index].as_ref().unwrap().previous;
        let next = self.nodes[index].as_ref().unwrap().next;
        *iterator = next;
        if let Some(prev) = previous {
            self.nodes[prev].as_mut().unwrap().next = next;
        }
        if let Some(n) = next {
            self.nodes[n].as_mut().unwrap().previous = previous;
        }
        let node = self.take_node(index);
        let value = node.value;
        free_node(node);
        self.count -= 1;
        value
    }
}

// ---- size of a referenced object, or the location fallback ----

pub struct SizedObject {
    pub fields: [u32; 7],
    pub target: Option<Box<SizedTarget>>,
}

pub struct SizedTarget {
    pub kind: u8,
    pub size_a: [f32; 3],
    pub size_b: [f32; 3],
}

pub trait SizedLocation {
    fn find_ref(&mut self, actor: u64) -> Option<SizedObject>;
    fn fallback_size(&mut self) -> u32;
}

pub fn computed_size(
    location: &mut dyn SizedLocation,
    actor: u64,
    max3: &mut dyn FnMut(f32, f32) -> f32,
) -> u32 {
    if let Some(found) = location.find_ref(actor) {
        let object = &found;
        if let Some(target) = &object.target {
            if target.kind == 21 && location.fallback_size() as f32 == 0.0 {
                let mut size = [
                    target.size_a[0] - target.size_b[0],
                    target.size_a[1] - target.size_b[1],
                    target.size_a[2] - target.size_b[2],
                ];
                let _ = &mut size;
                let partial = max3(size[0], size[1]);
                let amount = max3(partial, size[2]) * 0.5;
                return amount as u32;
            }
        }
        return location.fallback_size();
    }
    0
}

// ---- append with placement reconstruction of the record ----

#[derive(Clone, Copy)]
pub struct DefaultRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub word_08: u16,
}

impl DefaultRecord {
    pub fn new() -> Self {
        let mut record = Self {
            field_00: 0,
            field_04: 0,
            word_08: 0,
        };
        record.field_04 = 0;
        record.word_08 = 0xffff;
        record.field_00 = -1;
        record
    }
}

pub struct DefaultRecordArray {
    pub field_00: i32,
    pub entries: Vec<DefaultRecord>,
}

pub struct DefaultRecordOwner {
    pub fields: [i32; 18],
    pub array: DefaultRecordArray,
}

impl DefaultRecordOwner {
    pub fn append(
        &mut self,
        value: DefaultRecord,
        reserve: &mut dyn FnMut(&mut DefaultRecordArray) -> u32,
    ) -> u32 {
        let array = &mut self.array;
        let index = reserve(array);
        array.entries[index as usize] = DefaultRecord::new();
        array.entries[index as usize] = value;
        index
    }
}

// ---- value plus presence-byte location load ----

pub struct ValuePresenceOwner<T: crate::wv_b11::m08::LocationLoad> {
    pub field_00: i32,
    pub location: Option<T>,
    pub value: f32,
}

impl<T: crate::wv_b11::m08::LocationLoad> ValuePresenceOwner<T> {
    pub fn load_from(
        &mut self,
        file: &mut dyn crate::wv_b11::m04::ValueFile,
        create: &mut dyn FnMut() -> T,
    ) {
        file.read_bytes(&mut self.value.to_ne_bytes());
        let mut present = 0u8;
        file.read_bytes(&mut present.to_ne_bytes());
        if present != 0 {
            let mut created = create();
            created.load(file);
            self.location = Some(created);
        }
    }
}

// ---- grid entry access with a dimension bound ----

#[derive(Clone, Copy)]
pub struct GridEntry {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
}

pub struct GridEntries {
    pub fields: [i32; 42],
    pub dimension: u32,
    pub field_ac: i32,
    pub field_b0: i32,
    pub field_b4: i32,
    pub field_b8: i32,
    pub field_bc: i32,
    pub field_c0: i32,
    pub field_c4: i32,
    pub field_c8: i32,
    pub entries: Vec<GridEntry>,
}

impl GridEntries {
    pub fn entry_at(&mut self, index: u32) -> Option<&mut GridEntry> {
        if index >= self.dimension * self.dimension {
            return None;
        }
        Some(&mut self.entries[index as usize])
    }
}

// ---- form-parameter type check against the command tables ----

pub struct FunctionData {
    pub function: u16,
}

pub struct ParamInfo {
    pub type_id: u32,
}

pub struct CommandInfo {
    pub num_params: u16,
    pub params: Vec<ParamInfo>,
}

pub struct ParamTypeInfo {
    pub is_form: bool,
    pub bytes: [u8; 7],
}

pub fn param_is_form(
    data: Option<&FunctionData>,
    param: u32,
    commands: &[CommandInfo],
    types: &[ParamTypeInfo],
    special_check: &mut dyn FnMut(&FunctionData, u32) -> bool,
) -> bool {
    let mut is_form = false;
    if let Some(data) = data {
        if data.function as u32 + 0x1000 == 0x1198 {
            is_form = special_check(data, param);
        } else if param < param_count(Some(data), commands) {
            is_form = types[commands[data.function as usize].params[param as usize].type_id as usize].is_form;
        }
    }
    is_form
}

pub fn param_count(data: Option<&FunctionData>, commands: &[CommandInfo]) -> u32 {
    let mut count = 0u32;
    if let Some(data) = data {
        count = commands[data.function as usize].num_params as u32;
    }
    count
}

// ---- owner save: payload, presence flags, parts, then the value ----

pub trait SaveWriter {
    fn write_block(&mut self, bytes: &[u8]);
}

pub trait SaveFirstPart {
    fn save_to(&mut self, writer: &mut dyn SaveWriter);
}

pub trait SaveSecondPart {
    fn save_to(&mut self, writer: &mut dyn SaveWriter);
}

pub trait SaveThirdPart {
    fn save_to(&mut self, writer: &mut dyn SaveWriter);
}

pub struct SaveOwner {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub id: u32,
    pub field_10: i32,
    pub field_14: i32,
    pub value: u32,
    pub payload: [u8; 12],
    pub third: Option<Box<dyn SaveThirdPart>>,
    pub first: Option<Box<dyn SaveFirstPart>>,
    pub second: Option<Box<dyn SaveSecondPart>>,
}

impl SaveOwner {
    pub fn save_to(
        &mut self,
        writer: &mut dyn SaveWriter,
        manager_accepts: &mut dyn FnMut(u32) -> bool,
    ) {
        if manager_accepts(self.id) {
            writer.write_block(&self.payload);
            let mut flags = 0u8;
            if self.first.is_some() {
                flags = 1;
            }
            if self.second.is_some() {
                flags |= 2;
            }
            if self.third.is_some() {
                flags |= 4;
            }
            writer.write_block(&flags.to_le_bytes());
            if let Some(first) = self.first.as_mut() {
                first.save_to(writer);
            }
            if let Some(second) = self.second.as_mut() {
                second.save_to(writer);
            }
            if let Some(third) = self.third.as_mut() {
                third.save_to(writer);
            }
            writer.write_block(&self.value.to_ne_bytes());
        }
    }
}

// ---- copy form data between actor-value records ----

pub struct CopyString {
    pub data: Option<String>,
    pub length: u16,
    pub word_06: u16,
}

impl CopyString {
    pub fn copy_from(&mut self, source: &CopyString, copy: &mut dyn FnMut(&mut String, &str)) {
        if let (Some(dst), Some(src)) = (self.data.as_mut(), source.data.as_deref()) {
            copy(dst, src);
        }
    }
}

pub struct ActorValueCopy {
    pub fields_10: [i32; 11],
    pub field_38: i32,
    pub text: CopyString,
    pub field_44: i32,
    pub field_48: i32,
    pub field_4c: i32,
    pub field_50: i32,
    pub field_54: i32,
    pub field_58: i32,
    pub values: [i32; 15],
    pub is_actor_value: bool,
}

impl ActorValueCopy {
    pub fn copy_from_form(
        &mut self,
        source: Option<&ActorValueCopy>,
        virtual_call: &mut dyn FnMut(&mut ActorValueCopy),
        string_copy: &mut dyn FnMut(&mut String, &str),
        base_apply: &mut dyn FnMut(&mut ActorValueCopy, &ActorValueCopy),
    ) {
        virtual_call(self);
        if let Some(other) = source {
            if other.is_actor_value {
                self.field_38 = other.field_38;
                self.text.copy_from(&other.text, string_copy);
                self.field_44 = other.field_44;
                self.field_4c = other.field_4c;
                self.field_50 = other.field_50;
                self.field_54 = other.field_54;
                self.field_58 = other.field_58;
                let mut i = 0usize;
                while i < self.field_58 as usize && i < 15 {
                    self.values[i] = other.values[i];
                    i += 1;
                }
                while i < 15 {
                    self.values[i] = 0x49;
                    i += 1;
                }
                base_apply(self, other);
            }
        }
    }
}

// ---- triangle cross product ----

pub fn triangle_cross(
    verts: &[[f32; 3]],
    tris: &[[u16; 6]],
    index: u16,
) -> [f32; 3] {
    let tri = &tris[index as usize];
    let p0 = verts[tri[0] as usize];
    let p1 = verts[tri[1] as usize];
    let p2 = verts[tri[2] as usize];
    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ]
}

// ---- key-driven cleanup over the global node list ----

pub struct CleanupItem {
    pub key: u32,
    pub list: Option<Box<CleanupNode>>,
}

pub struct CleanupNode {
    pub item: Option<CleanupItem>,
    pub next: Option<Box<CleanupNode>>,
}

pub fn cleanup_by_key(head: &mut CleanupNode, key: u32) {
    let mut node: Option<&mut CleanupNode> = Some(head);
    loop {
        let current = match node {
            None => break,
            Some(n) => n,
        };
        if current.next.is_none() && current.item.is_none() {
            break;
        }
        let item_ptr = current.item.as_mut();
        let next = current.next.as_deref_mut();
        node = next;
        let item = match item_ptr {
            None => continue,
            Some(i) => i,
        };
        if item.key == 0 {
            continue;
        }
        if item.key == key {
            item.list = None;
        }
        if let Some(list) = item.list.as_deref_mut() {
            cleanup_inner_list(list, key);
        }
    }
}

fn cleanup_inner_list(list: &mut CleanupNode, key: u32) {
    let mut node: Option<&mut CleanupNode> = Some(list);
    while let Some(current) = node {
        if current.item.is_none() {
            break;
        }
        let cur_key = current.item.as_ref().unwrap().key;
        let next = current.next.as_deref_mut();
        if cur_key == key {
            current.item = None;
            break;
        }
        node = next;
    }
}

// ---- reset: clear fields, copy an empty data block, manager-gated flag ----

pub struct ResetData {
    pub field_00: u32,
    pub field_04: u32,
}

impl ResetData {
    pub fn copy_bytes_from(&mut self, source: &ResetData) {
        self.field_00 = source.field_00;
        self.field_04 = source.field_04;
    }
}

pub struct ResetOwner {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub id: Option<u64>,
    pub field_10: u32,
    pub field_14: u32,
    pub field_18: i32,
    pub flags: u32,
    pub byte_20: i8,
    pub byte_21: u8,
    pub half_22: u16,
    pub half_24: u16,
    pub half_26: u16,
    pub field_28: u32,
    pub field_2c: u32,
    pub field_30: u32,
    pub field_34: u32,
    pub data: ResetData,
    pub field_40: u32,
    pub field_44: u32,
    pub field_48: u32,
}

impl ResetOwner {
    pub fn reset(&mut self, manager_accepts: &mut dyn FnMut(u64) -> bool) {
        self.flags = 0;
        self.half_24 = 0;
        self.half_22 = 0;
        self.field_2c = 0;
        self.field_30 = 0;
        self.field_34 = 0;
        self.field_48 = 0;
        self.field_28 = 0;
        {
            let empty = ResetData {
                field_00: 0,
                field_04: 0,
            };
            self.data.copy_bytes_from(&empty);
        }
        let key = self.id.unwrap_or(0);
        self.field_18 = -1;
        self.byte_20 = -1;
        if manager_accepts(key) {
            self.flags &= !0x800;
        }
    }
}

// ---- chained clip calls over the six stored matrices ----

pub struct ClipOwner {
    pub pad_00: [u8; 0x64],
    // in canon order: +0x64, +0x74, +0x84, +0x94, +0xb4, +0xa4
    pub matrices: [[u8; 16]; 6],
}

impl ClipOwner {
    pub fn run_chain(
        &mut self,
        p1: u64,
        p2: u64,
        p3: u64,
        p4: u64,
        p5: u64,
        p6: u64,
        p7: u64,
        step: &mut dyn FnMut(&[u8; 16], [u64; 7]) -> i32,
    ) -> i32 {
        // buffer tokens: 1 = the 24-word buffer, 2 = the second 27-word
        // buffer, 3 = the first 27-word buffer (canon passes &C, &B, &A)
        let m = self.matrices;
        let mut r = step(&m[0], [p1, p2, p3, p4, 1, 2, 3]);
        loop {
            if r == 0 {
                break;
            }
            r = step(&m[1], [r as u64, 1, 2, 3, p5, p6, p7]);
            if r == 0 {
                break;
            }
            r = step(&m[2], [r as u64, p5, p6, p7, 1, 2, 3]);
            if r == 0 {
                break;
            }
            r = step(&m[3], [r as u64, 1, 2, 3, p5, p6, p7]);
            if r == 0 {
                break;
            }
            r = step(&m[4], [r as u64, p5, p6, p7, 1, 2, 3]);
            if r == 0 {
                break;
            }
            r = step(&m[5], [r as u64, 1, 2, 3, p5, p6, p7]);
            break;
        }
        r
    }
}
