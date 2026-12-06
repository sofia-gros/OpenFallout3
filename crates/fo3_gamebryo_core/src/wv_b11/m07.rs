//! State create-or-destroy, threshold pair scans, escort comparison,
//! map insertion, schedule copy-or-default, guarded cleanups with two
//! members, and assorted stream records.

// ---- state: nonzero creates-or-updates, zero destroys ----

pub trait UpdatableState {
    fn update(&mut self, value: u32);
    fn destroy(&mut self);
}

pub struct StateHolder<T: UpdatableState> {
    pub field_00: u32,
    pub state: Option<T>,
}

impl<T: UpdatableState> StateHolder<T> {
    pub fn set_state(&mut self, value: u32, create: &mut dyn FnMut() -> T, free: &mut dyn FnMut(T)) {
        if value != 0 {
            if self.state.is_none() {
                self.state = Some(create());
            }
            self.state.as_mut().unwrap().update(value);
        } else {
            if let Some(mut old) = self.state.take() {
                old.destroy();
                free(old);
            }
            self.state = None;
        }
    }
}

// ---- buffer record read with a result byte passthrough ----

pub trait BufferManager {
    fn read_block(&mut self, out: &mut [u8]) -> i8;
    fn read_reference(&mut self, out: &mut [u8]) -> i8;
}

pub struct BufferRecord {
    pub kind: i8,
    pub field_04: i32,
    pub field_08: i32,
}

impl BufferRecord {
    pub fn read_from(&mut self, manager: &mut dyn BufferManager) -> i8 {
        manager.read_block(&mut self.kind.to_ne_bytes());
        manager.read_block(&mut self.field_04.to_ne_bytes());
        let mut result = self.kind;
        if self.kind >= 0 {
            if self.kind > 4 {
                if self.kind == 5 {
                    return manager.read_block(&mut self.field_08.to_ne_bytes());
                }
            } else {
                let mut temp = 0i32;
                result = manager.read_reference(&mut temp.to_ne_bytes());
                self.field_08 = temp;
            }
        }
        result
    }
}

// ---- threshold scan over (threshold, result) pairs ----

pub struct ThresholdPair {
    pub threshold: Option<i32>,
    pub result: Option<i32>,
}

pub struct ThresholdFallback {
    pub value: i32,
}

fn value_of(pair_value: Option<i32>, fallback: &mut ThresholdFallback) -> i32 {
    match pair_value {
        Some(v) => v,
        None => {
            fallback.value = 0;
            fallback.value
        }
    }
}

pub fn threshold_scan(
    key: i32,
    pairs: &[ThresholdPair],
    count: i32,
    fallback: &mut ThresholdFallback,
) -> i32 {
    let mut last = 0i32;
    let mut found = -1i32;
    for i in 0..count {
        if found >= 0 {
            break;
        }
        let pair = &pairs[i as usize];
        if key <= value_of(pair.threshold, fallback) {
            found = value_of(pair.result, fallback);
        } else {
            last = value_of(pair.result, fallback);
        }
    }
    if found >= 0 {
        return found;
    }
    last
}

// ---- constructor with mixed defaults ----

pub struct MixedDefaults {
    pub field_04: i32,
    pub field_08: i32,
    pub byte_0c: bool,
    pub byte_0d: bool,
    pub byte_0e: bool,
    pub byte_0f: bool,
    pub byte_10: bool,
    pub byte_11: bool,
    pub half_12: u16,
    pub half_14: u16,
    pub half_16: u16,
    pub value_18: f32,
    pub value_1c: f32,
    pub field_20: i32,
}

impl MixedDefaults {
    pub fn new() -> Self {
        let mut record = Self {
            field_04: 0,
            field_08: 0,
            byte_0c: false,
            byte_0d: false,
            byte_0e: false,
            byte_0f: false,
            byte_10: false,
            byte_11: false,
            half_12: 0,
            half_14: 0,
            half_16: 0,
            value_18: 1.0,
            value_1c: 2.0,
            field_20: 0,
        };
        record.field_04 = 0;
        record.field_08 = 0;
        record.field_20 = 0;
        record.byte_0c = false;
        record.byte_0d = false;
        record.byte_0e = true;
        record.byte_0f = true;
        record.byte_10 = false;
        record.byte_11 = false;
        record.half_12 = 1;
        record.half_14 = 1;
        record.half_16 = 6;
        record
    }
}

// ---- escort data comparison through a checked cast ----

pub trait EscortCompare {
    fn data_differs(&mut self, other: Option<&mut Self>) -> bool;
}

pub struct EscortData<T: EscortCompare> {
    pub record: Option<T>,
    pub field_08: i32,
    pub is_escort: bool,
}

impl<T: EscortCompare> EscortData<T> {
    pub fn differs_from(&mut self, data: Option<&mut EscortData<T>>) -> bool {
        let other = match data {
            None => return true,
            Some(d) => {
                if !d.is_escort {
                    return true;
                }
                d
            }
        };
        if let Some(record) = self.record.as_mut() {
            if record.data_differs(other.record.as_mut()) {
                return true;
            }
        } else if other.record.is_some() {
            return true;
        }
        self.field_08 != other.field_08
    }
}

// ---- map insert-or-update with bucket/equals/new-entry seams ----

#[derive(Clone, Copy, PartialEq)]
pub struct MapKey {
    pub item: u64,
    pub id: i16,
}

pub struct MapEntry {
    pub next: Option<Box<MapEntry>>,
    pub key: MapKey,
    pub value: u32,
}

pub struct InsertMap {
    pub size: u32,
    pub buckets: Vec<Option<MapEntry>>,
    pub count: u32,
}

impl InsertMap {
    pub fn insert(
        &mut self,
        key: MapKey,
        value: u32,
        bucket: &mut dyn FnMut(&InsertMap, MapKey) -> usize,
        equals: &mut dyn FnMut(MapKey, MapKey) -> bool,
        set_entry: &mut dyn FnMut(&mut MapEntry, MapKey, u32),
    ) {
        let index = bucket(self, key);
        let mut found = false;
        {
            let mut entry = self.buckets[index].as_ref();
            while let Some(current) = entry {
                if equals(key, current.key) {
                    found = true;
                    break;
                }
                entry = current.next.as_deref();
            }
        }
        if found {
            let mut entry = self.buckets[index].as_mut();
            while let Some(current) = entry {
                if equals(key, current.key) {
                    current.value = value;
                    return;
                }
                entry = current.next.as_deref_mut();
            }
            return;
        }
        let mut entry = MapEntry {
            next: None,
            key,
            value: 0,
        };
        set_entry(&mut entry, key, value);
        entry.next = self.buckets[index].take().map(Box::new);
        self.buckets[index] = Some(entry);
        self.count += 1;
    }
}

// ---- schedule copy-or-default ----

#[derive(Clone, Copy, Default)]
pub struct Schedule {
    pub month: i8,
    pub day_of_week: i8,
    pub date: i8,
    pub hour: i8,
    pub duration: i32,
}

impl Schedule {
    pub fn set_from(&mut self, other: &Schedule) {
        *self = *other;
    }
}

pub struct ScheduleOwner {
    pub fields: [i32; 13],
    pub schedule: Schedule,
}

impl ScheduleOwner {
    pub fn apply_schedule(&mut self, new_schedule: Option<&Schedule>) {
        match new_schedule {
            Some(schedule) => {
                self.schedule.set_from(schedule);
            }
            None => {
                let temp = Schedule::default();
                self.schedule.set_from(&temp);
            }
        }
    }
}

// ---- guarded cleanup of two members inside the guard scope ----

pub trait CleanupMember {
    fn destroy(&mut self);
}

pub struct DualCleanupOwner<T: CleanupMember, U: CleanupMember> {
    pub table: u64,
    pub choice: Option<T>,
    pub target: Option<U>,
}

pub fn dual_guarded_cleanup<T: CleanupMember, U: CleanupMember>(
    owner: &mut DualCleanupOwner<T, U>,
    derived_table: u64,
    base_table: u64,
    free_choice: &mut dyn FnMut(T),
    free_target: &mut dyn FnMut(U),
) {
    owner.table = derived_table;
    if let Some(mut choice) = owner.choice.take() {
        choice.destroy();
        free_choice(choice);
    }
    owner.choice = None;
    if let Some(mut target) = owner.target.take() {
        target.destroy();
        free_target(target);
    }
    owner.table = base_table;
    owner.target = None;
}

// ---- result triple dispatch on the selected id ----

#[derive(Clone, Copy)]
pub struct ResultTriple {
    pub first: u32,
    pub second: u32,
    pub third: u32,
}

pub struct TripleDispatch {
    pub fields: [u32; 11],
    pub selected: i32,
}

impl TripleDispatch {
    pub fn dispatch(
        &mut self,
        actor: u64,
        current_id: &mut dyn FnMut(&mut TripleDispatch) -> i32,
        on_match: &mut dyn FnMut(&mut TripleDispatch, &mut ResultTriple, u64) -> ResultTriple,
        on_other: &mut dyn FnMut(&mut TripleDispatch, &mut ResultTriple, u64) -> ResultTriple,
    ) -> ResultTriple {
        let mut successful = ResultTriple {
            first: 0,
            second: 0,
            third: 0,
        };
        let mut fallback = ResultTriple {
            first: 0,
            second: 0,
            third: 0,
        };
        if current_id(self) == self.selected {
            on_match(self, &mut successful, actor)
        } else {
            on_other(self, &mut fallback, actor)
        }
    }
}

// ---- clear package flags when the manager rejects the id ----

pub struct InfoFlags {
    pub fields: [i32; 11],
    pub flags: u32,
}

impl InfoFlags {
    pub fn is_top(&self) -> bool {
        self.flags & 0x8000_0000 != 0
    }
    pub fn is_high(&self) -> bool {
        (self.flags >> 30) & 1 != 0
    }
}

pub struct FlagClearOwner {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub value_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub flags_1c: u32,
}

impl FlagClearOwner {
    pub fn clear(&mut self, mask: u32) {
        self.flags_1c &= !mask;
    }
    pub fn apply_info(&mut self, info: &InfoFlags, manager_accepts: &mut dyn FnMut(i32) -> bool) {
        let value = self.value_0c;
        if !manager_accepts(value) {
            if info.is_top() {
                self.clear(0x8000);
            }
            if info.is_high() {
                self.clear(0x10000);
            }
        }
    }
}

// ---- factory: allocate and construct with one argument ----

pub struct FactoryProduct {
    pub fields: [i32; 49],
    pub field_c0: i32,
}

pub fn create_product(arg: i32, construct: &mut dyn FnMut(i32) -> FactoryProduct) -> FactoryProduct {
    construct(arg)
}

// ---- linear record search by id ----

pub struct IdRecord {
    pub data: Option<u64>,
    pub id: u16,
    pub word_06: u16,
}

pub struct IdRecordOwner {
    pub fields: [i32; 27],
    pub records: Vec<IdRecord>,
    pub count: u32,
}

impl IdRecordOwner {
    pub fn find_record(&mut self, id: u16) -> Option<&mut IdRecord> {
        for i in 0..self.count as usize {
            if self.records[i].id == id {
                return Some(&mut self.records[i]);
            }
        }
        None
    }
}

// ---- script resolution through a two-step checked cast ----

pub fn resolve_script(
    index: u32,
    context: &[Option<u64>],
    check: &mut dyn FnMut(&[Option<u64>], u32) -> bool,
    cast_form: &mut dyn FnMut(u64) -> Option<u64>,
    form_script: &mut dyn FnMut(u64) -> Option<u64>,
    cast_ref: &mut dyn FnMut(u64) -> Option<u64>,
    ref_base: &mut dyn FnMut(u64) -> u64,
) -> Option<u64> {
    let mut result = None;
    if check(context, index) {
        let form = context[index as usize + 1].unwrap_or(0);
        let converted = cast_form(form);
        if let Some(converted) = converted {
            result = form_script(converted);
        } else {
            let reference = cast_ref(form);
            if let Some(reference) = reference {
                let converted = cast_form(ref_base(reference));
                match converted {
                    None => result = None,
                    Some(converted) => result = form_script(converted),
                }
            }
        }
    }
    result
}

// ---- short-key map insert-or-update through table slots ----

pub struct ShortInsertMap {
    pub hash_size: u32,
    pub buckets: Vec<Option<crate::wv_b11::m05::ShortMapNode>>,
    pub count: u32,
}

impl ShortInsertMap {
    pub fn insert(
        &mut self,
        key: u16,
        value: crate::wv_b11::m05::ShortPair,
        hash: &mut dyn FnMut(&ShortInsertMap, u16) -> usize,
        equals: &mut dyn FnMut(&ShortInsertMap, u16, u16) -> bool,
        new_node: &mut dyn FnMut(&ShortInsertMap) -> crate::wv_b11::m05::ShortMapNode,
        set_node: &mut dyn FnMut(&ShortInsertMap, &mut crate::wv_b11::m05::ShortMapNode, u16, crate::wv_b11::m05::ShortPair),
    ) {
        let index = hash(self, key);
        let mut found = false;
        {
            let mut node = self.buckets[index].as_ref();
            while let Some(current) = node {
                if equals(self, key, current.key) {
                    found = true;
                    break;
                }
                node = current.next.as_deref();
            }
        }
        if found {
            let mut depth = 0usize;
            {
                let mut node = self.buckets[index].as_ref();
                while let Some(current) = node {
                    if equals(self, key, current.key) {
                        break;
                    }
                    depth += 1;
                    node = current.next.as_deref();
                }
            }
            let mut node = self.buckets[index].as_mut();
            for _ in 0..depth {
                node = node.unwrap().next.as_deref_mut();
            }
            if let Some(current) = node {
                current.value = value;
            }
            return;
        }
        let mut node = new_node(self);
        set_node(self, &mut node, key, value);
        node.next = self.buckets[index].take().map(Box::new);
        self.buckets[index] = Some(node);
        self.count += 1;
    }
}

// ---- typed data pointer by kind ----

pub struct TypedData {
    pub field_00: i32,
    pub ptr_04: Option<u64>,
    pub ptr_08: Option<u64>,
    pub ptr_0c: Option<u64>,
}

pub struct TypedDataOwner {
    pub fields: [i32; 8],
    pub kind: u8,
    pub byte_21: u8,
    pub word_22: u16,
    pub field_24: i32,
    pub data: Option<Box<TypedData>>,
}

impl TypedDataOwner {
    pub fn typed_pointer(&self) -> Option<u64> {
        if let Some(data) = &self.data {
            if self.kind == 0x0f || self.kind == 0x1c {
                return data.ptr_0c;
            }
        }
        if let Some(data) = &self.data {
            if self.kind == 3 {
                return data.ptr_04;
            }
        }
        if let Some(data) = &self.data {
            if self.kind == 2 {
                return data.ptr_04;
            }
        }
        if let Some(data) = &self.data {
            if self.kind == 9 {
                return data.ptr_04;
            }
        }
        if let Some(data) = &self.data {
            if self.kind == 8 {
                return data.ptr_04;
            }
        }
        if let Some(data) = &self.data {
            if self.kind == 1 {
                return data.ptr_04;
            }
        }
        if let Some(data) = &self.data {
            if self.kind == 0x10 {
                return data.ptr_08;
            }
        }
        None
    }
}

// ---- chunk record write from a value record ----

pub struct ChunkValue {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub key_field: u32,
    pub address: u32,
}

#[derive(Clone, Copy)]
pub struct ChunkRecord {
    pub header: u32,
    pub data: u32,
    pub key: u32,
}

pub struct ChunkRecordOwner {
    pub kind: u8,
    pub field_04: u32,
    pub value: Option<Box<ChunkValue>>,
}

impl ChunkRecordOwner {
    pub fn write_record(
        &self,
        big_endian: bool,
        write: &mut dyn FnMut(&[u8]),
    ) {
        let mut record = ChunkRecord {
            header: 0,
            data: 0,
            key: 0,
        };
        record.header = self.kind as u32;
        if self.kind == 5 {
            record.data = self.value.as_ref().map_or(0, |v| v.address);
        } else if let Some(value) = &self.value {
            record.data = value.key_field;
        }
        record.key = if self.kind == 0xff || self.kind == 1 {
            0
        } else {
            self.field_04
        };
        if big_endian {
            record.data = record.data.swap_bytes();
            record.key = record.key.swap_bytes();
        }
        let mut bytes = [0u8; 12];
        bytes[0..4].copy_from_slice(&record.header.to_ne_bytes());
        bytes[4..8].copy_from_slice(&record.data.to_ne_bytes());
        bytes[8..12].copy_from_slice(&record.key.to_ne_bytes());
        write(&bytes);
    }
}

// ---- packed byte constructor from three integers and two floats ----

pub struct PackedBytes {
    pub table: u64,
    pub next: Option<u64>,
    pub previous: Option<u64>,
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub empty: bool,
    pub count: u16,
    pub first: u16,
    pub last: u16,
    pub value_18: f32,
    pub value_1c: f32,
    pub owner: Option<u64>,
}

impl PackedBytes {
    pub fn new(x: u32, y: u32, z: u32, p: f32, q: f32, table: u64) -> Self {
        Self {
            table,
            next: None,
            previous: None,
            a: x as u8,
            b: (x >> 8) as u8,
            c: (x >> 16) as u8,
            d: (x >> 24) as u8,
            e: y as u8,
            empty: (y >> 16) as u16 <= 0,
            count: (y >> 16) as u16,
            first: z as u16,
            last: (z >> 16) as u16,
            value_18: p,
            value_1c: q,
            owner: None,
        }
    }
}

// ---- ordered save sequence over the parts ----

pub trait SavePart {
    fn save_part(&mut self);
}

pub trait SavePartC {
    fn save_with_icon(&mut self, icon: u32);
}

pub struct SaveText {
    pub data: String,
    pub count: u16,
    pub word_06: u16,
}

impl SaveText {
    pub fn length(&self) -> u32 {
        if self.count == 0xffff {
            self.data.len() as u32
        } else {
            self.count as u32
        }
    }
}

pub struct SaveObject<A: SavePart, B: SavePart, C: SavePartC> {
    pub fields: [i32; 6],
    pub part_a: A,
    pub part_b: B,
    pub part_c: C,
    pub text: SaveText,
}

impl<A: SavePart, B: SavePart, C: SavePartC> SaveObject<A, B, C> {
    pub fn save(
        &mut self,
        prepare: &mut dyn FnMut(&mut SaveObject<A, B, C>),
        emit_text: &mut dyn FnMut(u32, &str, u32),
        finish: &mut dyn FnMut(&mut SaveObject<A, B, C>),
    ) {
        prepare(self);
        self.part_a.save_part();
        self.part_b.save_part();
        self.part_c.save_with_icon(0x4e4f_4349);
        if self.text.length() != 0 {
            let length = self.text.length();
            emit_text(0x4d41_4e41, &self.text.data.clone(), length + 1);
        }
        finish(self);
    }
}

// ---- kind-gated flag setter on an extra record, creating it on demand ----

pub struct ExtraFlag {
    pub pad_00: [u8; 0x10],
    pub flag: bool,
    pub pad_11: [u8; 0x0f],
}

pub struct ExtraFlagOwner {
    pub pad_00: [u8; 0x20],
    pub kind: u8,
    pub pad_21: [u8; 7],
    pub extra: Option<Box<ExtraFlag>>,
}

impl ExtraFlagOwner {
    pub fn set_flag(&mut self, value: bool, create: &mut dyn FnMut() -> Box<ExtraFlag>) {
        if self.kind == 0x0f || self.kind == 0x1c {
            if self.extra.is_none() {
                self.extra = Some(create());
            }
            self.extra.as_mut().unwrap().flag = value;
        }
    }
}

// ---- splice-drain a node chain, then destroy the remainder ----

pub struct SpliceChainNode<T> {
    pub item: Option<T>,
    pub next: Option<Box<SpliceChainNode<T>>>,
}

pub struct SpliceChainOwner<T> {
    pub field_00: i32,
    pub head: Option<Box<SpliceChainNode<T>>>,
    pub vector: [f32; 3],
}

impl<T> SpliceChainOwner<T> {
    pub fn drain_and_clear(
        &mut self,
        free_item: &mut dyn FnMut(T),
        destroy_node: &mut dyn FnMut(SpliceChainNode<T>),
        global_vector: [f32; 3],
    ) {
        self.field_00 = 0;
        while let Some(head) = self.head.as_mut() {
            if head.next.is_none() && head.item.is_none() {
                break;
            }
            if let Some(item) = head.item.take() {
                free_item(item);
            }
            let mut head_box = self.head.take().unwrap();
            if let Some(mut next) = head_box.next.take() {
                head_box.next = next.next.take();
                head_box.item = next.item.take();
                next.next = None;
                let next_owned = *next;
                self.head = Some(head_box);
                destroy_node(next_owned);
            } else {
                head_box.item = None;
                self.head = Some(head_box);
            }
        }
        if let Some(remaining) = self.head.take() {
            destroy_node(*remaining);
        }
        self.head = None;
        self.vector = global_vector;
    }
}

// ---- chunk write with a source-resolved value ----

pub struct ChunkSource {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
}

pub struct SourceChunk {
    pub kind: u8,
    pub source: Option<Box<ChunkSource>>,
    pub field_08: i32,
    pub field_0c: i32,
}

impl SourceChunk {
    pub fn write_to(&self, writer: &mut dyn crate::wv_b11::m05::GlobalStream) {
        writer.write_block(&self.kind.to_ne_bytes());
        writer.write_block(&self.field_08.to_ne_bytes());
        writer.write_block(&self.field_0c.to_ne_bytes());
        match self.kind {
            0 | 1 => {
                let mut value = 0i32;
                if let Some(source) = &self.source {
                    value = source.field_0c;
                }
                writer.write_form_id(&value.to_ne_bytes());
            }
            2 => {
                let ptr_value = self.source.as_deref().map_or(0, |s| s.field_00);
                writer.write_block(&ptr_value.to_ne_bytes());
            }
            _ => {}
        }
    }
}

// ---- cell load: two fields, a form id, then the cell check ----

pub trait CellObject {
    fn check(&mut self) -> Option<u64>;
}

pub struct CellLoad {
    pub field_00: i32,
    pub field_04: i32,
    pub value_08: u32,
    pub cell: Option<Box<dyn CellObject>>,
    pub value_10: u32,
}

impl CellLoad {
    pub fn load(
        &mut self,
        stream: &mut dyn BufferManager,
        fetch_cell: &mut dyn FnMut(u32) -> Option<Box<dyn CellObject>>,
    ) -> bool {
        let mut result = true;
        stream.read_block(&mut self.value_08.to_ne_bytes());
        stream.read_block(&mut self.value_10.to_ne_bytes());
        let mut form_id = 0u32;
        stream.read_reference(&mut form_id.to_ne_bytes());
        self.cell = fetch_cell(form_id);
        match self.cell.as_mut() {
            None => result = false,
            Some(cell) => {
                if cell.check().is_none() {
                    result = false;
                }
            }
        }
        result
    }
}

// ---- copy out the two vectors, always true ----

pub struct VectorPair {
    pub fields: [i32; 44],
    pub field_b0: i32,
    pub first: [i32; 3],
    pub second: [i32; 3],
}

impl VectorPair {
    pub fn copy_vectors(&self, out1: &mut [i32; 3], out2: &mut [i32; 3]) -> bool {
        *out1 = self.first;
        *out2 = self.second;
        true
    }
}

// ---- grid index: stride * row + column ----

pub trait GridQuery {
    fn cell_of(&mut self, position: u64, row: &mut u32, column: &mut u32);
}

pub struct GridIndexOwner {
    pub fields: [i32; 43],
    pub grid: Box<dyn GridQuery>,
    pub stride: u32,
}

impl GridIndexOwner {
    pub fn index_of(&mut self, position: u64) -> u32 {
        let mut row = 0u32;
        let mut column = 0u32;
        self.grid.cell_of(position, &mut row, &mut column);
        self.stride * row + column
    }
}
