//! Forwarding calls, grid clamping, member comparisons, mesh corner
//! reads, provider forwarding and kind-gated byte getters.

// ---- forward two record fields and the call arguments ----

pub struct ForwardInfo {
    pub field_00: i32,
    pub field_04: i32,
    pub word_08: u16,
    pub word_0a: u16,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
}

pub fn forward_record(
    info: &ForwardInfo,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    process: &mut dyn FnMut(i32, i32, u32, i32, i32, i32, i32, i32),
) {
    process(
        info.field_20,
        info.field_24,
        info.word_08 as u32,
        a2,
        a3,
        a4,
        a5,
        a6,
    );
}

// ---- grid cell from a point: subtract origin, divide, floor, clamp ----

fn clamp_to_limit(value: i32, limit: i32) -> i32 {
    let mut r = value;
    if value > limit {
        r = limit;
    } else if value < 0 {
        r = 0;
    }
    r
}

pub struct GridSpace {
    pub count: u32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub origin_x: f32,
    pub origin_y: f32,
}

impl GridSpace {
    pub fn cell_of(&self, point: &[f32; 2], out_y: &mut i32, out_x: &mut i32) {
        let mut y = point[1] - self.origin_y;
        y /= self.scale_y;
        let mut x = point[0] - self.origin_x;
        x /= self.scale_x;
        let ix = x.floor() as i32;
        *out_x = clamp_to_limit(ix, self.count as i32 - 1);
        let iy = y.floor() as i32;
        *out_y = clamp_to_limit(iy, self.count as i32 - 1);
    }
}

// ---- member inequality: two fields, then the optional sub-object ----

pub trait SubCompare {
    fn sub_differs(&mut self, other: &mut Self) -> bool;
}

pub struct MemberCompare<T: SubCompare> {
    pub field_00: i32,
    pub sub: Option<T>,
    pub field_08: i32,
}

impl<T: SubCompare> MemberCompare<T> {
    pub fn differs_from(&mut self, other: &mut Self) -> bool {
        if self.field_00 != other.field_00 {
            return true;
        }
        if self.field_08 != other.field_08 {
            return true;
        }
        if self.sub.is_some() || other.sub.is_some() {
            if self.sub.is_none() || other.sub.is_none() {
                return true;
            }
            if self
                .sub
                .as_mut()
                .unwrap()
                .sub_differs(other.sub.as_mut().unwrap())
            {
                return true;
            }
        }
        false
    }
}

// ---- mesh corner pair: values[row + corner], values[row + next corner] ----

#[derive(Clone, Copy)]
pub struct CornerPair {
    pub first: u16,
    pub second: u16,
}

pub struct CornerMesh {
    pub fields: [u32; 15],
    pub values: Vec<u16>,
}

impl CornerMesh {
    pub fn corner_pair(&self, triangle: u16, corner: i32) -> CornerPair {
        let row = triangle as usize * 8;
        CornerPair {
            first: self.values[row + corner as usize],
            second: self.values[row + ((corner + 1) % 3) as usize],
        }
    }
}

// ---- provider forwarding: get the object, pass it on ----

pub trait ObjectProvider {
    fn get_object(&mut self) -> Option<u64>;
}

pub struct ProviderOwner {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
    pub field_14: u32,
    pub provider: Option<Box<dyn ObjectProvider>>,
}

impl ProviderOwner {
    pub fn forward_object(&mut self, consume: &mut dyn FnMut(u64)) {
        if let Some(provider) = self.provider.as_mut() {
            if let Some(object) = provider.get_object() {
                consume(object);
            }
        }
    }
}

// ---- scoped search object: construct, run, destruct ----

pub fn scoped_search(
    first: i32,
    second: i32,
    construct: &mut dyn FnMut(),
    run: &mut dyn FnMut(i32, i32) -> bool,
    destruct: &mut dyn FnMut(),
) -> bool {
    construct();
    let result = run(first, second);
    destruct();
    result
}

// ---- disabled-gated smart fetch through the temporary-assign helper ----

pub struct DisabledFetchOwner {
    pub field_00: i32,
    pub field_04: i32,
    pub flags: u32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub field_28: i32,
    pub field_2c: i32,
    pub field_30: i32,
    pub field_34: i32,
    pub field_38: i32,
    pub field_3c: i32,
    pub field_40: i32,
    pub field_44: i32,
    pub field_48: i32,
    pub field_4c: i32,
    pub field_50: i32,
    pub context: Option<u64>,
}

impl DisabledFetchOwner {
    pub fn disabled(&self) -> bool {
        (self.flags >> 4) & 1 != 0
    }
    pub fn fetch(
        &mut self,
        result: &mut Option<u64>,
        assign: &mut dyn FnMut(&mut Option<u64>, Option<u64>),
    ) -> bool {
        if self.disabled() {
            return false;
        }
        assign(result, self.context);
        if result.is_some() {
            return true;
        }
        false
    }
}

// ---- float weight save with optional byte-swap, then the member chunk ----

pub trait WeightMember {
    fn write_chunk(&mut self, chunk_id: u32);
}

pub struct WeightSaveOwner {
    pub field_00: i32,
    pub member: Option<Box<dyn WeightMember>>,
    pub weight: f32,
}

impl WeightSaveOwner {
    pub fn save(&mut self, big_endian: bool, write_chunk: &mut dyn FnMut(u32, &[u8])) {
        let mut bits = self.weight.to_bits();
        if big_endian {
            bits = bits.swap_bytes();
        }
        write_chunk(0x4446_4b50, &f32::from_bits(bits).to_ne_bytes());
        if big_endian {
            bits = bits.swap_bytes();
        }
        let _ = bits;
        if let Some(member) = self.member.as_mut() {
            member.write_chunk(0x3244_4c50);
        }
    }
}

// ---- face vertices: hand out the three vertex pointers of a face ----

#[derive(Clone, Copy)]
pub struct Vertex3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy)]
pub struct FaceIndices {
    pub a: u16,
    pub b: u16,
    pub c: u16,
    pub word_06: u16,
    pub field_08: i32,
    pub field_0c: i32,
}

pub struct FaceMesh {
    pub fields: [i32; 11],
    pub vertices: Vec<Vertex3>,
    pub field_30: i32,
    pub field_34: i32,
    pub field_38: i32,
    pub faces: Vec<FaceIndices>,
}

impl FaceMesh {
    pub fn face_vertices(&self, index: u16) -> (&Vertex3, &Vertex3, &Vertex3) {
        let face = &self.faces[index as usize];
        (
            &self.vertices[face.a as usize],
            &self.vertices[face.b as usize],
            &self.vertices[face.c as usize],
        )
    }
}

// ---- kind-gated byte getters (kinds 15 and 28), three layouts ----

pub struct ByteDataA {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub value: u8,
}

pub struct ByteDataB {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub byte_10: u8,
    pub value: u8,
}

pub struct ByteDataC {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub value: u8,
}

pub struct KindByteOwnerA {
    pub fields: [i32; 8],
    pub kind: u8,
    pub field_24: i32,
    pub data: Option<Box<ByteDataA>>,
}

pub struct KindByteOwnerB {
    pub fields: [i32; 8],
    pub kind: u8,
    pub field_24: i32,
    pub data: Option<Box<ByteDataB>>,
}

pub struct KindByteOwnerC {
    pub fields: [i32; 8],
    pub kind: u8,
    pub field_24: i32,
    pub data: Option<Box<ByteDataC>>,
}

impl KindByteOwnerA {
    pub fn gated_byte(&self) -> u8 {
        let mut result = 0u8;
        if self.kind == 15 || self.kind == 28 {
            if let Some(entry) = &self.data {
                result = entry.value;
            }
        }
        result
    }
}

impl KindByteOwnerB {
    pub fn gated_byte(&self) -> u8 {
        let mut result = 0u8;
        if self.kind == 15 || self.kind == 28 {
            if let Some(entry) = &self.data {
                result = entry.value;
            }
        }
        result
    }
}

impl KindByteOwnerC {
    pub fn gated_byte(&self) -> u8 {
        let mut result = 0u8;
        if self.kind == 15 || self.kind == 28 {
            if let Some(entry) = &self.data {
                result = entry.value;
            }
        }
        result
    }
}

// ---- append a 16-byte record, returning the slot index ----

#[derive(Clone, Copy)]
pub struct Record16 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

pub struct Record16Array {
    pub data: Vec<Record16>,
    pub count: u32,
    pub capacity: u32,
}

pub struct Record16Owner {
    pub fields: [u32; 14],
    pub values: Record16Array,
}

impl Record16Owner {
    pub fn append(
        &mut self,
        value: Record16,
        reserve: &mut dyn FnMut(&mut Record16Array) -> u32,
    ) -> u32 {
        let array = &mut self.values;
        let index = reserve(array);
        array.data[index as usize] = value;
        index
    }
}

// ---- global-stream record write with a kind-dependent tail ----

pub trait GlobalStream {
    fn write_block(&mut self, bytes: &[u8]);
    fn write_form_id(&mut self, bytes: &[u8]);
}

pub struct FormRefRecord {
    pub id: u32,
}

pub struct GlobalStreamRecord {
    pub kind: i8,
    pub byte_01: u8,
    pub word_02: u16,
    pub field_04: u32,
    pub form_ref: Option<Box<FormRefRecord>>,
}

impl GlobalStreamRecord {
    pub fn write_to(&self, stream: &mut dyn GlobalStream) {
        stream.write_block(&self.kind.to_ne_bytes());
        stream.write_block(&self.field_04.to_ne_bytes());
        if self.kind < 0 {
            return;
        }
        if self.kind > 4 {
            if self.kind == 5 {
                let ptr_value = self.form_ref.as_deref().map_or(0, |r| r.id);
                stream.write_block(&ptr_value.to_ne_bytes());
            }
            return;
        }
        let mut id = 0u32;
        if let Some(form_ref) = &self.form_ref {
            id = form_ref.id;
        }
        stream.write_form_id(&id.to_ne_bytes());
    }
}

// ---- entry array copy with element assignment ----

#[derive(Clone, Copy)]
pub struct CopyEntry {
    pub first: u32,
    pub second: u32,
    pub kind: u16,
}

pub struct CopyEntryArray {
    pub capacity: u32,
    pub entries: Vec<CopyEntry>,
    pub count: u32,
}

impl CopyEntryArray {
    pub fn copy_into(
        &self,
        destination: &mut CopyEntryArray,
        set_size: &mut dyn FnMut(&mut CopyEntryArray, u32, bool),
    ) {
        set_size(destination, self.count, true);
        for i in 0..self.count as usize {
            destination.entries[i] = self.entries[i];
        }
    }
}

// ---- tagged value inequality with common/value projections ----

pub struct TaggedValue {
    pub kind: u8,
    pub field_04: i32,
    pub field_08: i32,
}

impl TaggedValue {
    pub fn common(&self) -> i32 {
        if self.kind != 255 && self.kind != 1 {
            self.field_04
        } else {
            0
        }
    }
    pub fn value_for(&self, kind: u8) -> i32 {
        if self.kind == kind {
            self.field_08
        } else {
            0
        }
    }
    pub fn differs_from(&self, other: Option<&Self>) -> bool {
        let other = match other {
            None => return true,
            Some(o) => o,
        };
        if self.kind != other.kind {
            return true;
        }
        if self.common() != other.common() {
            return true;
        }
        if self.value_for(0) != other.value_for(0) {
            return true;
        }
        if self.value_for(1) != other.value_for(1) {
            return true;
        }
        if self.value_for(4) != other.value_for(4) {
            return true;
        }
        if self.value_for(5) != other.value_for(5) {
            return true;
        }
        false
    }
}

// ---- direct entry access by index ----

#[derive(Clone, Copy)]
pub struct EntryPair {
    pub field_00: i32,
    pub field_04: i32,
}

pub struct EntryArrayDirect {
    pub fields: [i32; 22],
    pub entries: Vec<EntryPair>,
}

impl EntryArrayDirect {
    pub fn entry_at(&mut self, index: u16) -> &mut EntryPair {
        &mut self.entries[index as usize]
    }
}

// ---- value fetch: kind 12 uses the counter path, else the float child ----

pub trait FloatChild {
    fn float_value(&mut self) -> f32;
}

pub struct FetchObject {
    pub fields: [i32; 8],
    pub kind: u8,
    pub byte_21: u8,
    pub word_22: u16,
    pub field_24: i32,
    pub field_28: i32,
    pub field_2c: i32,
    pub child: Option<Box<dyn FloatChild>>,
}

impl FetchObject {
    pub fn fetch_value(
        &mut self,
        arg: i32,
        out: &mut f32,
        counter_value: &mut dyn FnMut(&mut FetchObject, i32) -> u32,
    ) -> bool {
        *out = 0.0;
        if self.kind == 12 {
            *out = counter_value(self, arg) as f32;
            return true;
        }
        if let Some(child) = self.child.as_mut() {
            let value = child.float_value();
            if !(value <= 0.0) {
                *out = value;
                return true;
            }
        }
        false
    }
}

// ---- selected-id dispatch to one of two actor calls ----

pub struct SelectedDispatch {
    pub fields: [u32; 11],
    pub selected: i32,
}

impl SelectedDispatch {
    pub fn dispatch_actor(
        &mut self,
        actor: u64,
        current_id: &mut dyn FnMut(&mut SelectedDispatch) -> i32,
        on_match: &mut dyn FnMut(&mut SelectedDispatch, u64),
        on_other: &mut dyn FnMut(&mut SelectedDispatch, u64),
    ) {
        if current_id(self) == self.selected {
            on_match(self, actor);
        } else {
            on_other(self, actor);
        }
    }
}

// ---- location replace: delete the old, deep-copy the source's ----

pub trait LocationCopy {
    fn copy_from(&mut self, source: &Self, shallow: bool);
    fn new_empty(&self) -> Self;
}

pub struct LocationHolder<T: LocationCopy> {
    pub location: Option<Box<T>>,
}

impl<T: LocationCopy> LocationHolder<T> {
    pub fn replace_from(&mut self, source: Option<&LocationHolder<T>>) {
        if let Some(source) = source {
            if self.location.is_some() {
                self.location = None;
            }
            if let Some(source_location) = &source.location {
                let mut fresh = Box::new(source_location.new_empty());
                fresh.copy_from(source_location, false);
                self.location = Some(fresh);
            }
        }
    }
}

// ---- short-key map find through table slots 1 and 2 ----

#[derive(Clone, Copy)]
pub struct ShortPair {
    pub first: u16,
    pub second: u16,
}

pub struct ShortMapNode {
    pub next: Option<Box<ShortMapNode>>,
    pub key: u16,
    pub value: ShortPair,
}

pub struct ShortMap {
    pub hash_size: u32,
    pub buckets: Vec<Option<ShortMapNode>>,
    pub count: u32,
}

impl ShortMap {
    pub fn find(
        &self,
        key: u16,
        result: &mut ShortPair,
        hash: &mut dyn FnMut(&ShortMap, u16) -> usize,
        equals: &mut dyn FnMut(&ShortMap, u16, u16) -> bool,
    ) -> bool {
        let index = hash(self, key);
        let mut node = self.buckets[index].as_ref();
        while let Some(current) = node {
            if equals(self, key, current.key) {
                *result = current.value;
                return true;
            }
            node = current.next.as_deref();
        }
        false
    }
}

// ---- partial copy assignment: fields +0x44 and +0x48 are NOT copied ----

#[derive(Clone, Copy)]
pub struct StateBlock {
    pub fields: [i32; 8],
}

#[derive(Clone, Copy)]
pub struct PartialCopyOwner {
    pub value_00: f32,
    pub value_04: f32,
    pub value_08: f32,
    pub value_0c: f32,
    pub value_10: f32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub state: StateBlock,
    pub field_40: i32,
    pub field_44: i32,
    pub field_48: i32,
    pub field_4c: i32,
    pub field_50: i32,
}

impl PartialCopyOwner {
    pub fn copy_from(&mut self, other: &Self) {
        self.value_00 = other.value_00;
        self.value_04 = other.value_04;
        self.value_08 = other.value_08;
        self.value_0c = other.value_0c;
        self.value_10 = other.value_10;
        self.field_14 = other.field_14;
        self.field_18 = other.field_18;
        self.field_1c = other.field_1c;
        self.state = other.state;
        self.field_40 = other.field_40;
        self.field_50 = other.field_50;
    }
}

// ---- edge vertices from the index strip, always true ----

pub struct EdgeLayout {
    pub fields: [i32; 11],
    pub verts: Vec<[u32; 3]>,
    pub field_30: i32,
    pub field_34: i32,
    pub field_38: i32,
    pub tris: Vec<u16>,
}

impl EdgeLayout {
    pub fn edge_vertices(
        &self,
        tri: u16,
        edge: i32,
        out1: &mut [u32; 3],
        out2: &mut [u32; 3],
    ) -> bool {
        let a = self.tris[tri as usize * 8 + edge as usize];
        let b = self.tris[tri as usize * 8 + ((edge + 1) % 3) as usize];
        *out1 = self.verts[a as usize];
        *out2 = self.verts[b as usize];
        true
    }
}
