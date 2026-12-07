//! Entry-array destruction, list clearing and draining, forwarding,
//! table-assigning constructors, formatted names, adjusted frees,
//! global cleanup and scene actor scans.

// ---- destroy every entry of an array (each entry copy releases) ----

pub struct ReleaseEntry {
    pub memory: Option<u64>,
    pub tag: u32,
}

pub fn destroy_entries(entries: &[ReleaseEntry], destroy: &mut dyn FnMut(u64)) {
    for entry in entries {
        if let Some(memory) = entry.memory {
            destroy(memory);
        }
    }
}

// ---- clear a hook list: delete each node in link order ----

pub struct HookNode {
    pub table: u64,
    pub next: Option<usize>,
}

pub struct HookListOwner {
    pub field_00: u32,
    pub nodes: Vec<HookNode>,
    pub head: Option<usize>,
}

impl HookListOwner {
    pub fn clear_list(
        &mut self,
        table_token: u64,
        cleanup_node: &mut dyn FnMut(usize),
        free_node: &mut dyn FnMut(usize),
    ) {
        let mut node = self.head;
        while let Some(index) = node {
            let next = self.nodes[index].next;
            self.nodes[index].table = table_token;
            cleanup_node(index);
            free_node(index);
            node = next;
        }
        self.head = None;
    }
}

// ---- splice-drain an embedded list until the check passes ----

pub struct SpliceNode {
    pub item: Option<u64>,
    pub next: Option<usize>,
    pub alive: bool,
}

pub struct SpliceList {
    pub item: Option<u64>,
    pub nodes: Vec<SpliceNode>,
    pub head: Option<usize>,
}

impl SpliceList {
    pub fn clear(
        &mut self,
        is_empty: &mut dyn FnMut(&SpliceList) -> bool,
        destroy_node: &mut dyn FnMut(usize),
        free_node: &mut dyn FnMut(usize),
    ) {
        while !is_empty(self) {
            match self.head {
                Some(index) => {
                    let node_next = self.nodes[index].next;
                    let node_item = self.nodes[index].item;
                    self.head = node_next;
                    self.item = node_item;
                    self.nodes[index].next = None;
                    destroy_node(index);
                    free_node(index);
                    self.nodes[index].alive = false;
                }
                None => {
                    self.item = None;
                }
            }
        }
    }
}

pub struct SpliceListOwner {
    pub fields: [u32; 12],
    pub list: SpliceList,
}

// ---- forward four floats to the component ----

pub fn forward_floats(a: f32, b: f32, c: f32, d: f32, component: &mut dyn FnMut(f32, f32, f32, f32)) {
    component(a, b, c, d);
}

// ---- constructor: base first, then the field/table assignments ----

pub struct TableCtorOwner {
    pub table: u64,
    pub field_04: u32,
    pub table08: u64,
    pub field_0c: u32,
    pub enabled: u8,
    pub byte_11: u8,
    pub byte_12: u8,
    pub byte_13: u8,
    pub field_14: u32,
    pub field_18: u32,
    pub table1c: u64,
    pub field_20: u32,
}

pub struct CtorTables {
    pub t1c_first: u64,
    pub t08_first: u64,
    pub t1c_second: u64,
    pub vtable: u64,
    pub t08_second: u64,
    pub t1c_third: u64,
}

impl TableCtorOwner {
    pub fn construct(&mut self, tables: &CtorTables, base: &mut dyn FnMut()) {
        base();
        self.field_14 = 0;
        self.field_18 = 0;
        self.field_0c = 0;
        self.enabled = 1;
        self.table1c = tables.t1c_first;
        self.table08 = tables.t08_first;
        self.table1c = tables.t1c_second;
        self.field_20 = 0;
        self.table = tables.vtable;
        self.table08 = tables.t08_second;
        self.table1c = tables.t1c_third;
    }
}

// ---- drain an entry list: clean the inner object, free the entry ----

pub struct DrainEntry {
    pub field_00: i32,
    pub next: Option<usize>,
    pub field_08: i32,
    pub field_0c: i32,
}

pub struct DrainOwner {
    pub fields: [i32; 8],
    pub entries: Vec<DrainEntry>,
    pub head: Option<usize>,
}

impl DrainOwner {
    pub fn drain(&mut self, clean_inner: &mut dyn FnMut(usize), free_entry: &mut dyn FnMut(usize)) {
        let mut entry = self.head;
        while let Some(index) = entry {
            let next = self.entries[index].next;
            clean_inner(index);
            free_entry(index);
            entry = next;
        }
        self.head = None;
    }
}

// ---- chained shape construction with global counters ----

pub struct ShapeCounters {
    pub first: i32,
    pub second: i32,
    pub third: i32,
}

pub struct ShapeRecord {
    pub table: u64,
    pub field_0c: i32,
    pub field_10: i32,
}

pub fn construct_shape(
    shape: u64,
    tables: (u64, u64, u64),
    counters: &mut ShapeCounters,
    register: &mut dyn FnMut(u64),
) -> ShapeRecord {
    let mut record = ShapeRecord {
        table: tables.0,
        field_0c: 0,
        field_10: 0,
    };
    counters.first += 1;
    record.table = tables.1;
    counters.second += 1;
    record.table = tables.2;
    register(shape);
    counters.third += 1;
    record
}

// ---- formatted object name with an index-dependent branch ----

pub struct NameOwner {
    pub fields: [i32; 3],
    pub index: u8,
}

pub fn format_name(
    owner: &NameOwner,
    a: Option<&str>,
    b: Option<&str>,
    form_id: Option<u32>,
    build: &mut dyn FnMut(&str, &str, &mut [u8; 260]),
    format: &mut dyn FnMut(&mut String, &[u8; 260], u32, u32),
    set_fallback: &mut dyn FnMut(&mut String),
    out: &mut String,
) {
    if let (Some(a), Some(b), Some(id)) = (a, b, form_id) {
        let n = owner.index as u32;
        if n > 0 {
            let mut buffer = [0u8; 260];
            build(a, b, &mut buffer);
            format(out, &buffer, id & 0x00ff_ffff, n);
        } else {
            set_fallback(out);
        }
    }
}

// ---- adjusted-free list walk (pad byte before each node) ----

pub struct AdjustedNode {
    pub address: u64,
    pub next_link: u64,
    pub pad_byte: u8,
}

pub struct AdjustedListOwner {
    pub fields: [u32; 5],
    pub nodes: Vec<AdjustedNode>,
    pub head: Option<usize>,
}

impl AdjustedListOwner {
    pub fn clear_adjusted(&mut self, free: &mut dyn FnMut(u64)) {
        let mut node = self.head;
        while let Some(index) = node {
            let link = self.nodes[index].next_link;
            let next = if link != 0 {
                self.nodes.iter().position(|n| n.address == link - 16)
            } else {
                None
            };
            let adjustment = self.nodes[index].pad_byte;
            free(self.nodes[index].address - adjustment as u64);
            node = next;
        }
        self.head = None;
    }
}

// ---- array container construction with a fixed capacity ----

pub struct ArrayContainer {
    pub data: Option<u64>,
    pub count: u32,
    pub capacity: u32,
    pub list_table: u64,
    pub list_head: i32,
    pub list_tail: i32,
    pub list_count: i32,
}

pub fn construct_array_container(
    list_table: u64,
    allocate_array: &mut dyn FnMut(u32) -> u64,
) -> ArrayContainer {
    let mut container = ArrayContainer {
        data: None,
        count: 0,
        capacity: 0,
        list_table,
        list_head: 0,
        list_tail: 0,
        list_count: 0,
    };
    container.capacity = 0x14;
    container.count = 0;
    container.data = Some(allocate_array(container.capacity));
    container
}

// ---- trap factory: construct the base, then set the table ----

pub struct TrapRecord {
    pub table: u64,
    pub field_04: i32,
    pub field_08: i32,
    pub owner: Option<u64>,
    pub context: Option<u64>,
    pub field_14: i32,
}

pub fn create_trap(
    a: Option<u64>,
    b: Option<u64>,
    table_token: u64,
    construct: &mut dyn FnMut(Option<u64>, Option<u64>) -> TrapRecord,
) -> TrapRecord {
    let mut record = construct(a, b);
    record.table = table_token;
    record
}

// ---- delete two global objects in order ----

pub struct GlobalObjects {
    pub first: Option<u64>,
    pub second: Option<u64>,
}

pub fn delete_globals(globals: &mut GlobalObjects, delete: &mut dyn FnMut(u64)) {
    if let Some(first) = globals.first {
        delete(first);
    }
    globals.first = None;
    if let Some(second) = globals.second {
        delete(second);
    }
    globals.second = None;
}

// ---- drain a doubly linked list from the head, freeing values ----

pub struct ValueNode {
    pub next: Option<usize>,
    pub previous: Option<usize>,
    pub value: Option<u64>,
}

pub struct ValueList {
    pub table: u64,
    pub nodes: Vec<ValueNode>,
    pub first: Option<usize>,
    pub last: Option<usize>,
    pub count: u32,
}

impl ValueList {
    pub fn remove_head(&mut self, destroy_node: &mut dyn FnMut(usize)) -> Option<u64> {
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
        value
    }
}

pub struct ValueListOwner {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub list: ValueList,
}

impl ValueListOwner {
    pub fn drain_values(
        &mut self,
        destroy_node: &mut dyn FnMut(usize),
        free_value: &mut dyn FnMut(u64),
    ) {
        self.field_04 = 0;
        while self.list.count != 0 {
            let value = self.list.remove_head(destroy_node);
            if let Some(value) = value {
                free_value(value);
            }
        }
    }
}

// ---- scene actor scan with a multi-condition filter ----

pub struct ScanActor {
    pub id: u64,
    pub active: bool,
    pub flag: bool,
    pub kind: i32,
    pub flags8: u8,
    pub process_owner: u64,
    pub state: i32,
}

pub struct ScanScene {
    pub id: u64,
    pub flags: u32,
    pub object: u64,
}

pub struct ScanInput {
    pub id: u64,
    pub scene: Option<u64>,
}

pub fn scan_scene_actors(
    input: Option<&ScanInput>,
    cast_scene: &mut dyn FnMut(u64) -> Option<ScanScene>,
    lookup_parent: &mut dyn FnMut(u64) -> Option<Option<u64>>,
    notify: &mut dyn FnMut(Option<u64>),
    actors: &[Option<ScanActor>],
    activate: &mut dyn FnMut(u64),
) {
    if let Some(input) = input {
        if let Some(scene_id) = input.scene {
            if let Some(scene) = cast_scene(scene_id) {
                if scene.flags & 0x100 != 0 {
                    let parent = lookup_parent(scene.object);
                    notify(parent.flatten());
                    for actor in actors.iter().flatten() {
                        if actor.active
                            && actor.flag
                            && actor.kind == 61
                            && (actor.flags8 & 0x20) == 0
                            && actor.process_owner == input.id
                            && actor.state == 4
                        {
                            activate(actor.id);
                        }
                    }
                }
            }
        }
    }
}
