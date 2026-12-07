//! Sample gathering with fallback fill, dual list copying, faction
//! search, broadcasts, kind-dispatched comparisons, lazy lists,
//! filtered dispatch, entry cleanup and handle updates.

// ---- gather samples from primary and secondary sources ----

#[derive(Clone, Copy)]
pub struct SampleSet {
    pub first: Option<u64>,
    pub second: Option<u64>,
    pub third: Option<u64>,
    pub fourth: Option<u64>,
}

pub fn gather_samples(
    output: &mut SampleSet,
    primary: Option<u64>,
    secondary: Option<u64>,
    category: i32,
    first_index: i32,
    second_index: i32,
    sample: &mut dyn FnMut(u64, i32, i32) -> Option<u64>,
) {
    let primary = match primary {
        None => return,
        Some(p) => p,
    };
    let first = sample(primary, category, first_index);
    output.first = first;
    let second = sample(primary, category, second_index);
    output.second = second;
    if let Some(secondary) = secondary {
        let third = sample(secondary, category, first_index);
        output.third = third;
        let fourth = sample(secondary, category, second_index);
        output.fourth = fourth;
        if first.is_none() {
            output.first = third;
        }
        if second.is_none() {
            output.second = fourth;
        }
        if third.is_none() {
            output.third = output.first;
        }
        if fourth.is_none() {
            output.fourth = output.second;
        }
    } else {
        output.fourth = None;
        output.third = None;
    }
}

// ---- chain list with tail append (shared shape) ----

pub struct ChainNode {
    pub item: Option<u64>,
    pub next: Option<usize>,
}

pub struct ChainList {
    pub nodes: Vec<ChainNode>,
    pub head: Option<usize>,
}

impl ChainList {
    pub fn new() -> Self {
        Self {
            nodes: vec![ChainNode {
                item: None,
                next: None,
            }],
            head: Some(0),
        }
    }
    pub fn append(&mut self, value: u64) {
        let mut cur = self.head.unwrap();
        while let Some(next) = self.nodes[cur].next {
            cur = next;
        }
        if self.nodes[cur].item.is_some() {
            let index = self.nodes.len();
            self.nodes.push(ChainNode {
                item: Some(value),
                next: None,
            });
            self.nodes[cur].next = Some(index);
        } else {
            self.nodes[cur].item = Some(value);
        }
    }
    pub fn items_in_order(&self) -> Vec<u64> {
        let mut out = Vec::new();
        let mut cur = self.head;
        while let Some(index) = cur {
            match self.nodes[index].item {
                Some(v) => out.push(v),
                None => break,
            }
            cur = self.nodes[index].next;
        }
        out
    }
}

// ---- replace both lists with copies of another owner's lists ----

pub struct DualListOwner {
    pub list_a: ChainList,
    pub list_b: ChainList,
}

impl DualListOwner {
    pub fn copy_from_other(
        &mut self,
        other: Option<&DualListOwner>,
        clear: &mut dyn FnMut(&mut ChainList),
    ) {
        if let Some(other) = other {
            clear(&mut self.list_b);
            clear(&mut self.list_a);
            for v in other.list_b.items_in_order() {
                self.list_b.append(v);
            }
            for v in other.list_a.items_in_order() {
                self.list_a.append(v);
            }
        }
    }
}

// ---- search factions for a value, or delegate when flagged ----

pub struct Faction {
    pub first_word: u64,
    pub field_04: i32,
    pub data: Vec<u64>,
    pub count: u32,
}

pub struct FactionLink {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

pub struct FactionNode {
    pub pad: [u8; 0x25],
    pub flags: u8,
    pub pad_26: [u8; 6],
    pub links: Vec<FactionLink>,
    pub head: Option<usize>,
}

impl FactionNode {
    pub fn search(
        &self,
        factions: &[Faction],
        x: Option<u64>,
        counter: i32,
        delegate: &mut dyn FnMut(Option<u64>) -> Option<u64>,
    ) -> Option<u64> {
        let x = x?;
        if self.flags & 1 != 0 {
            let _ = counter;
            return delegate(Some(x));
        }
        let mut link = self.head;
        while let Some(index) = link {
            let item = self.links[index].item;
            let it = match item {
                None => break,
                Some(i) => &factions[i],
            };
            let c = it.count;
            link = self.links[index].next;
            if c != 0 {
                for i in 0..c {
                    if it.data[i as usize] == x {
                        return Some(it.first_word);
                    }
                }
            }
            if link.is_none() {
                break;
            }
        }
        None
    }
}

// ---- broadcast a value over two sibling lists ----

pub struct BroadcastComponent {
    pub fields: [i32; 6],
    pub first_head: Option<usize>,
    pub second_head: Option<usize>,
    pub first_nodes: Vec<(Option<usize>, u64)>,
    pub second_nodes: Vec<usize>,
}

pub fn broadcast_value(
    first_nodes: &[(Option<usize>, u64)],
    first_head: Option<usize>,
    second_nodes: &[Option<usize>],
    second_head: Option<usize>,
    value: f32,
    apply_first: &mut dyn FnMut(u64, f32),
    call_second: &mut dyn FnMut(usize),
) {
    let mut node = first_head;
    while let Some(index) = node {
        apply_first(first_nodes[index].1, value);
        node = first_nodes[index].0;
    }
    let mut node = second_head;
    while let Some(index) = node {
        call_second(index);
        node = second_nodes[index];
    }
}

// ---- kind-dispatched comparison (kinds 69 and 70) ----

pub struct CompareForm {
    pub id: u64,
    pub kind: u8,
    pub field_0c: u32,
}

pub struct KindCompareOps<'a> {
    pub cast: &'a mut dyn FnMut(u64, u32) -> Option<u64>,
    pub resolve: &'a mut dyn FnMut(u64) -> Option<u64>,
    pub virtual_compare: &'a mut dyn FnMut(u64, u64) -> bool,
    pub base_compare: &'a mut dyn FnMut(u64) -> bool,
}

pub fn kind_compare(
    this: u64,
    input: &CompareForm,
    tag_a: u32,
    tag_b: u32,
    ops: &mut KindCompareOps,
) -> bool {
    let mut result = false;
    match input.kind {
        69 => {
            if let Some(other) = (ops.cast)(input.id, tag_a) {
                let current = (ops.resolve)(this);
                if current != Some(other) {
                    if let Some(current) = current {
                        result = (ops.virtual_compare)(current, other);
                    }
                }
            }
        }
        70 => {
            if let Some(other) = (ops.cast)(input.id, tag_b) {
                let current = (ops.resolve)(this);
                let next = (ops.resolve)(other);
                if let (Some(next), Some(current)) = (next, current) {
                    if next != current {
                        result = (ops.virtual_compare)(current, next);
                    }
                }
            }
        }
        _ => {
            result = (ops.base_compare)(input.id);
        }
    }
    result
}

// ---- kind-dispatched less-than comparison (kinds 69 and 70) ----

pub fn kind_less_than(
    this: &CompareForm,
    input: &CompareForm,
    forms: &[CompareForm],
    tag_a: u32,
    tag_b: u32,
    ops: &mut KindCompareOps,
) -> bool {
    let mut result = false;
    match input.kind {
        69 => {
            if let Some(other) = (ops.cast)(input.id, tag_a) {
                let other_form = &forms[other as usize];
                if this.field_0c < other_form.field_0c {
                    result = true;
                }
            }
        }
        70 => {
            if let Some(other) = (ops.cast)(input.id, tag_b) {
                if let Some(next) = (ops.resolve)(other) {
                    if next == this.id {
                        result = true;
                    } else {
                        result = (ops.virtual_compare)(this.id, next);
                    }
                }
            }
        }
        _ => {
            result = (ops.base_compare)(input.id);
        }
    }
    result
}

// ---- lazy list: add an item, or reset the list when empty ----

pub struct LazyListOwner {
    pub fields: [i32; 14],
    pub list: Option<u64>,
}

impl LazyListOwner {
    pub fn set_item(
        &mut self,
        id: u64,
        item: Option<u64>,
        create_list: &mut dyn FnMut() -> u64,
        destroy_list: &mut dyn FnMut(u64),
        add: &mut dyn FnMut(u64, u64, u64),
    ) {
        if let Some(item) = item {
            if self.list.is_none() {
                self.list = Some(create_list());
            }
            add(self.list.unwrap(), id, item);
        } else {
            if let Some(list) = self.list {
                destroy_list(list);
                self.list = None;
            }
            self.list = Some(create_list());
        }
    }
}

// ---- filtered dispatch by payload kind ----

pub struct DispatchPayload {
    pub fields: [i32; 7],
    pub kind_flags: u32,
}

pub fn dispatch_filtered(
    payload: &DispatchPayload,
    hash: &mut dyn FnMut(&DispatchPayload) -> u32,
    receive_a: &mut dyn FnMut(u32),
    receive_b: &mut dyn FnMut(u32),
) {
    let kind = payload.kind_flags & 0x7f;
    if kind == 0xe || kind == 0x10 || kind == 0x1e {
        let key = hash(payload);
        if key != 0 {
            if kind == 0xe || kind == 0x10 {
                receive_b(key);
            } else {
                receive_a(key);
            }
        }
    }
}

// ---- entry cleanup: drain matching items, then remove the entry ----

pub struct CleanupLink {
    pub field_00: u32,
    pub next: Option<usize>,
}

pub struct CleanupNode {
    pub fields: [u32; 4],
    pub links: Vec<CleanupLink>,
    pub link_head: Option<usize>,
    pub field_18: u32,
    pub object: Option<usize>,
}

pub struct CleanupEntry {
    pub fields: [u32; 5],
    pub first: Option<usize>,
}

pub fn cleanup_entry(
    key: u64,
    nodes: &mut [CleanupNode],
    lookup: &mut dyn FnMut(u64) -> Option<CleanupEntry>,
    contains: &mut dyn FnMut(usize, usize) -> bool,
    remove_item: &mut dyn FnMut(usize, usize, i32),
    remove_entry: &mut dyn FnMut(usize),
) {
    if let Some(entry) = lookup(key) {
        let entry_id = entry.fields[0] as usize;
        let mut node = entry.first;
        while let Some(index) = node {
            if let Some(object) = nodes[index].object {
                while contains(object, entry_id) {
                    remove_item(object, entry_id, 0);
                }
            }
            let next_link = nodes[index].link_head;
            node = match next_link {
                Some(l) => nodes[index].links[l].next,
                None => None,
            };
        }
        remove_entry(entry_id);
    }
}

// ---- rigid-body owner construction ----

pub struct RigidOwner {
    pub table: u64,
    pub references: i32,
    pub array_table: u64,
    pub buffer: Option<u64>,
    pub capacity: u16,
    pub count: u16,
    pub effective: u16,
    pub grow: u16,
}

pub struct RigidCounters {
    pub base: i32,
    pub owner: i32,
}

pub fn construct_rigid_owner(
    tables: (u64, u64, u64),
    counters: &mut RigidCounters,
) -> RigidOwner {
    let mut owner = RigidOwner {
        table: tables.0,
        references: 0,
        array_table: 0,
        buffer: None,
        capacity: 0,
        count: 0,
        effective: 0,
        grow: 0,
    };
    counters.base += 1;
    owner.table = tables.1;
    owner.grow = 1;
    owner.capacity = 0;
    owner.count = 0;
    owner.effective = 0;
    owner.buffer = None;
    owner.array_table = tables.2;
    counters.owner += 1;
    owner
}

// ---- broadcast over the global node chain ----

pub struct GlobalChainNode {
    pub item: Option<u64>,
    pub next: Option<usize>,
}

pub fn broadcast_global(
    nodes: &[GlobalChainNode],
    head: usize,
    arg: Option<u64>,
    apply: &mut dyn FnMut(u64, u64),
) {
    if let Some(arg) = arg {
        let mut node = Some(head);
        while let Some(index) = node {
            if nodes[index].next.is_none() && nodes[index].item.is_none() {
                break;
            }
            if let Some(item) = nodes[index].item {
                apply(item, arg);
            }
            node = nodes[index].next;
        }
    }
}

// ---- remove a key from every outer node, dropping empty nodes ----

pub struct OuterNode {
    pub table: u64,
    pub link_unk: u32,
    pub link_next: Option<usize>,
    pub field_0c: u32,
    pub field_10: u32,
    pub inner_head: Option<usize>,
    pub inner_nodes: Vec<InnerLink>,
}

pub struct InnerLink {
    pub flags: u32,
    pub next: Option<usize>,
    pub payload: Option<u64>,
    pub key: u32,
}

impl OuterNode {
    pub fn find_inner(&self, key: u32) -> Option<usize> {
        let mut link = self.inner_head;
        while let Some(index) = link {
            if self.inner_nodes[index].key == key {
                return Some(index);
            }
            link = self.inner_nodes[index].next;
        }
        None
    }
}

pub struct KeyCleanupOwner {
    pub field_00: u32,
    pub nodes: Vec<OuterNode>,
    pub head: Option<usize>,
}

impl KeyCleanupOwner {
    pub fn cleanup_key(
        &mut self,
        key: u32,
        remove_inner: &mut dyn FnMut(&mut OuterNode, Option<usize>),
        remove_outer: &mut dyn FnMut(&mut KeyCleanupOwner, usize),
    ) {
        if key == 0 {
            return;
        }
        let mut node = self.head;
        while let Some(index) = node {
            let next = self.nodes[index].link_next;
            if self.nodes[index].inner_head.is_some() {
                let existing = self.nodes[index].find_inner(key);
                remove_inner(&mut self.nodes[index], existing);
            }
            if self.nodes[index].inner_head.is_none() {
                remove_outer(self, index);
            }
            node = next;
        }
    }
}

// ---- find an item in a reference's group ----

pub struct GroupItem {
    pub head_word: i32,
    pub link_next: Option<usize>,
    pub field_08: i32,
    pub reference: u64,
}

pub struct GroupData {
    pub pad: [u8; 0x2c],
    pub group_first: Option<usize>,
    pub items: Vec<GroupItem>,
}

pub struct GroupBase {
    pub pad: [u8; 0x24],
    pub flags: u8,
    pub pad_25: [u8; 3],
    pub handle: u64,
}

pub struct GroupRef {
    pub pad: [u8; 0x3c],
    pub base: Option<GroupBase>,
}

pub fn find_in_group(
    reference: Option<&GroupRef>,
    ref_id: u64,
    global_data: Option<&GroupData>,
    resolve_data: &mut dyn FnMut(u64) -> Option<GroupData>,
) -> Option<usize> {
    let mut result = None;
    if let Some(reference) = reference {
        if let Some(base) = &reference.base {
            let data = if base.flags & 1 != 0 {
                resolve_data(base.handle)
            } else {
                global_data.cloned()
            };
            if let Some(data) = data {
                let mut link = data.group_first;
                while let Some(index) = link {
                    if data.items[index].reference == ref_id {
                        result = Some(index);
                        break;
                    }
                    link = data.items[index].link_next;
                }
            }
        }
    }
    result
}

impl Clone for GroupData {
    fn clone(&self) -> Self {
        Self {
            pad: self.pad,
            group_first: self.group_first,
            items: self.items.clone(),
        }
    }
}

impl Clone for GroupItem {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for GroupItem {}

// ---- handle update with rate-limited set and value sync ----

#[derive(Clone, Copy)]
pub struct SyncHandle {
    pub value: u32,
    pub flag: u8,
    pub byte_05: u8,
    pub byte_06: u8,
    pub byte_07: u8,
    pub data: u32,
}

pub struct SyncOwner {
    pub handle: SyncHandle,
    pub field_0c: i32,
    pub kind: u32,
}

pub struct SyncOps<'a> {
    pub blocked_a: &'a mut dyn FnMut() -> bool,
    pub blocked_b: &'a mut dyn FnMut() -> bool,
    pub is_valid: &'a mut dyn FnMut(&SyncHandle) -> bool,
    pub create: &'a mut dyn FnMut(u32, u32) -> SyncHandle,
    pub is_set: &'a mut dyn FnMut(&SyncHandle) -> bool,
    pub set: &'a mut dyn FnMut(&mut SyncHandle, bool),
    pub get_value: &'a mut dyn FnMut(&SyncHandle) -> f32,
    pub set_value: &'a mut dyn FnMut(&mut SyncHandle, f32),
    pub rate_pass: &'a mut dyn FnMut(u32) -> bool,
}

impl SyncOwner {
    pub fn sync_to(&mut self, value: f32, ops: &mut SyncOps) {
        if (ops.blocked_a)() || (ops.blocked_b)() {
            return;
        }
        if !(ops.is_valid)(&self.handle) {
            let updated = (ops.create)(self.handle.value, 0x20);
            self.handle.value = updated.value;
            self.handle.flag = updated.flag;
            self.handle.data = updated.data;
        }
        if self.kind == 3 {
            if !(ops.is_set)(&self.handle) {
                (ops.set)(&mut self.handle, false);
            }
        } else if (ops.rate_pass)(1000) && !(ops.is_set)(&self.handle) {
            (ops.set)(&mut self.handle, true);
        }
        let difference = (ops.get_value)(&self.handle) - value;
        if (difference as f64).abs() > 0.01 {
            (ops.set_value)(&mut self.handle, value);
        }
    }
}
