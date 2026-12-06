// Search / linked-structure rows. Bucket chains and slot arrays keep the
// canon traversal order exactly; allocation is modelled with owned nodes.

#[derive(Clone, Copy)]
pub struct Keyed {
    pub key: i32,
    pub tag: i32,
}

// Row 007a7560: for i in 0..n { p = arr[i]; if (p && p->key == x) return p } return none
pub fn find_keyed<'a>(arr: &'a [Option<Keyed>], x: i32) -> Option<&'a Keyed> {
    for item in arr.iter() {
        if let Some(p) = item {
            if p.key == x {
                return Some(p);
            }
        }
    }
    None
}

// Row 007a95c0: for i in 0..size { if (data[i]->object->value == value) return true } return false
pub fn collection_contains(values: &[u32], value: u32) -> bool {
    for v in values.iter() {
        if *v == value {
            return true;
        }
    }
    false
}

#[derive(Clone, Copy)]
pub struct ListData {
    pub key: i32,
    pub value: i32,
}

#[derive(Clone, Copy)]
pub struct ListNode {
    pub data: Option<ListData>,
    pub next: Option<usize>,
}

// Row 007bb2d0: node = this; while (node) { data = node->data;
// if (data && data->key == key) { *out = data->value; return true } node = node->next } return false
pub fn linked_find(nodes: &[ListNode], head: Option<usize>, key: i32, out: &mut i32) -> bool {
    let mut node = head;
    while let Some(idx) = node {
        let current = &nodes[idx];
        if let Some(data) = &current.data {
            if data.key == key {
                *out = data.value;
                return true;
            }
        }
        node = current.next;
    }
    false
}

#[derive(Clone, Copy)]
pub struct ListEntry {
    pub key: u32,
    pub value: i32,
}

// Row 007bb290: for item in list { entry = item->data; if (entry && key == entry->key)
// { candidate = entry->value; if (value == candidate || value == -1 || candidate == -1) return true } } return false
pub fn list_matches(entries: &[Option<ListEntry>], key: u32, value: i32) -> bool {
    for entry in entries.iter() {
        if let Some(entry) = entry {
            if key == entry.key {
                let candidate = entry.value;
                if value == candidate || value == -1 || candidate == -1 {
                    return true;
                }
            }
        }
    }
    false
}

#[derive(Clone, Copy)]
pub struct TableNode {
    pub unk1c: u32,
    pub unk20: Option<usize>,
}

#[derive(Default)]
pub struct Table {
    pub nodes: Vec<TableNode>,
    pub slots: Vec<Option<usize>>,
}

impl Table {
    // Row 007a9de0: n = *node; if (!n) return false; *key = n->unk1c; *out = n;
    // if (n->unk20) { *node = n->unk20; return true }
    // for i in (n->unk1c % 0x7f7 + 1)..0x7f7 { if (slots[i]) { *node = slots[i]; return true } }
    // *node = none; return false
    pub fn step(&self, node: &mut Option<usize>, key: &mut u32, out: &mut Option<usize>) -> bool {
        let n_idx = match *node {
            Some(i) => i,
            None => return false,
        };
        let n = &self.nodes[n_idx];
        *key = n.unk1c;
        *out = Some(n_idx);
        if let Some(link) = n.unk20 {
            *node = Some(link);
            return true;
        }
        let mut i = (n.unk1c % 0x7f7 + 1) as usize;
        while i < 0x7f7 {
            if let Some(Some(slot_node)) = self.slots.get(i) {
                *node = Some(*slot_node);
                return true;
            }
            i += 1;
        }
        *node = None;
        false
    }
}

#[derive(Clone, Copy)]
pub struct QNode {
    pub m14: i32,
    pub m18: Option<usize>,
}

pub struct SlotQueue {
    pub slots: [Option<usize>; 20],
    pub nodes: Vec<QNode>,
}

impl Default for SlotQueue {
    fn default() -> Self {
        SlotQueue { slots: [None; 20], nodes: Vec::new() }
    }
}

impl SlotQueue {
    // Row 007a9d50: result = none; for i in 0..20 { slot = &slots[i]; if (slot->node)
    // { result = slot->node; if (result->m18) { next->m14 = slot index; slot->node = result->m18 }
    // else { slot->node = none; result->m14 = 0; result->m18 = none } break } } return result
    // (canon stores the slot pointer itself in m14; the model stores the slot index)
    pub fn pop(&mut self) -> Option<usize> {
        let mut result = None;
        for i in 0..20 {
            if let Some(node_idx) = self.slots[i] {
                result = Some(node_idx);
                if let Some(next_idx) = self.nodes[node_idx].m18 {
                    self.nodes[next_idx].m14 = i as i32;
                    self.slots[i] = Some(next_idx);
                } else {
                    self.slots[i] = None;
                    self.nodes[node_idx].m14 = 0;
                    self.nodes[node_idx].m18 = None;
                }
                break;
            }
        }
        result
    }
}

struct HashNode {
    key: i32,
    val: i32,
    next: Option<Box<HashNode>>,
}

pub struct HashMap128 {
    buckets: Vec<Option<Box<HashNode>>>,
    pub count: u32,
}

impl HashMap128 {
    pub fn new(bucket_count: usize) -> Self {
        let mut buckets = Vec::new();
        for _ in 0..bucket_count {
            buckets.push(None);
        }
        HashMap128 { buckets, count: 0 }
    }

    fn index(&self, key: i32) -> usize {
        (key as u32 as usize) % self.buckets.len()
    }

    pub fn get(&self, key: i32) -> Option<i32> {
        let mut item = &self.buckets[self.index(key)];
        while let Some(node) = item {
            if node.key == key {
                return Some(node.val);
            }
            item = &node.next;
        }
        None
    }

    // Row 007a7290: index = hash(key); item = buckets[index]; while (item)
    // { if (keys equal) { item->val = val; return } item = item->next }
    // item = new; set(item, key, val); item->next = buckets[index]; buckets[index] = item; count++
    pub fn set(&mut self, key: i32, val: i32) {
        let index = self.index(key);
        {
            let mut item = &mut self.buckets[index];
            while let Some(node) = item {
                if node.key == key {
                    node.val = val;
                    return;
                }
                item = &mut node.next;
            }
        }
        let mut node = Box::new(HashNode { key, val: 0, next: None });
        node.val = val;
        node.next = self.buckets[index].take();
        self.buckets[index] = Some(node);
        self.count += 1;
    }
}

// Row 007aabd0: collect children into array (capacity seam modelled by Vec);
// total = children.len; for each child total += count(child); return total
pub fn count_descendants(item: i32, collect: &dyn Fn(i32, &mut Vec<i32>)) -> i32 {
    let mut children: Vec<i32> = Vec::new();
    collect(item, &mut children);
    let mut total = children.len() as i32;
    for child in children.iter() {
        total += count_descendants(*child, collect);
    }
    total
}

// Row 007a66d0: copy input into 260-char buffer (bounded-copy seam = truncation),
// lowercase each char (lower seam), compare against 4 names (equality seam =
// exact string equality), return values[i] on match, else 0
pub fn lookup_name(
    input: &str,
    names: &[&str],
    values: &[i32],
    lower: impl Fn(char) -> char,
) -> i32 {
    let mut buffer: String = String::new();
    for c in input.chars().take(259) {
        buffer.push(c);
    }
    let lowered: String = buffer.chars().map(|c| lower(c)).collect();
    for i in 0..4 {
        if let (Some(name), Some(value)) = (names.get(i), values.get(i)) {
            if *name == lowered {
                return *value;
            }
        }
    }
    0
}
