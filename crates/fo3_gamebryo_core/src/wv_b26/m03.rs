//! Hook-list removal, value conversion, kind-based sizes, callback
//! updates, scaled copies, condition setting, node queries, path
//! building, random selection, sky factors and drain loops.

// ---- remove a node from the hook list, then adjusted-free it ----

pub struct HookListNode {
    pub fields: [u32; 4],
    pub link_next: Option<usize>,
    pub pad_byte: u8,
}

pub struct HookList {
    pub fields: [u32; 5],
    pub nodes: Vec<HookListNode>,
    pub head: Option<usize>,
}

impl HookList {
    pub fn remove_node(&mut self, node: usize, free: &mut dyn FnMut(u64)) {
        let mut first = self.head;
        let removed_next = self.nodes[node].link_next;
        if self.head == Some(node) {
            first = removed_next;
        } else {
            let mut current = self.head;
            while let Some(index) = current {
                let next = self.nodes[index].link_next;
                if next == Some(node) {
                    self.nodes[index].link_next = self.nodes[node].link_next;
                    break;
                }
                current = next;
            }
        }
        self.head = first;
        let offset = self.nodes[node].pad_byte;
        free(node as u64 - offset as u64);
    }
}

// ---- convert a value through a resolved target ----

#[derive(Clone, Copy)]
pub struct ConvertValue {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
}

pub struct ConvertTarget {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
}

pub fn convert_value(
    output: &mut ConvertValue,
    input: Option<&ConvertValue>,
    expected: u32,
    replacement: u32,
    resolve: &mut dyn FnMut() -> Option<ConvertTarget>,
) {
    output.field_00 = 0;
    if let Some(input) = input {
        if input.field_0c == 0 && input.field_08 == expected {
            if let Some(target) = resolve() {
                output.field_00 = replacement;
                output.field_0c = 7;
                output.field_08 = target.field_0c;
                output.field_04 = 0;
                output.field_10 = 0;
            }
        }
    }
}

// ---- record size from the global kind byte ----

pub fn record_size(kind: u8) -> i32 {
    let mut result = 12;
    if kind >= 0x5d {
        result = 16;
    }
    result += 16;
    if kind >= 0x69 {
        result += 8;
    }
    result
}

// ---- update: two steps, two callbacks, then the tail call ----

pub struct CallbackOwner {
    pub fields: [i32; 8],
    pub callback1: Option<u64>,
    pub field_24: i32,
    pub callback2: Option<u64>,
    pub tail: [i32; 6],
}

impl CallbackOwner {
    pub fn update(
        &mut self,
        id: u64,
        delta: f32,
        step_a: &mut dyn FnMut(),
        step_b: &mut dyn FnMut(),
        invoke: &mut dyn FnMut(u64, u64, f32),
        tail: &mut dyn FnMut(&mut [i32; 6]),
    ) {
        step_a();
        step_b();
        if let Some(callback) = self.callback1 {
            invoke(callback, id, delta);
        }
        if let Some(callback) = self.callback2 {
            invoke(callback, id, delta);
        }
        tail(&mut self.tail);
    }
}

// ---- copy a source, then scale its position by a constant ----

pub struct ScaleDest {
    pub fields: [u32; 9],
    pub position: [f32; 3],
}

pub struct ScaleSource {
    pub fields: [u32; 12],
    pub position: [f32; 3],
}

pub fn copy_and_scale(
    dest: &mut ScaleDest,
    source: &ScaleSource,
    base_copy: &mut dyn FnMut(&mut ScaleDest, &ScaleSource),
) -> usize {
    base_copy(dest, source);
    let scale = 6.999040126800537_f64;
    dest.position = [
        (source.position[0] as f64 * scale) as f32,
        (source.position[1] as f64 * scale) as f32,
        (source.position[2] as f64 * scale) as f32,
    ];
    0
}

// ---- set conditions, building a temporary set when none is given ----

pub struct ConditionOwner {
    pub id: u64,
}

impl ConditionOwner {
    pub fn set_conditions(
        &self,
        conditions: Option<u64>,
        construct_temp: &mut dyn FnMut() -> u64,
        destroy_temp: &mut dyn FnMut(u64),
        apply: &mut dyn FnMut(u64, u64),
    ) {
        if let Some(conditions) = conditions {
            apply(conditions, self.id);
        } else {
            let temp = construct_temp();
            apply(temp, self.id);
            destroy_temp(temp);
        }
    }
}

// ---- node priority value: info flags, or the root fallback ----

pub struct QueryNode {
    pub ext_info: Option<u32>,
    pub parent: Option<usize>,
    pub kind: u32,
}

pub fn node_value(
    nodes: &[QueryNode],
    node: usize,
    a: i32,
    manager_query: &mut dyn FnMut(i32) -> i32,
    fallback: &mut dyn FnMut(usize) -> i32,
) -> i32 {
    let start = &nodes[node];
    if let Some(flags) = start.ext_info {
        let v = flags & 0x1f;
        return if v < 0x1f { v as i32 } else { 0x1f };
    }
    let mut root = node;
    while let Some(parent) = nodes[root].parent {
        root = parent;
    }
    if nodes[root].kind == 0x11 {
        return manager_query(a);
    }
    fallback(node)
}

// ---- scaled vector application between two marker calls ----

pub struct ScaledOwner {
    pub field_00: i32,
    pub field_04: i32,
    pub inner: Option<u64>,
}

pub fn apply_scaled(
    owner: &ScaledOwner,
    vector: &[f32; 3],
    factor: f64,
    marker: &mut dyn FnMut(),
    apply: &mut dyn FnMut(u64, &[f32; 3], f32),
) {
    let scaled = [
        (vector[0] as f64 * factor) as f32,
        (vector[1] as f64 * factor) as f32,
        (vector[2] as f64 * factor) as f32,
    ];
    if let Some(inner) = owner.inner {
        marker();
        apply(inner, &scaled, 0.0);
        marker();
    }
}

// ---- build a path string from a node chain ----

pub struct PathString {
    pub data: Option<String>,
    pub length: u16,
    pub capacity: u16,
}

pub struct PathNode {
    pub fields: [i32; 10],
    pub parent: Option<usize>,
    pub text: String,
}

pub fn build_path(
    output: &mut PathString,
    single: bool,
    nodes: &[PathNode],
    first_node: &mut dyn FnMut(i32) -> Option<usize>,
    free: &mut dyn FnMut(),
    append: &mut dyn FnMut(&mut PathString, &str),
) {
    if output.data.is_some() {
        free();
    }
    output.data = None;
    output.capacity = 0;
    output.length = 0;
    let mut node = first_node(0);
    if let Some(start) = node {
        let mut current = start;
        loop {
            let text = nodes[current].text.clone();
            append(output, &text);
            if nodes[current].parent.is_some() {
                append(output, " | ");
            }
            if single {
                break;
            }
            match nodes[current].parent {
                Some(parent) => current = parent,
                None => break,
            }
        }
        node = None;
    }
    let _ = node;
}

// ---- random selection that changes the global pick ----

pub struct PickData {
    pub fields: [i32; 21],
    pub byte_54: u8,
    pub flags: u8,
}

pub struct PickOwner {
    pub fields: [i32; 3],
    pub data: Option<PickData>,
}

pub fn try_pick(
    owner: &PickOwner,
    current_pick: &mut u32,
    random: &mut dyn FnMut() -> u32,
) -> bool {
    if let Some(data) = &owner.data {
        if (data.flags & 0x3f) != 0 {
            let a = (data.flags & !0xc0u8) as u32;
            let b = (random() % (8 * a)) / a;
            if b != *current_pick {
                *current_pick = b;
                return true;
            }
        }
    }
    false
}

// ---- sky brightness factor from three angles ----

pub struct SkyAngles {
    pub fields: [i32; 22],
    pub f58: f32,
    pub f5c: f32,
    pub tail: [i32; 5],
    pub f74: f32,
}

impl SkyAngles {
    pub fn factor(&self) -> f32 {
        let low = 180.0 - self.f58;
        let high = 180.0 - self.f5c;
        if self.f74 > 180.0 {
            return 0.0;
        }
        if self.f74 <= self.f58 && self.f74 >= self.f5c {
            return (self.f74 - self.f5c) / (self.f58 - self.f5c);
        }
        if self.f74 >= low && self.f74 <= high {
            return (high - self.f74) / (high - low);
        }
        if self.f74 > self.f58 && self.f74 < low {
            return 1.0;
        }
        0.0
    }
}

// ---- name compare: equal means no update, otherwise set and report ----

pub struct NameHolder {
    pub pad: [u8; 0x38],
    pub name: Option<String>,
}

impl NameHolder {
    pub fn update_name(
        &mut self,
        text: Option<&str>,
        compare: &mut dyn FnMut(&str, &str) -> i32,
        set: &mut dyn FnMut(&mut NameHolder, Option<String>),
    ) -> bool {
        let buffer = text.map(|t| t.to_string());
        let r = match (&buffer, &self.name) {
            (Some(buf), Some(name)) => compare(name, buf),
            (None, None) => 0,
            (Some(_), None) => -1,
            (None, Some(_)) => 1,
        };
        if r == 0 {
            return false;
        }
        set(self, buffer);
        true
    }
}

// ---- holder drain: process the current entry, pop the next node ----

pub struct HolderEntry {
    pub id: u64,
}

pub struct HolderNode {
    pub item: Option<u64>,
    pub next: Option<usize>,
    pub alive: bool,
}

pub struct HolderDrain {
    pub field_00: i32,
    pub current: Option<u64>,
    pub nodes: Vec<HolderNode>,
    pub pending: Option<usize>,
}

impl HolderDrain {
    pub fn drain(
        &mut self,
        process: &mut dyn FnMut(u64),
        free_entry: &mut dyn FnMut(u64),
        destroy_node: &mut dyn FnMut(usize),
        free_node: &mut dyn FnMut(usize),
    ) {
        while self.pending.is_some() || self.current.is_some() {
            if let Some(current) = self.current {
                process(current);
                free_entry(current);
            }
            match self.pending {
                Some(index) => {
                    self.pending = self.nodes[index].next;
                    self.current = self.nodes[index].item;
                    self.nodes[index].next = None;
                    destroy_node(index);
                    free_node(index);
                    self.nodes[index].alive = false;
                }
                None => {
                    self.current = None;
                }
            }
        }
    }
}

// ---- guarded allocation: initialise under a release guard ----

pub struct GuardedObject {
    pub field_00: i32,
    pub size: u16,
    pub field_06: u16,
    pub field_08: i32,
    pub field_0c: i32,
}

pub fn create_guarded(
    input: u64,
    allocate: &mut dyn FnMut(u32, u32) -> u64,
    initialise: &mut dyn FnMut(u64, u64) -> u64,
    release: &mut dyn FnMut(u64, u32, u32),
    set_size: &mut dyn FnMut(u64, u16),
) -> u64 {
    let memory = allocate(16, 26);
    set_size(memory, 16);
    let result = initialise(memory, input);
    let _ = release;
    result
}
