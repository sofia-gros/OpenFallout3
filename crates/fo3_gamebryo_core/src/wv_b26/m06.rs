//! Object creation, dispatch checks, topic processing, resets,
//! container lookup, reference clearing, record writing, bounds
//! queries, transform composition and grid filling.

// ---- create an object in a scratch buffer, then attach a product ----

pub struct ScratchObject {
    pub fields: [i32; 7],
    pub product: Option<u64>,
}

pub fn create_object(
    first: u64,
    second: u64,
    alloc: &mut dyn FnMut(u32) -> Option<u64>,
    construct: &mut dyn FnMut(u64, u64, u64) -> ScratchObject,
    factory_of_manager: &mut dyn FnMut() -> u64,
    factory_create: &mut dyn FnMut(u64, u64, i32, f32) -> Option<u64>,
) -> Option<ScratchObject> {
    let memory = alloc(32);
    // Canon note: when the allocation fails the canon code still
    // dereferences the null result to store the product; that is
    // undefined behaviour in the original and is not reproduced.
    let mut result = memory.map(|m| construct(m, first, second));
    let factory = factory_of_manager();
    if let Some(object) = &mut result {
        object.product = factory_create(factory, first, 0, 0.0);
    }
    result
}

// ---- dispatch gate: owner must match the active context ----

pub struct DispatchEntry {
    pub fields: [u32; 8],
    pub target: Option<u64>,
    pub field_24: u32,
    pub owner: Option<u64>,
}

pub struct DispatchItem {
    pub fields: [u32; 7],
    pub id: u32,
}

pub struct DispatchGlobal {
    pub active: bool,
    pub link_object: Option<u64>,
    pub id: u64,
}

pub fn dispatch_check(
    entry: &DispatchEntry,
    owner_filtered: bool,
    global: &DispatchGlobal,
    resolve: &mut dyn FnMut(u64) -> Option<u64>,
    filter: &mut dyn FnMut(&DispatchItem) -> bool,
    notify: &mut dyn FnMut(u32),
    item_of: &mut dyn FnMut(u64) -> Option<DispatchItem>,
) -> bool {
    let item;
    if global.active {
        let expected = global.link_object.map(|o| o + 0x10);
        if entry.owner != expected {
            return false;
        }
        item = entry.target.and_then(|t| item_of(t));
    } else {
        if resolve(entry.owner.unwrap_or(0)) != Some(global.id) {
            return false;
        }
        item = entry.target.and_then(|t| item_of(t));
    }
    if let Some(item) = item {
        if !owner_filtered || !filter(&item) {
            notify(item.id);
        }
        return true;
    }
    false
}

// ---- process new flagged topic infos ----

pub struct TopicInfo {
    pub fields: [i32; 8],
    pub field_20: u16,
    pub is_new: bool,
    pub byte_23: u8,
    pub byte_24: u8,
    pub flags_25: i8,
}

impl TopicInfo {
    pub fn flag_bit2(&self) -> bool {
        ((self.flags_25 >> 2) & 1) != 0
    }
}

pub fn process_topics(
    param: u32,
    get_list: &mut dyn FnMut(u32) -> Option<Vec<Option<TopicInfo>>>,
    process: &mut dyn FnMut(&TopicInfo),
) {
    if let Some(list) = get_list(param) {
        let count = list.len();
        let mut i = 0;
        while i < count {
            if let Some(info) = &list[i] {
                if info.flag_bit2() && info.is_new {
                    process(info);
                }
            }
            i += 1;
        }
    }
}

// ---- owner reset: clear fields, reset children, then self ----

pub struct ResetOwner {
    pub fields: [i32; 44],
    pub first: Option<u64>,
    pub second: Option<u64>,
    pub field_110: f32,
    pub field_114: i32,
    pub flags: u32,
}

impl ResetOwner {
    pub fn reset(
        &mut self,
        reset_first: &mut dyn FnMut(u64),
        reset_second: &mut dyn FnMut(u64),
        reset_self: &mut dyn FnMut(),
    ) {
        self.field_110 = 0.0;
        let updated = (self.flags & !8) | 1;
        self.fields[7] = 0;
        self.fields[5] = 0;
        self.fields[4] = 0;
        self.flags = updated;
        if let Some(first) = self.first {
            reset_first(first);
        }
        if let Some(second) = self.second {
            reset_second(second);
        }
        reset_self();
    }
}

// ---- trap contact check through the zone shell ----

pub struct ContactPoint {
    pub fields: [Option<u64>; 19],
}

pub fn trap_contact(
    point: &ContactPoint,
    resolve: &mut dyn FnMut(Option<u64>) -> Option<u64>,
    reference_check: &mut dyn FnMut(u64) -> bool,
    find_zone: &mut dyn FnMut(&ContactPoint, u64, u64, i32, i32) -> Option<u64>,
) -> bool {
    let mut result = false;
    let trap_ref = resolve(point.fields[10]);
    let reference = resolve(point.fields[8]);
    if let (Some(trap_ref), Some(reference)) = (trap_ref, reference) {
        if reference_check(reference) {
            let zone = find_zone(point, trap_ref, reference, 0, 1);
            result = zone.is_some();
        }
    }
    result
}

// ---- find the container holding an item ----

pub struct LookupItem {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub key: u32,
}

pub struct ContainerLink {
    pub item: Option<u64>,
    pub next: Option<usize>,
}

pub fn find_container(
    item_addr: u64,
    item: &LookupItem,
    links: &[ContainerLink],
    head: usize,
    find_in: &mut dyn FnMut(u64, u32, i32) -> Option<u64>,
) -> Option<u64> {
    let mut node = Some(head);
    while let Some(index) = node {
        let container = links[index].item;
        let container = match container {
            None => break,
            Some(c) => c,
        };
        node = links[index].next;
        if find_in(container, item.key, 0) == Some(item_addr) {
            return Some(container);
        }
    }
    None
}

// ---- clear references on matching held objects ----

pub struct HeldObject {
    pub id: u64,
    pub kind_of_target: bool,
    pub reference: Option<u64>,
    pub text: String,
}

pub fn clear_references(
    holders: &[Option<u64>],
    count: u16,
    get_object: &mut dyn FnMut(u64, i32) -> Option<usize>,
    objects: &mut [HeldObject],
    set_text: &mut dyn FnMut(&mut HeldObject, &str, u32),
) {
    for i in 0..count as usize {
        if let Some(holder) = holders[i] {
            if let Some(object_index) = get_object(holder, 3) {
                let is_match = objects[object_index].kind_of_target;
                if is_match {
                    objects[object_index].reference = None;
                    set_text(&mut objects[object_index], "", 0);
                }
            }
        }
    }
}

// ---- record writing with optional byte swapping ----

pub struct RecordData {
    pub index: u32,
    pub a: u32,
    pub b: u32,
    pub values: [u32; 2],
}

impl RecordData {
    pub fn swap_all(&mut self) {
        self.index = self.index.swap_bytes();
        self.a = self.a.swap_bytes();
        self.b = self.b.swap_bytes();
        let mut p = 0;
        let mut count = 2;
        while count != 0 {
            self.values[p] = self.values[p].swap_bytes();
            p += 1;
            count -= 1;
        }
    }
}

pub struct RecordOwner {
    pub fields: [i32; 6],
    pub name: u64,
    pub icon: u64,
    pub data: RecordData,
    pub strings: [u64; 4],
}

pub struct RecordOps<'a> {
    pub prepare: &'a mut dyn FnMut(),
    pub write_tag: &'a mut dyn FnMut(u32, u32),
    pub name_prepare: &'a mut dyn FnMut(u64),
    pub icon_prepare: &'a mut dyn FnMut(u64, u32),
    pub write_data: &'a mut dyn FnMut(&RecordData, u32),
    pub set_string: &'a mut dyn FnMut(u64, u32),
    pub finish: &'a mut dyn FnMut(),
    pub swap_flag: bool,
}

pub fn write_record(owner: &mut RecordOwner, ops: &mut RecordOps) {
    (ops.prepare)();
    (ops.write_tag)(0x5844_4e49, owner.data.index);
    (ops.name_prepare)(owner.name);
    (ops.icon_prepare)(owner.icon, 0x4e4f_4349);
    if ops.swap_flag {
        owner.data.swap_all();
    }
    (ops.write_data)(&owner.data, 20);
    if ops.swap_flag {
        owner.data.swap_all();
    }
    (ops.set_string)(owner.strings[0], 0x4d41_4e41);
    (ops.set_string)(owner.strings[1], 0x4d41_4e4a);
    (ops.set_string)(owner.strings[2], 0x4d41_4e45);
    (ops.set_string)(owner.strings[3], 0x4d41_4e4d);
    (ops.finish)();
}

// ---- bounds query with lock, or the degenerate global box ----

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Aabb {
    pub min: Vec4,
    pub max: Vec4,
}

pub struct BoundsInner {
    pub fields: [i32; 40],
    pub aabb: Aabb,
}

pub struct BoundsOwner {
    pub table: u64,
    pub field_04: i32,
    pub inner: Option<BoundsInner>,
}

pub fn get_aabb(
    owner: Option<&BoundsOwner>,
    global_vec: Vec4,
    lock: &mut dyn FnMut(),
) -> Aabb {
    if let Some(owner) = owner {
        if let Some(inner) = &owner.inner {
            lock();
            let out = inner.aabb;
            lock();
            return out;
        }
    }
    Aabb {
        min: global_vec,
        max: global_vec,
    }
}

// ---- transform composition ----

#[derive(Clone, Copy)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy)]
pub struct Matrix3 {
    pub entry: [[f32; 3]; 3],
}

impl Matrix3 {
    pub fn mul_matrix(&self, other: &Matrix3) -> Matrix3 {
        let mut out = [[0.0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = self.entry[i][0] * other.entry[0][j]
                    + self.entry[i][1] * other.entry[1][j]
                    + self.entry[i][2] * other.entry[2][j];
            }
        }
        Matrix3 { entry: out }
    }
    pub fn mul_point(&self, pt: &Point3) -> Point3 {
        Point3 {
            x: self.entry[0][0] * pt.x + self.entry[0][1] * pt.y + self.entry[0][2] * pt.z,
            y: self.entry[1][0] * pt.x + self.entry[1][1] * pt.y + self.entry[1][2] * pt.z,
            z: self.entry[2][0] * pt.x + self.entry[2][1] * pt.y + self.entry[2][2] * pt.z,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Transform {
    pub rotate: Matrix3,
    pub translate: Point3,
    pub scale: f32,
}

pub fn compose_transform(a: &Transform, b: &Transform) -> Transform {
    let rotated = a.rotate.mul_point(&b.translate);
    Transform {
        scale: a.scale * b.scale,
        rotate: a.rotate.mul_matrix(&b.rotate),
        translate: Point3 {
            x: a.translate.x + a.scale * rotated.x,
            y: a.translate.y + a.scale * rotated.y,
            z: a.translate.z + a.scale * rotated.z,
        },
    }
}

// ---- grid height fill from provider cells ----

pub struct GridCell {
    pub fields: [i32; 9],
    pub flags: u32,
    pub height: f32,
    pub origin_x: i32,
    pub origin_y: i32,
}

pub struct HeightGrid {
    pub field_00: i32,
    pub field_04: i32,
    pub active: bool,
    pub byte_09: u8,
    pub field_0a: u16,
    pub fields: [i32; 5],
    pub values: Vec<f32>,
    pub maximum: f32,
    pub size: i32,
    pub origin_x: i32,
    pub origin_y: i32,
}

pub fn fill_grid(
    grid: &mut HeightGrid,
    scale: f64,
    cell_at: &mut dyn FnMut(i32, i32) -> Option<GridCell>,
    manager_check: &mut dyn FnMut() -> bool,
) {
    grid.maximum = -f32::MAX;
    let n = grid.size;
    let mut x = 0;
    if n > 0 {
        loop {
            let mut y = 0;
            while y < n {
                let mut value = -f32::MAX;
                if let Some(cell) = cell_at(x, y) {
                    if cell.flags & 2 != 0 {
                        value = cell.height;
                    }
                }
                grid.values[(y * grid.size + x) as usize] = (value as f64 * scale) as f32;
                if grid.maximum < value {
                    grid.maximum = value;
                }
                y += 1;
            }
            x += 1;
            if x >= n {
                break;
            }
        }
    }
    if let Some(cell) = cell_at(0, 0) {
        grid.origin_x = cell.origin_x;
        grid.origin_y = cell.origin_y;
    }
    if !manager_check() && grid.maximum == -f32::MAX {
        grid.active = false;
    }
}

// ---- call every target in a node chain ----

pub struct CallNode {
    pub target: Option<u64>,
    pub next: Option<usize>,
}

pub fn call_chain(nodes: &[CallNode], head: Option<usize>, call: &mut dyn FnMut(u64)) {
    let mut node = head;
    while let Some(index) = node {
        match nodes[index].target {
            None => break,
            Some(target) => call(target),
        }
        node = nodes[index].next;
    }
}

// ---- push an event node for selected payload kinds ----

pub struct EventPayload {
    pub fields: [i32; 7],
    pub flags: u32,
}

pub struct EventNode {
    pub field_00: i32,
    pub next: Option<usize>,
    pub payload: usize,
    pub world: u64,
    pub inner_constructed: bool,
}

pub struct EventOwner {
    pub field_00: i32,
    pub nodes: Vec<EventNode>,
    pub head: Option<usize>,
}

impl EventOwner {
    pub fn on_event(
        &mut self,
        payload_index: usize,
        payloads: &[EventPayload],
        resolve_world: &mut dyn FnMut(usize) -> Option<u64>,
        construct_inner: &mut dyn FnMut() -> bool,
    ) {
        let kind = payloads[payload_index].flags & 0x7f;
        if kind == 0xc || kind == 0x16 || kind == 0x18 {
            if let Some(world) = resolve_world(payload_index) {
                let inner = construct_inner();
                let index = self.nodes.len();
                self.nodes.push(EventNode {
                    field_00: 0,
                    next: self.head,
                    payload: payload_index,
                    world,
                    inner_constructed: inner,
                });
                self.head = Some(index);
            }
        }
    }
}

// ---- check every object, optionally filtered by item value ----

pub struct CheckItem {
    pub value: i32,
}

pub struct CheckLink {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

pub struct CheckObject {
    pub fields: [i32; 11],
    pub links: Vec<CheckLink>,
    pub head: Option<usize>,
    pub items: Vec<CheckItem>,
}

pub struct OuterCheckLink {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

pub fn check_all_objects(
    objects: &[CheckObject],
    links: &[OuterCheckLink],
    head: usize,
    filter: i32,
    check: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let mut result = true;
    let mut node = Some(head);
    while let Some(index) = node {
        let object_index = match links[index].item {
            Some(i) if result => i,
            _ => break,
        };
        let object = &objects[object_index];
        let mut proceed = true;
        if filter != 0 {
            proceed = false;
            let mut link = object.head;
            while let Some(l) = link {
                let item = object.links[l].item;
                let item = match item {
                    None => break,
                    Some(i) => i,
                };
                let equal = object.items[item].value == filter;
                link = object.links[l].next;
                if equal {
                    proceed = true;
                    break;
                }
            }
        }
        if proceed {
            result = check(object_index);
        }
        node = links[index].next;
    }
    result
}
