//! Globally registered owner construction, triangle height queries,
//! actor-value info construction, condition reset, entry array resizing,
//! effect creation with a random rotation, and record field rotation.

// ---- owner construction registered on the global list ----

pub struct ProviderRef {
    pub position: [i32; 3],
    pub provider: Option<usize>,
}

pub struct RegisterGlobals {
    pub default_position: [i32; 3],
    pub counter: i32,
    pub current: Option<usize>,
    pub head: Option<usize>,
    pub links: Vec<(usize, Option<usize>)>,
}

pub struct RegisteredOwner {
    pub reference: Option<usize>,
    pub field_04: i32,
    pub position: [i32; 3],
    pub field_14: i32,
    pub field_18: i32,
}

impl RegisteredOwner {
    pub fn construct(
        index: usize,
        reference: Option<&ProviderRef>,
        globals: &mut RegisterGlobals,
        provider_call: &mut dyn FnMut(usize, usize) -> i32,
        allocate_link: &mut dyn FnMut() -> Option<()>,
    ) -> RegisteredOwner {
        let mut owner = RegisteredOwner {
            reference: None,
            field_04: 0,
            position: globals.default_position,
            field_14: 0,
            field_18: 0,
        };
        owner.reference = reference.map(|_| index);
        if let Some(r) = reference {
            owner.position = r.position;
        }
        owner.field_04 = 0;
        if let Some(r) = reference {
            if let Some(provider) = r.provider {
                owner.field_04 = provider_call(provider, index);
            }
        }
        owner.field_18 = 0;
        owner.field_14 = globals.counter;
        globals.counter += 1;
        if let Some(current) = globals.current {
            if allocate_link().is_some() {
                let link_index = globals.links.len();
                globals.links.push((current, globals.head));
                globals.head = Some(link_index);
            }
        }
        globals.current = Some(index);
        owner
    }
}

// ---- triangle height query with an acceptance callback ----

pub struct HeightTriangle {
    pub i0: u16,
    pub i1: u16,
    pub i2: u16,
    pub field_06: u16,
    pub field_08: u32,
    pub field_0c: u32,
}

pub struct HeightMesh {
    pub fields: [u32; 11],
    pub vertices: Vec<[f32; 3]>,
    pub field_30: u32,
    pub field_34: u32,
    pub field_38: u32,
    pub triangles: Vec<HeightTriangle>,
    pub epsilon: f32,
}

impl HeightMesh {
    pub fn height_at(
        &self,
        index: u16,
        at: &mut [f32; 3],
        height: &mut f32,
        callback: Option<&mut dyn FnMut(&[f32; 3], u16, &[f32; 3]) -> bool>,
        fallback: &mut dyn FnMut(&HeightMesh, u16, &mut [f32; 3], &mut f32, f32, f32) -> bool,
        barycentric: &mut dyn FnMut(&[f32; 3], &[f32; 3], &[f32; 3], &[f32; 3], &mut f32, f32, f32) -> bool,
    ) -> bool {
        let epsilon = self.epsilon;
        match callback {
            None => fallback(self, index, at, height, epsilon, epsilon),
            Some(accept) => {
                let triangle = &self.triangles[index as usize];
                let a = self.vertices[triangle.i0 as usize];
                let b = self.vertices[triangle.i1 as usize];
                let c = self.vertices[triangle.i2 as usize];
                if barycentric(&a, &b, &c, at, height, epsilon, epsilon) {
                    let mut adjusted = *at;
                    adjusted[2] += *height;
                    return accept(at, index, &adjusted);
                }
                false
            }
        }
    }
}

// ---- actor-value info construction ----

pub struct ActorValueInfo {
    pub kind: u8,
    pub name: Option<String>,
    pub abbreviation: String,
    pub flags: u32,
    pub section: i32,
    pub derived: Option<u64>,
    pub mapping: Option<u64>,
    pub callback: Option<u64>,
    pub enum_count: i32,
    pub values: [i32; 15],
    pub name_count: i32,
    pub names: [Option<String>; 10],
}

pub fn construct_actor_value_info(
    index: i32,
    text: Option<&str>,
    resolve: &mut dyn FnMut(i32) -> u32,
    base_setup: &mut dyn FnMut(u32, bool),
    format_name: &mut dyn FnMut(&str) -> String,
    set_abbreviation: &mut dyn FnMut(&mut String, &str, i32),
) -> ActorValueInfo {
    let mut info = ActorValueInfo {
        kind: 0,
        name: None,
        abbreviation: String::new(),
        flags: 0,
        section: 0,
        derived: None,
        mapping: None,
        callback: None,
        enum_count: 0,
        values: [0; 15],
        name_count: 0,
        names: Default::default(),
    };
    info.kind = 0x59;
    if index != -1 {
        let resolved = resolve(index);
        base_setup(resolved, false);
    }
    info.name = text.map(|t| t.to_string());
    if let Some(t) = text {
        let _ = format_name(t);
    }
    set_abbreviation(&mut info.abbreviation, "", 0);
    info.flags = 0;
    info.derived = None;
    info.mapping = None;
    info.callback = None;
    info.enum_count = 0;
    for i in 0..15 {
        info.values[i] = 0x49;
    }
    info.name_count = 0;
    for j in 0..10 {
        info.names[j] = None;
    }
    info
}

// ---- condition object: apply a function id, and the reset wrapper ----

pub struct ConditionObject {
    pub flags: u8,
    pub value: f32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
}

impl ConditionObject {
    pub fn apply_function(&mut self, v: i32) {
        let mut idx = v as u32;
        let mut w = v;
        if v.wrapping_sub(0x1000) as u32 <= 0x237 {
            idx = v.wrapping_sub(0x1000) as u32;
        } else if v as u32 <= 0x237 {
            w = v + 0x1000;
        }
        if idx > 0x237 {
            return;
        }
        let v = w;
        self.field_08 = 0;
        self.field_0c = 0;
        self.field_10 = 0;
        self.field_08 = (self.field_08 & !0xffff) | (idx as u16 as i32);
        match v {
            0x1001 => {
                self.flags = (self.flags & 0x1f) | 0x80;
                if self.flags & 4 == 0 {
                    self.value = 100.0;
                }
            }
            0x106b => {
                self.flags = (self.flags & 0x1f) | 0x20;
                if self.flags & 4 == 0 {
                    self.value = 0.0;
                }
            }
            0x10f7 => {
                self.field_0c = 0x28;
                self.flags &= 0x1f;
                if self.flags & 4 == 0 {
                    self.value = 1.0;
                }
            }
            0x103e | 0x1040 | 0x1043 | 0x1044 | 0x1045 | 0x1046 | 0x1047 | 0x1048 | 0x105b
            | 0x1065 | 0x1066 | 0x1067 | 0x106a | 0x106f | 0x1070 | 0x1136 => {
                self.flags &= 0x1f;
                if self.flags & 4 == 0 {
                    self.value = 1.0;
                }
            }
            _ => {}
        }
    }

    pub fn reset_condition(&mut self) {
        self.flags = 0;
        self.value = 0.0;
        self.field_08 = 0;
        self.field_0c = 0;
        self.field_10 = 0;
        self.field_14 = 0;
        self.field_18 = 0;
        self.apply_function(0x1048);
    }
}

// ---- entry array resize with construct-on-grow ----

#[derive(Clone, Copy)]
pub struct ResizeEntry {
    pub field_00: i32,
    pub field_04: i32,
    pub word_08: u16,
    pub word_0a: u16,
}

pub struct EntryResizeArray {
    pub data: Vec<ResizeEntry>,
    pub size: u32,
    pub capacity: u32,
}

impl EntryResizeArray {
    pub fn set_size(
        &mut self,
        new_count: u32,
        exact: bool,
        allocate: &mut dyn FnMut(&mut EntryResizeArray, u32),
        release: &mut dyn FnMut(&mut EntryResizeArray),
        realloc: &mut dyn FnMut(&mut EntryResizeArray, u32, u32),
        construct: &mut dyn FnMut(&mut EntryResizeArray, u32, u32),
    ) {
        if new_count == 0 {
            if !self.data.is_empty() || self.capacity != 0 {
                if exact {
                    release(self);
                    self.data = Vec::new();
                    self.capacity = 0;
                }
                self.size = 0;
            }
            return;
        }
        let cap = self.capacity;
        if new_count > cap {
            if cap == 0 {
                allocate(self, new_count);
            } else {
                realloc(self, new_count, self.size);
            }
            self.capacity = new_count;
            construct(self, self.size, new_count - self.size);
            self.size = new_count;
            return;
        }
        if new_count < self.size {
            self.size = new_count;
            if exact && new_count <= cap / 4 {
                realloc(self, new_count, new_count);
                self.capacity = new_count;
            }
            return;
        }
        construct(self, self.size, new_count - self.size);
        self.size = new_count;
    }
}

// ---- pair array resize (same policy, pair elements) ----

pub struct PairResizeArray {
    pub data: Vec<[u32; 2]>,
    pub size: u32,
    pub capacity: u32,
}

impl PairResizeArray {
    pub fn set_size(
        &mut self,
        requested: u32,
        shrink: bool,
        allocate: &mut dyn FnMut(&mut PairResizeArray, u32),
        release: &mut dyn FnMut(&mut PairResizeArray),
        realloc: &mut dyn FnMut(&mut PairResizeArray, u32, u32),
        construct: &mut dyn FnMut(&mut PairResizeArray, u32, u32),
    ) {
        if requested == 0 {
            if !self.data.is_empty() || self.capacity != 0 {
                if shrink {
                    release(self);
                    self.data = Vec::new();
                    self.capacity = 0;
                }
                self.size = 0;
            }
            return;
        }
        if requested > self.capacity {
            if self.capacity == 0 {
                allocate(self, requested);
            } else {
                realloc(self, requested, self.size);
            }
            let first = self.size;
            let added = requested - self.size;
            self.capacity = requested;
            construct(self, first, added);
            self.size = requested;
            return;
        }
        if requested < self.size {
            self.size = requested;
            if shrink && requested <= (self.capacity >> 2) {
                realloc(self, requested, requested);
                self.capacity = requested;
            }
            return;
        }
        construct(self, self.size, requested - self.size);
        self.size = requested;
    }
}

// ---- effect creation with a random z rotation ----

pub type Matrix3 = [f32; 9];

pub struct EffectSource {
    pub form_attachment: Option<u64>,
}

pub struct CreatedEffect {
    pub source: u64,
    pub height: f32,
    pub kind: i32,
    pub flags: i32,
    pub applied: Option<(Option<u64>, Matrix3, [f32; 3], f32, i32)>,
}

pub fn create_effect(
    source: Option<&EffectSource>,
    source_id: u64,
    height: f32,
    kind: i32,
    angles: [f32; 3],
    position: [f32; 3],
    scale: f32,
    color: i32,
    flags: i32,
    angle_constant: f64,
    random_next: &mut dyn FnMut(i32) -> u32,
    sin_cos: &mut dyn FnMut(f32) -> (f32, f32),
    euler_matrix: &mut dyn FnMut([f32; 3]) -> Matrix3,
    multiply: &mut dyn FnMut(&Matrix3, &Matrix3) -> Matrix3,
    register: &mut dyn FnMut(&CreatedEffect),
) -> Option<CreatedEffect> {
    let mut result = None;
    if let Some(source) = source {
        let mut effect = CreatedEffect {
            source: source_id,
            height,
            kind,
            flags,
            applied: None,
        };
        let value = random_next(-1);
        let angle = ((value as f32) as f64 * angle_constant) as f32;
        let (sine, cosine) = sin_cos(angle);
        let random_rotation: Matrix3 = [cosine, sine, 0.0, -sine, cosine, 0.0, 0.0, 0.0, 1.0];
        let euler = euler_matrix(angles);
        let rotation = multiply(&euler, &random_rotation);
        let attachment = source.form_attachment;
        effect.applied = Some((attachment, rotation, position, scale, color));
        register(&effect);
        result = Some(effect);
    }
    result
}

// ---- record field rotation with packed flag fan-out ----

pub struct RotateRecord {
    pub word_00: u16,
    pub word_02: u16,
    pub word_04: u16,
    pub word_06: u16,
    pub word_08: u16,
    pub word_0a: u16,
    pub flags: u32,
}

impl RotateRecord {
    pub fn get_flag(&self, mask: u32) -> bool {
        self.flags & mask != 0
    }
    pub fn set_flag(&mut self, mask: u32, on: bool) {
        if on {
            self.flags |= mask;
        } else {
            self.flags &= !mask;
        }
    }
}

pub struct RotateOwner {
    pub fields: [i32; 15],
    pub records: Vec<RotateRecord>,
}

impl RotateOwner {
    pub fn rotate_record(
        &mut self,
        param: u16,
        apply: &mut dyn FnMut(&mut RotateRecord, i32, u32, bool, bool),
    ) {
        let r = &mut self.records[param as usize];
        let t = r.word_02;
        r.word_02 = r.word_00;
        r.word_00 = t;
        let b1 = (r.flags as u8) & 1;
        let s = r.word_08;
        let b0 = r.get_flag(2);
        if b1 != 0 {
            r.flags |= 2;
            r.word_08 = r.word_06;
        } else {
            r.flags &= !2u32;
            r.word_08 = r.word_06;
        }
        r.word_06 = s;
        r.set_flag(1, b0);
        let f = r.flags;
        if (f & 0x0fff_0000) > 0 {
            let lo = f >> 16;
            let hi = f >> 22;
            apply(r, 0, hi & 0xf, (hi & 0x20) > 0, (hi & 0x10) > 0);
            apply(r, 1, lo & 0xf, (lo & 0x20) > 0, (0x10 & lo) > 0);
        }
    }
}
