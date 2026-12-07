//! Cached getters, keyed array removal, aligned node creation,
//! query results, state transitions, positional list removal,
//! setting registration, receiver refresh and tree summation.

// ---- shared cache storage for the cached getters ----

#[derive(Clone, Copy)]
pub struct CacheGlobals {
    pub a: f32,
    pub b: f32,
}

// ---- cached getter: refresh from input byte, clamp below ----

pub struct CacheInput {
    pub fields: [i32; 20],
    pub value: u8,
}

pub struct CacheOwnerA {
    pub fields: [i32; 3],
    pub input: Option<CacheInput>,
    pub rest: [i32; 68],
    pub flags: u32,
}

pub fn cached_value_a(
    owner: &mut CacheOwnerA,
    globals: &mut CacheGlobals,
    base: f32,
    divisor: f64,
    threshold: f64,
) -> f32 {
    if owner.flags & 0x1000 != 0 {
        if owner.flags & 0x100 != 0 {
            if let Some(input) = &owner.input {
                globals.a = (input.value as f64 / divisor) as f32;
                owner.flags &= !0x100;
            }
        }
        let value = globals.a - base;
        globals.b = if (value as f64) < threshold { 0.0 } else { value };
        owner.flags &= !0x1000;
    }
    globals.b
}

// ---- cached getter: refresh from data byte, clamp above ----

pub struct CacheData {
    pub fields: [i32; 20],
    pub byte_50: u8,
    pub byte_51: u8,
    pub byte_52: u8,
    pub byte_53: u8,
}

pub struct CacheOwnerB {
    pub fields: [i32; 3],
    pub data: Option<CacheData>,
    pub rest: [i32; 68],
    pub flags: u32,
}

pub fn cached_value_b(
    owner: &mut CacheOwnerB,
    globals: &mut CacheGlobals,
    base: f32,
    divisor: f64,
    threshold: f64,
    limit: f32,
) -> f32 {
    if owner.flags & 0x2000 != 0 {
        if owner.flags & 0x800 != 0 {
            if let Some(data) = &owner.data {
                globals.a = (data.byte_53 as f64 / divisor) as f32;
                owner.flags &= !0x800;
            }
        }
        let value = base + globals.a;
        globals.b = if (value as f64) > threshold {
            limit
        } else {
            value
        };
        owner.flags &= !0x2000;
    }
    globals.b
}

// ---- cached getter: byte 0x52 divided by 6 ----

pub struct ClockRecord {
    pub fields: [i32; 20],
    pub byte_50: u8,
    pub byte_51: u8,
    pub byte_52: u8,
    pub byte_53: u8,
}

pub struct ClockOwner {
    pub fields: [i32; 3],
    pub record: Option<ClockRecord>,
    pub rest: [i32; 68],
    pub flags: u32,
}

pub fn cached_value_c(owner: &mut ClockOwner, cache: &mut f32) -> f32 {
    if owner.flags & 0x400 != 0 && owner.record.is_some() {
        *cache = (owner.record.as_ref().unwrap().byte_52 as f64 / 6.0) as f32;
        owner.flags &= !0x400;
    }
    *cache
}

// ---- cached getter: actor byte divided by 6 ----

pub struct ActorByte {
    pub fields: [u32; 20],
    pub value: u8,
}

pub struct CacheOwnerD {
    pub fields: [u32; 3],
    pub actor: Option<ActorByte>,
    pub rest: [u32; 68],
    pub flags: u32,
}

pub fn cached_value_d(owner: &mut CacheOwnerD, cache: &mut f32) -> f32 {
    if owner.flags & 0x100 != 0 && owner.actor.is_some() {
        *cache = (owner.actor.as_ref().unwrap().value as f64 / 6.0) as f32;
        owner.flags &= !0x100;
    }
    *cache
}

// ---- remove a value from the keyed node's array ----

pub struct ArrayNode {
    pub fields: [i32; 4],
    pub link_flags: u32,
    pub link_next: Option<usize>,
    pub link_payload: Option<u64>,
    pub link_key: u32,
    pub rest: [i32; 8],
    pub array: Vec<u64>,
    pub array_count: usize,
}

pub struct KeyedArrayOwner {
    pub fields: [i32; 5],
    pub nodes: Vec<ArrayNode>,
    pub head: Option<usize>,
    pub links: Vec<(Option<usize>, u32)>,
    pub link_head: Option<usize>,
}

pub fn remove_from_keyed_array(
    owner: &mut KeyedArrayOwner,
    key: u32,
    value: u64,
    search: &mut dyn FnMut(&[u64], usize, u64) -> i32,
    remove_node: &mut dyn FnMut(&mut KeyedArrayOwner, usize),
) {
    let node_index = match owner.head {
        None => return,
        Some(n) => n,
    };
    let mut link = owner.link_head;
    let mut found = None;
    while let Some(index) = link {
        if owner.links[index].1 == key {
            found = Some(index);
            break;
        }
        link = owner.links[index].0;
    }
    let _ = node_index;
    let found = match found {
        None => return,
        Some(f) => f,
    };
    let node = found;
    let index = search(
        &owner.nodes[node].array,
        owner.nodes[node].array_count,
        value,
    );
    if index != -1 {
        let index = index as usize;
        let count = owner.nodes[node].array_count;
        let mut n = count - index - 1;
        if n >= 1 {
            n = 1;
        }
        owner.nodes[node]
            .array
            .copy_within(count - n..count, index);
        owner.nodes[node].array_count -= 1;
    }
    if owner.nodes[node].array_count == 0 {
        remove_node(owner, node);
    }
}

// ---- get or create an aligned keyed node ----

pub struct AlignedNode {
    pub table: u64,
    pub fields: [i32; 3],
    pub link_flags: u32,
    pub link_next: Option<usize>,
    pub link_payload: Option<u64>,
    pub link_key: u32,
    pub vec_a: [f32; 4],
    pub vec_b: [f32; 4],
    pub mask: u32,
    pub tail: [i32; 3],
}

pub struct AlignedOwner {
    pub fields: [i32; 5],
    pub nodes: Vec<AlignedNode>,
    pub head: Option<usize>,
}

impl AlignedOwner {
    pub fn find_link(&self, key: u32) -> Option<usize> {
        let mut link = self.head;
        while let Some(index) = link {
            if self.nodes[index].link_key == key {
                return Some(index);
            }
            link = self.nodes[index].link_next;
        }
        None
    }

    pub fn get_or_create(
        &mut self,
        key: u32,
        payload: Option<u64>,
        flags: u32,
        node_table: u64,
        alloc_aligned: &mut dyn FnMut() -> usize,
    ) -> usize {
        if let Some(found) = self.find_link(key) {
            return found;
        }
        let index = alloc_aligned();
        let mut node = AlignedNode {
            table: 0,
            fields: [0; 3],
            link_flags: 0,
            link_next: None,
            link_payload: payload,
            link_key: key,
            vec_a: [0.0; 4],
            vec_b: [0.0; 4],
            mask: 0x20,
            tail: [0; 3],
        };
        // Canon construction order: the two vectors are zeroed
        // component by component (w, z, y, x), then the mask and
        // the table are set.
        node.vec_a = [0.0, 0.0, 0.0, 0.0];
        node.table = node_table;
        node.link_flags |= flags;
        node.link_next = self.head;
        self.nodes.insert(index, node);
        self.head = Some(index);
        index
    }
}

// ---- query producing a result object ----

pub struct QueryEntry {
    pub fields: [i32; 9],
    pub byte_24: i8,
    pub flags_25: i8,
    pub flags_26: u8,
    pub byte_27: i8,
}

pub struct QueryResult {
    pub fields: [i32; 3],
    pub entry: Option<usize>,
    pub rest: [Option<u64>; 3],
}

pub fn run_query(
    subject: u64,
    object: u64,
    filter: u64,
    exclusions: u64,
    flag: bool,
    query: &mut dyn FnMut(u64, u64, u64, bool, u64, u64) -> Option<usize>,
    entries: &[QueryEntry],
    make_result: &mut dyn FnMut(u64, u64, usize, u64) -> Option<QueryResult>,
    search_form: &mut dyn FnMut(usize) -> u64,
    apply_entry: &mut dyn FnMut(usize, i32, u64),
    call_entry: &mut dyn FnMut(usize),
) -> Option<QueryResult> {
    let entry = query(subject, object, filter, true, exclusions, 0);
    if let Some(entry) = entry {
        let form = search_form(entry);
        let value = make_result(form, subject, entry, 0);
        if flag {
            if let Some(result) = &value {
                if let Some(entry_index) = result.entry {
                    if (entries[entry_index].flags_25 >> 3) & 1 != 0 {
                        apply_entry(entry_index, 0, subject);
                        call_entry(entry_index);
                    }
                }
            }
        }
        return value;
    }
    None
}

// ---- state transition with list draining ----

#[derive(Clone, Copy)]
pub struct DrainItem {
    pub id: u64,
    pub is_set: bool,
}

pub struct StateNode {
    pub item: Option<DrainItem>,
    pub next: Option<usize>,
}

pub struct StateObject {
    pub pad_00: [u8; 4],
    pub flags_a: Option<u64>,
    pub pad_08: [u8; 0x20],
    pub extra: Option<u64>,
    pub marked: Option<u64>,
    pub pad_30: [u8; 8],
    pub sink: Option<u64>,
    pub state: i32,
    pub nodes: Vec<StateNode>,
    pub list_head: Option<usize>,
    pub field_100: f32,
}

pub struct StateOps<'a> {
    pub deactivate: &'a mut dyn FnMut(),
    pub activate: &'a mut dyn FnMut(),
    pub refresh: &'a mut dyn FnMut(),
    pub flags_of: &'a mut dyn FnMut(u64) -> &'a mut u32,
    pub item_call: &'a mut dyn FnMut(u64),
    pub item_finalize: &'a mut dyn FnMut(u64),
    pub free_item: &'a mut dyn FnMut(u64),
    pub sink_set: &'a mut dyn FnMut(u64, f32),
    pub global_flag: &'a mut u8,
}

pub fn transition_state(obj: &mut StateObject, s: i32, ops: &mut StateOps) {
    let state = obj.state;
    if (state == 0 || state == 1 || state == 4) && (s == 3 || s == 2) {
        (ops.deactivate)();
        if let Some(marked) = obj.marked {
            let _ = marked;
            obj.marked = Some(marked);
        }
        if let Some(flags_a) = obj.flags_a {
            let f = (ops.flags_of)(flags_a);
            *f &= !1;
        }
        if let Some(extra) = obj.extra {
            let f = (ops.flags_of)(extra);
            *f &= !1;
        }
    } else if (state == 3 || state == 2 || state == 4) && (s == 0 || s == 1) {
        (ops.activate)();
        if let Some(flags_a) = obj.flags_a {
            let f = (ops.flags_of)(flags_a);
            *f |= 1;
        }
        if let Some(extra) = obj.extra {
            let f = (ops.flags_of)(extra);
            *f |= 1;
        }
        loop {
            let head = obj.list_head;
            let empty = match head {
                None => true,
                Some(h) => obj.nodes[h].next.is_none() && obj.nodes[h].item.is_none(),
            };
            if empty {
                break;
            }
            let head = head.unwrap();
            let item = obj.nodes[head].item;
            if let Some(item) = item {
                if item.is_set {
                    (ops.item_call)(item.id);
                }
                (ops.item_finalize)(item.id);
                (ops.free_item)(item.id);
            }
            // remove head: adopt the next node's contents
            let next = obj.nodes[head].next;
            match next {
                Some(n) => {
                    let adopted = obj.nodes[n].item;
                    obj.nodes[head].item = adopted;
                    obj.nodes[head].next = obj.nodes[n].next;
                    obj.nodes[n].next = None;
                }
                None => {
                    obj.nodes[head].item = None;
                }
            }
        }
        *ops.global_flag = 0;
        obj.state = s;
        if let Some(sink) = obj.sink {
            (ops.sink_set)(sink, 0.0);
        }
        obj.field_100 = 0.0;
    }
    obj.state = s;
    (ops.refresh)();
}

// ---- doubly linked list: remove at an iterator position ----

pub struct DNode {
    pub next: Option<usize>,
    pub prev: Option<usize>,
    pub element: u32,
}

pub struct DList {
    pub nodes: Vec<DNode>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub count: u32,
    pub freed: Vec<usize>,
}

impl DList {
    pub fn remove_head(&mut self) -> u32 {
        let node = self.head.unwrap();
        self.head = self.nodes[node].next;
        match self.head {
            Some(h) => self.nodes[h].prev = None,
            None => self.tail = None,
        }
        let element = self.nodes[node].element;
        self.nodes[node].element = 0;
        self.freed.push(node);
        self.count -= 1;
        element
    }

    pub fn remove_at(
        &mut self,
        position: &mut Option<usize>,
        remove_tail: &mut dyn FnMut(&mut DList) -> u32,
    ) -> u32 {
        let node = (*position).unwrap();
        if Some(node) == self.head {
            *position = self.nodes[node].next;
            self.remove_head()
        } else if Some(node) == self.tail {
            *position = None;
            remove_tail(self)
        } else {
            let prev = self.nodes[node].prev;
            let next = self.nodes[node].next;
            *position = next;
            if let Some(p) = prev {
                self.nodes[p].next = next;
            }
            if let Some(n) = next {
                self.nodes[n].prev = prev;
            }
            let element = self.nodes[node].element;
            self.nodes[node].element = 0;
            self.freed.push(node);
            self.count -= 1;
            element
        }
    }
}

// ---- float getter through a provider, with an offset fallback ----

pub fn provider_float(
    owner: Option<&(i32, i32, Option<u64>)>,
    provider_of: &mut dyn FnMut(u64) -> Option<u64>,
    get_float: &mut dyn FnMut(u64) -> f32,
) -> f32 {
    if let Some(owner) = owner {
        if let Some(inner) = owner.2 {
            if let Some(provider) = provider_of(inner) {
                return get_float(provider);
            }
        }
        if let Some(inner) = owner.2 {
            let target = inner + 0xd0;
            return get_float(target);
        }
    }
    0.0
}

// ---- setting owner construction: ensure the manager, register ----

pub struct SettingRecord {
    pub table: u64,
    pub value: Option<u64>,
    pub name: String,
}

pub struct ManagerRecord {
    pub table: u64,
    pub flag: bool,
    pub bytes: [u8; 3],
    pub fields: [i32; 65],
    pub field_108: i32,
    pub field_10c: i32,
    pub field_110: i32,
}

pub fn construct_setting(
    name: &str,
    value: Option<u64>,
    owner_table: u64,
    manager_table: u64,
    manager: &mut Option<ManagerRecord>,
    register: &mut dyn FnMut(&mut ManagerRecord, usize),
    registry: &mut Vec<SettingRecord>,
) -> usize {
    let mut record = SettingRecord {
        table: 0,
        value,
        name: name.to_string(),
    };
    record.table = owner_table;
    if manager.is_none() {
        *manager = Some(ManagerRecord {
            table: manager_table,
            flag: false,
            bytes: [0; 3],
            fields: [0; 65],
            field_108: 0,
            field_10c: 0,
            field_110: 0,
        });
    }
    let index = registry.len();
    registry.push(record);
    register(manager.as_mut().unwrap(), index);
    index
}

// ---- receiver refresh ----

pub struct RefreshReceiver {
    pub table: Option<u64>,
    pub field_04: i32,
    pub flags: u32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub list: u64,
    pub id: u16,
    pub field_22: u16,
    pub fields: [i32; 5],
    pub node: Option<u64>,
}

pub struct RefreshOps<'a> {
    pub resolve: &'a mut dyn FnMut(u64) -> Option<u64>,
    pub set_value: &'a mut dyn FnMut(&mut RefreshReceiver, u64),
    pub clear_list: &'a mut dyn FnMut(u64),
    pub static_reset: &'a mut dyn FnMut(),
    pub clear_self_list: &'a mut dyn FnMut(&mut RefreshReceiver) -> i32,
    pub copy_script_a: &'a mut dyn FnMut(&[i32; 21]),
    pub copy_script_b: &'a mut dyn FnMut(&[i32; 21]),
    pub clear_node: &'a mut dyn FnMut(u64),
    pub free: &'a mut dyn FnMut(u64),
    pub global_a: &'a mut i32,
    pub global_b: &'a mut i32,
}

pub fn refresh_receiver(receiver: &mut RefreshReceiver, id: u64, ops: &mut RefreshOps) {
    if ((receiver.flags >> 14) & 1) == 0 {
        let rid = receiver.id;
        if rid != 0xffff {
            if let Some(value) = (ops.resolve)(id) {
                (ops.set_value)(receiver, value);
            }
        }
        (ops.clear_list)(receiver.list);
        (ops.static_reset)();
        (ops.clear_self_list)(receiver);
        let script = [0i32; 21];
        (ops.copy_script_a)(&script);
        (ops.copy_script_b)(&script);
    }
    let shifted = receiver.node;
    *ops.global_a = 0;
    *ops.global_b = 0;
    if let Some(node) = shifted {
        (ops.clear_node)(node);
        (ops.free)(node);
    }
}

// ---- recursive tree sum ----

pub struct TreeOps {
    pub wrap: fn(u64) -> Option<(u64, Option<u64>)>,
    pub property: fn(u64) -> f32,
    pub children: fn(u64) -> Option<(Vec<u64>, u16)>,
    pub constant: f64,
}

pub fn tree_sum(node: Option<u64>, ops: &TreeOps) -> f32 {
    let mut total = 0.0f32;
    if let Some(node) = node {
        if let Some((_, detail)) = (ops.wrap)(node) {
            if let Some(object) = detail {
                let value = (ops.property)(object);
                total = (value as f64 + ops.constant) as f32;
            }
        }
        if let Some((nodes, count)) = (ops.children)(node) {
            if count != 0 {
                for i in 0..count as usize {
                    let child = nodes[i];
                    total = tree_sum(Some(child), ops) + total;
                }
            }
        }
    }
    total
}
