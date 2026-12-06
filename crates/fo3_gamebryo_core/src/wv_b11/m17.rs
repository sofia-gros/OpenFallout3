//! Weapon loading, shader flag copying, owner teardown, decal
//! destruction, composite saves, form classification, wall push-out,
//! candidate acceptance and record size computation.

// ---- weapon package loading (mirror of the save layout) ----

pub struct WeaponLoadData {
    pub field_00: u32,
    pub use_target: Option<u64>,
    pub target_location: Option<u64>,
    pub flags: [bool; 6],
    pub values: [u16; 3],
    pub floats: [f32; 2],
    pub weapon: Option<u64>,
}

impl WeaponLoadData {
    pub fn load_from(
        &mut self,
        buffer: &mut dyn crate::wv_b11::m14::LoadBuffer,
        resolve_weapon: &mut dyn FnMut(u32) -> Option<u64>,
        create_target: &mut dyn FnMut() -> u64,
        load_target: &mut dyn FnMut(u64, &mut dyn crate::wv_b11::m14::LoadBuffer),
        create_location: &mut dyn FnMut() -> u64,
        load_location: &mut dyn FnMut(u64, &mut dyn crate::wv_b11::m14::LoadBuffer),
    ) {
        for i in 0..6 {
            let mut b = [0u8; 1];
            buffer.read_bytes(&mut b);
            self.flags[i] = b[0] != 0;
        }
        for i in 0..3 {
            buffer.read_bytes(&mut self.values[i].to_ne_bytes());
        }
        for i in 0..2 {
            buffer.read_bytes(&mut self.floats[i].to_ne_bytes());
        }
        self.weapon = resolve_weapon(buffer.read_form_id());
        let mut first = [0u8; 1];
        buffer.read_bytes(&mut first);
        if first[0] != 0 {
            let target = create_target();
            load_target(target, buffer);
            self.use_target = Some(target);
        }
        let mut second = [0u8; 1];
        buffer.read_bytes(&mut second);
        if second[0] != 0 {
            let location = create_location();
            load_location(location, buffer);
            self.target_location = Some(location);
        }
    }
}

// ---- shader property flag copying ----

pub struct ShaderProperty {
    pub fields: [i32; 7],
    pub flags: u32,
    pub word_20: u16,
    pub flags2: u16,
    pub alpha: f32,
    pub fade_alpha: f32,
    pub envmap_scale: f32,
    pub camera_distance: f32,
    pub last_render_pass: i32,
    pub field_38: i32,
    pub field_3c: i32,
    pub field_40: i32,
    pub field_44: i32,
    pub field_48: i32,
}

impl ShaderProperty {
    pub fn get_flag(&self, bit: u32) -> bool {
        (self.flags >> bit) & 1 != 0
    }
    pub fn set_flag(&mut self, bit: u32, on: bool) {
        if on {
            self.flags |= 1 << bit;
        } else {
            self.flags &= !(1 << bit);
        }
    }
    pub fn get_flag2(&self, bit: u32) -> bool {
        (self.flags2 >> bit) & 1 != 0
    }
    pub fn set_flag2(&mut self, bit: u32, on: bool) {
        if on {
            self.flags2 |= 1 << bit;
        } else {
            self.flags2 &= !(1 << bit);
        }
    }
    pub fn get_not_flag(&self, bit: u32) -> bool {
        !(self.flags >> bit) & 1 != 0
    }
    pub fn set_not_flag(&mut self, bit: u32, off: bool) {
        if !off {
            self.flags |= 1 << bit;
        } else {
            self.flags &= !(1 << bit);
        }
    }
    pub fn copy_flags_from(&mut self, src: &ShaderProperty) {
        self.set_flag(12, src.get_flag(12));
        for bit in 0..9 {
            self.set_flag2(bit, src.get_flag2(bit));
        }
        self.set_flag(23, src.get_flag(23));
        self.set_flag(20, src.get_flag(20));
        self.set_flag(21, src.get_flag(21));
        self.set_flag(13, src.get_flag(13));
        self.set_flag(17, src.get_flag(17));
        self.set_not_flag(27, src.get_not_flag(27));
        self.field_48 = src.field_48;
        self.set_flag(26, src.get_flag(26));
        self.set_flag(22, src.get_flag(22));
        self.set_flag(19, src.get_flag(19));
        self.set_flag(18, src.get_flag(18));
        self.set_not_flag(28, src.get_not_flag(28));
    }
}

// ---- owner teardown: drain the node list, then unregister ----

pub struct TeardownNode {
    pub item: Option<u64>,
    pub next: Option<usize>,
    pub alive: bool,
}

pub struct TeardownOwner {
    pub field_00: i32,
    pub head: Option<usize>,
    pub nodes: Vec<TeardownNode>,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
}

impl TeardownOwner {
    pub fn teardown(
        &mut self,
        index: usize,
        global_flag: bool,
        free_item: &mut dyn FnMut(u64),
        destroy_node: &mut dyn FnMut(usize),
        free_node: &mut dyn FnMut(usize),
        unregister: &mut dyn FnMut(usize),
    ) {
        self.field_00 = 0;
        while let Some(head) = self.head {
            if self.nodes[head].next.is_none() && self.nodes[head].item.is_none() {
                break;
            }
            if let Some(item) = self.nodes[head].item {
                free_item(item);
            }
            let next = self.nodes[head].next;
            match next {
                Some(n) => {
                    self.nodes[head].next = self.nodes[n].next;
                    self.nodes[head].item = self.nodes[n].item;
                    self.nodes[n].next = None;
                    destroy_node(n);
                    free_node(n);
                    self.nodes[n].alive = false;
                }
                None => {
                    self.nodes[head].item = None;
                }
            }
        }
        if let Some(remaining) = self.head {
            destroy_node(remaining);
            free_node(remaining);
            self.nodes[remaining].alive = false;
        }
        self.head = None;
        if !global_flag || self.field_14 != -1 {
            unregister(index);
        }
    }
}

// ---- decal effect destruction ----

pub struct DecalNode {
    pub id: u64,
    pub references: i32,
    pub fields: [i32; 4],
    pub parent: Option<u64>,
}

pub struct DecalEffect {
    pub texture: Option<u64>,
    pub context: Option<u64>,
    pub flag_2c: bool,
    pub flag_2d: bool,
    pub second_node: Option<DecalNode>,
}

impl DecalEffect {
    pub fn destroy(
        &mut self,
        counter: &mut i32,
        release_node: &mut dyn FnMut(u64),
        detach_child: &mut dyn FnMut(u64, u64),
        cleanup: &mut dyn FnMut(&mut DecalEffect),
    ) {
        self.texture = None;
        self.context = None;
        if !self.flag_2c {
            if let Some(node) = self.second_node.take() {
                release_node(node.id);
                if let Some(parent) = node.parent {
                    detach_child(parent, node.id);
                }
            }
        }
        cleanup(self);
        if self.flag_2d {
            *counter -= 1;
        }
    }
}

// ---- composite package save with swapped header data ----

#[derive(Clone, Copy)]
pub struct SwapData {
    pub field_00: u32,
    pub word_04: u16,
    pub word_06: u16,
    pub word_08: u16,
    pub word_0a: u16,
}

impl SwapData {
    pub fn swap(&mut self) {
        self.field_00 = self.field_00.swap_bytes();
        self.word_06 = self.word_06.swap_bytes();
        self.word_08 = self.word_08.swap_bytes();
    }
}

pub struct CompositeSave {
    pub fields: [i32; 7],
    pub data: SwapData,
    pub sub_28: Option<u64>,
    pub sub_2c: Option<u64>,
    pub sub_30: Option<u64>,
    pub sub_34: Option<u64>,
    pub sub_38: u64,
    pub sub_40: u64,
    pub sub_48: Option<u32>,
    pub sub_4c: u64,
    pub sub_5c: u64,
    pub sub_6c: u64,
}

pub struct CompositeOps<'a> {
    pub begin: &'a mut dyn FnMut(),
    pub end: &'a mut dyn FnMut(),
    pub write_data: &'a mut dyn FnMut(u32, &SwapData),
    pub save_tagged: &'a mut dyn FnMut(u64, u32),
    pub global_sub: &'a mut dyn FnMut() -> Option<u64>,
    pub save_38: &'a mut dyn FnMut(u64),
    pub save_40: &'a mut dyn FnMut(u64),
    pub touch_34: &'a mut dyn FnMut(u64),
    pub write_pair: &'a mut dyn FnMut(u32, u32),
    pub vcall_28: &'a mut dyn FnMut(u64),
    pub save_4c: &'a mut dyn FnMut(u64, u32),
}

impl CompositeSave {
    pub fn save_all(&mut self, swap_enabled: bool, ops: &mut CompositeOps) {
        (ops.begin)();
        if swap_enabled {
            self.data.swap();
        }
        (ops.write_data)(0x5444_4b50, &self.data);
        if swap_enabled {
            self.data.swap();
        }
        if let Some(sub) = self.sub_2c {
            (ops.save_tagged)(sub, 0x5444_4c50);
        }
        if let Some(other) = (ops.global_sub)() {
            (ops.save_tagged)(other, 0x3244_4c50);
        }
        (ops.save_38)(self.sub_38);
        if let Some(sub) = self.sub_30 {
            (ops.save_tagged)(sub, 0x5444_5450);
        }
        (ops.save_40)(self.sub_40);
        if let Some(sub) = self.sub_34 {
            (ops.touch_34)(sub);
        }
        if let Some(value) = self.sub_48 {
            (ops.write_pair)(0x4d41_4e43, value);
        }
        if let Some(sub) = self.sub_28 {
            (ops.vcall_28)(sub);
        }
        (ops.save_4c)(self.sub_4c, 0x4142_4f50);
        (ops.save_4c)(self.sub_5c, 0x4145_4f50);
        (ops.save_4c)(self.sub_6c, 0x4143_4f50);
        (ops.end)();
    }
}

// ---- fixed buffer save with partial swapping ----

pub struct BufferSaveOwner {
    pub field_00: i32,
    pub sub_04: Option<u64>,
    pub sub_08: Option<u64>,
    pub bytes: [u8; 6],
    pub word_12: u16,
    pub word_14: u16,
    pub word_16: u16,
    pub float_18: f32,
    pub float_1c: f32,
    pub sub_20: Option<u32>,
}

fn swap_buffer(buf: &mut [u8; 24]) {
    for offset in [6usize, 8, 10] {
        let v = u16::from_ne_bytes(buf[offset..offset + 2].try_into().unwrap());
        buf[offset..offset + 2].copy_from_slice(&v.swap_bytes().to_ne_bytes());
    }
    for offset in [12usize, 16] {
        let v = u32::from_ne_bytes(buf[offset..offset + 4].try_into().unwrap());
        buf[offset..offset + 4].copy_from_slice(&v.swap_bytes().to_ne_bytes());
    }
}

impl BufferSaveOwner {
    pub fn save_buffer(
        &self,
        swap_enabled: bool,
        write: &mut dyn FnMut(u32, &[u8; 24]),
        save_tagged: &mut dyn FnMut(u64, u32),
    ) {
        let mut buf = [0u8; 24];
        for i in 0..6 {
            buf[i] = self.bytes[i];
        }
        buf[6..8].copy_from_slice(&self.word_12.to_ne_bytes());
        buf[8..10].copy_from_slice(&self.word_14.to_ne_bytes());
        buf[10..12].copy_from_slice(&self.word_16.to_ne_bytes());
        buf[12..16].copy_from_slice(&self.float_18.to_ne_bytes());
        buf[16..20].copy_from_slice(&self.float_1c.to_ne_bytes());
        buf[20..24].copy_from_slice(&self.sub_20.unwrap_or(0).to_ne_bytes());
        if swap_enabled {
            swap_buffer(&mut buf);
        }
        write(0x3357_4b50, &buf);
        if swap_enabled {
            swap_buffer(&mut buf);
        }
        if let Some(sub) = self.sub_04 {
            save_tagged(sub, 0x3244_5450);
        }
        if let Some(sub) = self.sub_08 {
            save_tagged(sub, 0x3244_4c50);
        }
    }
}

// ---- form kind classification ----

pub struct FormKind {
    pub type_id: u8,
    pub flags_a0: u8,
    pub kind_f4: u8,
}

pub fn classify_form(form: Option<&FormKind>, check: &mut dyn FnMut(&FormKind) -> bool) -> i32 {
    let mut result = 0i32;
    if let Some(form) = form {
        match form.type_id {
            0x15 => result = 1,
            0x19 => result = 3,
            0x1b => result = 5,
            0x1c => result = 6,
            0x1e => result = 8,
            0x1f | 0x32 => result = 9,
            0x26 => result = 0xa,
            0x27 => result = 0xb,
            0x2a => result = 0xe,
            0x2b => result = 0xf,
            0x2e => result = 0x10,
            0x2f => result = if check(form) { 0x12 } else { 0x11 },
            0x1d => result = if form.flags_a0 & 2 != 0 { 0x12 } else { 7 },
            0x1a => result = 4,
            0x18 => result = 2,
            0x28 => {
                let k = form.kind_f4;
                result = 0xc;
                if k <= 2 {
                    result = 0x16;
                } else if (3..=12).contains(&k) {
                    result = 0x17;
                }
            }
            0x29 => result = 0xd,
            0x14 => result = 0x18,
            _ => {}
        }
    }
    result
}

// ---- push a point out of triangle walls ----

pub struct PushTri {
    pub indices: [u16; 3],
    pub neighbor: [u16; 3],
    pub flags: u32,
}

pub struct PushMesh {
    pub fields: [i32; 15],
    pub tris: Vec<PushTri>,
}

fn push_from_edge(
    result: &mut [f32; 3],
    pos: &[f32; 3],
    tri: u16,
    edge: i32,
    radius: f32,
    edge_of: &mut dyn FnMut(u16, i32) -> ([f32; 3], [f32; 3]),
    distance: &mut dyn FnMut(&[f32; 3], &[f32; 3], &[f32; 3]) -> f32,
    normal: &mut dyn FnMut(u16) -> [f32; 3],
    normalize: &mut dyn FnMut(&mut [f32; 3]),
) {
    let (from, to) = edge_of(tri, edge);
    let d = distance(pos, &from, &to);
    if d < radius {
        let n = normal(tri);
        let dir = [from[0] - to[0], from[1] - to[1], from[2] - to[2]];
        let mut c = [
            n[1] * dir[2] - n[2] * dir[1],
            n[2] * dir[0] - n[0] * dir[2],
            n[0] * dir[1] - n[1] * dir[0],
        ];
        normalize(&mut c);
        let scale = radius - d;
        result[0] += c[0] * scale;
        result[1] += c[1] * scale;
        result[2] += c[2] * scale;
    }
}

impl PushMesh {
    pub fn push_out(
        &self,
        pos: [f32; 3],
        radius: f32,
        find_triangle: &mut dyn FnMut(&[f32; 3], i32) -> u16,
        edge_of: &mut dyn FnMut(u16, i32) -> ([f32; 3], [f32; 3]),
        distance: &mut dyn FnMut(&[f32; 3], &[f32; 3], &[f32; 3]) -> f32,
        normal: &mut dyn FnMut(u16) -> [f32; 3],
        normalize: &mut dyn FnMut(&mut [f32; 3]),
    ) -> [f32; 3] {
        let mut result = pos;
        let index = find_triangle(&pos, 0);
        if index != 0xffff {
            let mut adjacent = [0u16; 4];
            let mut count = 0usize;
            {
                let tri = &self.tris[index as usize];
                for i in 0..3 {
                    if tri.flags & (1 << i) == 0 && tri.neighbor[i] != 0xffff {
                        adjacent[count] = tri.neighbor[i];
                        count += 1;
                    } else {
                        push_from_edge(&mut result, &pos, index, i as i32, radius, edge_of, distance, normal, normalize);
                    }
                }
            }
            for j in 0..count {
                let other = adjacent[j];
                let t = &self.tris[other as usize];
                for i in 0..3 {
                    if t.flags & (1 << i) == 0 && t.neighbor[i] == 0xffff {
                        push_from_edge(&mut result, &pos, other, i as i32, radius, edge_of, distance, normal, normalize);
                    }
                }
            }
        }
        result
    }
}

// ---- candidate acceptance test ----

pub struct CandidateRef {
    pub table: usize,
    pub field_08: u32,
    pub info_byte_20: Option<u8>,
}

pub struct CandidateInput {
    pub source: usize,
    pub other: usize,
    pub flag: bool,
}

pub struct CandidateOps<'a> {
    pub check_source: &'a mut dyn FnMut(usize, usize) -> bool,
    pub same_form: &'a mut dyn FnMut(usize, usize) -> bool,
    pub check_candidate: &'a mut dyn FnMut(usize, usize) -> bool,
    pub check_block: &'a mut dyn FnMut(usize, usize, i32) -> bool,
    pub other_blocks: &'a mut dyn FnMut(usize, usize) -> bool,
}

pub fn accept_candidate(
    candidate: usize,
    refs: &[CandidateRef],
    input: Option<&CandidateInput>,
    selected: &mut Option<usize>,
    ops: &mut CandidateOps,
) -> bool {
    let input = match input {
        None => return false,
        Some(i) => i,
    };
    let flag = input.flag;
    let source = input.source;
    let other = input.other;
    let cand = &refs[candidate];
    if (ops.check_source)(cand.table, source)
        && (ops.same_form)(candidate, source)
        && (cand.field_08 >> 5) & 1 == 0
    {
        if (ops.check_candidate)(cand.table, candidate) {
            if candidate == other {
                return false;
            }
            if (ops.check_block)(cand.table, candidate, 1) {
                return false;
            }
            if flag {
                if let Some(byte) = cand.info_byte_20 {
                    if byte == 1 {
                        return false;
                    }
                }
                if (ops.other_blocks)(other, candidate) {
                    return false;
                }
            }
        }
        *selected = Some(candidate);
        return true;
    }
    false
}

// ---- record size computation ----

pub struct SizeRecord {
    pub id: u32,
    pub flags: u8,
    pub count: i32,
}

pub struct SizeOwner {
    pub fields: [i32; 6],
    pub inner_node: Option<u64>,
    pub name: String,
}

fn add_low(total: &mut u32, value: u16) {
    let low = (*total as u16).wrapping_add(value);
    *total = (*total & 0xffff_0000) | low as u32;
}

impl SizeOwner {
    pub fn total_size(
        &self,
        manager_active: bool,
        debug: bool,
        record: Option<&SizeRecord>,
        base_size: &mut dyn FnMut() -> u16,
        cast_node: &mut dyn FnMut(u64) -> Option<u64>,
        node_size: &mut dyn FnMut(u64) -> u16,
        lookup_name: &mut dyn FnMut(u32) -> String,
        log: &mut dyn FnMut(u16, u32, &str, i32, u32),
    ) -> u16 {
        let mut total: u32 = 0;
        if manager_active {
            total = 6;
        }
        add_low(&mut total, (base_size()).wrapping_add(1));
        total += self.name.len() as u32 + 0x22;
        if let Some(node) = self.inner_node {
            if let Some(selected) = cast_node(node) {
                add_low(&mut total, node_size(selected));
            }
        }
        if debug {
            if let Some(record) = record {
                let name = lookup_name(record.id);
                log(total as u16, record.id, &name, record.count, 0x174);
            }
        }
        total as u16
    }
}
