//! File-format readers with kind switches, list drains, guarded
//! cleanups, grouped index arithmetic and table lookups.

// ---- file value: read kind and value, then a kind-dependent payload ----

pub trait ValueFile {
    fn read_bytes(&mut self, out: &mut [u8]);
    fn read_value(&mut self, out: &mut [u8]);
}

pub struct FileValueRecord {
    pub kind: i8,
    pub byte_01: u8,
    pub word_02: u16,
    pub value: u32,
    pub payload: u32,
}

impl FileValueRecord {
    pub fn read_from(&mut self, file: &mut dyn ValueFile) {
        file.read_bytes(&mut self.kind.to_ne_bytes());
        file.read_bytes(&mut self.value.to_ne_bytes());
        match self.kind {
            0 | 1 | 2 | 3 | 4 => {
                let mut buf = [0u8; 4];
                file.read_value(&mut buf);
                self.payload = u32::from_ne_bytes(buf);
            }
            5 => {
                file.read_bytes(&mut self.payload.to_ne_bytes());
            }
            _ => {}
        }
    }
}

// ---- second file value: two plain fields, then a kind-dependent field ----

pub struct FileValueRecordB {
    pub kind: u8,
    pub byte_01: u8,
    pub word_02: u16,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
}

impl FileValueRecordB {
    pub fn read_from(&mut self, file: &mut dyn ValueFile) {
        file.read_bytes(&mut self.kind.to_ne_bytes());
        file.read_bytes(&mut self.field_08.to_ne_bytes());
        file.read_bytes(&mut self.field_0c.to_ne_bytes());
        match self.kind {
            0 | 1 => {
                let mut buf = [0u8; 4];
                file.read_value(&mut buf);
                self.field_04 = i32::from_ne_bytes(buf);
            }
            2 => {
                file.read_bytes(&mut self.field_04.to_ne_bytes());
            }
            _ => {}
        }
    }
}

// ---- current-id dispatch: matching id uses the local path, else child ----

pub trait CurrentChild {
    fn current_value(&mut self) -> u32;
}

pub struct CurrentDispatch {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
    pub field_14: u32,
    pub field_18: u32,
    pub field_1c: u32,
    pub field_20: u32,
    pub field_24: u32,
    pub field_28: u32,
    pub current: u32,
}

impl CurrentDispatch {
    pub fn dispatch(
        &mut self,
        value: u32,
        current_id: &mut dyn FnMut(&mut CurrentDispatch) -> u32,
        local_apply: &mut dyn FnMut(&mut CurrentDispatch, u32) -> u32,
        make_child: &mut dyn FnMut(&mut CurrentDispatch) -> Option<Box<dyn CurrentChild>>,
    ) -> u32 {
        if current_id(self) == self.current {
            return local_apply(self, value);
        }
        let child = make_child(self);
        if let Some(mut child) = child {
            return child.current_value();
        }
        0
    }
}

// ---- drain a node list through a virtual-style callback, then reset ----

pub struct DrainNode {
    pub next: Option<Box<DrainNode>>,
}

pub struct DrainList {
    pub head: Option<Box<DrainNode>>,
    pub tail: Option<Box<DrainNode>>,
    pub count: i32,
}

impl DrainList {
    pub fn drain(&mut self, visit: &mut dyn FnMut(&mut DrainNode)) {
        let mut node = self.head.take();
        while let Some(mut current) = node {
            node = current.next.take();
            visit(&mut current);
        }
        self.count = 0;
        self.head = None;
        self.tail = None;
    }
}

// ---- guarded cleanup: swap the table, destroy+free the data, restore ----

pub fn guarded_data_cleanup<T>(
    table: &mut u64,
    derived_table: u64,
    base_table: u64,
    data: &mut Option<T>,
    destroy_data: &mut dyn FnMut(&mut T),
    free_data: &mut dyn FnMut(T),
) {
    *table = derived_table;
    if let Some(mut old) = data.take() {
        destroy_data(&mut old);
        free_data(old);
    }
    *table = base_table;
}

// ---- data-compare through a checked cast of the argument ----

pub trait ComparableData {
    fn data_differs(&mut self, other: Option<&mut Self>) -> bool;
}

pub struct ComparableDataHolder<T: ComparableData> {
    pub data: Option<T>,
}

pub struct CastCompareOwner<T: ComparableData> {
    pub data: Option<T>,
}

impl<T: ComparableData> CastCompareOwner<T> {
    pub fn differs_from_cast(
        &mut self,
        other: Option<&mut ComparableDataHolder<T>>,
    ) -> bool {
        let other = match other {
            None => return true,
            Some(o) => o,
        };
        if let Some(data) = self.data.as_mut() {
            if data.data_differs(other.data.as_mut()) {
                return true;
            }
        } else if other.data.is_some() {
            return true;
        }
        false
    }
}

// ---- smart-pointer assignment through a temporary ----

pub fn assign_through_temporary<T: Clone>(
    dest: &mut Option<T>,
    source: Option<T>,
    incref: &mut dyn FnMut(&T),
    decref: &mut dyn FnMut(&T),
) {
    if let Some(tmp) = &source {
        incref(tmp);
    }
    let tmp = source;
    if let Some(old) = dest.as_ref() {
        decref(old);
    }
    if let Some(new) = &tmp {
        incref(new);
    }
    *dest = tmp.clone();
    if let Some(tmp) = &tmp {
        decref(tmp);
    }
}

// ---- grouped index arithmetic ----

fn group_offset(group: u32, value: u32) -> i8 {
    match group {
        0 => (value.wrapping_sub(5)) as i8,
        1 => (value.wrapping_sub(12)) as i8,
        2 => (value.wrapping_sub(32)) as i8,
        3 => value as i8,
        4 => (value.wrapping_sub(25)) as i8,
        5 => (value.wrapping_sub(46)) as i8,
        _ => 0,
    }
}

pub fn grouped_index(value: u32) -> i32 {
    let group: u32;
    if value.wrapping_sub(5) <= 6 {
        group = 0;
    } else if value.wrapping_sub(12) <= 19 {
        group = 1;
    } else if value.wrapping_sub(32) <= 13 {
        group = 2;
    } else {
        group = if value > 4 { 5 } else { 3 };
    }
    (group + 10) as i32 * 100 + group_offset(group, value) as i32
}

// ---- triangle query from an indexed vertex strip ----

pub struct TriangleOwner {
    pub indices: Vec<u16>,
    pub vertices: Vec<[f32; 3]>,
}

impl TriangleOwner {
    pub fn query_triangle(
        &self,
        id: u16,
        point: &[f32; 3],
        height: &mut f32,
        a: f32,
        b: f32,
        solve: &mut dyn FnMut(&[f32; 3], &[f32; 3], &[f32; 3], &[f32; 3], &mut f32, f32, f32) -> bool,
    ) -> bool {
        let base = id as usize * 8;
        let i0 = self.indices[base];
        let v0 = self.vertices[i0 as usize];
        let i1 = self.indices[base + 1];
        let v1 = self.vertices[i1 as usize];
        let i2 = self.indices[base + 2];
        let v2 = self.vertices[i2 as usize];
        solve(&v0, &v1, &v2, point, height, a, b)
    }
}

// ---- global linked-list search by entry index ----

pub struct IndexEntry {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub index: i32,
}

pub struct IndexLink {
    pub item: Option<usize>,
    pub next: Option<Box<IndexLink>>,
}

pub fn find_entry_by_index<'a>(
    entries: &'a [IndexEntry],
    head: Option<&'a IndexLink>,
    index: i32,
) -> Option<&'a IndexEntry> {
    if index >= 0 {
        let mut link = head;
        while let Some(current) = link {
            if let Some(item_index) = current.item {
                let item = &entries[item_index];
                if item.index == index {
                    return Some(item);
                }
            }
            link = current.next.as_deref();
        }
    }
    None
}

// ---- notify both sub-objects, in +0x2c then +0x30 order ----

pub trait SubNotifier {
    fn notify(&mut self);
}

pub struct DualSubRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub field_28: i32,
    pub sub_2c: Option<Box<dyn SubNotifier>>,
    pub sub_30: Option<Box<dyn SubNotifier>>,
}

impl DualSubRecord {
    pub fn notify_both(&mut self) {
        if let Some(sub) = self.sub_2c.as_mut() {
            sub.notify();
        }
        if let Some(sub) = self.sub_30.as_mut() {
            sub.notify();
        }
    }
}

// ---- byte-swap all six words ----

pub struct SixWordBlob {
    pub word_00: u32,
    pub word_04: u32,
    pub word_08: u32,
    pub word_0c: u32,
    pub word_10: u32,
    pub word_14: u32,
}

impl SixWordBlob {
    pub fn byte_swap_all(&mut self) {
        self.word_00 = self.word_00.swap_bytes();
        self.word_04 = self.word_04.swap_bytes();
        self.word_08 = self.word_08.swap_bytes();
        self.word_0c = self.word_0c.swap_bytes();
        self.word_10 = self.word_10.swap_bytes();
        self.word_14 = self.word_14.swap_bytes();
    }
}

// ---- byte-swap in canon order: +04, +18, +14, halfword +08, +0c, +10 ----

pub struct OrderedSwapRecord {
    pub field_00: i32,
    pub word_04: u32,
    pub half_08: u16,
    pub word_0c: u32,
    pub word_10: u32,
    pub word_14: u32,
    pub word_18: u32,
}

impl OrderedSwapRecord {
    pub fn byte_swap_all(&mut self) {
        self.word_04 = self.word_04.swap_bytes();
        self.word_18 = self.word_18.swap_bytes();
        self.word_14 = self.word_14.swap_bytes();
        self.half_08 = self.half_08.swap_bytes();
        self.word_0c = self.word_0c.swap_bytes();
        self.word_10 = self.word_10.swap_bytes();
    }
}

// ---- name search over the 73-entry global table ----

pub struct NamedRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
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
    pub name: String,
}

pub fn find_record_by_name(
    table: &[Option<&NamedRecord>; 73],
    name: &str,
    compare: &mut dyn FnMut(&str, &str) -> i32,
) -> i32 {
    let mut found = 73i32;
    for i in 0..73 {
        if found != 73 {
            break;
        }
        let candidate = table[i].map(|r| r.name.as_str()).unwrap_or("");
        if compare(candidate, name) == 0 {
            found = i as i32;
        }
    }
    found
}

// ---- kind-gated inner value (kinds 15 and 28), default 0 ----

pub struct InnerValue {
    pub field_00: i32,
    pub field_04: i32,
    pub value: i32,
}

pub struct KindInnerRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub kind: u8,
    pub field_24: i32,
    pub data: Option<Box<InnerValue>>,
}

impl KindInnerRecord {
    pub fn inner_value(&self) -> i32 {
        let mut result = 0i32;
        if self.kind == 15 || self.kind == 28 {
            if let Some(entry) = &self.data {
                result = entry.value;
            }
        }
        result
    }
}

// ---- global table field reads: +0x38 and +0x3c, index <= 72 ----

pub struct WideEntry {
    pub fields: [i32; 16],
}

pub fn entry_field_38(table: &[Option<&WideEntry>; 73], index: u32) -> i32 {
    let mut result = 0i32;
    if index <= 72 {
        if let Some(entry) = table[index as usize] {
            result = entry.fields[0x38 / 4];
        }
    }
    result
}

pub fn entry_field_3c(table: &[Option<&WideEntry>; 73], index: u32) -> i32 {
    let mut result = 0i32;
    if index <= 72 {
        if let Some(entry) = table[index as usize] {
            result = entry.fields[0x3c / 4];
        }
    }
    result
}

// ---- global table: hand out (pointer to +0x5c, count at +0x58) ----

pub struct CountedRecord {
    pub fields: [i32; 24],
}

pub fn entry_data_and_count<'a>(
    table: &'a [Option<&'a CountedRecord>; 73],
    index: u32,
    count: &mut i32,
) -> Option<&'a i32> {
    let mut result = None;
    *count = 0;
    if index <= 72 {
        if let Some(record) = table[index as usize] {
            result = Some(&record.fields[0x5c / 4]);
            *count = record.fields[0x58 / 4];
        }
    }
    result
}

// ---- stream value with a reference-resolved branch ----

pub trait RefStream {
    fn write_block(&mut self, bytes: &[u8]);
    fn read_reference(&mut self, out: &mut u32);
}

pub struct RefStreamValue {
    pub kind: u8,
    pub byte_01: u8,
    pub byte_02: u8,
    pub byte_03: u8,
    pub value: u32,
    pub first: u32,
    pub second: u32,
}

impl RefStreamValue {
    pub fn write_to(&mut self, stream: &mut dyn RefStream) {
        stream.write_block(&self.kind.to_le_bytes());
        stream.write_block(&self.first.to_le_bytes());
        stream.write_block(&self.second.to_le_bytes());
        if self.kind > 1 {
            if self.kind == 2 {
                stream.write_block(&self.value.to_le_bytes());
            }
        } else {
            let mut reference = 0u32;
            stream.read_reference(&mut reference);
            self.value = reference;
        }
    }
}

// ---- stream finish: read, close, free, clear ----

pub trait FinishStream {
    fn read_result(&mut self, out: &mut u32) -> bool;
    fn close(&mut self);
}

pub struct FinishOwner {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
    pub field_14: u32,
    pub field_18: u32,
    pub stream: Option<Box<dyn FinishStream>>,
    pub field_20: u32,
    pub result: u32,
}

impl FinishOwner {
    pub fn finish(&mut self, free_stream: &mut dyn FnMut(Box<dyn FinishStream>)) -> bool {
        match self.stream.as_mut() {
            Some(stream) => {
                if !stream.read_result(&mut self.result) {
                    return false;
                }
            }
            None => return false,
        }
        let mut finished = self.stream.take();
        if let Some(stream) = finished.as_mut() {
            stream.close();
        }
        if let Some(stream) = finished {
            free_stream(stream);
        }
        self.stream = None;
        true
    }
}

// ---- nested record read: header, presence byte, then the child ----

pub trait NestedReader {
    fn read_block(&mut self, bytes: &mut [u8]);
}

pub trait NestedChild {
    fn read_from(&mut self, reader: &mut dyn NestedReader);
}

pub struct NestedRecord<T: NestedChild> {
    pub field_00: i32,
    pub child: Option<T>,
    pub header: [u8; 4],
}

impl<T: NestedChild> NestedRecord<T> {
    pub fn read_from(&mut self, reader: &mut dyn NestedReader) {
        reader.read_block(&mut self.header);
        let mut flag = self.child.is_some();
        reader.read_block(&mut (flag as u8).to_le_bytes());
        if flag {
            if let Some(child) = self.child.as_mut() {
                child.read_from(reader);
            }
        }
    }
}

// ---- save with a swapped local copy and a child chunk call ----

pub trait ChunkPayload {
    fn write_chunk(&mut self, chunk_id: u32);
}

pub struct ChunkSaveOwner {
    pub field_00: i32,
    pub payload: Option<Box<dyn ChunkPayload>>,
    pub value: u32,
}

impl ChunkSaveOwner {
    pub fn save(
        &mut self,
        big_endian: bool,
        write_chunk: &mut dyn FnMut(u32, &[u8]),
    ) {
        let mut value = self.value;
        if big_endian {
            value = value.swap_bytes();
        }
        write_chunk(0x3245_4b50, &value.to_ne_bytes());
        if big_endian {
            value = value.swap_bytes();
        }
        let _ = value;
        if let Some(payload) = self.payload.as_mut() {
            payload.write_chunk(0x3244_4c50);
        }
    }
}

// ---- hash-bucket find with hash/equals seams ----

#[derive(Clone, Copy, PartialEq)]
pub struct BucketKey {
    pub item: u64,
    pub id: i16,
}

pub struct BucketNode {
    pub next: Option<Box<BucketNode>>,
    pub key: BucketKey,
    pub value: Option<u64>,
}

pub struct BucketTable {
    pub field_04: i32,
    pub buckets: Vec<Option<BucketNode>>,
}

impl BucketTable {
    pub fn find(
        &self,
        item: u64,
        id: i16,
        output: &mut Option<u64>,
        hash: &mut dyn FnMut(BucketKey) -> usize,
        equals: &mut dyn FnMut(BucketKey, BucketKey) -> bool,
    ) -> bool {
        let key = BucketKey { item, id };
        let mut node = self.buckets[hash(key)].as_ref();
        while let Some(current) = node {
            if equals(BucketKey { item, id }, current.key) {
                *output = current.value;
                return true;
            }
            node = current.next.as_deref();
        }
        false
    }
}

// ---- command dispatch through the function pointer at +0x54 ----

pub struct CommandRecord {
    pub fields: [i32; 21],
    pub call: Option<fn(i32, u32, f32, f32, i32)>,
}

pub fn dispatch_command(
    table: &[Option<&CommandRecord>],
    first: i32,
    index: u32,
    a: f32,
    b: f32,
    last: i32,
) {
    if index <= 0x48 {
        if let Some(command) = table.get(index as usize).copied().flatten() {
            if let Some(call) = command.call {
                call(first, index, a, b, last);
            }
        }
    }
}
