//! m04: 0x006f0450, 0x006f0dc0, 0x006f1080, 0x006f3a40, 0x006f4840,
//! 0x006f48f0, 0x006f4a60, 0x006f4b90.
use crate::reatk_6e_b1a::{e, Log};

// ---- 0x006f0450: fill a node with grid objects where bits are set ----
pub fn grid_point(index: u32, count: u32, spacing: f32, fallback: f32) -> [f32; 3] {
    if index < count {
        [
            (index & 0xf) as f32 * spacing,
            (index >> 4) as f32 * spacing,
            0.0,
        ]
    } else {
        [fallback, fallback, fallback]
    }
}

pub fn grid_fill(
    node_present: bool,
    origin: [f32; 3],
    count: u32,
    bits: &[u32],
    spacing: f32,
    fallback: f32,
    log: &mut Log,
    create_obj: &mut dyn FnMut(f32) -> u32,
) {
    if !node_present {
        return;
    }
    let half = spacing * 0.5;
    for i in 0..count {
        let word = (i / 32) as usize;
        if bits[word] & (1u32 << (i - (i / 32) * 32)) != 0 {
            let mut p = grid_point(i, count, spacing, fallback);
            p[0] += origin[0];
            p[1] += origin[1];
            p[2] += origin[2];
            let obj = create_obj(spacing);
            e(log, format!("create_obj({spacing})->{obj}"));
            e(log, format!("attach_child({obj},true)"));
            e(log, format!(
                "set_translate({obj},{:?})",
                [p[0] + half, p[1] + half, p[2]]
            ));
        }
    }
}

// ---- 0x006f0dc0: update the node at an index, if present ----
pub fn update_node_at(nodes: &[u32], index: usize, log: &mut Log) {
    let node = nodes[index];
    if node != 0 {
        e(log, format!("update_node({node},time=0,flags=00000)"));
    }
}

// ---- 0x006f1080: flatten a node array into an output array ----
#[derive(Default)]
pub struct OutArray {
    pub data: Vec<u32>,
    pub size: usize,
    pub capacity: usize,
}

impl OutArray {
    fn add(&mut self, p: u32, log: &mut Log) {
        if self.size == self.capacity {
            if self.capacity == 0 {
                self.data = vec![0; 4];
                self.capacity = 4;
                e(log, "out_alloc(4)".into());
            } else {
                let n = if self.capacity > 0x400 {
                    self.capacity + 0x400
                } else {
                    self.capacity * 2
                };
                e(log, format!("out_realloc({n},{})", self.size));
                self.data.resize(n, 0);
                self.capacity = n;
            }
        }
        self.size += 1;
        let idx = self.size - 1;
        self.data[idx] = p;
        e(log, format!("out_add({p})"));
    }
    fn append(&mut self, p: u32, log: &mut Log, index_of: &mut dyn FnMut() -> usize) {
        let idx = index_of();
        if idx >= self.data.len() {
            self.data.resize(idx + 1, 0);
        }
        self.data[idx] = p;
        e(log, format!("out_append({p})"));
    }
}

pub struct SrcNode {
    pub id: u32,
    pub count: u16,
    pub children: Vec<u32>,
}

pub struct SrcArray {
    pub nodes: Vec<SrcNode>,
    pub has_buffer: bool,
}

pub fn flatten_nodes(
    src: &mut SrcArray,
    out: &mut OutArray,
    log: &mut Log,
    index_of: &mut dyn FnMut() -> usize,
) {
    let n = src.nodes.len();
    let mut s = n;
    if n > 0 {
        let mut i = 0usize;
        loop {
            let (count, children, id) = {
                let node = &src.nodes[i];
                (node.count as u32, node.children.clone(), node.id)
            };
            if count > 10 {
                for child in children.iter().take(count as usize) {
                    if *child != 0 {
                        out.add(*child, log);
                    }
                }
            } else {
                out.append(id, log, index_of);
            }
            i += 1;
            if i >= n {
                break;
            }
        }
        s = src.nodes.len();
    }
    if src.has_buffer {
        e(log, format!("src_clear_buffer({s})"));
        src.nodes.clear();
    }
}

// ---- 0x006f3a40: device object constructor ----
#[derive(Debug, PartialEq)]
pub struct DeviceObj {
    pub f2c: i32,
    pub f00: i32,
    pub f04: i32,
    pub f08: u8,
    pub f09: u8,
    pub f38: u8,
    pub f39: u8,
    pub f0c: i32,
    pub handle: u32,
    pub f3a: u8,
    pub f30: i32,
    pub f3b: u8,
    pub f3c: u8,
    pub f3d: u8,
    pub f3e: u8,
    pub f3f: u8,
    pub f40: u8,
    pub f34: i32,
    pub flag_a820: bool,
    pub flag_a821: bool,
}

pub fn device_ctor(
    log: &mut Log,
    renderer_field: u32,
    get_dc: &mut dyn FnMut() -> u32,
    lang_id: &mut dyn FnMut() -> u16,
    create_device: &mut dyn FnMut() -> i32,
    device_check: &mut dyn FnMut() -> bool,
    create_handle: &mut dyn FnMut(i32, i32) -> u32,
) -> DeviceObj {
    let mut flag_a820 = true;
    let p = get_dc();
    e(log, "renderer_get_dc(0)".into());
    let lang = lang_id();
    e(log, format!(
        "desc(size=0x1c,kind=4,field={renderer_field},dc={p},lang={lang})"
    ));
    if create_device() < 0 {
        e(log, "create_device()->negative".into());
        flag_a820 = false;
    } else if flag_a820 {
        if device_check() {
            e(log, "device_check()->true".into());
            flag_a820 = false;
        } else {
            e(log, "device_init(1)".into());
        }
    }
    let mut handle = 0;
    if flag_a820 {
        handle = create_handle(0x2f, 0);
        e(log, format!("create_handle(0x2f,0)->{handle}"));
    }
    DeviceObj {
        f2c: 0,
        f00: 0,
        f04: 0,
        f08: 0,
        f09: 0,
        f38: 0,
        f39: 0,
        f0c: -1,
        handle,
        f3a: 0,
        f30: -1,
        f3b: 0,
        f3c: 0,
        f3d: 0,
        f3e: 0,
        f3f: 0,
        f40: 0,
        f34: -1,
        flag_a820,
        flag_a821: false,
    }
}

// ---- 0x006f4840: write a float through an indirect target ----
#[derive(Default)]
pub struct FloatTarget {
    pub value: f32,
}

pub fn set_float_indirect(
    self_present: bool,
    src_target: Option<usize>,
    holder: Option<Option<usize>>,
    targets: &mut [FloatTarget],
    value: f32,
) {
    let target: Option<usize>;
    if self_present && src_target.is_some() {
        target = src_target;
    } else {
        match holder {
            None => return,
            Some(inner) => target = inner,
        }
    }
    if let Some(t) = target {
        targets[t].value = value;
    }
}

// ---- 0x006f48f0: store a scaled vector, optionally refreshing ----
#[derive(Default)]
pub struct ScaledVec {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub pending: bool,
    pub dirty: bool,
}

pub fn set_vector_scaled(point: [f32; 3], update: bool, st: &mut ScaledVec, log: &mut Log) {
    const SCALE: f64 = 0.1428767293691635;
    st.x = (point[0] as f64 * SCALE) as f32;
    st.y = (point[1] as f64 * SCALE) as f32;
    st.z = (point[2] as f64 * SCALE) as f32;
    st.w = 0.0;
    if update {
        e(log, "refresh_c2e0(true)".into());
        st.pending = false;
        st.dirty = false;
    }
}

// ---- 0x006f4a60: forward a value getter through the table ----
pub fn get_value_indirect(log: &mut Log, get: &mut dyn FnMut() -> u32) -> u32 {
    let v = get();
    e(log, format!("table_get()->{v}"));
    v
}

// ---- 0x006f4b90: return the child only if marked 'A' ----
pub fn child_if_marked(child: Option<(u32, u8)>) -> u32 {
    match child {
        Some((id, mark)) if mark == b'A' => id,
        _ => 0,
    }
}